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
//! (`menu-slot-handler`, API 0.4.115). `/factory pocket` opens the same crusher without a block,
//! a menu of the player's own (`[[player_menus]]`), whose clicks the same handler hears (API 0.4.229):
//! it takes back what it cannot crush (`machines::refuse_click`) and names the dust as the player types
//! in its field (`menu-text-handler`). `/factory pocket <name or UUID>` opens the pocket of another
//! player to an operator (`machines::open_menu_of`, API 0.4.229): both move the same ore, and of a player
//! who is away it shows what the player's file holds. `/factory workbench` opens the grid of a crafting table where
//! there is none, as a Philosopher's Stone does (`machines::open_game_menu`, API 0.4.229).
//! `/factory toast` shows the caller toasts of the mod, as
//! AE2 says that a crafting job is done (`overlays::show_toast`, API 0.4.120). The pick-block key
//! on a hand crusher gives a battery, as the mod says (`pick-handler`, API 0.4.124), and a hit
//! with an empty hand on it is taken instead of digging it (`block-hit-handler`, API 0.4.125).
//! Its sensor is a part on a side of a cable bus, and its frame a bus of its own: `/factory part`
//! puts a sensor on, names the parts there and takes it off again (`machines::put_part`,
//! `parts_at`, `take_part`, API 0.4.129).
//! A battery that a dispenser fires at a crusher charges it with 1000 energy (`dispense-handler`,
//! API 0.4.130). Its void and fountain keep containers of their own (`inventory-handler`,
//! API 0.4.134): the void takes everything hoppers and pipes bring and keeps none of it, the
//! fountain gives stone without end. Its sorter is a chest with slots and a menu as any other, whose
//! code answers hoppers and pipes all the same (API 0.4.229): in goes only what the picture in its first
//! slot shows, and the last of it stays. A click on the picture, with whatever it is, takes it away
//! (`machines::clicked`). A recipe of its code (`crafting-handler`, API 0.4.137): a speed
//! upgrade beside a raw iron in a crafting grid grinds it into two iron dust and stays in the grid,
//! as a knife of AE2 does. Its silo counts what goes into it in the memory of this code, without a
//! word to the engine for each thing, and writes the number down when somebody looks at the silo
//! (`machine-settle-handler`, API 0.4.147), as a network of AE2 does with its storage cells. Hoppers
//! reach it only from above (`machines::set_gates`, API 0.4.147). Its first version saved the energy
//! of a generator as `charge`: such a generator goes through this code once, with its chunk
//! (`old-data-handler` and `save_version` in mod.toml, API 0.4.162). So does every machine that stands for
//! one of a mod of Forge in a world of Minecraft 1.7.10 (`[forge]` in mod.toml, API 0.4.178). A battery of
//! that mod had its energy in its tag: the code says what battery it is now (`old-item-handler`, API 0.4.232).
//! `/factory old` says what that mod kept of the caller in a file of its own (`storage::old_player_file`,
//! `world::old_block`, API 0.4.232).
//! A charged battery (`custom_data` with `charged`) is an ingredient of its code in recipes of the
//! game (`{"type": "factory:charged"}` in `data/factory/recipe/charged_generator.json`,
//! `ingredient-handler`), and the same predicate of its code in an advancement
//! (`data/factory/advancement/charged_battery.json`, `item-predicate-handler`). It takes away its
//! recipe of iron dust from gravel when the server starts and after `/reload` (`recipes::remove`), as
//! `mantle/remove_recipes` of Tinkers' Construct does (API 0.4.190). Its advancement
//! `factory:opened_machine` has a trigger of its own, which the code grants when a menu of its
//! machines opens (`game::award_advancement`). On the client it says at once what iron dust does to a
//! frame, so the arm swings with the click (`click-guess-handler`, API 0.4.229), and tells a recipe viewer
//! that nothing can be washed in the pocket crusher (`transfer-handler`, API 0.4.229). A switch lets the
//! click of a hand with a battery go, so that the lever it is like stays (`machines::pass_click`, API 0.4.244).

use std::collections::{BTreeMap, BTreeSet};

use tachyon_sdk::api::catalog::{self, KindLook, LookArea, LookLabel, LookProgress, LookSpot};
use tachyon_sdk::api::host::current_side;
use tachyon_sdk::api::inventory::{BlockRef, Slot};
use tachyon_sdk::api::machines::{Gate, Machine, Picture, Ticking, Update, ValueChange, Viewing};
use tachyon_sdk::api::menus::{self, Refusal};
use tachyon_sdk::api::overlays::{self, Toast, ToastIcon};
use tachyon_sdk::api::types::Side;
use tachyon_sdk::events::{GuiEvent, Settled, ShownTake, ShownTaken};
use tachyon_sdk::prelude::*;
use tachyon_sdk::snbt::Compound;
use tachyon_sdk::{
    BlockHits, DataReload, Dispensers, EntityHits, Gui, Inventories, MachineLife, MachineSettle,
    MenuSlots, MenuText, Menus, OldItems, Picks, snbt,
};

