//! Garden: rich soil (API 0.4.78). The soil is `like` dirt, so the game treats it as dirt; with
//! `random_ticks = true` its random ticks also come here, and each one gives the block on top a
//! random tick of its own with `world::random_tick`: saplings, bamboo and grass on rich soil
//! grow about twice as fast. `/garden` tells how many ticks the soil gave since the server
//! started.
//!
//! `/garden notes` tells how many note blocks played since then (`note-handler`, API 0.4.150), and
//! `/garden blight` turns the land around into mushroom fields and back (`world::set_biome`, API 0.4.166), and
//! `/garden mist` closes a morning mist in on the gardener or lets it go (`game::set_fog`, API 0.4.150).
//!
//! Nettles sting who walks through them (`touch-handler`, API 0.4.168), not who sneaks; `/garden nettles`
//! tells how often they did.
//!
//! The topiary sapling grows into what the code makes of it (`tree-handler`, API 0.4.178): a ball of leaves on a
//! trunk, of another height each time, and a big one of four saplings in a square. Its leaves are the mod's
//! own and wait until something near them changes (`decays`, API 0.4.193), so those of the big ball stay though
//! many are farther from the trunk than leaves of the game may be.

use tachyon_sdk::prelude::*;

struct Garden {
    /// Random ticks the soil gave what grows on it.
    given: u64,
    /// Note blocks that played.
    heard: u64,
    /// Stings of the nettles.
    stings: u64,
    /// Who is in the mist.
    misty: Vec<String>,
}

impl Mod for Garden {
    fn start(_: Config) -> Result<Self, String> {
        Command::new("garden", "Tells how often rich soil helped things grow")
            .runs()
            .then(literal("notes").runs())
            .then(literal("nettles").runs())
            .then(literal("mist").runs())
            .then(literal("blight").runs())
            .register()?;
        Ok(Self {
            given: 0,
            heard: 0,
            stings: 0,
            misty: Vec::new(),
        })
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        match call.path.last().map(String::as_str) {
            Some("notes") => {
                let said = format!("Note blocks played {} times", self.heard);
                reply(&Styled::new(&said).into());
                return Ok(i32::try_from(self.heard).unwrap_or(i32::MAX));
            }
            Some("nettles") => {
                reply(&Styled::new(&format!("Nettles stung {} times", self.stings)).into());
                return Ok(i32::try_from(self.stings).unwrap_or(i32::MAX));
            }
            Some("mist") => {
                let player = call.player.as_ref().ok_or("only players see mist")?;
                return self.turn_mist(&player.uuid);
            }
            Some("blight") => return blight(&call),
            _ => {}
        }
        let said = format!("Rich soil helped things grow {} times", self.given);
        reply(&Styled::new(&said).into());
        Ok(i32::try_from(self.given).unwrap_or(i32::MAX))
    }
}

/// The land 16 blocks around, from 8 below to 8 above, is mushroom fields now, or plains again where
/// it was that already.
fn blight(call: &Invocation) -> Result<i32, String> {
    const FIELDS: &str = "minecraft:mushroom_fields";
    let (dimension, at) = (&call.dimension, call.position.block());
    let corner = |by: i32| BlockPos {
        x: at.x + by * 16,
        y: at.y + by * 8,
        z: at.z + by * 16,
    };
    let sick = world::biome(dimension, at).as_deref() == Some(FIELDS);
    let (biome, replaces) = match sick {
        true => ("minecraft:plains", vec![FIELDS.to_owned()]),
        false => (FIELDS, Vec::new()),
    };
    let cells = world::set_biome(dimension, corner(-1), corner(1), biome, &replaces)?;
    reply(&Styled::new(&format!("{cells} cells are {biome}")).into());
    Ok(i32::try_from(cells).unwrap_or(i32::MAX))
}

impl Garden {
    /// Closes the mist in on a player or lets it go.
    fn turn_mist(&mut self, player: &str) -> Result<i32, String> {
        if let Some(at) = self.misty.iter().position(|p| p == player) {
            self.misty.remove(at);
            game::set_fog(player, None)?;
            return Ok(0);
        }
        let mist = game::Fog {
            color: Some(0x00D8_E4E0),
            start: -4.0,
            end: 24.0,
            hides_sky: false,
            ticks: 60,
        };
        game::set_fog(player, Some(mist))?;
        self.misty.push(player.to_owned());
        Ok(1)
    }
}

impl Notes for Garden {
    fn notes_played(&mut self, notes: Vec<PlayedNote>) {
        self.heard += notes.len() as u64;
    }
}

impl Touches for Garden {
    /// Comes when somebody walks in and every half second while they stay.
    fn blocks_touched(&mut self, touches: Vec<Touch>) {
        for touch in touches.iter().filter(|touch| !touch.standing) {
            let careful = touch.entity.player.as_ref().is_some_and(|p| p.sneaking);
            let sting = || entities::damage(&touch.entity.uuid, 1.0, "minecraft:generic", None);
            if !careful && sting().is_ok() {
                self.stings += 1;
            }
        }
    }
}

impl Trees for Garden {
    /// The tree comes only where air, leaves and what gives way are in its place.
    fn grow_tree(&mut self, growth: TreeGrowth) -> Option<Vec<world::BlockChange>> {
        let tree = topiary(&growth);
        let gives_way = |change: &world::BlockChange| {
            if change.pos.y == growth.pos.y {
                // The saplings: the trunk stands in their places.
                return true;
            }
            let there = world::get_block(&growth.dimension, change.pos);
            there.is_some_and(|state| {
                let facts = world::block_info(&state);
                state.contains("_leaves") || facts.is_some_and(|facts| facts.replaceable)
            })
        };
        tree.iter().all(gives_way).then_some(tree)
    }
}

/// A ball of leaves on a trunk, as gardeners cut box: a thin one, or a thick one of four saplings.
fn topiary(growth: &TreeGrowth) -> Vec<world::BlockChange> {
    let thick = i32::from(growth.big);
    let radius = 2 + 6 * thick;
    // The least of the ball stands 2 to 4 blocks above the ground.
    let middle = radius + 2 + (growth.seed & 0xFF) as i32 % 3;
    let mut tree = Vec::new();
    let reach = -radius..=radius + thick;
    for y in 0..=middle + radius {
        for z in reach.clone() {
            for x in reach.clone() {
                // Twice the way from the middle, which is between the logs of a thick trunk.
                let away = [2 * x - thick, 2 * (y - middle), 2 * z - thick];
                let round: i32 = away.iter().map(|v| v * v).sum();
                let trunk = (0..=thick).contains(&x) && (0..=thick).contains(&z) && y <= middle;
                let block = match (trunk, round <= (2 * radius + 1).pow(2)) {
                    (true, _) => "minecraft:oak_log",
                    (false, true) => "garden:box_leaves",
                    (false, false) => continue,
                };
                let pos = BlockPos {
                    x: growth.pos.x + x,
                    y: growth.pos.y + y,
                    z: growth.pos.z + z,
                };
                tree.push(world::BlockChange {
                    pos,
                    block: block.to_owned(),
                });
            }
        }
    }
    tree
}

impl Blocks for Garden {
    fn random_ticks(&mut self, ticks: Vec<RandomTick>) {
        for tick in ticks {
            let above = BlockPos {
                y: tick.pos.y + 1,
                ..tick.pos
            };
            if world::random_tick(&tick.dimension, above) {
                self.given += 1;
            }
        }
    }
}

tachyon_sdk::run!(Garden, blocks, notes, touches, trees);
