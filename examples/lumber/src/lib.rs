//! Lumber: breaking a log fells the tree above it (API 0.4).
//!
//! - The mod subscribes to `block-break` with a filter on `#minecraft:logs`, so it is not even
//!   called for other blocks.
//! - It reads the neighbours with `world.get-block` and breaks the connected logs of the same
//!   kind with `world.break-block`; a sneaking player breaks only the one they hit.
//! - It counts felled logs per player in its storage. `/lumber` shows the count, and other mods
//!   can ask for it: `mods.call("lumber", "count", <player uuid>)` answers with a little-endian
//!   u32.
//!
//! `config/lumber.toml`: `limit = 128` is the most logs one hit fells.

wit_bindgen::generate!({
    path: "../../wit",
    world: "game-mod",
});

use std::cell::Cell;
use std::collections::{HashSet, VecDeque};

use exports::tachyon::api::handler::Guest;
use tachyon::api::commands::{CommandNode, CommandSpec, Invocation, register, reply};
use tachyon::api::events::{BlockEvent, Event, EventKind, Filter, Outcome, subscribe_filtered};
use tachyon::api::game::send_action_bar;
use tachyon::api::types::{BlockPos, ConfigEntry, ConfigValue, GameMode, Text, Vec3};
use tachyon::api::{storage, world};

thread_local! {
    static LIMIT: Cell<usize> = const { Cell::new(128) };
}

fn key(player: &str) -> String {
    format!("felled:{player}")
}

fn felled(player: &str) -> u32 {
    storage::get(&key(player))
        .and_then(|bytes| bytes.try_into().ok())
        .map_or(0, u32::from_le_bytes)
}

/// The block without its properties: logs lie and stand.
fn id(block: &str) -> &str {
    block.split('[').next().unwrap_or(block)
}

/// Logs of the same kind connected to `start`, at its height and above, without `start`.
fn tree(dimension: &str, start: BlockPos, log: &str) -> Vec<BlockPos> {
    let limit = LIMIT.get();
    let mut seen = HashSet::from([(start.x, start.y, start.z)]);
    let mut queue = VecDeque::from([start]);
    let mut found = Vec::new();
    while let Some(at) = queue.pop_front() {
        for dy in 0..=1 {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    let next = BlockPos {
                        x: at.x + dx,
                        y: at.y + dy,
                        z: at.z + dz,
                    };
                    if found.len() >= limit || !seen.insert((next.x, next.y, next.z)) {
                        continue;
                    }
                    let block = world::get_block(dimension, next);
                    if block.is_some_and(|block| id(&block) == log) {
                        found.push(next);
                        queue.push_back(next);
                    }
                }
            }
        }
    }
    found
}

fn fell(event: &BlockEvent) {
    let player = &event.player;
    if player.sneaking {
        return;
    }
    let drops = player.game_mode != GameMode::Creative;
    let mut count = 1;
    for pos in tree(&event.dimension, event.pos, id(&event.block)) {
        count += u32::from(world::break_block(&event.dimension, pos, drops));
    }
    let total = felled(&player.uuid) + count;
    storage::set(&key(&player.uuid), &total.to_le_bytes());
    if count == 1 {
        return;
    }
    let at = Vec3 {
        x: f64::from(event.pos.x) + 0.5,
        y: f64::from(event.pos.y) + 0.5,
        z: f64::from(event.pos.z) + 0.5,
    };
    let spread = Vec3 {
        x: 0.5,
        y: 0.5,
        z: 0.5,
    };
    world::play_sound(
        &event.dimension,
        at,
        "minecraft:block.wood.break",
        "block",
        1.0,
        0.6,
    );
    let _ = world::spawn_particles(&event.dimension, at, "minecraft:cloud", spread, 0.02, 12);
    let text = format!("{{\"text\":\"Felled {count} logs\",\"color\":\"gold\"}}");
    send_action_bar(&player.uuid, &Text::Formatted(text));
}

struct Lumber;

impl Guest for Lumber {
    fn init(config: Vec<ConfigEntry>) -> Result<(), String> {
        for entry in config {
            match (entry.key.as_str(), entry.value) {
                ("limit", ConfigValue::Integer(limit)) => {
                    LIMIT.set(usize::try_from(limit.clamp(0, 4096)).unwrap_or(0));
                }
                ("limit", _) => return Err("limit must be a whole number".into()),
                _ => {}
            }
        }
        register(&CommandSpec {
            nodes: vec![CommandNode {
                parent: None,
                name: "lumber".into(),
                argument: None,
                executes: true,
                permission: 0,
                suggestions: Vec::new(),
            }],
            description: "How many logs you felled".into(),
        })?;
        subscribe_filtered(
            EventKind::BlockBreak,
            &Filter {
                blocks: vec!["#minecraft:logs".into()],
                items: Vec::new(),
                entities: Vec::new(),
            },
        );
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        match event {
            Event::BlockBreak(event) => {
                fell(&event);
                Outcome::Pass
            }
            Event::ModCall(call) if call.kind == "count" => match String::from_utf8(call.payload) {
                Ok(player) => Outcome::Answer(felled(&player).to_le_bytes().to_vec()),
                Err(_) => Outcome::Refuse("the payload is a player's UUID as text".into()),
            },
            Event::ModCall(call) => Outcome::Refuse(format!("lumber has no `{}`", call.kind)),
            _ => Outcome::Pass,
        }
    }

    fn command(invocation: Invocation) -> Result<i32, String> {
        let player = invocation.player.ok_or("only players fell trees")?;
        let count = felled(&player.uuid);
        reply(&Text::Plain(format!("You felled {count} logs")));
        Ok(i32::try_from(count).unwrap_or(i32::MAX))
    }
}

export!(Lumber);
