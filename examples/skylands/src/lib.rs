//! Skylands: a dimension, a portal and a fluid of the mod's own (API 0.4.19). All three are in
//! mod.toml and data/ and need no code. The code adds `/anchor`: it keeps the chunk you stand in
//! loaded and ticking with nobody near, so a farm on an island goes on while you are away.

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
        Command::new("anchor", "Keeps the chunk you stand in loaded, or lets it go")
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

mcr_mod::run!(Skylands);
