//! Factory: a generator and a crusher. The engine keeps their slots and numbers, moves items with
//! hoppers, hands the energy over and shows their menus (see mod.toml); this code says what happens
//! in their turns. On the client it tells recipe viewers how crushing looks (API 0.4.66). On the
//! server it keeps in memory which of its machines stand in loaded chunks, as a mod with a network
//! of machines would (`machine-life-handler`, API 0.4.110): `/factory machines` says how many.
//! `/factory still` changes them all at once outside their turns, as a network changes the
//! machines on it, without waking them (`machines::set_states`, `put_values`, `put_slots`,
//! API 0.4.113). It knows who looks into its machines from the news of their menus
//! (`menu-handler`, API 0.4.114): `/factory viewers` compares that with `machines::viewers`, and
//! `/factory close` closes the caller's menu. Its hand crusher shows in a `shown` slot what the
//! ore will become and crushes one at a click there, both in the middle of the click
//! (`menu-slot-handler`, API 0.4.115).

use std::collections::BTreeSet;

use mcr_mod::api::catalog::{self, KindLook, LookArea, LookLabel, LookProgress, LookSpot};
use mcr_mod::api::host::current_side;
use mcr_mod::api::inventory::{BlockRef, Slot};
use mcr_mod::api::machines::{Machine, Picture, Ticking, Update, ValueChange, Viewing};
use mcr_mod::api::types::Side;
use mcr_mod::events::{GuiEvent, ShownTake, ShownTaken};
use mcr_mod::prelude::*;
use mcr_mod::{Gui, MachineLife, MenuSlots, Menus};

/// Energy a machine holds.
const CAPACITY: i32 = 10_000;
/// Energy a burning generator makes in a tick, and a crusher uses.
const MADE: i32 = 40;
const USED: i32 = 20;
/// Ticks a piece of coal burns.
const BURN_TICKS: i32 = 1600;
/// Ticks a recipe takes that does not say.
const CRUSH_TICKS: i32 = 200;
/// The values of the crusher's water: how much, and which fluid (API 0.4.30).
const WATER: usize = 10;
const FLUID: usize = 11;
/// 1 while the crusher crushes: it hums and smokes (`[machines.working]`).
const BUSY: usize = 12;
/// What the speed upgrades in its slot make (API 0.4.44): thousandths of the ticks of a recipe,
/// and the energy of a tick. A crusher saved before it had them reads 0: then the constants.
const SPEED: usize = 13;
const USE: usize = 14;
/// The value `energy` of a generator.
const GENERATOR_ENERGY: u32 = 2;

/// Where a machine stands: its dimension and block.
type Place = (String, i32, i32, i32);

struct Factory {
    /// The machines of the mod in loaded chunks.
    here: BTreeSet<Place>,
    /// Players with the menu of a machine open, by the news of the menus.
    looking: BTreeSet<(String, Place)>,
}

fn place(machine: &Machine) -> Place {
    let at = &machine.block;
    (at.dimension.clone(), at.pos.x, at.pos.y, at.pos.z)
}

fn held(machine: &Machine, index: i32) -> Option<&ItemStack> {
    let slot = machine.slots.iter().find(|s| s.index == index)?;
    Some(&slot.item)
}

/// `"ticks": 300` in a recipe file.
fn ticks_of(json: &str) -> Option<i32> {
    let rest = json.split_once("\"ticks\"")?.1.trim_start();
    let number = rest.strip_prefix(':')?.trim_start();
    let end = number.find(|c: char| !c.is_ascii_digit());
    number[..end.unwrap_or(number.len())].parse().ok()
}

/// `lit=true` when the block has to change.
fn lit(machine: &Machine, on: bool) -> String {
    match machine.state.contains("lit=true") == on {
        true => String::new(),
        false => format!("lit={on}"),
    }
}

