//! Protects a box of blocks: players below a permission level can neither break nor place
//! blocks inside it. The box comes from `config/protect.toml`:
//!
//! ```toml
//! min = [-16, -64, -16]
//! max = [16, 320, 16]
//! message = "This area is protected"
//! bypass_permission = 2
//! ```
//!
//! `/protect` (permission level 2) tells where the box is.

wit_bindgen::generate!({
    path: "../../wit",
    world: "game-mod",
});

use std::sync::OnceLock;

use exports::tachyon::api::handler::Guest;
use tachyon::api::commands::{CommandNode, CommandSpec, Invocation, register, reply};
use tachyon::api::events::{Event, EventKind, Outcome, subscribe};
use tachyon::api::game::send_action_bar;
use tachyon::api::log::{Level, write};
use tachyon::api::types::{BlockPos, ConfigEntry, ConfigValue, Player, Text};

struct Region {
    min: [i32; 3],
    max: [i32; 3],
    message: String,
    bypass: u8,
}

impl Region {
    fn contains(&self, pos: &BlockPos) -> bool {
        let p = [pos.x, pos.y, pos.z];
        (0..3).all(|i| self.min[i] <= p[i] && p[i] <= self.max[i])
    }
}

static REGION: OnceLock<Option<Region>> = OnceLock::new();

fn integer(config: &[ConfigEntry], key: &str) -> Option<i64> {
    config
        .iter()
        .find(|e| e.key == key)
        .and_then(|e| match e.value {
            ConfigValue::Integer(n) => Some(n),
            _ => None,
        })
}

fn corner(config: &[ConfigEntry], name: &str) -> Option<[i32; 3]> {
    let mut out = [0; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = i32::try_from(integer(config, &format!("{name}.{i}"))?).ok()?;
    }
    Some(out)
}

fn read_region(config: &[ConfigEntry]) -> Option<Region> {
    let (a, b) = (corner(config, "min")?, corner(config, "max")?);
    let message = config
        .iter()
        .find(|e| e.key == "message")
        .and_then(|e| match &e.value {
            ConfigValue::Text(text) => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "This area is protected".into());
    Some(Region {
        min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
        max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
        message,
        bypass: integer(config, "bypass_permission").map_or(2, |n| n.clamp(0, 5) as u8),
    })
}

/// Whether the region stops this player here, telling them so.
fn denied(player: &Player, pos: &BlockPos) -> bool {
    let Some(Some(region)) = REGION.get() else {
        return false;
    };
    if player.permission >= region.bypass || !region.contains(pos) {
        return false;
    }
    send_action_bar(&player.uuid, &Text::Plain(region.message.clone()));
    true
}

struct Protect;

impl Guest for Protect {
    fn init(config: Vec<ConfigEntry>) -> Result<(), String> {
        let region = read_region(&config);
        if region.is_none() {
            write(
                Level::Warn,
                "config/protect.toml has no `min` and `max` corners; nothing is protected",
            );
        }
        let _ = REGION.set(region);
        subscribe(&[EventKind::BlockBreak, EventKind::BlockPlace]);
        register(&CommandSpec {
            nodes: vec![CommandNode {
                parent: None,
                name: "protect".into(),
                argument: None,
                executes: true,
                permission: 2,
                suggestions: Vec::new(),
            }],
            description: "Shows the protected area".into(),
        })?;
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        let stopped = match &event {
            Event::BlockBreak(e) | Event::BlockPlace(e) => denied(&e.player, &e.pos),
            _ => false,
        };
        if stopped {
            Outcome::Cancel
        } else {
            Outcome::Pass
        }
    }

    fn command(_: Invocation) -> Result<i32, String> {
        match REGION.get() {
            Some(Some(r)) => {
                reply(&Text::Plain(format!(
                    "Protected: {} {} {} to {} {} {}",
                    r.min[0], r.min[1], r.min[2], r.max[0], r.max[1], r.max[2]
                )));
                Ok(1)
            }
            _ => Err("No area is protected".into()),
        }
    }
}

export!(Protect);
