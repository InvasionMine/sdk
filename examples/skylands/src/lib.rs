//! Skylands: a dimension, a portal and a fluid of the mod's own (API 0.4.19). All three are in
//! mod.toml and data/ and need no code. The code adds `/anchor`: it keeps the chunk you stand in
//! loaded and ticking with nobody near, so a farm on an island goes on while you are away.
//!
//! It also builds the shrines that float over cherry groves (API 0.4.67):
//! `data/skylands/worldgen/structure/shrine.json` is of `"type": "mcr:code"`, so the generator
//! places its box and the server asks [`Structures::build`] for its blocks, chunk by chunk.

use mcr_mod::prelude::*;

/// Chunks one call of `/anchor list` names.
const LISTED: usize = 16;

struct Skylands;

/// The chunk a position is in.
fn chunk_of(at: &Vec3) -> (i32, i32) {
    ((at.x.floor() as i32) >> 4, (at.z.floor() as i32) >> 4)
}

impl Mod for Skylands {
    fn start(_: Config) -> Result<Self, String> {
        Command::new(
            "anchor",
            "Keeps the chunk you stand in loaded, or lets it go",
        )
        .permission(2)
        .runs()
        .then(literal("list").permission(2).runs())
        .register()?;
        Ok(Self)
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let dimension = call.dimension.as_str();
        let held = world::forced_chunks(dimension);
        if call.path.iter().any(|node| node == "list") {
            let names: Vec<String> = held
                .iter()
                .take(LISTED)
                .map(|(x, z)| format!("{x} {z}"))
                .collect();
            let text = if names.is_empty() {
                "No chunks are anchored here".to_owned()
            } else {
                format!("Anchored chunks: {}", names.join(", "))
            };
            reply(&text.into());
            return Ok(held.len() as i32);
        }
        let (x, z) = chunk_of(&call.position);
        let keep = !held.contains(&(x, z));
        world::force_chunk(dimension, x, z, keep)?;
        let text = if keep {
            format!("Chunk {x} {z} stays loaded")
        } else {
            format!("Chunk {x} {z} is let go")
        };
        reply(&text.into());
        Ok(1)
    }
}

/// A field of the structure's file, as `"name":"value"` stands in its JSON.
fn setting<'s>(settings: &'s str, name: &str) -> Option<&'s str> {
    let from = settings.find(&format!("\"{name}\":\""))? + name.len() + 4;
    let rest = &settings[from..];
    Some(&rest[..rest.find('"')?])
}

/// The loot of a shrine's chest, by the shrine's own number.
const LOOT: [&str; 2] = [
    "minecraft:chests/simple_dungeon",
    "minecraft:chests/abandoned_mineshaft",
];

impl Structures for Skylands {
    /// A floor, four pillars, a roof and a chest in the middle, of the blocks the structure's
    /// file names (`floor`, `pillars`, `roof`). The engine turns the shrine and leaves out what
    /// is beyond the chunk being built.
    fn build(&mut self, build: StructureBuild) -> Vec<StructureBlock> {
        if build.builder != "skylands:shrine" {
            return Vec::new();
        }
        let block = |name, or| setting(&build.settings, name).unwrap_or(or).to_owned();
        let floor = block("floor", "minecraft:smooth_quartz");
        let pillars = block("pillars", "minecraft:glowstone");
        let roof = block("roof", "minecraft:cherry_slab[type=bottom]");
        let (w, h, d) = (build.size.x, build.size.y, build.size.z);
        let mut blocks = Vec::new();
        let mut put = |x, y, z, block: String| {
            blocks.push(StructureBlock {
                pos: BlockPos { x, y, z },
                block,
            });
        };
        for x in 0..w {
            for z in 0..d {
                put(x, 0, z, floor.clone());
                put(x, h - 1, z, roof.clone());
            }
        }
        for (x, z) in [(0, 0), (w - 1, 0), (0, d - 1), (w - 1, d - 1)] {
            for y in 1..h - 1 {
                put(x, y, z, pillars.clone());
            }
        }
        // Every chunk of one shrine gets the same seed, so its chest is the same wherever it is
        // asked for.
        let table = LOOT[build.seed.rem_euclid(LOOT.len() as i64) as usize];
        let chest = format!("minecraft:chest[facing=south]{{LootTable:\"{table}\"}}");
        put(w / 2, 1, d / 2, chest);
        blocks
    }
}

mcr_mod::run!(Skylands, structures);