/// Crushes the input while there is energy and room for the result.
fn crusher(index: u32, turn: &Ticking) -> Update {
    let machine = &turn.machine;
    let (mut progress, mut energy) = (machine.values[0], machine.values[2]);
    let mut total = 0;
    let mut slots = Vec::new();
    let input = held(machine, 0);
    let (mut water, mut fluid) = (machine.values[WATER], machine.values[FLUID]);
    let tank = [recipes::FluidAmount {
        fluid,
        amount: water.max(0) as u32,
    }];
    let found = input.and_then(|i| {
        recipes::find_with_fluids("factory:crushing", std::slice::from_ref(i), &tank)
    });
    let result = found.as_ref().and_then(|f| f.results.first());
    let output = held(machine, 1);
    let room = |result: &ItemStack| match output {
        None => true,
        Some(there) => there.same_item(result) && there.count + result.count <= 64,
    };
    let mut works = false;
    if let (Some(input), Some(found), Some(result)) = (input, &found, result)
        && room(result)
    {
        let number = |place: usize, or: i32| match machine.values.get(place) {
            Some(n) if *n > 0 => *n,
            _ => or,
        };
        let ticks = ticks_of(&found.recipe.json).unwrap_or(CRUSH_TICKS);
        total = (ticks * number(SPEED, 1000) / 1000).max(1);
        let cost = number(USE, USED) * turn.elapsed as i32;
        works = energy >= cost;
        if works {
            energy -= cost;
            progress += turn.elapsed as i32;
        }
        if progress >= total {
            progress = 0;
            let taken = found.taken.first().map_or(1, |t| t.count);
            water -= found.drained.first().map_or(0, |d| d.count as i32);
            if water <= 0 {
                (water, fluid) = (0, 0);
            }
            let there = output.map_or(0, |o| o.count);
            slots.push(Slot {
                index: 0,
                item: input.with_count(input.count.saturating_sub(taken)),
            });
            slots.push(Slot {
                index: 1,
                item: result.with_count(there + result.count),
            });
        }
    } else {
        progress = 0;
    }
    // The other numbers are the faces and redstone, which the player sets.
    let mut values = machine.values.clone();
    values[..3].copy_from_slice(&[progress, total, energy]);
    (values[WATER], values[FLUID]) = (water, fluid);
    if let Some(busy) = values.get_mut(BUSY) {
        *busy = i32::from(works);
    }
    Update {
        index,
        values,
        slots,
        state: lit(machine, works),
        // Nothing to do until something is put in or taken out, or energy comes.
        next: (!works).then_some(0),
    }
}

/// What one ore in the slot of a hand crusher becomes: what its crushing recipe makes.
fn crushed(ore: Option<&ItemStack>) -> ItemStack {
    let one = ore
        .filter(|ore| !ore.is_empty())
        .map(|ore| ore.with_count(1));
    let found = one.and_then(|one| recipes::find("factory:crushing", std::slice::from_ref(&one)));
    let made = found.and_then(|found| found.results.into_iter().next());
    made.unwrap_or_else(ItemStack::empty)
}

fn same_stack(a: &ItemStack, b: &ItemStack) -> bool {
    (a.is_empty() && b.is_empty()) || (a.same_item(b) && a.count == b.count)
}

/// The turn of a hand crusher, when ore came in through a hopper: its `shown` slot keeps up.
fn hand_crusher(index: u32, turn: &Ticking) -> Update {
    let machine = &turn.machine;
    let made = crushed(held(machine, 0));
    let shows = held(machine, 1).cloned().unwrap_or_else(ItemStack::empty);
    let slots = match same_stack(&shows, &made) {
        true => Vec::new(),
        false => vec![Slot {
            index: 1,
            item: made,
        }],
    };
    Update {
        index,
        values: Vec::new(),
        slots,
        state: String::new(),
        next: Some(0),
    }
}

/// Burns coal while there is room for the energy. The port in mod.toml gives it to others.
fn generator(index: u32, turn: &Ticking) -> Update {
    let machine = &turn.machine;
    let (mut burning, mut fuel, mut energy) =
        (machine.values[0], machine.values[1], machine.values[2]);
    let mut slots = Vec::new();
    if burning > 0 {
        burning = (burning - turn.elapsed as i32).max(0);
        energy = (energy + MADE).min(CAPACITY);
    }
    if burning == 0
        && energy < CAPACITY
        && let Some(coal) = held(machine, 0)
    {
        burning = BURN_TICKS;
        fuel = BURN_TICKS;
        slots.push(Slot {
            index: 0,
            item: coal.with_count(coal.count - 1),
        });
    }
    Update {
        index,
        values: vec![burning, fuel, energy],
        slots,
        state: lit(machine, burning > 0),
        // Without a fire it waits for coal, or for somebody to use what it has.
        next: (burning == 0).then_some(0),
    }
}

impl Mod for Factory {
    fn start(_config: Config) -> Result<Self, String> {
        if current_side() == Side::Server {
            Command::new(
                "factory",
                "Says how many machines of the factory stand in loaded chunks",
            )
            .then(literal("machines").runs())
            .then(literal("still").runs())
            .then(literal("viewers").runs())
            .then(literal("close").runs())
            .then(literal("picture").runs())
            .register()?;
        }
        Ok(Self {
            here: BTreeSet::new(),
            looking: BTreeSet::new(),
        })
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        if call.has("still") {
            return self.still();
        }
        if call.has("picture") {
            return self.picture();
        }
        if call.has("viewers") {
            return Ok(self.viewers(call.player.as_ref().map(|p| p.uuid.as_str())));
        }
        if call.has("close") {
            let closed = call
                .player
                .as_ref()
                .is_some_and(|p| machines::close_menu(&p.uuid));
            let said = if closed {
                "factory closed the menu"
            } else {
                "nothing to close"
            };
            reply(&Text::Plain(said.into()));
            return Ok(i32::from(closed));
        }
        let count = self.here.len();
        reply(&Text::Plain(format!("factory knows {count} machines")));
        Ok(i32::try_from(count).unwrap_or(i32::MAX))
    }
}

