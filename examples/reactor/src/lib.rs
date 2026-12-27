//! Reactor: a core that warms up while a mob is caged in it. What it looks like is in mod.toml and
//! orb.mdl; this code makes the heat, the hum and the burst. The hum is a sound that goes on
//! (`world::set_sound_loop`, API 0.4.173): each turn says how loud and how high it is now, and clients
//! get there smoothly. When the orb bursts, the view of who is near shakes (`game::shake_camera`,
//! API 0.4.173), less the farther they are. A hot core that is broken loses a cinder, one that
//! a player lifts with Carry On keeps it (`machines::lifted`, API 0.4.246).

use tachyon_sdk::api::inventory::{BlockRef, Slot};
use tachyon_sdk::api::machines::{Machine, Ticking, Update};
use tachyon_sdk::api::world::{SoundLoop, SoundPlace};
use tachyon_sdk::prelude::*;

/// The heat at which it bursts, and what a tick adds or takes.
const MOST: i32 = 1000;
const WARMS: i32 = 5;
const COOLS: i32 = 10;
/// How hot a core has to be for a cinder to fall out when it is broken.
const CINDERS: i32 = 100;
/// Ticks between two turns (`tick` in mod.toml). After a sleep more have passed, but nothing warmed
/// up in them.
const TURN: u32 = 2;
/// Blocks from which a burst is still felt, and degrees it shakes the view by right there.
const FELT: f64 = 48.0;
const SHAKE: f64 = 8.0;

/// The name of the hum of one core.
fn hum(block: &BlockRef) -> String {
    let BlockPos { x, y, z } = block.pos;
    format!("{} {x} {y} {z}", block.dimension)
}

/// The middle of the orb.
fn orb(block: &BlockRef) -> Vec3 {
    let corner = block.pos.corner();
    Vec3::new(corner.x + 0.5, corner.y + 2.5, corner.z + 0.5)
}

/// Lets it hum as hot as it is, or falls silent.
fn sound(block: &BlockRef, heat: i32, ticks: u32) {
    if heat == 0 {
        world::stop_sound_loop(&hum(block), 20);
        return;
    }
    let hot = heat as f32 / MOST as f32;
    let sound = SoundLoop {
        sound: "minecraft:block.beacon.ambient".into(),
        category: "block".into(),
        volume: 0.3 + 2.0 * hot,
        pitch: 0.5 + 1.2 * hot,
        range: 48.0,
    };
    let place = SoundPlace::At(orb(block));
    if let Err(why) = world::set_sound_loop(&hum(block), &block.dimension, &place, &sound, ticks) {
        warn!("a core is silent: {why}");
    }
}

/// How much the view of somebody shakes who is so many blocks from a burst.
fn shake(distance: f64) -> f32 {
    ((1.0 - distance / FELT).max(0.0) * SHAKE) as f32
}

fn burst(block: &BlockRef) {
    let at = orb(block);
    world::play_sound(
        &block.dimension,
        at,
        "minecraft:entity.generic.explode",
        "block",
        4.0,
        0.7,
    );
    let _ = world::spawn_particles(
        &block.dimension,
        at,
        "minecraft:explosion_emitter",
        Vec3::new(0.0, 0.0, 0.0),
        0.0,
        1,
    );
    for player in game::players() {
        let (dx, dy, dz) = (
            player.position.x - at.x,
            player.position.y - at.y,
            player.position.z - at.z,
        );
        let strength = shake((dx * dx + dy * dy + dz * dz).sqrt());
        if player.dimension == block.dimension && strength > 0.0 {
            let _ = game::shake_camera(&player.uuid, strength, 60);
        }
    }
}

/// The heat after `elapsed` ticks.
fn next_heat(heat: i32, caged: bool, elapsed: u32) -> i32 {
    let passed = elapsed.min(TURN) as i32;
    match caged {
        true => heat + WARMS * passed,
        false => (heat - COOLS * passed).max(0),
    }
}

fn turn(index: u32, turn: &Ticking) -> Update {
    let machine: &Machine = &turn.machine;
    let before = machine.values[0];
    let caged = machine.slots.iter().any(|slot| !slot.item.is_empty());
    let mut heat = next_heat(before, caged, turn.elapsed);
    let mut slots = Vec::new();
    if heat >= MOST {
        burst(&machine.block);
        heat = MOST / 2;
        slots.push(Slot {
            index: 0,
            item: ItemStack::empty(),
        });
    }
    if heat != before {
        sound(&machine.block, heat, TURN);
    }
    Update {
        index,
        values: vec![heat],
        slots,
        state: String::new(),
        // Cold and empty it sleeps until something is put in.
        next: (heat == 0 && !caged).then_some(0),
    }
}

struct Reactor;

impl Mod for Reactor {
    fn start(_: Config) -> Result<Self, String> {
        Ok(Self)
    }
}

impl Machines for Reactor {
    fn tick_machines(&mut self, machines: Vec<Ticking>) -> Vec<Update> {
        (0..).zip(&machines).map(|(i, m)| turn(i, m)).collect()
    }

    fn machine_event(&mut self, event: MachineEvent) -> bool {
        if let MachineEvent::Removed(machine) = event {
            world::stop_sound_loop(&hum(&machine.block), 5);
            // In a player's arms it stays as hot as it was, and so does the cinder in it: what falls out
            // here would be there once more when the core is put down.
            if machine.values[0] >= CINDERS && !machines::lifted(&machine.block) {
                let cinder = ItemStack::new("minecraft:coal", 1);
                let _ = world::drop_item(&machine.block.dimension, orb(&machine.block), &cinder);
            }
        }
        false
    }
}

impl MachineLife for Reactor {
    /// A core nobody is near is not there: its hum must not go on without it.
    fn machines_unloaded(&mut self, machines: Vec<Machine>) {
        for machine in machines {
            world::stop_sound_loop(&hum(&machine.block), 0);
        }
    }
}

tachyon_sdk::run!(Reactor, machines, machine_life);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_is_felt_less_farther_away() {
        assert_eq!(shake(0.0), SHAKE as f32);
        assert_eq!(shake(24.0), SHAKE as f32 / 2.0);
        assert_eq!(shake(100.0), 0.0);
    }

    #[test]
    fn a_core_warms_from_where_it_was_however_long_it_slept() {
        assert_eq!(next_heat(0, true, 2), 10);
        assert_eq!(next_heat(0, true, 5000), 10);
        assert_eq!(next_heat(100, false, 2), 80);
        assert_eq!(next_heat(10, false, 2), 0);
    }
}
