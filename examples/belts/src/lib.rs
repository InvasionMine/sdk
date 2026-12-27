//! Belts: parts of machines that code moves and the graphics card draws (`api::look_parts`, API 0.4.244). Code says
//! where a part is, clients get there smoothly in the ticks it says; of a stack on a belt it says once how fast
//! it goes and where it stops.

use tachyon_sdk::api::look_parts::{
    self, Change, Edit, ModelPart, Parent, PartScroll, Path, PathPoint, PathTurn, Pose, Ride,
    Stance, ThingPart,
};
use tachyon_sdk::api::machines::{Ticking, Update};
use tachyon_sdk::api::moving::Turn;
use tachyon_sdk::prelude::*;

/// Ticks of one stroke of a press, and how far its plate goes.
const STROKE: i64 = 40;
const DEPTH: f64 = 0.8;

/// How far down the plate is at a tick of its stroke, 0 to 1: quick down, slow up.
fn pressed(tick: i64) -> f64 {
    let t = tick.rem_euclid(STROKE) as f64 / STROKE as f64;
    match t {
        t if t < 0.25 => (t / 0.25).powi(3),
        t if t < 0.5 => 1.0,
        t => 1.0 - (t - 0.5) / 0.5,
    }
}

fn press(block: BlockPos, now: i64) -> Edit {
    let down = Vec3::new(0.0, -DEPTH * pressed(now), 0.0);
    Edit::pose(block, "plate", 0, Pose::new(down, Turn::NONE), 1)
}

/// Lengths of the two halves of an arm, and where the first is held.
const HALF: f64 = 1.0;
const SHOULDER: f64 = 0.5;

/// The parts of an arm from the shoulder on, each with its turn. A part turns about the middle of its model's
/// block and lies along y in it, so its middle is half its length beyond its joint.
fn arm_at(now: i64) -> [Pose; 3] {
    let t = now as f64 / 20.0;
    let about = Turn::about_y(t * 30.0);
    let lower = Turn::about_x(35.0 + 20.0 * t.sin()).then(about);
    let upper = Turn::about_x(110.0 + 25.0 * (t * 0.7).sin()).then(about);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let along = |from: Vec3, turn: Turn, by: f64| {
        let way = turn.apply(up);
        Vec3::new(
            from.x + way.x * by,
            from.y + way.y * by,
            from.z + way.z * by,
        )
    };
    let shoulder = Vec3::new(0.0, SHOULDER - 0.25, 0.0);
    let elbow = along(shoulder, lower, HALF);
    let wrist = along(elbow, upper, HALF);
    [
        Pose::new(along(shoulder, lower, HALF / 2.0), lower),
        Pose::new(along(elbow, upper, HALF / 2.0), upper),
        Pose::new(wrist, about),
    ]
}

const ARM: [(&str, &str); 3] = [
    ("lower", "block/arm_lower"),
    ("upper", "block/arm_upper"),
    ("hand", "block/arm_hand"),
];

fn arm(block: BlockPos, now: i64, out: &mut Vec<Edit>) {
    for ((name, model), pose) in ARM.into_iter().zip(arm_at(now)) {
        // The same model again is nothing new: only the pose goes to clients.
        let model = Change::Model(ModelPart::new(model));
        out.push(Edit::new(block, name, 0, model));
        out.push(Edit::pose(block, name, 0, pose, 1));
    }
}

/// Blocks a belt is long, and those its slope begins and ends at.
const LENGTH: usize = 8;
const SLOPE: (usize, usize) = (2, 5);
/// Blocks in a tick.
const SPEED: f32 = 1.0 / 16.0;
/// What goes along it, one stack to a block.
const GOODS: [(&str, u32); LENGTH] = [
    ("minecraft:iron_ingot", 64),
    ("minecraft:cobblestone", 64),
    ("minecraft:diamond_sword", 1),
    ("minecraft:oak_stairs", 16),
    ("minecraft:redstone", 5),
    ("minecraft:glass", 32),
    ("minecraft:chest", 1),
    ("minecraft:enchanted_golden_apple", 4),
];

