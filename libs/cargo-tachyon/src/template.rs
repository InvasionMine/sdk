//! A new mod: a manifest with the schema editors check it by, and a commented starting point for its side.

use std::path::{Path, PathBuf};

use crate::pack::{ID_RULE, valid_id};

const MANIFEST: &str = r#"#:schema https://gitlab.com/invasion-mc/sdk/-/raw/master/sdk/mod.schema.json

[mod]
id = "{id}"
name = "{id}"
version = "0.1.0"
api = "^0.4"
environment = "{side}"
entry = "{id}.wasm"
description = ""
authors = []
"#;

const CARGO: &str = r#"[package]
name = "{id}"
version = "0.1.0"
edition = "2024"
publish = false

[lib]
crate-type = ["cdylib"]

[dependencies]
tachyon-sdk = "0.4"

# For speed: opt-level "s" makes mods 3-10 % slower for 2-9 % less size.
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
# The names of functions stay: a crash in a player's log says where it was.
strip = "debuginfo"

# A workspace of its own, so the mod builds anywhere.
[workspace]
"#;

const CONFIG: &str = r#"[build]
target = "wasm32-wasip2"

# The game runs the SIMD instructions of WebAssembly; the compiler puts them into loops over arrays by itself.
[target.wasm32-wasip2]
rustflags = ["-C", "target-feature=+simd128"]
"#;

const SOURCE: &str = r#"//! The mod `{id}`. `cargo tachyon build` makes dist/{id}-0.1.0.tachyonmod of it, which goes into the game's
//! `mods/`. What there is to use: https://docs.rs/tachyon-sdk, https://gitlab.com/invasion-mc/sdk.

use tachyon_sdk::prelude::*;

struct MyMod {
    greeting: String,
}

impl Mod for MyMod {
    /// Once at the start with `config/{id}.toml`: register commands and keys, subscribe.
    fn start(config: Config) -> Result<Self, String> {
{start}        Ok(Self {
            greeting: config.text("greeting", "Hello from a mod!"),
        })
    }

    /// Events the mod subscribed to, and its keys, screens, tasks and messages.
    fn event(&mut self, event: Event) -> Outcome {
        match event {
{arms}            _ => {}
        }
        Outcome::Pass
    }
{command}}

tachyon_sdk::run!(MyMod);
"#;

const SERVER_START: &str = r#"        if current_side() == Side::Server {
            subscribe(&[EventKind::PlayerJoin]);
            Command::new("hello", "Says hello").runs().register()?;
        }
"#;
const SERVER_ARM: &str = r#"            Event::PlayerJoin(player) => {
                game::send_message(&player.uuid, &self.greeting.as_str().into());
            }
"#;
const SERVER_COMMAND: &str = r#"
    /// Commands the mod registered.
    fn command(&mut self, _call: Invocation) -> Result<i32, String> {
        reply(&Styled::new(&self.greeting).color("gold").into());
        Ok(1)
    }
"#;
const CLIENT_START: &str = r#"        if current_side() == Side::Client {
            keys::register("hello", "key.keyboard.h", "Say hello")?;
        }
"#;
const CLIENT_ARM: &str = r#"            Event::KeyPressed(key) if key == "hello" => hud::set_text(&self.greeting),
"#;

/// The files of a new mod. `side`: `client`, `server` or `both`.
pub fn files(id: &str, side: &str) -> Vec<(&'static str, String)> {
    let on = |of: &str, text: &'static str| match side == "both" || side == of {
        true => text,
        false => "",
    };
    let start = [on("server", SERVER_START), on("client", CLIENT_START)].concat();
    let arms = [on("server", SERVER_ARM), on("client", CLIENT_ARM)].concat();
    let source = SOURCE
        .replace("{start}", &start)
        .replace("{arms}", &arms)
        .replace("{command}", on("server", SERVER_COMMAND));
    let named = |text: &str| text.replace("{id}", id).replace("{side}", side);
    vec![
        ("mod.toml", named(MANIFEST)),
        ("Cargo.toml", named(CARGO)),
        (".cargo/config.toml", CONFIG.to_owned()),
        (".gitignore", "/target\n/dist\n*.wasm\n".to_owned()),
        ("src/lib.rs", named(&source)),
    ]
}

/// Writes a new mod into `parent/<id>`, which must not be there yet.
pub fn create(parent: &Path, id: &str, side: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err(format!("`{id}` is not a mod id: {ID_RULE}"));
    }
    let root = parent.join(id);
    if root.exists() {
        return Err(format!("{} already exists", root.display()));
    }
    for (name, text) in files(id, side) {
        let path = root.join(name);
        let failed = |e| format!("{}: {e}", path.display());
        std::fs::create_dir_all(path.parent().unwrap_or(&root)).map_err(failed)?;
        std::fs::write(&path, text).map_err(failed)?;
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_mod_has_the_code_of_its_side() {
        let source = |side| files("lamps", side).pop().unwrap().1;
        let (server, client, both) = (source("server"), source("client"), source("both"));
        assert!(server.contains("PlayerJoin") && !server.contains("KeyPressed"));
        assert!(client.contains("KeyPressed") && !client.contains("PlayerJoin"));
        assert!(both.contains("PlayerJoin") && both.contains("KeyPressed"));
        for (name, text) in files("lamps", "both") {
            for left in ["{id}", "{side}", "{start}", "{arms}", "{command}"] {
                assert!(!text.contains(left), "{left} is left in {name}");
            }
            if name.ends_with(".toml") {
                assert!(text.parse::<toml::Table>().is_ok(), "{name}");
            }
        }
    }
}