impl Factory {
    /// `/factory still`: every machine of the factory lit, every generator with 777 energy and a
    /// piece of coal in its slot, all in a few calls and without a turn for any of them. They see
    /// it in their next turn, when something wakes them.
    fn still(&self) -> Result<i32, String> {
        let known = self.here.iter().filter_map(|(dimension, x, y, z)| {
            machines::get(&BlockRef {
                dimension: dimension.clone(),
                pos: BlockPos::new(*x, *y, *z),
            })
        });
        let known: Vec<Machine> = known.collect();
        let lit: Vec<(BlockRef, String)> = known
            .iter()
            .map(|m| (m.block.clone(), "lit=true".to_owned()))
            .collect();
        let changed = machines::set_states(&lit)?;
        let generators: Vec<&Machine> = known
            .iter()
            .filter(|m| m.kind == "factory:generator")
            .collect();
        let energy: Vec<ValueChange> = generators
            .iter()
            .map(|m| ValueChange {
                block: m.block.clone(),
                index: GENERATOR_ENERGY,
                value: 777,
            })
            .collect();
        let wrote = machines::put_values(&energy);
        for generator in &generators {
            let coal = Slot {
                index: 0,
                item: ItemStack::new("minecraft:coal", 1),
            };
            machines::put_slots(&generator.block, &[coal])?;
        }
        reply(&Text::Plain(format!(
            "factory lit {changed} blocks and wrote {wrote} values"
        )));
        Ok(i32::try_from(changed).unwrap_or(i32::MAX))
    }
}

impl Factory {
    /// `/factory picture`: the picture slot of every hand crusher asks for a hundred raw iron, as
    /// far as the slot lets (`machines::set_pictures`), and says what it reads back
    /// (`machines::picture_at`, API 0.4.116).
    fn picture(&self) -> Result<i32, String> {
        let mut said = Vec::new();
        for (dimension, x, y, z) in &self.here {
            let block = BlockRef {
                dimension: dimension.clone(),
                pos: BlockPos::new(*x, *y, *z),
            };
            let kind = machines::get(&block).map(|m| m.kind);
            if kind.as_deref() != Some("factory:hand_crusher") {
                continue;
            }
            let wish = Picture {
                item: Some(ItemStack::new("minecraft:raw_iron", 1)),
                fluid: None,
                amount: 100,
            };
            machines::set_pictures(&block, &[(2, Some(wish))])?;
            if let Some(seen) = machines::picture_at(&block, 2) {
                let what = seen.item.map(|item| item.item).or(seen.fluid);
                said.push(format!("{} of {}", seen.amount, what.unwrap_or_default()));
            }
        }
        reply(&Text::Plain(format!(
            "factory pictures {}",
            said.join(", ")
        )));
        Ok(i32::try_from(said.len()).unwrap_or(i32::MAX))
    }

    /// `/factory viewers`: who looks into the machines by the news of their menus, by
    /// `machines::viewers`, and the menu the caller has open.
    fn viewers(&self, caller: Option<&str>) -> i32 {
        let by_news = self.looking.len();
        let at = |(dimension, x, y, z): &Place| BlockRef {
            dimension: dimension.clone(),
            pos: BlockPos::new(*x, *y, *z),
        };
        let by_viewers: usize = self
            .here
            .iter()
            .map(|p| machines::viewers(&at(p)).len())
            .sum();
        let menu = caller.and_then(machines::menu_of);
        let menu = menu.map_or_else(|| "none".to_owned(), |m| m.menu);
        reply(&Text::Plain(format!(
            "factory sees {by_news} by news, {by_viewers} by viewers, menu {menu}"
        )));
        i32::try_from(by_news).unwrap_or(i32::MAX)
    }
}

fn looker(viewing: &Viewing) -> Option<(String, Place)> {
    let block = viewing.menu.block.as_ref()?;
    let place = (
        block.dimension.clone(),
        block.pos.x,
        block.pos.y,
        block.pos.z,
    );
    Some((viewing.player.clone(), place))
}

