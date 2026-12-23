//! Skylands: a dimension, a portal and a fluid of the mod's own (API 0.4.19). All three are in
//! mod.toml and data/ and need no code. The code adds `/anchor`: it keeps the chunk you stand in
//! loaded and ticking with nobody near, so a farm on an island goes on while you are away.
//!
//! It also builds the shrines that float over cherry groves (API 0.4.67):
//! `data/skylands/worldgen/structure/shrine.json` is of `"type": "tachyon:code"`, so the generator
//! places its box and the server asks [`Structures::build`] for its blocks, chunk by chunk.
//!
//! The dimension `skylands:terraces` is made by the code itself (API 0.4.69): its generator in
//! `data/skylands/dimension/terraces.json` is of `"type": "tachyon:code"`, and the server asks
//! [`Generators::fill`] for the blocks of every chunk. Its biomes come from the code too (API
//! 0.4.70): the biome source `skylands:heights` asks [`Biomes::biomes`], and the carvers of those
//! biomes cut caves into the terraces (`"carvers": true`). Go there with
//! `/execute in skylands:terraces run tp @s ~ 120 ~`.
//!
//! The high terraces are a biome of the mod's own, `skylands:hollows`, and the carver
//! `skylands:galleries` it lists is of code (API 0.4.74): the server asks [`Carvers::carve`] which
//! blocks of a chunk its starts around cut, and straight galleries run through the stone there.
//! Its file lists the blocks it may cut (`replaceable`, API 0.4.99): stone, so dirt and ores stay.
//!
//! The same biome has arches of stone over its terraces, a feature of code (API 0.4.193):
//! `data/skylands/worldgen/feature/arch.json` is of `"type": "tachyon:code"`, its `placed_feature` says
//! where it is tried, and the server asks [`Features::place`] for its blocks. The code looks at the land
//! around, up to 16 blocks away, so an arch may stand in two chunks. Try `/place feature skylands:arch`.
//!
//! The gas `skylands:aether` thins out: its random ticks come to [`Blocks::random_ticks`] (API 0.4.193).
//!
//! Barrels of supplies stand in the terraces, one in every sixteenth chunk in the order people first came to
//! them. No generator can know that order, so the code puts them when it hears that chunks come in
//! ([`Chunks::chunks_loaded`], API 0.4.232), before anybody sees the chunk. `/anchor awake` says how many chunks of
//! the terraces are in the world.

use std::collections::HashSet;

use tachyon_sdk::prelude::*;

/// Chunks one call of `/anchor list` names.
const LISTED: usize = 16;

/// The dimension the code makes.
const TERRACES: &str = "skylands:terraces";

/// The key in `storage`: how many chunks of the terraces people found.
const FOUND: &str = "found";

/// The first of so many new chunks gets supplies.
const SUPPLIES: u32 = 16;

