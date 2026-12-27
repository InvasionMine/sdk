//! Movers: bodies of blocks off the grid (API 0.4.244). A turntable turns what is built on it, a lift carries it
//! up and down. The engine keeps the blocks, draws them and carries who stands on them; the mod takes
//! them out of the world, says once a tick where all of its bodies are, and puts them back.

use std::collections::{HashSet, VecDeque};

use tachyon_sdk::api::look_parts::{self, Change, Edit, ModelPart, Parent, Pose};
use tachyon_sdk::prelude::*;

const TURNTABLE: &str = "movers:turntable";
const LIFT: &str = "movers:lift";
const EMPTY: &str = "minecraft:air";

/// Blocks a mover takes at most.
const LIMIT: usize = 4096;
/// Degrees a turntable turns in a tick: a round takes six seconds.
const TURN: f64 = 3.0;
/// How far and how fast a lift goes, and how long it waits at both ends.
const HEIGHT: f64 = 8.0;
const SPEED: f64 = 0.1;
const WAIT: u32 = 40;

const SIDES: [(i32, i32, i32); 6] = [
    (0, 1, 0),
    (0, -1, 0),
    (1, 0, 0),
    (-1, 0, 0),
    (0, 0, 1),
    (0, 0, -1),
];

/// A body on its way.
struct Mover {
    body: moving::BodyId,
    /// The block that moves it.
    base: BlockPos,
    lifts: bool,
    up: bool,
    wait: u32,
    /// How far a turntable has turned, in degrees.
    turned: f64,
}

impl Mover {
    /// What is saved with the body; it is enough to go on after a restart.
    fn data(&self) -> Vec<u8> {
        let BlockPos { x, y, z } = self.base;
        let (lifts, up) = (i32::from(self.lifts), i32::from(self.up));
        [x, y, z, lifts, up]
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect()
    }

    fn of(body: moving::BodyId, data: &[u8]) -> Option<Self> {
        let numbers = data
            .chunks_exact(4)
            .map(|n| i32::from_le_bytes([n[0], n[1], n[2], n[3]]));
        let [x, y, z, lifts, up] = numbers.collect::<Vec<_>>().try_into().ok()?;
        Some(Self {
            body,
            base: BlockPos { x, y, z },
            lifts: lifts != 0,
            up: up != 0,
            wait: WAIT,
            turned: 0.0,
        })
    }

    /// Where the body goes in this tick; none when it stays.
    fn step(&mut self, mut place: moving::Place) -> Option<moving::Place> {
        if !self.lifts {
            place.rotation = place.rotation.then(moving::Turn::about_y(TURN));
            self.turned = (self.turned + TURN) % 360.0;
            return Some(place);
        }
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        let low = f64::from(self.base.y) + 1.5;
        let (end, way) = if self.up {
            (low + HEIGHT, SPEED)
        } else {
            (low, -SPEED)
        };
        place.position.y += way;
        if (place.position.y - end) * way >= 0.0 {
            place.position.y = end;
            self.up = !self.up;
            self.wait = WAIT;
        }
        Some(place)
    }
}

/// What is built on a mover: every block that hangs together with the one on it and is not below that.
fn built_on(dimension: &str, first: BlockPos) -> Result<Vec<BlockPos>, String> {
    let mut found = Vec::new();
    let mut seen = HashSet::from([(first.x, first.y, first.z)]);
    let mut next = VecDeque::from([first]);
    while let Some(at) = next.pop_front() {
        let Some(block) = world::get_block(dimension, at) else {
            continue;
        };
        let name = block.split('[').next().unwrap_or_default();
        if matches!(
            name,
            EMPTY | TURNTABLE | LIFT | "minecraft:water" | "minecraft:lava"
        ) {
            continue;
        }
        if found.len() == LIMIT {
            return Err(format!("there are more than {LIMIT} blocks on it"));
        }
        found.push(at);
        for (x, y, z) in SIDES {
            let (x, y, z) = (at.x + x, at.y + y, at.z + z);
            if y >= first.y && seen.insert((x, y, z)) {
                next.push_back(BlockPos { x, y, z });
            }
        }
    }
    match found.is_empty() {
        true => Err("nothing stands on it".into()),
        false => Ok(found),
    }
}

/// Shows the needle a block over the highest one of a body, turned back. Clients draw it where the body is,
/// between two ticks too.
fn needle(facts: &moving::BodyFacts, turned: f64) {
    let block = BlockPos { x: 0, y: 0, z: 0 };
    let at = Vec3::new(0.0, f64::from(facts.bounds.1.y) + 1.0, 0.0);
    let pose = Pose::new(at, moving::Turn::about_y(-turned));
    // The same model again is nothing new: only the pose goes to clients.
    let model = Change::Model(ModelPart::new("block/needle"));
    let edits = [
        Edit::new(block, "needle", 0, model),
        Edit::pose(block, "needle", 0, pose, 1),
    ];
    look_parts::set(&Parent::Body(facts.body), &edits);
}

