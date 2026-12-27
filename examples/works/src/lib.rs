//! Works: what a generator, a pump, a miner and a masher do in their turns. Cables, pipes, tubes and the
//! tank are only in mod.toml: the engine moves energy, fluids and items without this code.

use tachyon_sdk::api::inventory::{BlockRef, Slot};
use tachyon_sdk::api::machines::{Machine, Ticking, Update};
use tachyon_sdk::prelude::*;

/// Energy a generator holds and makes in a tick.
const CAPACITY: i32 = 10_000;
const MADE: i32 = 40;
/// Ticks a piece of coal burns.
const BURN_TICKS: i32 = 1600;
/// What a block of water or lava is, and what lifting it costs.
const BUCKET: i32 = 1000;
/// What a spring gives in a tick.
const SPRING: u32 = 60;
const LIFT: i32 = 200;
/// What a pump holds.
const PUMP: i32 = 4000;

/// Energy a miner uses for a block, and how deep it reaches: at most 16 blocks from the machine.
const DIG: i32 = 100;
const DEEP: i32 = 16;

/// Energy a masher uses for a hit.
const STRIKE: i32 = 50;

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

/// Digs the next block under the miner with the pickaxe in its first slot, as a player would
/// (API 0.4.32). What the block leaves goes into the other nine slots. The engine wears the
/// pickaxe in its slot, so the update leaves that slot alone.
fn miner(index: u32, machine: &Machine) -> Update {
    let [energy, depth] = machine.values[..] else {
        return asleep(index);
    };
    let depth = depth.max(1);
    let held = |i: i32| machine.slots.iter().find(|s| s.index == i).map(|s| &s.item);
    let mut outputs: Vec<Option<ItemStack>> = (1..10).map(|i| held(i).cloned()).collect();
    // It wakes with energy, a pickaxe or room; under the deepest block it is done.
    let full = outputs.iter().all(Option::is_some);
    if energy < DIG || depth > DEEP || held(0).is_none() || full {
        return asleep(index);
    }
    let hand = machines::Hand {
        machine: machine.block.clone(),
        slot: 0,
        at: machine.block.pos.offset(0, -depth, 0),
        face: Direction::Up,
    };
    // Air, water and what no pickaxe breaks: on to the next block.
    let Some(drops) = machines::dig(&hand) else {
        return Update {
            index,
            values: vec![energy, depth + 1],
            slots: Vec::new(),
            state: String::new(),
            next: None,
        };
    };
    // The next block shows that it is being worked on (API 0.4.168).
    let next = hand.at.offset(0, -1, 0);
    world::set_cracks(&machine.block.dimension, next, Some(4));
    let mut slots = Vec::new();
    for drop in drops {
        // Onto a stack of the same, else into an empty slot. A block seldom leaves more kinds
        // than there are empty slots; what has no room is lost.
        let fits = |o: &Option<ItemStack>| {
            o.as_ref()
                .is_some_and(|o| o.same_item(&drop) && o.count + drop.count <= 64)
        };
        let place = outputs.iter().position(fits);
        let place = place.or_else(|| outputs.iter().position(Option::is_none));
        let Some(place) = place else {
            continue;
        };
        let count = outputs[place].as_ref().map_or(0, |o| o.count) + drop.count;
        let item = drop.with_count(count);
        outputs[place] = Some(item.clone());
        slots.push(Slot {
            index: place as i32 + 1,
            item,
        });
    }
    Update {
        index,
        values: vec![energy - DIG, depth],
        slots,
        state: String::new(),
        next: None,
    }
}