/// The hand crusher a player carries without a block (`[[player_menus]]`).
const POCKET: &str = "factory:pocket_crusher";

/// A chest that takes one kind of thing, and its slots after the picture of that.
const SORTER: &str = "factory:sorter";
const SORTED: usize = 12;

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
/// The value `energy` of a crusher, and what a battery from a dispenser gives it.
const CRUSHER_ENERGY: usize = 2;
const BATTERY: i32 = 1000;

/// Where a machine stands: its dimension and block.
type Place = (String, i32, i32, i32);

/// How many things a silo keeps besides the one in its slot.
#[derive(Debug, Clone, Copy)]
struct Silo {
    stored: i32,
    /// The number the engine has for it.
    written: i32,
}

struct Factory {
    /// The machines of the mod in loaded chunks.
    here: BTreeSet<Place>,
    silos: BTreeMap<Place, Silo>,
    /// Players with the menu of a machine open, by the news of the menus.
    looking: BTreeSet<(String, Place)>,
    /// What players typed in the field of the pocket crusher, by their UUID, while it is open.
    names: BTreeMap<String, String>,
    /// The open menu, on the client.
    menu: Option<String>,
}

fn place_of(at: &BlockRef) -> Place {
    (at.dimension.clone(), at.pos.x, at.pos.y, at.pos.z)
}

fn place(machine: &Machine) -> Place {
    place_of(&machine.block)
}

fn held(machine: &Machine, index: i32) -> Option<&ItemStack> {
    let slot = machine.slots.iter().find(|s| s.index == index)?;
    Some(&slot.item)
}

/// Takes the things like `stack` that lie on a silo; how many. The engine says when there is
/// something to look at (`machines::watch_items`, API 0.4.149).
fn gather(silo: &BlockRef, stack: &ItemStack) -> i32 {
    let corner = silo.pos.corner();
    let low = Vec3::new(corner.x, corner.y + 1.0, corner.z);
    let high = Vec3::new(corner.x + 1.0, corner.y + 1.25, corner.z + 1.0);
    let things = entities::in_box(&silo.dimension, low, high, &["minecraft:item".into()]);
    let mut count = 0;
    for thing in things {
        // A look first: other things stay where they are.
        let there = entities::take_item(&thing.uuid, u32::MAX, true);
        if there.is_some_and(|there| there.same_item(stack)) {
            let taken = entities::take_item(&thing.uuid, u32::MAX, false);
            count += taken.map_or(0, |taken| taken.count as i32);
        }
    }
    count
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
            subscribe(&[EventKind::ServerStarted]);
            Command::new(
                "factory",
                "Says how many machines of the factory stand in loaded chunks",
            )
            .then(literal("machines").runs())
            .then(literal("still").runs())
            .then(literal("viewers").runs())
            .then(literal("close").runs())
            .then(literal("picture").runs())
            .then(
                literal("pocket")
                    .then(argument("whose", ArgumentKind::Word).permission(2).runs())
                    .runs(),
            )
            .then(literal("workbench").runs())
            .then(literal("toast").runs())
            .then(literal("part").runs())
            .then(literal("swap").then(literal("walled").runs()).runs())
            .then(literal("old").runs())
            .register()?;
        }
        Ok(Self {
            here: BTreeSet::new(),
            silos: BTreeMap::new(),
            looking: BTreeSet::new(),
            names: BTreeMap::new(),
            menu: None,
        })
    }

    fn event(&mut self, event: Event) -> Outcome {
        if matches!(event, Event::ServerStarted) {
            take_recipes_away();
        }
        Outcome::Pass
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        if call.has("still") {
            return self.still();
        }
        if call.has("picture") {
            return self.picture();
        }
        if call.has("part") {
            return Ok(part(&call));
        }
        if call.has("swap") {
            return Ok(swap(&call));
        }
        if call.has("toast") {
            return Ok(toasts(call.player.as_ref().map(|p| p.uuid.as_str())));
        }
        if call.has("old") {
            let kept = call.player.as_ref().and_then(|p| remembered(&p.name));
            let found = kept.is_some();
            let kept = kept.unwrap_or_else(|| "nothing".to_owned());
            reply(&Text::Plain(format!("the old factory kept {kept}")));
            return Ok(i32::from(found));
        }
        if call.has("pocket") {
            return pocket(&call);
        }
        if call.has("workbench") {
            let title = Text::Plain("Field Crafting".into());
            let caller = call.player.as_ref();
            let opened = caller.is_some_and(|p| {
                machines::open_game_menu(&p.uuid, "minecraft:crafting", Some(&title))
            });
            return Ok(i32::from(opened));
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
        // The kinds its code runs are known without a world, too (API 0.4.145).
        let kinds = machines::declared().len();
        let said = format!("factory knows {count} machines of {kinds} kinds");
        reply(&Text::Plain(said));
        Ok(i32::try_from(count).unwrap_or(i32::MAX))
    }
}

