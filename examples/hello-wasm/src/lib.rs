//! An example mod without the SDK: one command that counts greetings in the engine's storage,
//! and diamond ore nobody can break. Blocks and items of a mod need no code: they are data in
//! `mod.toml` (see the `gems` example).
//!
//! Build: `cargo build --release --target wasm32-wasip2`, then put
//! `target/wasm32-wasip2/release/hello_wasm.wasm` next to `mod.toml`.

wit_bindgen::generate!({
    path: "../../wit",
    world: "game-mod",
});

use exports::tachyon::api::handler::Guest;
use tachyon::api::commands::{CommandNode, CommandSpec, Invocation, register};
use tachyon::api::events::{Event, EventKind, Outcome, subscribe};
use tachyon::api::log::{Level, write};
use tachyon::api::storage;
use tachyon::api::types::ConfigEntry;

/// The block without its properties.
fn id(block: &str) -> &str {
    block.split('[').next().unwrap_or(block)
}

struct Hello;

impl Guest for Hello {
    fn init(_config: Vec<ConfigEntry>) -> Result<(), String> {
        write(Level::Info, "hello from a WebAssembly mod");
        register(&CommandSpec {
            nodes: vec![CommandNode {
                parent: None,
                name: "hello".into(),
                argument: None,
                executes: true,
                permission: 0,
                suggestions: Vec::new(),
            }],
            description: "Greets the player".into(),
        })?;
        subscribe(&[EventKind::BlockBreak, EventKind::Tick]);
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        match event {
            Event::BlockBreak(broken) if id(&broken.block) == "minecraft:diamond_ore" => {
                Outcome::Cancel
            }
            // A deliberately runaway handler, used by the engine's tests to check the fuel limit.
            Event::Tick(666) => loop {
                std::hint::black_box(());
            },
            // And one for the limit of memory.
            Event::Tick(667) => {
                drop(std::hint::black_box(vec![1_u8; 100 << 20]));
                Outcome::Pass
            }
            _ => Outcome::Pass,
        }
    }

    fn command(invocation: Invocation) -> Result<i32, String> {
        let previous = storage::get("greetings")
            .and_then(|bytes| <[u8; 4]>::try_from(bytes.as_slice()).ok())
            .map_or(0, u32::from_le_bytes);
        let count = previous + 1;
        storage::set("greetings", &count.to_le_bytes());
        let who = invocation
            .player
            .map_or_else(|| "the console".to_owned(), |p| p.name);
        write(Level::Info, &format!("hello, {who} (greeting #{count})"));
        Ok(1)
    }
}

export!(Hello);
