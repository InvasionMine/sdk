//! Skylands: a dimension, a portal and a fluid of the mod's own (API 0.4.19). All three are in
//! mod.toml and data/ and need no code. The code adds `/anchor`: it keeps the chunk you stand in
//! loaded and ticking with nobody near, so a farm on an island goes on while you are away.
//!
//! It also builds the shrines that float over cherry groves (API 0.4.67):
//! `data/skylands/worldgen/structure/shrine.json` is of `"type": "mcr:code"`, so the generator
//! places its box and the server asks [`Structures::build`] for its blocks, chunk by chunk.
//!
//! The dimension `skylands:terraces` is made by the code itself (API 0.4.69): its generator in
//! `data/skylands/dimension/terraces.json` is of `"type": "mcr:code"`, and the server asks
//! [`Generators::fill`] for the blocks of every chunk. Go there with
//! `/execute in skylands:terraces run tp @s ~ 120 ~`.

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

/// A number field of the generator's JSON, as `"name":4` stands in it.
fn number(settings: &str, name: &str) -> Option<f64> {
    let from = settings.find(&format!("\"{name}\":"))? + name.len() + 3;
    let rest = &settings[from..];
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

/// Places in the generator's `"blocks"`.
const BEDROCK: u16 = 0;
const STONE: u16 = 1;
const DIRT: u16 = 2;
const GRASS: u16 = 3;
const WATER: u16 = 4;

impl Generators for Skylands {
    /// Grassy terraces `step` blocks high over stone, with lakes up to `sea_level`. Only from
    /// the request: every thread that makes the world has an instance of its own.
    fn fill(request: ChunkRequest) -> Vec<Vec<u32>> {
        if request.generator != "skylands:terraces" {
            return Vec::new();
        }
        let step = number(&request.settings, "step").unwrap_or(4.0).max(1.0);
        let sea = number(&request.settings, "sea_level").unwrap_or(62.0) as i32;
        // The seed moves the waves, so that worlds differ.
        let shift_x = (request.seed & 0xffff) as f64;
        let shift_z = ((request.seed >> 16) & 0xffff) as f64;
        let mut columns = Vec::with_capacity(256);
        for z in 0..16 {
            for x in 0..16 {
                let wx = f64::from(request.chunk_x * 16 + x) + shift_x;
                let wz = f64::from(request.chunk_z * 16 + z) + shift_z;
                let wave = (wx / 37.0).sin() + (wz / 29.0).cos() + ((wx + wz) / 53.0).sin() / 2.0;
                // From 49 to 95, cut into steps.
                let top = ((72.0 + wave * 9.0) / step).floor() * step;
                let top = (top as i32).max(request.min_y + 5);
                let mut column = Column::new();
                column
                    .put(BEDROCK, 1)
                    .put(STONE, (top - 4 - request.min_y) as u32)
                    .put(DIRT, 3)
                    .put(GRASS, 1);
                if top < sea {
                    column.put(WATER, (sea - top) as u32);
                }
                columns.push(column.runs());
            }
        }
        columns
    }
}

mcr_mod::run!(Skylands, structures, generators);