/// What Old Factory kept of a player of a world of Minecraft 1.7.10, in a file of its own beside that of the
/// game: how many machines they had built, and the last one by the number its block had in that world.
fn remembered(player: &str) -> Option<String> {
    let kept = storage::old_player_file(player, "factory")?;
    let kept = Compound::read(&kept)?;
    let number = |key: &str| u32::try_from(kept.number(key)?).ok();
    let last = world::old_block(number("Last")?, number("Data")?)?;
    Some(format!(
        "{} machines, the last one {last}",
        number("Built")?
    ))
}

/// `/factory pocket`: the caller's own, or with a name or a UUID that of another player (API 0.4.229).
fn pocket(call: &Invocation) -> Result<i32, String> {
    let Some(caller) = &call.player else {
        return Ok(0);
    };
    let Some(whose) = call.text_at("whose") else {
        let opened = machines::open_player_menu(&caller.uuid, POCKET);
        return Ok(i32::from(opened));
    };
    let owner = game::player_by_name(whose).map_or_else(|| whose.to_owned(), |p| p.uuid);
    let title = Text::Plain(format!("Pocket of {whose}"));
    machines::open_menu_of(&caller.uuid, &owner, POCKET, Some(&title))?;
    Ok(1)
}

/// `/factory part` (API 0.4.129): puts a sensor on the floor of the block over the caller's head,
/// which makes a frame there, lights it, gives it a flatter shape and a redstone signal
/// (API 0.4.132), a thinner plate to bump into (API 0.4.143) and its lit front (API 0.4.133), blue on
/// a plate of gold (API 0.4.136), shows a dust of iron and a number on that front (API 0.4.155), puts a
/// facade of planks on the top of the frame (API 0.4.141), has the frame leave a dust of iron when
/// it breaks (API 0.4.145), names the parts of that bus and takes the sensor off again; the frame, a
/// bus of the mod, stays.
fn part(call: &Invocation) -> i32 {
    let Vec3 { x, y, z } = call.position;
    let bus = BlockRef {
        dimension: call.dimension.clone(),
        pos: BlockPos::new(x.floor() as i32, y.floor() as i32 + 2, z.floor() as i32),
    };
    let put = machines::put_part(&bus, Direction::Down, &ItemStack::new("factory:sensor", 1));
    // Its light and a flatter shape of its own (API 0.4.132).
    let place = machines::part_place(&bus, Direction::Down);
    let lit = machines::set_part_light(&place, 7);
    let flat = (Vec3::new(3.0, 3.0, 15.0), Vec3::new(13.0, 13.0, 16.0));
    let shaped = machines::set_part_boxes(&place, &[flat]).is_ok();
    // A thinner plate to bump into than the crosshair finds, in hundredths of a pixel (API 0.4.143).
    let thin = (Vec3::new(4.9, 4.9, 15.5), Vec3::new(11.1, 11.1, 16.0));
    let bumped = machines::set_part_collision(&place, &[thin]).is_ok();
    // A full redstone signal out of its side, the floor of the frame.
    let mut levels = vec![None; 6];
    levels[0] = Some(15);
    let signal = machines::set_signals(&[(place.clone(), levels)]);
    // Its lit front, the second of the models its first number picks; blue, the third colour of
    // the front; and its plate of gold, the second texture of the plate (API 0.4.136).
    let looked = machines::set_part_looks(&place, &[1, 2, 1]);
    // What there is of something, as a storage monitor shows it (API 0.4.155).
    let screen = machines::PartScreen {
        item: Some(ItemStack::new("factory:iron_dust", 1)),
        fluid: None,
        text: "1.2K".to_owned(),
        color: 0xff_ffff,
    };
    let shown = machines::set_part_screen(&place, Some(&screen)).is_ok();
    // A facade of planks on the top of the frame (API 0.4.141).
    let faced = machines::set_facade(&bus, Direction::Up, Some("minecraft:oak_planks")).is_ok();
    let facade = machines::facade_at(&bus, Direction::Up).filter(|_| faced);
    // It leaves a dust of iron beside its block (API 0.4.145).
    let left = [
        ItemStack::new("factory:frame", 1),
        ItemStack::new("factory:iron_dust", 1),
    ];
    let left = machines::set_bus_drops(&bus, Some(&left)).is_ok();
    let leaves = machines::bus_drops(&bus).filter(|_| left);
    let leaves = leaves.map_or(0, |leaves| leaves.len());
    let parts = machines::parts_at(&bus).into_iter();
    let parts: Vec<String> = parts
        .map(|(side, id)| format!("{} {id}", side_name(side)))
        .collect();
    let taken = machines::take_part(&bus, Direction::Down).unwrap_or_default();
    let taken: Vec<&str> = taken.iter().map(|stack| stack.item.as_str()).collect();
    reply(&Text::Plain(format!(
        "factory put a sensor: {put}; lit: {lit}; shaped: {shaped}; bumped: {bumped}; signal: {signal}; looked: {looked}; shown: {shown}; facade: {}; leaves: {leaves}; parts: {}; took: {}",
        facade.unwrap_or_default(),
        parts.join(", "),
        taken.join(", ")
    )));
    i32::from(put)
}