/// How much higher the belt is so far along it.
fn height(along: usize) -> f64 {
    (along.clamp(SLOPE.0, SLOPE.1) - SLOPE.0) as f64
}

/// The line stacks ride: an eighth of a block above the belt, whose top is at 13/16.
fn line() -> Path {
    let points = [0, SLOPE.0, SLOPE.1, LENGTH].map(|along| PathPoint {
        at: Vec3::new(0.5, 0.9375 + height(along), along as f64),
        along: along as f32,
    });
    Path {
        points: points.to_vec(),
        turn: PathTurn::Tilt,
        lift: 0.125,
    }
}

/// The belt itself over the block so far along: level, or half a right angle up and so much longer.
fn piece(along: usize) -> Pose {
    let rise = height(along + 1) - height(along);
    let turn = Turn::about_x(-45.0 * rise);
    // The top of the model is that far above the middle it turns about.
    let up = turn.apply(Vec3::new(0.0, 0.3125, 0.0));
    let top = 0.8125 + height(along) + rise / 2.0;
    let at = Vec3::new(-up.x, top - up.y - 0.5, along as f64 - up.z);
    Pose {
        scale: Vec3::new(1.0, 1.0, (1.0 + rise).sqrt()),
        ..Pose::new(at, turn)
    }
}

/// Where the stack of a number is at a tick.
fn along(number: usize, now: i64) -> f32 {
    let round = (LENGTH as f32 / SPEED) as i64;
    let begins = number as f32 + (now % round) as f32 * SPEED;
    begins % LENGTH as f32
}

/// All of a belt. What of it is as clients know it goes no farther than the server.
fn belt(block: BlockPos, now: i64, out: &mut Vec<Edit>) {
    out.push(Edit::new(block, "line", 0, Change::Path(line())));
    for at in 0..LENGTH {
        let number = at as u32;
        let model = ModelPart {
            // A round is half the picture, as much as lies on a block.
            scroll: Some(PartScroll {
                speed: -SPEED,
                offset: 0.0,
                across: 0.0,
                down: 0.5,
                into: Some("block/belt_scroll".into()),
            }),
            ..ModelPart::new("block/belt_piece")
        };
        out.push(Edit::new(block, "piece", number, Change::Model(model)));
        out.push(Edit::pose(block, "piece", number, piece(at), 0));
        let (item, count) = GOODS[at];
        let angle = at as i32 * 40;
        let thing = ThingPart {
            angle: angle as f32,
            seed: angle,
            near: 16,
            shadow: true,
            ..ThingPart::new(ItemStack::new(item, count))
        };
        let along = along(at, now);
        let ride = Ride {
            path: "line".into(),
            along,
            speed: SPEED,
            stop: Some(LENGTH as f32),
            // One that begins anew does not slide back to where it does.
            ticks: if along < 1.0 { 0 } else { 2 },
        };
        out.push(Edit::new(block, "stack", number, Change::Thing(thing)));
        out.push(Edit::ride(block, "stack", number, ride));
    }
}

/// Ticks until the next stack is at the end of a belt.
fn next_end(now: i64) -> u32 {
    let gap = (1.0 / SPEED) as i64;
    (gap - now.rem_euclid(gap)) as u32
}

/// What lies on a depot: a pile, a chest that turns to who looks and a compass.
fn depot(block: BlockPos, out: &mut Vec<Edit>) {
    let at = |x: f64, z: f64| Pose::new(Vec3::new(x, 0.4375, z), Turn::NONE);
    let lies = |item, count| ThingPart {
        shadow: true,
        ..ThingPart::new(ItemStack::new(item, count))
    };
    let chest = ThingPart {
        stance: Stance::Upright,
        offset: Vec3::new(0.0, 0.09375, 0.0625),
        ..lies("minecraft:chest", 1)
    };
    let things = [
        (lies("minecraft:copper_ingot", 64), at(-0.25, -0.25)),
        (chest, at(0.2, 0.2)),
        (lies("minecraft:compass", 1), at(0.25, -0.25)),
    ];
    for (number, (thing, pose)) in (0..).zip(things) {
        out.push(Edit::new(block, "stack", number, Change::Thing(thing)));
        out.push(Edit::pose(block, "stack", number, pose, 0));
    }
}

