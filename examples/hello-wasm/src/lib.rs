//! An example mod: registers a block and a command, counts greetings in engine-side storage and
//! protects diamond ore from being broken.
//!
//! Build: `cargo build --release --target wasm32-wasip2`, then put
//! `target/wasm32-wasip2/release/hello_wasm.wasm` next to `mod.toml`.

wit_bindgen::generate!({
    path: "../../wit/v0.1",
    world: "game-mod",
});

use exports::mcr::api::handler::Guest;
use mcr::api::events::{Event, Outcome};
use mcr::api::log::{Level, write};
use mcr::api::registry::{BlockSettings, register_block, register_command};
use mcr::api::storage::{world_get, world_set};
use mcr::api::types::Identifier;

struct Hello;

impl Guest for Hello {
    fn init() -> Result<(), String> {
        write(Level::Info, "hello from a WebAssembly mod");
        register_command("hello", "Greets the player")?;
        register_block(&BlockSettings {
            id: Identifier {
                namespace: "hello".into(),
                path: "glow_stone".into(),
            },
            hardness: 1.5,
            blast_resistance: 6.0,
            light_emission: 15,
        })?;
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        match event {
            Event::Command(command) if command.name == "hello" => {
                let previous = world_get("greetings")
                    .and_then(|bytes| <[u8; 4]>::try_from(bytes.as_slice()).ok())
                    .map_or(0, u32::from_le_bytes);
                let count = previous + 1;
                world_set("greetings", &count.to_le_bytes());
                write(
                    Level::Info,
                    &format!("hello, {} (greeting #{count})", command.player),
                );
                Outcome::Pass
            }
            Event::BlockBroken(broken) if broken.block.path == "diamond_ore" => Outcome::Cancel,
            // A deliberately runaway handler, used by the engine's tests to check the fuel limit.
            Event::ServerTick(666) => loop {
                std::hint::black_box(());
            },
            _ => Outcome::Pass,
        }
    }
}

export!(Hello);