/// `/factory swap` (API 0.4.142): swaps the boxes of 2×2×2 blocks 3 and 6 blocks east of the caller,
/// at the end of the tick, as the spatial IO port of AE2 swaps a region with its plot. With `walled`
/// (API 0.4.154) the second box gets a wall of glass, and crafting tables count as nothing.
fn swap(call: &Invocation) -> i32 {
    let Vec3 { x, y, z } = call.position;
    let east = |dx: i32| world::BlockBox {
        dimension: call.dimension.clone(),
        min: BlockPos::new(x.floor() as i32 + dx, y.floor() as i32, z.floor() as i32),
        size: BlockPos::new(2, 2, 2),
    };
    let swapped = match call.has("walled") {
        true => {
            let rules = world::SwapRules {
                keep: None,
                blank: Some("minecraft:crafting_table".into()),
                wall: Some("minecraft:glass".into()),
            };
            world::swap_with(&east(3), &east(6), &rules)
        }
        false => world::swap(&east(3), &east(6), None),
    };
    let said = match &swapped {
        Ok(()) => "at the end of the tick".to_owned(),
        Err(why) => why.clone(),
    };
    reply(&Text::Plain(format!("factory swaps: {said}")));
    i32::from(swapped.is_ok())
}

fn side_name(side: Direction) -> &'static str {
    match side {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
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

/// `/factory toast`: five toasts for the caller at once. A player gets at most four toasts of mods
/// in a tick, so the fifth is refused, and the answer says how many went out.
fn toasts(caller: Option<&str>) -> i32 {
    let Some(player) = caller else {
        return 0;
    };
    let toast = |n: u32| Toast {
        title: Text::Plain("Factory".into()),
        lines: vec![
            Text::Plain(format!("Toast {n} of the factory")),
            Text::Formatted(r#"{"text":"with some dust","color":"dark_gray"}"#.into()),
        ],
        icon: Some(ToastIcon::Item(ItemStack {
            item: "factory:iron_dust".into(),
            count: 1,
            components: String::new(),
        })),
        millis: 2500,
    };
    let mut shown = 0;
    let mut refused = String::from("none refused");
    for n in 1..=5 {
        match overlays::show_toast(player, &toast(n)) {
            Ok(()) => shown += 1,
            Err(e) => refused = e,
        }
    }
    reply(&Text::Plain(format!(
        "factory showed {shown} toasts; {refused}"
    )));
    shown
}

impl BlockHits for Factory {
    /// A hit with an empty hand on a hand crusher turns its crank instead of digging it; with
    /// something in the hand it is dug as any block.
    fn hit(&mut self, hit: BlockHit) -> bool {
        hit.block.starts_with("factory:hand_crusher") && hit.tool.item == "minecraft:air"
    }
}

impl EntityHits for Factory {
    /// A battery is no club: with one in the hand nobody is hurt, but by a blow in too much of a hurry.
    fn hit_entity(&mut self, hit: EntityHit) -> bool {
        hit.weapon.item == "factory:battery" && hit.strength > 0.9
    }
}

/// What iron dust does to a frame: `None` for all other clicks, `Some(false)` for a frame that glows
/// already.
fn dusts(item: &ItemStack, block: &str) -> Option<bool> {
    let dust = item.item == "factory:iron_dust" && block.starts_with("factory:frame");
    dust.then(|| !block.contains("light_level=15"))
}

/// What [`UseOn`] will say on the server, for the client: the arm swings with the click.
impl ClickGuesses for Factory {
    fn guess(&mut self, click: OwnClick) -> ClickGuess {
        let block = click.block.as_ref();
        match block.and_then(|at| dusts(&click.item, &at.block)) {
            Some(true) => ClickGuess::Done,
            Some(false) => ClickGuess::Refuse,
            None => ClickGuess::Pass,
        }
    }
}

impl UseOn for Factory {
    /// Iron dust on a frame makes it glow (API 0.4.145): one of the dust is used up, and a frame that
    /// glows takes no more. On other blocks the dust does nothing of its own.
    fn use_on(&mut self, click: ItemOnBlock) -> UseResult {
        match dusts(&click.item, &click.block) {
            Some(true) => {}
            Some(false) => return UseResult::Refuse,
            None => return UseResult::Pass,
        }
        let frame = BlockRef {
            dimension: click.dimension,
            pos: click.pos,
        };
        if !machines::set_part_light(&frame, 15) {
            return UseResult::Refuse;
        }
        if click.player.game_mode != GameMode::Creative {
            let owner = inventory::Owner::Entity(click.player.uuid);
            let left = click.item.with_count(click.item.count - 1);
            let _ = inventory::set(&owner, click.index, &left);
        }
        UseResult::Done
    }
}

impl Picks for Factory {
    /// A hand crusher is picked as the battery it runs on; the other blocks as the game picks them.
    fn picked(&mut self, pick: BlockPick) -> Option<ItemStack> {
        pick.block
            .starts_with("factory:hand_crusher")
            .then(|| ItemStack {
                item: "factory:battery".into(),
                count: 1,
                components: String::new(),
            })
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

/// The ore in the hand crusher a player looks into, in a block or in the pocket; `None` for other
/// menus.
fn ore_in(viewing: &Viewing) -> Option<ItemStack> {
    let slots = match &viewing.menu.block {
        Some(block) => {
            machines::get(block)
                .filter(|m| m.kind == "factory:hand_crusher")?
                .slots
        }
        None if viewing.menu.menu == POCKET => {
            // Whoever looks, the ore is the owner's (API 0.4.229).
            let owner = machines::menu_owner_of(&viewing.player)?;
            machines::player_menu_contents(&owner.player, POCKET)?
        }
        None => return None,
    };
    let ore = slots.into_iter().find(|slot| slot.index == 0);
    Some(ore.map_or_else(ItemStack::empty, |slot| slot.item))
}

impl Factory {
    /// The dust of an ore in the hand crusher a player looks into; that of the pocket has the name
    /// typed in its field.
    fn dust(&self, viewing: &Viewing, ore: &ItemStack) -> ItemStack {
        let mut dust = crushed(Some(ore));
        let name = self.names.get(&viewing.player);
        if let Some(name) = name.filter(|_| viewing.menu.menu == POCKET && !dust.is_empty()) {
            let name = snbt::quote(name);
            dust.components = format!("{{\"minecraft:custom_name\":{name}}}");
        }
        dust
    }
}

/// Its hand crushers, in the middle of a click on their menu.
impl MenuSlots for Factory {
    /// Ore went in or out, or the menu of the pocket opened: the `shown` slot says what it becomes. A
    /// click on the picture of a sorter that has one takes it away.
    fn slots_changed(&mut self, viewing: Viewing) -> Vec<Slot> {
        if viewing.menu.menu == SORTER {
            let click = machines::clicked(&viewing.player);
            let picture = click.filter(|c| c.slot == Some(0) && !c.before.is_empty());
            let cleared = picture.map(|_| Slot {
                index: 0,
                item: ItemStack::empty(),
            });
            return cleared.into_iter().collect();
        }
        let Some(ore) = ore_in(&viewing) else {
            return Vec::new();
        };
        let dust = self.dust(&viewing, &ore);
        // What no recipe crushes does not go into the pocket: that no filter of a slot knows.
        let wrong = viewing.menu.menu == POCKET && dust.is_empty() && !ore.is_empty();
        if wrong && machines::refuse_click(&viewing.player) {
            return Vec::new();
        }
        vec![Slot {
            index: 1,
            item: dust,
        }]
    }

    /// A click on the `shown` slot crushes one ore, if what it makes fits.
    fn take_shown(&mut self, take: ShownTake) -> Option<ShownTaken> {
        let ore = ore_in(&take.viewing)?;
        let made = self.dust(&take.viewing, &ore);
        if made.is_empty() || made.count > take.room {
            return None;
        }
        let left = ore.with_count(ore.count - 1);
        let next = self.dust(&take.viewing, &left);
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

/// The name for the dust of the pocket crusher, while its menu is open.
impl MenuText for Factory {
    fn typed(&mut self, viewing: Viewing, text: String) -> Vec<Slot> {
        match text.is_empty() {
            true => self.names.remove(&viewing.player),
            false => self.names.insert(viewing.player.clone(), text),
        };
        self.slots_changed(viewing)
    }
}

impl Menus for Factory {
    fn menus_opened(&mut self, menus: Vec<Viewing>) {
        self.looking.extend(menus.iter().filter_map(looker));
        // A trigger of its own (`factory:machine_opened` in `opened_machine.json`), which nothing of
        // the game fires (API 0.4.190).
        for viewing in menus.iter().filter(|v| v.menu.block.is_some()) {
            let _ = game::award_advancement(
                &viewing.player,
                "factory:opened_machine",
                Some("opened"),
                true,
            );
        }
    }

    fn menus_closed(&mut self, menus: Vec<Viewing>) {
        for viewing in &menus {
            if viewing.menu.menu == POCKET {
                self.names.remove(&viewing.player);
            }
            if let Some(looker) = looker(viewing) {
                self.looking.remove(&looker);
            }
        }
    }
}

impl MachineLife for Factory {
    fn machines_loaded(&mut self, machines: Vec<Machine>) {
        machines.iter().for_each(|machine| self.came(machine));
    }

    fn machines_unloaded(&mut self, machines: Vec<Machine>) {
        machines.iter().for_each(|machine| self.went(machine));
    }
}

impl Factory {
    fn came(&mut self, machine: &Machine) {
        self.here.insert(place(machine));
        if machine.kind == "factory:silo" {
            let stored = machine.values[0];
            let silo = Silo {
                stored,
                written: stored,
            };
            self.silos.insert(place(machine), silo);
            let lid = Gate {
                sides: vec![Direction::Up],
                takes: true,
                gives: false,
                only: Vec::new(),
                loose: false,
            };
            if let Err(err) = machines::set_gates(&machine.block, &[lid]) {
                tachyon_sdk::api::log::write(tachyon_sdk::api::log::Level::Warn, &err);
            }
            // What falls on it, up to a quarter of a block over the lid (API 0.4.149).
            let over = (Vec3::new(0.0, 16.0, 0.0), Vec3::new(16.0, 20.0, 16.0));
            machines::watch_items(&machine.block, Some(over));
        }
    }

    fn went(&mut self, machine: &Machine) {
        self.here.remove(&place(machine));
        self.silos.remove(&place(machine));
    }

    /// The turn of a silo: something came into its slot or fell on it. All but one of it goes to the
    /// rest, of which the engine does not hear until it asks.
    fn silo(&mut self, index: u32, turn: &Ticking) -> Update {
        let machine = &turn.machine;
        let mut slots = Vec::new();
        if let Some(silo) = self.silos.get_mut(&place(machine)) {
            // A command may have given it another number.
            if machine.values[0] != silo.written {
                silo.stored = machine.values[0];
                silo.written = silo.stored;
            }
            let there = held(machine, 0).filter(|stack| stack.count > 0);
            if let Some(stack) = there.filter(|stack| stack.count > 1) {
                silo.stored += stack.count as i32 - 1;
                slots.push(Slot {
                    index: 0,
                    item: stack.with_count(1),
                });
            }
            if let Some(stack) = there {
                silo.stored += gather(&machine.block, stack);
            }
        }
        Update {
            index,
            values: Vec::new(),
            slots,
            state: String::new(),
            next: Some(0),
        }
    }
}

impl MachineSettle for Factory {
    /// Somebody looks at silos: those whose number the engine does not know say it.
    fn settle_machines(&mut self, machines: Vec<BlockRef>) -> Vec<Settled> {
        // The world is about to be saved, and what the mod notes for itself goes along.
        if machines.is_empty() {
            let stored: i32 = self.silos.values().map(|silo| silo.stored).sum();
            storage::set("stored", &stored.to_le_bytes());
        }
        let mut settled = Vec::new();
        for (index, block) in (0..).zip(&machines) {
            let silo = self.silos.get_mut(&place_of(block));
            if let Some(silo) = silo.filter(|silo| silo.stored != silo.written) {
                silo.written = silo.stored;
                settled.push(Settled {
                    index,
                    values: vec![silo.stored],
                    slots: Vec::new(),
                });
            }
        }
        settled
    }
}

/// A machine as it is saved now; `None` for those that are saved as ever. The generator had its energy as
/// `charge` before `save_version` 1. The mod of Forge had that of both its machines as a number of its
/// own: it comes to what there is, as the machine may have worked here before this code could read it.
fn renewed(old: &OldMachine) -> Option<String> {
    let mut saved = Compound::read(&old.data)?;
    // There are none yet in a machine that stands here for the first time.
    let mut values = Compound::read(saved.get("Values").unwrap_or_default())?;
    let charge = values.number("charge");
    let forge = saved.get("Forge").and_then(Compound::read);
    let more = forge.and_then(|forge| forge.number("Energy"));
    if charge.is_none() && more.is_none() {
        return None;
    }
    let energy = charge.or_else(|| values.number("energy")).unwrap_or(0);
    let energy = energy.saturating_add(more.unwrap_or(0));
    values.remove("charge");
    values.set("energy", energy.clamp(0, CAPACITY.into()).to_string());
    let values = values.to_string();
    saved.set("Values", values);
    Some(saved.to_string())
}

impl OldData for Factory {
    fn renew(&mut self, machines: Vec<OldMachine>) -> Vec<Option<String>> {
        machines.iter().map(renewed).collect()
    }
}

impl OldItems for Factory {
    /// The battery of Old Factory had its energy in its tag; ours has it where the engine keeps the charge of
    /// things.
    fn renew_item(old: OldItem) -> Option<ItemStack> {
        if old.name != "OldFactory:battery" {
            return None;
        }
        let mut components = Compound::read(&old.item.components)?;
        let mut data = Compound::read(components.get("minecraft:custom_data")?)?;
        let energy = data.number("Energy")?.clamp(0, CAPACITY.into());
        data.remove("Energy");
        data.set("tachyon_charge", energy.to_string());
        let data = data.to_string();
        components.set("minecraft:custom_data", data);
        let components = components.to_string();
        Some(ItemStack {
            item: old.item.item,
            count: old.item.count,
            components,
        })
    }
}

impl Machines for Factory {
    fn tick_machines(&mut self, machines: Vec<Ticking>) -> Vec<Update> {
        let turns = (0..).zip(&machines);
        turns
            .map(|(index, turn)| match turn.machine.kind.as_str() {
                "factory:generator" => generator(index, turn),
                "factory:hand_crusher" => hand_crusher(index, turn),
                "factory:crusher" => crusher(index, turn),
                "factory:silo" => self.silo(index, turn),
                // The others have nothing to do in a turn: the code of the void, the fountain and the
                // sorter answers hoppers and pipes at once (`inventory-handler`), and the frame and
                // the sensor on it only stand there.
                _ => Update {
                    index,
                    values: Vec::new(),
                    slots: Vec::new(),
                    state: String::new(),
                    next: Some(0),
                },
            })
            .collect()
    }

    fn machine_event(&mut self, event: MachineEvent) -> bool {
        match event {
            MachineEvent::Placed(placed) => self.came(&placed.machine),
            MachineEvent::Removed(machine) => self.went(&machine),
            // The switch is no lever to a hand with a battery (`machines::pass_click`, API 0.4.244).
            MachineEvent::Used(used) if used.machine.kind == "factory:switch" => {
                if used.item.item == "factory:battery" {
                    machines::pass_click(&used.player);
                }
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

/// Recipes that a viewer wants laid out in the menus of the factory, on the client.
impl Transfers for Factory {
    /// The pocket crusher has no water to wash anything in; all the rest the engine lays out from the
    /// player's things.
    fn transfer(&mut self, transfer: Transfer) -> Option<Result<(), Refusal>> {
        let (_, recipe) = transfer.recipe?;
        let washes = recipe.starts_with("factory:washing_");
        (washes && self.menu.as_deref() == Some(POCKET)).then(|| {
            menus::say_why("There is no water in here");
            Err(Refusal::Impossible)
        })
    }
}

impl Gui for Factory {
    fn gui_event(&mut self, event: GuiEvent) -> bool {
        if let GuiEvent::Layout(layout) = event {
            self.menu = layout.menu;
            return false;
        }
        // On the client: there is no catalogue in `start`, nor on the server.
        if matches!(event, GuiEvent::CatalogReady)
            && let Err(err) = catalog::set_kind_look(&crushing_look())
        {
            tachyon_sdk::api::log::write(tachyon_sdk::api::log::Level::Warn, &err);
        }
        false
    }
}

/// The machine whose container is asked.
fn machine_at(at: &Holder) -> Option<Machine> {
    machines::get(&BlockRef {
        dimension: at.dimension.clone(),
        pos: at.pos,
    })
}

/// What a sorter holds: its picture, then every slot, empty ones too.
fn sorted(machine: &Machine) -> Vec<ItemStack> {
    let slots = 0..=SORTED as i32;
    let there = |slot| {
        held(machine, slot)
            .cloned()
            .unwrap_or_else(ItemStack::empty)
    };
    slots.map(there).collect()
}

/// What comes of `item` that a hopper or a pipe brings a sorter which holds `slots`: what is left of
/// it, and the slots that change. Begun stacks come before empty slots.
fn sort_in(slots: &[ItemStack], item: ItemStack) -> (ItemStack, Vec<Slot>) {
    let mut left = item;
    let mut changed = Vec::new();
    if left.is_empty() || slots[0].item != left.item {
        return (left, changed);
    }
    let most = items::info(&left.item).map_or(64, |info| info.max_stack_size);
    let mut order: Vec<usize> = (1..slots.len()).collect();
    order.sort_by_key(|at| slots[*at].is_empty());
    for at in order {
        let there = &slots[at];
        let same = there.item == left.item && there.components == left.components;
        let part = left.count.min(most.saturating_sub(there.count));
        if part > 0 && (there.is_empty() || same) {
            changed.push(Slot {
                index: at as i32,
                item: left.with_count(there.count + part),
            });
            left.count -= part;
        }
    }
    (left, changed)
}

impl Inventories for Factory {
    /// The fountain shows a stack of stone, the void one empty slot, the sorter those it has.
    fn slots(&mut self, at: Holder) -> Vec<ItemStack> {
        let Some(machine) = machine_at(&at) else {
            return Vec::new();
        };
        match machine.kind.as_str() {
            "factory:fountain" => vec![ItemStack::new("minecraft:stone", 64)],
            "factory:void" => vec![ItemStack::new("minecraft:air", 0)],
            SORTER => sorted(&machine).split_off(1),
            _ => Vec::new(),
        }
    }

    /// The void takes all, the fountain nothing, the sorter what its picture shows.
    fn insert(&mut self, at: Holder, item: ItemStack, simulate: bool) -> ItemStack {
        let Some(machine) = machine_at(&at) else {
            return item;
        };
        match machine.kind.as_str() {
            "factory:void" => ItemStack::new("minecraft:air", 0),
            SORTER => {
                let (left, changed) = sort_in(&sorted(&machine), item.clone());
                // The engine keeps the slots, so the code says what they hold now.
                match simulate || machines::put_slots(&machine.block, &changed).is_ok() {
                    true => left,
                    false => item,
                }
            }
            _ => item,
        }
    }

    /// The fountain gives as much stone as is asked, a stack at most, the sorter all but the last
    /// thing it has.
    fn take(&mut self, at: Holder, slot: u32, count: u32, simulate: bool) -> ItemStack {
        let nothing = ItemStack::new("minecraft:air", 0);
        let Some(machine) = machine_at(&at) else {
            return nothing;
        };
        match (machine.kind.as_str(), slot) {
            ("factory:fountain", 0) => ItemStack::new("minecraft:stone", count.min(64)),
            (SORTER, slot) => {
                let there = sorted(&machine).split_off(1);
                let all: u32 = there.iter().map(|stack| stack.count).sum();
                let Some(stack) = there.get(slot as usize) else {
                    return nothing;
                };
                let part = count.min(stack.count).min(all.saturating_sub(1));
                let left = Slot {
                    index: slot as i32 + 1,
                    item: stack.with_count(stack.count - part),
                };
                match part > 0 && (simulate || machines::put_slots(&machine.block, &[left]).is_ok())
                {
                    true => stack.with_count(part),
                    false => nothing,
                }
            }
            _ => nothing,
        }
    }
}

impl Dispensers for Factory {
    /// A battery charges the crusher the dispenser faces with 1000 energy and is used up; a full
    /// crusher makes the dispenser fail, and before anything else the battery flies out with the
    /// click of a failure.
    fn dispense(&mut self, at: Dispensing) -> Dispensed {
        if at.item.item != "factory:battery" {
            return Dispensed::Thrown;
        }
        let (dx, dy, dz) = match at.facing {
            Direction::Down => (0, -1, 0),
            Direction::Up => (0, 1, 0),
            Direction::North => (0, 0, -1),
            Direction::South => (0, 0, 1),
            Direction::West => (-1, 0, 0),
            Direction::East => (1, 0, 0),
        };
        let front = BlockRef {
            dimension: at.dimension,
            pos: BlockPos::new(at.pos.x + dx, at.pos.y + dy, at.pos.z + dz),
        };
        let crusher = machines::get(&front).filter(|m| m.kind == "factory:crusher");
        let Some(crusher) = crusher else {
            items::fail_dispense();
            return Dispensed::Thrown;
        };
        let energy = crusher.values.get(CRUSHER_ENERGY).copied().unwrap_or(0);
        if energy >= CAPACITY {
            return Dispensed::Failed;
        }
        machines::set_value(&front, "energy", (energy + BATTERY).min(CAPACITY));
        let mut left = at.item;
        left.count -= 1;
        Dispensed::Done(left)
    }
}

impl Crafting for Factory {
    /// A speed upgrade and a raw iron, alone in the grid anywhere, make two iron dust; the upgrade
    /// stays in its cell.
    fn craft(&mut self, grid: CraftingGrid) -> Option<GridCraft> {
        let used: Vec<&ItemStack> = grid.items.iter().filter(|s| s.count > 0).collect();
        let one = |item: &str| used.iter().filter(|s| s.item == item).count() == 1;
        if used.len() != 2 || !one(UPGRADE) || !one("minecraft:raw_iron") {
            return None;
        }
        let stays = |cell: &ItemStack| match cell.item.as_str() {
            UPGRADE => ItemStack {
                count: 1,
                ..cell.clone()
            },
            _ => ItemStack::new("minecraft:air", 0),
        };
        Some(GridCraft {
            recipe: "factory:grinding_by_upgrade".into(),
            result: ItemStack::new("factory:iron_dust", 2),
            remaining: grid.items.iter().map(stays).collect(),
        })
    }
}

/// The speed upgrade, which grinds raw iron in a crafting grid.
const UPGRADE: &str = "factory:speed_upgrade";

/// Recipes of the data the factory takes away, as `mantle/remove_recipes` does (API 0.4.190).
const TAKEN_AWAY: &str = "factory:gravel_dust";

fn take_recipes_away() {
    recipes::remove(&[TAKEN_AWAY.to_owned()]);
}

impl DataReload for Factory {
    /// `/reload` brought every recipe back.
    fn data_reloaded(&mut self) {
        if current_side() == Side::Server {
            take_recipes_away();
        }
    }
}

/// Whether a stack is a battery that is charged: `custom_data` with `charged`.
fn charged(stack: &ItemStack) -> bool {
    stack.item == "factory:battery" && stack.components.contains("charged")
}

impl Ingredients for Factory {
    /// `factory:charged` takes batteries, and only charged ones.
    fn ingredient_items(&mut self, kind: String, _json: String) -> IngredientItems {
        let items = match kind.as_str() {
            "factory:charged" => vec!["factory:battery".to_owned()],
            _ => Vec::new(),
        };
        IngredientItems {
            items,
            exact: false,
        }
    }

    fn ingredient_matches(&mut self, kind: String, _json: String, stack: ItemStack) -> bool {
        kind == "factory:charged" && charged(&stack)
    }
}

impl ItemPredicates for Factory {
    fn item_matches(&mut self, kind: String, _json: String, stack: ItemStack) -> bool {
        kind == "factory:charged" && charged(&stack)
    }
}

tachyon_sdk::run!(
    Factory,
    machines,
    entity_hits,
    gui,
    machine_life,
    machine_settle,
    old_data,
    old_items,
    menus,
    menu_slots,
    menu_text,
    picks,
    block_hits,
    click_guesses,
    transfers,
    use_on,
    dispensers,
    inventories,
    crafting,
    data_reload,
    ingredients,
    item_predicates,
);