/// Hits one living thing on the masher with the sword in its first slot, as a player would, and
/// picks up what lies there: items into the other nine slots, experience into its value.
fn masher(index: u32, machine: &Machine) -> Update {
    let [mut energy, experience] = machine.values[..] else {
        return asleep(index);
    };
    let BlockPos { x, y, z } = machine.block.pos;
    let (x, y, z) = (f64::from(x), f64::from(y), f64::from(z));
    let min = Vec3 { x, y: y + 1.0, z };
    let max = Vec3 {
        x: x + 1.0,
        y: y + 3.0,
        z: z + 1.0,
    };
    let block = &machine.block;
    let outputs: Vec<u32> = (1..10).collect();
    machines::pick_up(block, &outputs, min, max);
    let points = machines::pick_up_experience(block, min, max);
    let sword = machine.slots.iter().any(|s| s.index == 0);
    if energy >= STRIKE && sword {
        let near = entities::in_box(&block.dimension, min, max, &[]);
        let living = |e: &&Entity| {
            e.health.is_some() && e.player.is_none() && e.kind != "minecraft:armor_stand"
        };
        if let Some(target) = near.iter().find(living) {
            let blow = machines::Blow {
                machine: block.clone(),
                slot: 0,
                target: target.uuid.clone(),
            };
            if machines::strike(&blow) {
                energy -= STRIKE;
            }
        }
    }
    // The slots are as the engine left them: the sword wore, what fell went in.
    Update {
        index,
        values: vec![energy, experience.saturating_add_unsigned(points)],
        slots: Vec::new(),
        state: String::new(),
        next: None,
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

impl Works {
    /// Learns the numbers of the fluids once.
    fn learn_fluids(&mut self) {
        if self.fluids.is_empty() {
            let liquid = |id: &str| matches!(id, "minecraft:water" | "minecraft:lava");
            let all = networks::fluids().into_iter();
            let known = all.filter(|f| liquid(&f.id)).map(|f| (f.id, f.number));
            self.fluids = known.collect();
        }
    }

    /// What comes out of the spring at a side; at the bottom, its second port, nothing.
    fn springs(&self, store: &FluidStore) -> i32 {
        let id = match (store.port, store.face) {
            (0, Some(Direction::Up)) => "minecraft:lava",
            (0, _) => "minecraft:water",
            _ => return 0,
        };
        let known = self.fluids.iter().find(|(known, _)| known == id);
        known.map_or(0, |(_, number)| *number)
    }
}

impl Machines for Works {
    fn tick_machines(&mut self, machines: Vec<Ticking>) -> Vec<Update> {
        self.learn_fluids();
        let turns = (0..).zip(&machines);
        turns
            .map(|(index, turn)| match turn.machine.kind.as_str() {
                "works:generator" => generator(index, turn),
                "works:pump" => self.pump(index, &turn.machine),
                "works:miner" => miner(index, &turn.machine),
                "works:masher" => masher(index, &turn.machine),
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

impl FluidOffers for Works {
    /// The basin takes lava, as much as comes, and nothing else (API 0.4.179). Lava with data of its
    /// own stays out too: `offered_numbers` tells the number of each offer with its data, and the
    /// number of a fluid with data is above 65535 (API 0.4.183).
    fn fluid_offered(&mut self, offers: Vec<FluidOffer>) -> Vec<u32> {
        let numbers = networks::offered_numbers();
        let plain = |at: usize| numbers.get(at).is_none_or(|number| *number <= 0xFFFF);
        let lava = |offer: &FluidOffer| offer.fluid == "minecraft:lava";
        let taken = offers
            .iter()
            .enumerate()
            .map(|(at, offer)| match lava(offer) && plain(at) {
                true => offer.amount,
                false => 0,
            });
        taken.collect()
    }
}

/// The spring at the bottom of a stack of them.
fn lowest(spring: &BlockRef) -> Option<BlockPos> {
    let below = (1..).map(|down| spring.pos.offset(0, -down, 0));
    let is_spring = |at: &BlockPos| {
        let block = world::get_block(&spring.dimension, *at);
        block.is_some_and(|block| block == "works:spring")
    };
    below.take_while(is_spring).last()
}

/// The spring (API 0.4.244): it never runs dry, and what comes in at its bottom is gone. Springs that stand on one
/// another are one: a network that reaches two of them gets no more than from one.
impl FluidStores for Works {
    fn stored_fluids(&mut self, stores: Vec<FluidStore>) -> Vec<StoreTanks> {
        self.learn_fluids();
        let tank = |store: &FluidStore| {
            let fluid = self.springs(store);
            let tank = StoreTank {
                fluid,
                amount: if fluid == 0 { 0 } else { BUCKET as u32 },
                capacity: BUCKET as u32,
                gives: if fluid == 0 { 0 } else { SPRING },
            };
            StoreTanks {
                tanks: vec![tank],
                holder: lowest(&store.machine),
            }
        };
        stores.iter().map(tank).collect()
    }

    fn move_fluids(&mut self, moves: Vec<StoreMove>) -> Vec<u32> {
        self.learn_fluids();
        let went = |own: &StoreMove| match own.out {
            true if own.fluid == self.springs(&own.store) => own.amount.min(SPRING),
            true => 0,
            false => own.amount,
        };
        moves.iter().map(went).collect()
    }
}

tachyon_sdk::run!(Works, machines, fluid_offers, fluid_stores);
