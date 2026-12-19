//! Gems: a ruby and a ruby block declared in `mod.toml` (no code needed for that), plus code
//! that uses them:
//!
//! - `/gems` gives a ruby and a ruby block and sets a ruby block two blocks south of the
//!   player; it needs the `gems.give` permission (everyone by default).
//! - Breaking a ruby block tells the player; placing a plain red concrete block turns it into
//!   red wool (`replace-block`).
//! - `/rb` is a short name for `/gems` (`replace-command`).
//! - Every 1200 ticks (`scheduler.repeat`) the mod sends itself a message (`mods.send`) and
//!   logs it, which shows how mods talk to each other.

wit_bindgen::generate!({
    path: "../../wit",
    world: "game-mod",
});

use exports::tachyon::api::handler::Guest;
use tachyon::api::commands::{CommandNode, CommandSpec, Invocation, register, reply};
use tachyon::api::events::{Event, EventKind, Outcome, subscribe};
use tachyon::api::game::{give_item, send_message};
use tachyon::api::log::{Level, write};
use tachyon::api::types::{BlockPos, ConfigEntry, ItemStack, Text};
use tachyon::api::{mods, permissions, scheduler, world};

fn one(item: &str) -> ItemStack {
    ItemStack {
        item: item.into(),
        count: 1,
        components: String::new(),
    }
}

struct Gems;

impl Guest for Gems {
    fn init(_config: Vec<ConfigEntry>) -> Result<(), String> {
        permissions::declare("give", 0)?;
        register(&CommandSpec {
            nodes: vec![CommandNode {
                parent: None,
                name: "gems".into(),
                argument: None,
                executes: true,
                permission: 0,
                suggestions: Vec::new(),
            }],
            description: "Gives rubies and sets a ruby block".into(),
        })?;
        subscribe(&[
            EventKind::BlockBreak,
            EventKind::BlockPlace,
            EventKind::PlayerCommand,
        ]);
        scheduler::repeat(1200, "shine");
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        match event {
            Event::BlockBreak(e) if e.block == "gems:ruby_block" => {
                let text = "§cA ruby block broke; it drops itself.";
                send_message(&e.player.uuid, &Text::Plain(text.into()));
                Outcome::Pass
            }
            Event::BlockPlace(e) if e.block == "minecraft:red_concrete" => {
                Outcome::ReplaceBlock("minecraft:red_wool".into())
            }
            Event::PlayerCommand(e) if e.command == "rb" => Outcome::ReplaceCommand("gems".into()),
            Event::Scheduled(tag) if tag == "shine" => {
                mods::send("gems", "shine", b"sparkle");
                Outcome::Pass
            }
            Event::ModMessage(m) => {
                let text = String::from_utf8_lossy(&m.payload);
                write(
                    Level::Info,
                    &format!("{} says {}: {text}", m.sender, m.kind),
                );
                Outcome::Pass
            }
            _ => Outcome::Pass,
        }
    }

    fn command(invocation: Invocation) -> Result<i32, String> {
        let Some(player) = invocation.player else {
            return Err("only players get gems".into());
        };
        if !permissions::check(&player.uuid, "give") {
            return Err("you may not take gems".into());
        }
        give_item(&player.uuid, &one("gems:ruby"))?;
        give_item(&player.uuid, &one("gems:ruby_block"))?;
        let at = BlockPos {
            x: player.position.x.floor() as i32,
            y: player.position.y.floor() as i32,
            z: player.position.z.floor() as i32 + 2,
        };
        world::set_block(&player.dimension, at, "gems:ruby_block")?;
        reply(&Text::Plain(format!(
            "A ruby block at {} {} {}",
            at.x, at.y, at.z
        )));
        Ok(1)
    }
}

export!(Gems);
