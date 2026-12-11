//! Factory: a generator and a crusher. The engine keeps their slots and numbers, moves items with
//! hoppers, hands the energy over and shows their menus (see mod.toml); this code says what happens
//! in their turns. On the client it tells recipe viewers how crushing looks (API 0.4.66).

use mcr_mod::Gui;
use mcr_mod::api::catalog::{self, KindLook, LookArea, LookLabel, LookProgress, LookSpot};
use mcr_mod::api::inventory::Slot;
use mcr_mod::api::machines::{Machine, Ticking, Update};
use mcr_mod::events::GuiEvent;
use mcr_mod::prelude::*;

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

struct Factory;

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
        Ok(Self)
    }
}

impl Machines for Factory {
    fn tick_machines(&mut self, machines: Vec<Ticking>) -> Vec<Update> {
        let turns = (0..).zip(&machines);
        turns
            .map(|(index, turn)| match turn.machine.kind.as_str() {
                "factory:generator" => generator(index, turn),
                _ => crusher(index, turn),
            })
            .collect()
    }

    fn machine_event(&mut self, event: MachineEvent) -> bool {
        // "clear" of the crusher; the engine itself turns the buttons of the faces.
        if let MachineEvent::Pressed(pressed) = event
            && pressed.button == "clear"
        {
            machines::set_value(&pressed.machine.block, "progress", 0);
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
        if matches!(event, GuiEvent::CatalogReady) {
            if let Err(err) = catalog::set_kind_look(&crushing_look()) {
                mcr_mod::api::log::write(mcr_mod::api::log::Level::Warn, &err);
            }
        }
        false
    }
}

mcr_mod::run!(Factory, machines, gui);