struct Belts;

impl Mod for Belts {
    fn start(_: Config) -> Result<Self, String> {
        Ok(Self)
    }
}

impl Machines for Belts {
    fn tick_machines(&mut self, machines: Vec<Ticking>) -> Vec<Update> {
        let Some(first) = machines.first() else {
            return Vec::new();
        };
        // The machines of one call are all in one dimension.
        let parent = Parent::World(first.machine.block.dimension.clone());
        let now = world::game_time();
        let mut edits = Vec::new();
        let mut turns = Vec::new();
        for (index, Ticking { machine, .. }) in (0..).zip(&machines) {
            let block = machine.block.pos;
            let next = match machine.kind.as_str() {
                "belts:press" => {
                    edits.push(press(block, now));
                    continue;
                }
                "belts:belt" => {
                    belt(block, now, &mut edits);
                    next_end(now)
                }
                "belts:depot" => {
                    depot(block, &mut edits);
                    // Until its chunk is loaded again.
                    0
                }
                _ => {
                    arm(block, now, &mut edits);
                    continue;
                }
            };
            turns.push(Update {
                index,
                values: Vec::new(),
                slots: Vec::new(),
                state: String::new(),
                next: Some(next),
            });
        }
        look_parts::set(&parent, &edits);
        turns
    }

    fn machine_event(&mut self, _: MachineEvent) -> bool {
        false
    }
}

tachyon_sdk::run!(Belts, machines);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_ends_where_it_began() {
        assert_eq!(pressed(0), 0.0);
        assert_eq!(pressed(STROKE / 4), 1.0);
        assert_eq!(pressed(STROKE * 3), 0.0);
        assert!((0..STROKE).all(|t| (0.0..=1.0).contains(&pressed(t))));
    }

    #[test]
    fn the_pieces_of_a_belt_lie_end_to_end_under_its_line() {
        let end = |at: usize, side: f64| {
            let Pose {
                at,
                rotation,
                scale,
            } = piece(at);
            let own = rotation.apply(Vec3::new(0.0, 0.3125, side * 0.5 * scale.z));
            (at.y + 0.5 + own.y, at.z + 0.5 + own.z)
        };
        for at in 0..LENGTH {
            let (y, z) = end(at, 1.0);
            let next = at + 1;
            assert!((y - 0.8125 - height(next)).abs() < 1e-9, "{at}: {y}");
            assert!((z - next as f64).abs() < 1e-9, "{at}: {z}");
        }
        assert_eq!(line().points[2].at.y, 3.9375);
    }

    #[test]
    fn stacks_begin_anew_when_one_is_at_the_end() {
        assert_eq!([along(0, 0), along(7, 8), along(7, 16)], [0.0, 7.5, 0.0]);
        assert_eq!([next_end(0), next_end(15), next_end(16)], [16, 1, 16]);
    }

    #[test]
    fn the_joints_of_an_arm_hold_together() {
        for now in 0..200 {
            let [lower, upper, hand] = arm_at(now);
            let elbow = |pose: &Pose, by: f64| {
                let way = pose.rotation.apply(Vec3::new(0.0, by, 0.0));
                Vec3::new(pose.at.x + way.x, pose.at.y + way.y, pose.at.z + way.z)
            };
            let near =
                |a: Vec3, b: Vec3| (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs() < 1e-9;
            assert!(near(elbow(&lower, 0.5), elbow(&upper, -0.5)));
            assert!(near(elbow(&upper, 0.5), hand.at));
        }
    }
}