struct Movers {
    all: Vec<Mover>,
}

impl Movers {
    fn set_going(&mut self, dimension: &str, base: BlockPos, lifts: bool) -> Result<(), String> {
        let anchor = BlockPos {
            y: base.y + 1,
            ..base
        };
        let blocks = built_on(dimension, anchor)?;
        let mut mover = Mover {
            body: 0,
            base,
            lifts,
            up: true,
            wait: 0,
            turned: 0.0,
        };
        let options = moving::BodyOptions {
            kind: if lifts { "lift" } else { "turntable" }.into(),
            solid: true,
            range: 10,
            contacts: false,
            data: mover.data(),
        };
        let middle = Vec3 {
            x: 0.5,
            y: 0.5,
            z: 0.5,
        };
        mover.body = moving::assemble(dimension, anchor, middle, &blocks, &options)?.body;
        self.all.push(mover);
        Ok(())
    }

    fn put_back(&mut self, body: moving::BodyId) -> Result<(), String> {
        moving::put_back(body, None, moving::Mirror::None)?;
        self.all.retain(|mover| mover.body != body);
        Ok(())
    }

    fn tick(&mut self) {
        let mut places = Vec::new();
        for mover in &mut self.all {
            let Some(facts) = moving::facts(mover.body) else {
                continue;
            };
            let Some(place) = mover.step(facts.place) else {
                continue;
            };
            if !mover.lifts {
                needle(&facts, mover.turned);
            }
            places.push(moving::BodyPlace {
                body: mover.body,
                place,
                velocity: None,
                jump: false,
            });
        }
        // One call for all of them, however many there are.
        if !places.is_empty() {
            moving::set_places(&places);
        }
    }
}

impl Mod for Movers {
    fn start(_: Config) -> Result<Self, String> {
        let filter = Filter {
            blocks: vec![TURNTABLE.into(), LIFT.into()],
            items: Vec::new(),
            entities: Vec::new(),
        };
        subscribe_filtered(EventKind::BlockInteract, &filter);
        subscribe(&[EventKind::Tick]);
        Ok(Self { all: Vec::new() })
    }

    fn event(&mut self, event: Event) -> Outcome {
        let click = match event {
            Event::Tick(_) => {
                self.tick();
                return Outcome::Pass;
            }
            Event::BlockInteract(click) => click,
            _ => return Outcome::Pass,
        };
        if click.hand != Hand::MainHand || click.player.sneaking {
            return Outcome::Pass;
        }
        let block = world::get_block(&click.dimension, click.pos).unwrap_or_default();
        let at = |mover: &&Mover| {
            (mover.base.x, mover.base.y, mover.base.z) == (click.pos.x, click.pos.y, click.pos.z)
        };
        let done = match self.all.iter().find(at).map(|mover| mover.body) {
            Some(body) => self.put_back(body),
            None => self.set_going(&click.dimension, click.pos, block.starts_with(LIFT)),
        };
        if let Err(why) = done {
            let _ = game::send_message(&click.player.uuid, &Styled::new(&why).into());
        }
        Outcome::Cancel
    }
}

impl Bodies for Movers {
    fn used(&mut self, click: BodyClick) -> bool {
        if click.hand != Hand::MainHand {
            return false;
        }
        let hit = click.hit;
        if click.sneaking {
            return self.put_back(hit.body).is_ok();
        }
        if click.item.item != EMPTY || !hit.block.contains("_stairs[") {
            return false;
        }
        let seat = Vec3 {
            x: f64::from(hit.pos.x) + 0.5,
            y: f64::from(hit.pos.y) + 0.5,
            z: f64::from(hit.pos.z) + 0.5,
        };
        moving::seat(hit.body, &click.player.uuid, seat, true).is_ok()
    }

    fn loaded(&mut self, bodies: Vec<moving::BodyId>) {
        for body in bodies {
            let facts = moving::facts(body);
            self.all
                .extend(facts.and_then(|facts| Mover::of(body, &facts.options.data)));
        }
    }

    fn saving(&mut self, bodies: Vec<moving::BodyId>) {
        for mover in self.all.iter().filter(|own| bodies.contains(&own.body)) {
            moving::set_data(mover.body, &mover.data());
        }
    }

    fn unloaded(&mut self, bodies: Vec<moving::BodyId>) {
        self.all.retain(|mover| !bodies.contains(&mover.body));
    }
}

tachyon_sdk::run!(Movers, bodies);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mover_goes_on_from_its_bytes() {
        let base = BlockPos { x: -5, y: 64, z: 7 };
        let mover = Mover {
            body: 3,
            base,
            lifts: true,
            up: false,
            wait: 0,
            turned: 0.0,
        };
        let again = Mover::of(3, &mover.data()).unwrap();
        assert_eq!((again.base.x, again.base.y, again.base.z), (-5, 64, 7));
        assert!(again.lifts && !again.up && again.wait == WAIT);
        assert!(Mover::of(3, &[1, 2]).is_none());
    }
}