struct Skylands {
    /// The chunks of the terraces that are in the world.
    awake: HashSet<(i32, i32)>,
}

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
        .then(literal("awake").permission(2).runs())
        .register()?;
        Ok(Self {
            awake: HashSet::new(),
        })
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let dimension = call.dimension.as_str();
        let part = |name: &str| call.path.iter().any(|node| node == name);
        if part("awake") {
            let awake = self.awake.len();
            reply(&format!("{awake} chunks of the terraces are in the world").into());
            return Ok(awake as i32);
        }
        let held = world::forced_chunks(dimension);
        if part("list") {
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

/// The height of the grass of the terraces at a column: waves from 49 to 95, cut into steps of
/// `step`. The seed moves the waves, so that worlds differ.
fn terrace_top(seed: i64, step: f64, x: i32, z: i32, min_y: i32) -> i32 {
    let wx = f64::from(x) + (seed & 0xffff) as f64;
    let wz = f64::from(z) + ((seed >> 16) & 0xffff) as f64;
    let wave = (wx / 37.0).sin() + (wz / 29.0).cos() + ((wx + wz) / 53.0).sin() / 2.0;
    let top = ((72.0 + wave * 9.0) / step).floor() * step;
    (top as i32).max(min_y + 5)
}

impl Generators for Skylands {
    /// Grassy terraces `step` blocks high over stone, with lakes up to `lakes`. Only from the
    /// request: every thread that makes the world has an instance of its own. The dimension's
    /// `sea_level` is 0, so that the caves the carvers cut stay dry.
    fn fill(request: ChunkRequest) -> Vec<Vec<u32>> {
        if request.generator != "skylands:terraces" {
            return Vec::new();
        }
        let step = number(&request.settings, "step").unwrap_or(4.0).max(1.0);
        let sea = number(&request.settings, "lakes").unwrap_or(62.0) as i32;
        let mut columns = Vec::with_capacity(256);
        for z in 0..16 {
            for x in 0..16 {
                let (wx, wz) = (request.chunk_x * 16 + x, request.chunk_z * 16 + z);
                let top = terrace_top(request.seed, step, wx, wz, request.min_y);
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

impl Biomes for Skylands {
    /// The biomes of the terraces by their height, the same at every y of a column: the first of
    /// `"biomes"` under the lakes, the third on the high terraces from `high` up, the second
    /// between.
    fn biomes(request: BiomeRequest) -> Vec<u32> {
        if request.generator != "skylands:heights" {
            return Vec::new();
        }
        let step = number(&request.settings, "step").unwrap_or(4.0).max(1.0);
        let sea = number(&request.settings, "lakes").unwrap_or(62.0) as i32;
        let high = number(&request.settings, "high").unwrap_or(80.0) as i32;
        let mut layer = Vec::with_capacity(16);
        for z in 0..4 {
            for x in 0..4 {
                // The middle of the cell's column.
                let wx = request.chunk_x * 16 + x * 4 + 2;
                let wz = request.chunk_z * 16 + z * 4 + 2;
                let top = terrace_top(request.seed, step, wx, wz, request.min_y);
                layer.push(match top {
                    top if top < sea => 0,
                    top if top >= high => 2,
                    _ => 1,
                });
            }
        }
        let layers = (request.height / 4) as usize;
        layer.repeat(layers)
    }
}

impl Carvers for Skylands {
    /// Two straight galleries through the middle of every chunk the carver starts in, one along
    /// x and one along z, `reach` blocks each way and `radius` round, at `level` give or take
    /// `spread` by the start's seed.
    fn carve(request: CarveRequest) -> Vec<Vec<u32>> {
        if request.carver != "skylands:galleries" {
            return Vec::new();
        }
        let level = number(&request.settings, "level").unwrap_or(30.0);
        let spread = number(&request.settings, "spread").unwrap_or(0.0).max(0.0) as i64;
        let radius = number(&request.settings, "radius")
            .unwrap_or(2.5)
            .clamp(1.0, 8.0);
        let reach = number(&request.settings, "reach")
            .unwrap_or(96.0)
            .clamp(0.0, 120.0) as i32;
        let mut cuts = Cuts::new(&request);
        let (x0, z0) = (request.chunk_x * 16, request.chunk_z * 16);
        for start in &request.starts {
            let y = level + ((start.seed >> 16).rem_euclid(2 * spread + 1) - spread) as f64;
            let (cx, cz) = (start.chunk_x * 16 + 8, start.chunk_z * 16 + 8);
            for x in 0..16 {
                for z in 0..16 {
                    let (dx, dz) = (x0 + x - cx, z0 + z - cz);
                    // Across the gallery along x, then across the one along z.
                    for (across, along) in [(dz, dx), (dx, dz)] {
                        let across = f64::from(across);
                        if along.abs() > reach || across.abs() > radius {
                            continue;
                        }
                        let half = (radius * radius - across * across).sqrt();
                        for y in (y - half).ceil() as i32..=(y + half).floor() as i32 {
                            cuts.cut(x, y, z);
                        }
                    }
                }
            }
        }
        cuts.runs()
    }
}

/// The four ways along the ground.
const WAYS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Whether an arch may go through a block: air, and what gives way or is leaves.
fn gives_way(dimension: &str, pos: BlockPos) -> bool {
    let Some(state) = world::get_block(dimension, pos) else {
        return false;
    };
    let id = state.split('[').next().unwrap_or_default();
    registries::in_tag("minecraft:block", "minecraft:leaves", id)
        || world::block_info(&state).is_some_and(|facts| facts.replaceable)
}

impl Features for Skylands {
    /// An arch from the place to another foot `least` to `most` blocks away, of `block`, where both
    /// stand on grass and nothing is in its way. `at.random` chooses the way and how far: there is no
    /// other chance, for the same place may be asked for again and must get the same arch. No arch is
    /// begun where a structure starts, and with a `biome` in the file the land under it becomes that
    /// biome (API 0.4.232).
    fn place(at: FeaturePlace) -> Option<Vec<world::BlockChange>> {
        if at.feature != "skylands:arch" {
            return None;
        }
        let (chunk_x, chunk_z) = (at.pos.x >> 4, at.pos.z >> 4);
        if !world::structure_starts(&at.dimension, chunk_x, chunk_z).is_empty() {
            return None;
        }
        let block = setting(&at.settings, "block").unwrap_or("minecraft:mossy_cobblestone");
        // The land the code sees ends 16 blocks from the place.
        let length = |name, or| number(&at.settings, name).unwrap_or(or).clamp(4.0, 16.0) as i32;
        let (least, most) = (length("least", 8.0), length("most", 16.0));
        let (dx, dz) = WAYS[at.random.rem_euclid(4) as usize];
        let longer = i64::from((most - least).max(0)) + 1;
        let span = least + (at.random >> 8).rem_euclid(longer) as i32;
        let column = |along: i32| (at.pos.x + dx * along, at.pos.z + dz * along);

        let foot = |along: i32| {
            let (x, z) = column(along);
            let surface = world::Heightmap::MotionBlockingNoLeaves;
            let y = world::height(&at.dimension, x, z, surface)?;
            let ground = world::get_block(&at.dimension, BlockPos { x, y: y - 1, z })?;
            ground.starts_with("minecraft:grass_block").then_some(y)
        };
        let (from, to) = (foot(0)?, foot(span)?);
        if from.abs_diff(to) > 4 {
            return None;
        }
        // Half a circle over the line between the feet.
        let half = f64::from(span) / 2.0;
        let crown = |along: i32| {
            let line = f64::from(from) + f64::from((to - from) * along) / f64::from(span);
            let side = (f64::from(along) - half) / half;
            (line + half * (1.0 - side * side).max(0.0).sqrt()).round() as i32
        };
        let mut arch = Vec::new();
        for along in 0..=span {
            // Down to the lower of those beside it, so that the blocks hang together.
            let beside = [along - 1, along + 1];
            let beside = beside.into_iter().filter(|a| (0..=span).contains(a));
            let top = crown(along);
            let low = beside.map(crown).min().unwrap_or(top).min(top);
            let (x, z) = column(along);
            for y in low..=top {
                let pos = BlockPos { x, y, z };
                if !gives_way(&at.dimension, pos) {
                    return None;
                }
                arch.push(world::BlockChange {
                    pos,
                    block: block.to_owned(),
                });
            }
        }
        if let Some(biome) = setting(&at.settings, "biome") {
            // Noted now, the cells change with the blocks.
            let (x, z) = column(span);
            let end = BlockPos { x, y: to, z };
            if let Err(why) = world::set_biome(&at.dimension, at.pos, end, biome, &[]) {
                warn!("the land under an arch stays: {why}");
            }
        }
        Some(arch)
    }
}

impl Chunks for Skylands {
    /// Supplies for those who go where nobody has been: a barrel in the middle of the first new chunk of
    /// the terraces and of every sixteenth after it, on the ground or on a lake.
    fn chunks_loaded(&mut self, dimension: String, chunks: Vec<ChunkArrival>) {
        if dimension != TERRACES {
            return;
        }
        self.awake.extend(chunks.iter().map(|c| (c.x, c.z)));
        let before = storage::get(FOUND).and_then(|v| v.try_into().ok());
        let before = before.map_or(0, u32::from_le_bytes);
        let mut found = before;
        for chunk in chunks.iter().filter(|c| c.made) {
            found += 1;
            if found % SUPPLIES != 1 {
                continue;
            }
            let (x, z) = (chunk.x * 16 + 8, chunk.z * 16 + 8);
            let Some(y) = world::height(&dimension, x, z, world::Heightmap::WorldSurface) else {
                continue;
            };
            let barrel = format!("minecraft:barrel[facing=up]{{LootTable:\"{}\"}}", LOOT[0]);
            if let Err(why) = world::set_block(&dimension, BlockPos { x, y, z }, &barrel) {
                warn!("no supplies in chunk {} {}: {why}", chunk.x, chunk.z);
            }
        }
        if found != before {
            storage::set(FOUND, &found.to_le_bytes());
        }
    }

    fn chunks_unloaded(&mut self, dimension: String, chunks: Vec<(i32, i32)>) {
        if dimension == TERRACES {
            self.awake.retain(|chunk| !chunks.contains(chunk));
        }
    }
}

impl Blocks for Skylands {
    /// Aether thins out: each random tick takes one of its eight parts away, until none is left.
    fn random_ticks(&mut self, ticks: Vec<RandomTick>) {
        for tick in ticks {
            let level = tick.state.split("level=").nth(1);
            let level = level.and_then(|l| l.trim_end_matches(']').parse::<u8>().ok());
            // A full block has level 0, the last part is level 7.
            let thinner = match level {
                Some(level @ 0..7) => format!("skylands:aether[level={}]", level + 1),
                Some(_) => "minecraft:air".to_owned(),
                None => continue,
            };
            if let Err(why) = world::set_block(&tick.dimension, tick.pos, &thinner) {
                warn!("aether: {why}");
            }
        }
    }
}

tachyon_sdk::run!(
    Skylands, structures, generators, biomes, carvers, features, chunks, blocks
);
