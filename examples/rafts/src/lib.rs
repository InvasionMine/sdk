//! Rafts: living bodies of blocks (API 0.4.244). `/raft launch` takes a structure out of the world and lets it live:
//! the engine moves it, draws it and keeps its blocks working. The mod only pushes it (`/raft go`) and
//! says which of its blocks stay dry (`/raft pump`), once a tick for all rafts together, and holds it in the air
//! (`/raft hover`) in each step of physics.

use std::collections::{BTreeMap, HashSet, VecDeque};

use tachyon_sdk::prelude::*;

/// Blocks of a raft, and of the room in one, at most.
const LIMIT: usize = 4096;
/// How hard an engine pushes, for each unit of the mass, in blocks per second squared.
const THRUST: f64 = 3.0;
/// How far up a raft goes to hover, in blocks.
const RISE: f64 = 2.0;
/// What holds it there: for each block it is away, and for each block a second it goes.
const SPRING: f64 = 20.0;
const BRAKE: f64 = 9.0;

const SIDES: [(i32, i32, i32); 6] = [
    (0, 1, 0),
    (0, -1, 0),
    (1, 0, 0),
    (-1, 0, 0),
    (0, 0, 1),
    (0, 0, -1),
];

/// What the mod does with a body; nothing of it is saved.
#[derive(Default)]
struct Raft {
    /// Where the engine pushes, along the axes of the body.
    way: Option<Vec3>,
    /// Where it hovers.
    height: Option<f64>,
    hold: Option<Hold>,
}

/// A room that is kept dry.
struct Hold {
    dimension: String,
    /// A block of it, by its place in the plot.
    first: BlockPos,
    place: physics::DryId,
}

fn is_open(block: &str) -> bool {
    matches!(
        block.split('[').next().unwrap_or_default(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" | "minecraft:water"
    )
}

/// The blocks that hang together with one: those that are `open` to air and water, or all others. None when there
/// are more than [`LIMIT`] of them or they go where nothing is loaded.
fn together(
    first: BlockPos,
    open: bool,
    look: impl Fn(BlockPos) -> Option<String>,
) -> Option<Vec<BlockPos>> {
    let mut found = Vec::new();
    let mut seen = HashSet::from([(first.x, first.y, first.z)]);
    let mut next = VecDeque::from([first]);
    while let Some(at) = next.pop_front() {
        if is_open(&look(at)?) != open {
            continue;
        }
        if found.len() == LIMIT {
            return None;
        }
        found.push(at);
        for (x, y, z) in SIDES {
            let (x, y, z) = (at.x + x, at.y + y, at.z + z);
            if seen.insert((x, y, z)) {
                next.push_back(BlockPos { x, y, z });
            }
        }
    }
    Some(found)
}

/// Keeps the room around a block of a body dry.
fn pump(dimension: &str, first: BlockPos) -> Result<Hold, String> {
    let room = together(first, true, |at| world::get_block(dimension, at));
    let room = room.filter(|room| !room.is_empty());
    let room = room.ok_or("the hull is open")?;
    Ok(Hold {
        dimension: dimension.to_owned(),
        first,
        place: physics::keep_dry(dimension, &room)?,
    })
}

struct Rafts {
    all: BTreeMap<moving::BodyId, Raft>,
}

impl Rafts {
    fn launch(&mut self, call: &Invocation) -> Result<&'static str, String> {
        let feet = call.position;
        let below = BlockPos {
            x: feet.x.floor() as i32,
            y: (feet.y - 0.1).floor() as i32,
            z: feet.z.floor() as i32,
        };
        let blocks = together(below, false, |at| world::get_block(&call.dimension, at));
        let blocks = blocks.ok_or("it hangs together with too much")?;
        if blocks.is_empty() {
            return Err("you stand on nothing".into());
        }
        let options = moving::BodyOptions {
            kind: "raft".into(),
            solid: true,
            range: 16,
            contacts: false,
            data: Vec::new(),
        };
        let body = physics::assemble(&call.dimension, below, &blocks, &options)?;
        self.all.insert(body, Raft::default());
        Ok("off it goes")
    }

    /// The body under somebody's feet and the block over the deck there, by its place in the plot.
    fn deck(call: &Invocation) -> Result<(physics::LivingFacts, BlockPos), String> {
        let feet = call.position;
        let (from, to) = (
            Vec3::new(feet.x, feet.y + 0.5, feet.z),
            Vec3::new(feet.x, feet.y - 1.5, feet.z),
        );
        let none = "you stand on no raft";
        let hit = moving::cast(&call.dimension, from, to).ok_or(none)?;
        let facts = physics::facts(&[hit.body]).pop().ok_or(none)?;
        let over = BlockPos {
            x: facts.origin.x + hit.pos.x,
            y: facts.origin.y + hit.pos.y + 1,
            z: facts.origin.z + hit.pos.z,
        };
        Ok((facts, over))
    }

    fn go(&mut self, call: &Invocation) -> Result<&'static str, String> {
        let (facts, _) = Self::deck(call)?;
        let player = call.player.as_ref().ok_or("only players look somewhere")?;
        let raft = self.all.entry(facts.body).or_default();
        if raft.way.take().is_some() {
            return Ok("the engine stops");
        }
        let yaw = f64::from(player.rotation.yaw).to_radians();
        let ahead = Vec3::new(-yaw.sin(), 0.0, yaw.cos());
        raft.way = Some(facts.rotation.back().apply(ahead));
        Ok("the engine pushes")
    }

    /// It hangs a little higher from now on, or comes down again.
    fn hover(&mut self, call: &Invocation) -> Result<String, String> {
        let (facts, _) = Self::deck(call)?;
        let raft = self.all.entry(facts.body).or_default();
        let said = match raft.height.take() {
            Some(height) if (facts.position.y - height).abs() < 0.1 => "it hung still".into(),
            Some(height) => format!("it is {:.2} blocks away", height - facts.position.y),
            None => {
                raft.height = Some(facts.position.y + RISE);
                "up it goes".into()
            }
        };
        physics::watch_steps(self.all.values().any(|raft| raft.height.is_some()));
        Ok(said)
    }

    fn pump(&mut self, call: &Invocation) -> Result<&'static str, String> {
        let (facts, over) = Self::deck(call)?;
        let raft = self.all.entry(facts.body).or_default();
        if let Some(hold) = raft.hold.take() {
            physics::let_water_in(hold.place);
            return Ok("the hold is as wet as the world");
        }
        raft.hold = Some(pump(&call.dimension, over)?);
        Ok("the hold is dry")
    }

    fn tick(&mut self) {
        let going = self.all.iter().filter(|(_, raft)| raft.way.is_some());
        let going: Vec<_> = going.map(|(body, _)| *body).collect();
        if !going.is_empty() {
            let facts = physics::facts(&going);
            let forces = facts.iter().filter_map(|facts| {
                let way = self.all.get(&facts.body)?.way?;
                let hard = facts.mass * THRUST;
                Some(physics::Force {
                    body: facts.body,
                    force: Vec3::new(way.x * hard, way.y * hard, way.z * hard),
                    torque: Vec3::new(0.0, 0.0, 0.0),
                    at: None,
                    local: true,
                    group: None,
                })
            });
            physics::push(&forces.collect::<Vec<_>>());
        }
        // A wall came or went: the room is looked at again.
        let holds = self.all.values().filter_map(|raft| raft.hold.as_ref());
        let places: Vec<_> = holds.map(|hold| hold.place).collect();
        if places.is_empty() {
            return;
        }
        let changed = physics::changed_dry(&places);
        for raft in self.all.values_mut() {
            if let Some(hold) = raft.hold.take_if(|hold| changed.contains(&hold.place)) {
                physics::let_water_in(hold.place);
                raft.hold = pump(&hold.dimension, hold.first).ok();
            }
        }
    }
}

