//! Waypoints: one component with a server half and a client half that talk over the mod's
//! channel. The messages are short UTF-8 texts; a bigger mod would use a binary format of its
//! own.
//!
//! - Server: `/mark` remembers where the player stands (in the mod's storage, so it
//!   survives restarts) and sends it to the player's client: `wp <x> <y> <z>`. Joining players
//!   get their saved waypoint. A `ping` from a client is answered with `pong <tick>`.
//! - Client: shows the waypoint at the bottom left of the HUD; `N` sends `ping` and shows the
//!   answer.

wit_bindgen::generate!({
    path: "../../wit",
    world: "game-mod",
});

use exports::tachyon::api::handler::Guest;
use tachyon::api::channel::{to_client, to_server};
use tachyon::api::commands::{CommandNode, CommandSpec, Invocation, register, reply};
use tachyon::api::events::{Event, EventKind, Outcome, subscribe};
use tachyon::api::host::{Side, current_side, current_tick};
use tachyon::api::hud::{Anchor, DrawOp, TextOp, draw, set_text};
use tachyon::api::types::{ConfigEntry, Text};
use tachyon::api::{keys, storage};

fn key_of(uuid: &str) -> String {
    format!("wp/{uuid}")
}

struct Waypoints;

impl Guest for Waypoints {
    fn init(_config: Vec<ConfigEntry>) -> Result<(), String> {
        match current_side() {
            Side::Server => {
                register(&CommandSpec {
                    nodes: vec![CommandNode {
                        parent: None,
                        name: "mark".into(),
                        argument: None,
                        executes: true,
                        permission: 0,
                        suggestions: Vec::new(),
                    }],
                    description: "Remembers where you stand".into(),
                })?;
                subscribe(&[EventKind::PlayerJoin]);
            }
            Side::Client => keys::register("ping", "key.keyboard.n", "Ask the server")?,
        }
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        match event {
            Event::PlayerJoin(player) => {
                if let Some(saved) = storage::get(&key_of(&player.uuid)) {
                    to_client(&player.uuid, &saved);
                }
            }
            Event::ChannelMessage(message) => match message.player {
                // Server: a client asks.
                Some(player) if message.payload == b"ping" => {
                    to_client(&player.uuid, format!("pong {}", current_tick()).as_bytes());
                }
                Some(_) => {}
                // Client: the server tells.
                None => {
                    let text = String::from_utf8_lossy(&message.payload).into_owned();
                    if let Some(at) = text.strip_prefix("wp ") {
                        draw(&[DrawOp::Text(TextOp {
                            anchor: Anchor::BottomLeft,
                            x: 2,
                            y: 2,
                            text: format!("Waypoint: {at}"),
                            color: 0xFF80_FFFF,
                            shadow: true,
                        })]);
                    } else if let Some(tick) = text.strip_prefix("pong ") {
                        set_text(&format!("The server answered at tick {tick}"));
                    }
                }
            },
            Event::KeyPressed(key) if key == "ping" => to_server(b"ping"),
            _ => {}
        }
        Outcome::Pass
    }

    fn command(invocation: Invocation) -> Result<i32, String> {
        let Some(player) = invocation.player else {
            return Err("only players have waypoints".into());
        };
        let p = player.position;
        let text = format!(
            "wp {} {} {}",
            p.x.floor() as i32,
            p.y.floor() as i32,
            p.z.floor() as i32
        );
        storage::set(&key_of(&player.uuid), text.as_bytes());
        to_client(&player.uuid, text.as_bytes());
        reply(&Text::Plain("Waypoint saved".into()));
        Ok(1)
    }
}

export!(Waypoints);