/// Its hand crushers, in the middle of a click on their menu.
impl MenuSlots for Factory {
    /// Ore went in or out: the `shown` slot says what it becomes.
    fn slots_changed(&mut self, viewing: Viewing) -> Vec<Slot> {
        let block = viewing.menu.block;
        let machine = block.and_then(|block| machines::get(&block));
        match machine {
            Some(m) if m.kind == "factory:hand_crusher" => vec![Slot {
                index: 1,
                item: crushed(held(&m, 0)),
            }],
            _ => Vec::new(),
        }
    }

    /// A click on the `shown` slot crushes one ore, if what it makes fits.
    fn take_shown(&mut self, take: ShownTake) -> Option<ShownTaken> {
        let machine = machines::get(take.viewing.menu.block.as_ref()?)?;
        let ore = held(&machine, 0)?.clone();
        let made = crushed(Some(&ore));
        if made.is_empty() || made.count > take.room {
            return None;
        }
        let left = ore.with_count(ore.count - 1);
        let next = crushed(Some(&left));
        Some(ShownTaken {
            item: made,
            slots: vec![
                Slot {
                    index: 0,
                    item: left,
                },
                Slot {
                    index: 1,
                    item: next,
                },
            ],
        })
    }
}

impl Menus for Factory {
    fn menus_opened(&mut self, menus: Vec<Viewing>) {
        self.looking.extend(menus.iter().filter_map(looker));
    }

    fn menus_closed(&mut self, menus: Vec<Viewing>) {
        for viewing in &menus {
            if let Some(looker) = looker(viewing) {
                self.looking.remove(&looker);
            }
        }
    }
}

impl MachineLife for Factory {
    fn machines_loaded(&mut self, machines: Vec<Machine>) {
        self.here.extend(machines.iter().map(place));
    }

    fn machines_unloaded(&mut self, machines: Vec<Machine>) {
        for machine in &machines {
            self.here.remove(&place(machine));
        }
    }
}

impl Machines for Factory {
    fn tick_machines(&mut self, machines: Vec<Ticking>) -> Vec<Update> {
        let turns = (0..).zip(&machines);
        turns
            .map(|(index, turn)| match turn.machine.kind.as_str() {
                "factory:generator" => generator(index, turn),
                "factory:hand_crusher" => hand_crusher(index, turn),
                _ => crusher(index, turn),
            })
            .collect()
    }

    fn machine_event(&mut self, event: MachineEvent) -> bool {
        match event {
            MachineEvent::Placed(placed) => {
                self.here.insert(place(&placed.machine));
            }
            MachineEvent::Removed(machine) => {
                self.here.remove(&place(&machine));
            }
            // "clear" of the crusher; the engine itself turns the buttons of the faces.
            MachineEvent::Pressed(pressed) if pressed.button == "clear" => {
                machines::set_value(&pressed.machine.block, "progress", 0);
            }
            _ => {}
        }
        false
    }
}

/// How recipe viewers draw crushing (API 0.4.66): the raw metal, an arrow that fills over the
/// recipe's ticks, the dust, the seconds under the arrow and what it costs over it.
fn crushing_look() -> KindLook {
    let spot = |x, y| LookSpot { x, y };
    KindLook {
        kind: "factory:crushing".into(),
        width: 110,
        height: 36,
        // Operations of `gui.draw`: a grey panel with a dark edge (1 fill, 3 outline).
        ops: vec![1, 0, 0, 110, 36, 0xFFC6_C6C6, 3, 0, 0, 110, 36, 0xFF55_5555],
        text: String::new(),
        inputs: vec![spot(12, 6)],
        outputs: vec![spot(80, 6)],
        progress: Some(LookProgress {
            x: 43,
            y: 7,
            width: 24,
            height: 16,
            flags: 0,
            sprite: "minecraft:container/furnace/burn_progress".into(),
        }),
        labels: vec![LookLabel {
            x: 55,
            y: 26,
            color: 0xFF40_4040,
            flags: 2,
            widest: 0,
            text: "{seconds} s".into(),
        }],
        areas: vec![LookArea {
            x: 43,
            y: 7,
            width: 24,
            height: 16,
            tooltip: format!("{USED} energy a tick, {{ticks}} ticks"),
        }],
    }
}

impl Gui for Factory {
    fn gui_event(&mut self, event: GuiEvent) -> bool {
        // On the client: there is no catalogue in `start`, nor on the server.
        if matches!(event, GuiEvent::CatalogReady)
            && let Err(err) = catalog::set_kind_look(&crushing_look())
        {
            mcr_mod::api::log::write(mcr_mod::api::log::Level::Warn, &err);
        }
        false
    }
}

mcr_mod::run!(Factory, machines, gui, machine_life, menus, menu_slots);
