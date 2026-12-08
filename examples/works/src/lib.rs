//! Works: what a generator and a pump do in their turns. Cables, pipes, tubes and the tank are
//! only in mod.toml: the engine moves energy, fluids and items without this code.

use mcr_mod::api::inventory::Slot;
use mcr_mod::api::machines::{Machine, Ticking, Update};
use mcr_mod::prelude::*;

/// Energy a generator holds and makes in a tick.
const CAPACITY: i32 = 10_000;
const MADE: i32 = 40;
/// Ticks a piece of coal burns.
const BURN_TICKS: i32 = 1600;
/// What a block of water or lava is, and what lifting it costs.
const BUCKET: i32 = 1000;
const LIFT: i32 = 200;
/// What a pump holds.
const PUMP: i32 = 4000;

/// The fluids a pump knows, with their numbers in this game.
struct Works {
    fluids: Vec<(String, i32)>,
}

fn generator(index: u32, turn: &Ticking) -> Update {
    let machine = &turn.machine;
    let [mut burning, mut fuel, mut energy] = machine.values[..] else {
        return asleep(index);
    };
    let mut slots = Vec::new();
    if burning > 0 {
        let ticks = burning.min(turn.elapsed as i32);
        burning -= ticks;
        energy = (energy + MADE * ticks).min(CAPACITY);
    }
    if burning == 0
        && energy < CAPACITY
        && let Some(coal) = machine.slots.first()
    {
        (burning, fuel) = (BURN_TICKS, BURN_TICKS);
        slots.push(Slot {
            index: 0,
            item: coal.item.with_count(coal.item.count - 1),
        });
    }
    Update {
        index,
        values: vec![burning, fuel, energy],
        slots,
        state: String::new(),
        // Without a fire it waits for coal, or for somebody to use what it has.
        next: (burning == 0).then_some(0),
    }
}

/// Nothing changes until something happens to the machine.
fn asleep(index: u32) -> Update {
    Update {
        index,
        values: Vec::new(),
        slots: Vec::new(),
        state: String::new(),
        next: Some(0),
    }
}

impl Works {
    /// Lifts the source under the pump, unless a redstone signal stops it.
    fn pump(&self, index: u32, machine: &Machine) -> Update {
        let [energy, amount, fluid] = machine.values[..] else {
            return asleep(index);
        };
        // It wakes with another signal, with energy, or when the pipes empty what was full.
        if machine.power > 0 || energy < LIFT || amount >= PUMP {
            return asleep(index);
        }
        // There is not enough room or no source yet: it looks again in its next turn.
        let later = Update {
            next: None,
            ..asleep(index)
        };
        if amount + BUCKET > PUMP {
            return later;
        }
        let dimension = &machine.block.dimension;
        let below = machine.block.pos.offset(0, -1, 0);
        let block = world::get_block(dimension, below).unwrap_or_default();
        let source = |(id, _): &&(String, i32)| {
            let rest = block.strip_prefix(id.as_str());
            rest.is_some_and(|state| state.is_empty() || state == "[level=0]")
        };
        let found = self.fluids.iter().find(source).map(|(_, number)| *number);
        let lifted = found.filter(|number| amount == 0 || fluid == *number);
        let Some(number) = lifted else {
            return later;
        };
        if !world::set_block(dimension, below, "minecraft:air").unwrap_or(false) {
            return asleep(index);
        }
        Update {
            index,
            values: vec![energy - LIFT, amount + BUCKET, number],
            slots: Vec::new(),
            state: String::new(),
            next: None,
        }
    }
}

impl Mod for Works {
    fn start(_config: Config) -> Result<Self, String> {
        Ok(Self { fluids: Vec::new() })
    }
}

impl Machines for Works {
    fn tick_machines(&mut self, machines: Vec<Ticking>) -> Vec<Update> {
        if self.fluids.is_empty() {
            let liquid = |id: &str| matches!(id, "minecraft:water" | "minecraft:lava");
            let all = networks::fluids().into_iter();
            let known = all.filter(|f| liquid(&f.id)).map(|f| (f.id, f.number));
            self.fluids = known.collect();
        }
        let turns = (0..).zip(&machines);
        turns
            .map(|(index, turn)| match turn.machine.kind.as_str() {
                "works:generator" => generator(index, turn),
                "works:pump" => self.pump(index, &turn.machine),
                _ => asleep(index),
            })
            .collect()
    }

    fn machine_event(&mut self, event: MachineEvent) -> bool {
        // The button of the tank.
        if let MachineEvent::Pressed(pressed) = event {
            for net in networks::at(&pressed.machine.block) {
                let text = format!(
                    "{}: {} pipes, {} ends, {} per tick",
                    net.carries, net.pipes, net.ends, net.moved
                );
                game::send_message(&pressed.player, &text.as_str().into());
            }
        }
        false
    }
}

mcr_mod::run!(Works, machines);
