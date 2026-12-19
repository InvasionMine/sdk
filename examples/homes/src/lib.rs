//! Homes: `/sethome [name]`, `/home [name]`, `/delhome <name>` and `/homes`. Homes live in the
//! engine's storage, which the server saves with the world, under `home:<uuid>:<name>`.
//! `config/homes.toml` may set `max_homes` (3 by default). A home in another dimension takes the
//! player there.

wit_bindgen::generate!({
    path: "../../wit",
    world: "game-mod",
});

use std::sync::OnceLock;

use exports::tachyon::api::handler::Guest;
use tachyon::api::commands::{
    ArgumentKind, ArgumentValue, CommandNode, CommandSpec, Invocation, register, reply,
};
use tachyon::api::entities::teleport;
use tachyon::api::events::{Event, Outcome};
use tachyon::api::storage;
use tachyon::api::types::{ConfigEntry, ConfigValue, Player, Rotation, Text, Vec3};

static MAX_HOMES: OnceLock<usize> = OnceLock::new();

const DEFAULT_NAME: &str = "home";

fn literal(name: &str, executes: bool) -> CommandNode {
    CommandNode {
        parent: None,
        name: name.into(),
        argument: None,
        executes,
        permission: 0,
        suggestions: Vec::new(),
    }
}

fn name_argument(executes: bool) -> CommandNode {
    CommandNode {
        parent: Some(0),
        name: "name".into(),
        argument: Some(ArgumentKind::Word),
        executes,
        permission: 0,
        suggestions: vec![DEFAULT_NAME.into()],
    }
}

/// A command with an optional or required home name after it.
fn command(name: &str, description: &str, name_optional: bool) -> CommandSpec {
    CommandSpec {
        nodes: vec![literal(name, name_optional), name_argument(true)],
        description: description.into(),
    }
}

fn key(player: &Player, name: &str) -> String {
    format!("home:{}:{name}", player.uuid)
}

fn say(text: String) {
    reply(&Text::Plain(text));
}

struct Home {
    position: Vec3,
    rotation: Rotation,
    dimension: String,
}

impl Home {
    fn encode(&self) -> String {
        let p = &self.position;
        let r = &self.rotation;
        format!(
            "{} {} {} {} {} {}",
            p.x, p.y, p.z, r.yaw, r.pitch, self.dimension
        )
    }

    fn decode(text: &str) -> Option<Self> {
        let mut parts = text.split(' ');
        let mut number = || parts.next()?.parse::<f64>().ok();
        let (x, y, z, yaw, pitch) = (number()?, number()?, number()?, number()?, number()?);
        Some(Home {
            position: Vec3 { x, y, z },
            rotation: Rotation {
                yaw: yaw as f32,
                pitch: pitch as f32,
            },
            dimension: parts.next()?.to_owned(),
        })
    }
}

fn home_name(invocation: &Invocation) -> String {
    invocation
        .arguments
        .iter()
        .find(|a| a.name == "name")
        .and_then(|a| match &a.value {
            ArgumentValue::Text(text) => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| DEFAULT_NAME.to_owned())
}

fn names(player: &Player) -> Vec<String> {
    let prefix = key(player, "");
    storage::keys(&prefix)
        .into_iter()
        .map(|k| k[prefix.len()..].to_owned())
        .collect()
}

struct Homes;

impl Guest for Homes {
    fn init(config: Vec<ConfigEntry>) -> Result<(), String> {
        let max = config
            .iter()
            .find(|e| e.key == "max_homes")
            .and_then(|e| match e.value {
                ConfigValue::Integer(n) => usize::try_from(n).ok(),
                _ => None,
            })
            .unwrap_or(3);
        let _ = MAX_HOMES.set(max);
        register(&command(
            "sethome",
            "Remembers where you stand as a home",
            true,
        ))?;
        register(&command("home", "Takes you to a home", true))?;
        register(&command("delhome", "Forgets a home", false))?;
        register(&CommandSpec {
            nodes: vec![literal("homes", true)],
            description: "Lists your homes".into(),
        })?;
        Ok(())
    }

    fn handle(_: Event) -> Outcome {
        Outcome::Pass
    }

    fn command(invocation: Invocation) -> Result<i32, String> {
        let player = invocation
            .player
            .as_ref()
            .ok_or("only players have homes")?;
        let name = home_name(&invocation);
        match invocation.command.as_str() {
            "sethome" => {
                let max = MAX_HOMES.get().copied().unwrap_or(3);
                let existing = names(player);
                if !existing.contains(&name) && existing.len() >= max {
                    return Err(format!("You already have {max} homes"));
                }
                let home = Home {
                    position: player.position,
                    rotation: player.rotation,
                    dimension: player.dimension.clone(),
                };
                storage::set(&key(player, &name), home.encode().as_bytes());
                say(format!("Home {name} set"));
                Ok(1)
            }
            "home" => {
                let home = storage::get(&key(player, &name))
                    .and_then(|bytes| String::from_utf8(bytes).ok())
                    .and_then(|text| Home::decode(&text))
                    .ok_or_else(|| format!("You have no home named {name}"))?;
                if !teleport(
                    &player.uuid,
                    &home.dimension,
                    home.position,
                    Some(home.rotation),
                ) {
                    return Err(format!("Home {name} cannot be reached"));
                }
                say(format!("Welcome home ({name})"));
                Ok(1)
            }
            "delhome" => {
                let key = key(player, &name);
                if storage::get(&key).is_none() {
                    return Err(format!("You have no home named {name}"));
                }
                storage::remove(&key);
                say(format!("Home {name} deleted"));
                Ok(1)
            }
            "homes" => {
                let list = names(player);
                if list.is_empty() {
                    say("You have no homes; /sethome makes one".into());
                } else {
                    say(format!("Homes: {}", list.join(", ")));
                }
                Ok(list.len() as i32)
            }
            other => Err(format!("unknown command {other}")),
        }
    }
}

export!(Homes);