impl Mod for Rafts {
    fn start(_: Config) -> Result<Self, String> {
        Command::new("raft", "Lets the structure you stand on float")
            .permission(2)
            .then(literal("launch").permission(2).runs())
            .then(literal("go").permission(2).runs())
            .then(literal("pump").permission(2).runs())
            .then(literal("hover").permission(2).runs())
            .register()?;
        subscribe(&[EventKind::Tick]);
        Ok(Self {
            all: BTreeMap::new(),
        })
    }

    fn event(&mut self, event: Event) -> Outcome {
        if let Event::Tick(_) = event {
            self.tick();
        }
        Outcome::Pass
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let said = match call.path.last().map(String::as_str) {
            Some("launch") => self.launch(&call)?.to_owned(),
            Some("go") => self.go(&call)?.to_owned(),
            Some("hover") => self.hover(&call)?,
            _ => self.pump(&call)?.to_owned(),
        };
        reply(&said.into());
        Ok(1)
    }
}

impl LivingBodies for Rafts {
    fn went(&mut self, _: String, bodies: Vec<moving::BodyId>, _: bool) {
        self.all.retain(|body, _| !bodies.contains(body));
    }

    /// A spring and a brake hold those that hover. Told once a tick they would swing.
    fn step(&mut self, dimension: String, seconds: f64) {
        let up = self.all.iter().filter(|(_, raft)| raft.height.is_some());
        let up: Vec<_> = up.map(|(body, _)| *body).collect();
        let impulses = physics::facts(&up).into_iter().filter_map(|facts| {
            let height = self.all.get(&facts.body)?.height?;
            let far = height - facts.position.y;
            let weight = -physics::around(&dimension, height).gravity.y;
            let pull = weight + SPRING * far - BRAKE * facts.linear.y;
            Some(physics::Force {
                body: facts.body,
                force: Vec3::new(0.0, facts.mass * pull * seconds, 0.0),
                torque: Vec3::new(0.0, 0.0, 0.0),
                at: None,
                local: false,
                group: Some("rafts:hover".into()),
            })
        });
        physics::queue(&impulses.collect::<Vec<_>>());
    }
}

tachyon_sdk::run!(Rafts, physics);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_room_is_what_walls_leave() {
        // A box of three with one block in it, and nothing else in the world.
        let look = |hole: bool| {
            move |at: BlockPos| {
                let far = at.x.abs().max(at.y.abs()).max(at.z.abs());
                let wall = far == 1 && !(hole && (at.x, at.y, at.z) == (1, 0, 0));
                Some(
                    if wall {
                        "minecraft:stone"
                    } else {
                        "minecraft:air"
                    }
                    .to_owned(),
                )
            }
        };
        let middle = BlockPos { x: 0, y: 0, z: 0 };
        assert_eq!(together(middle, true, look(false)).unwrap().len(), 1);
        assert!(together(middle, true, look(true)).is_none());
        let wall = BlockPos { x: 1, y: 1, z: 1 };
        assert_eq!(together(wall, false, look(false)).unwrap().len(), 26);
    }
}
