//! A tour of the mod API: one use of most events and calls, small enough to read in one go. The
//! engine's tests drive it.
//!
//! - chat: `!text` is shouted (upper case), lines with "spam" are dropped;
//! - falls hurt half as much; ender pearls cannot be thrown;
//! - deaths and the server's start are logged;
//! - `/tour remind <ticks>` broadcasts a reminder later (scheduler);
//! - `/tour whois <name>` tells where a player is; the code suggests the names of those online that
//!   start like what is typed (`suggestion-handler`, API 0.4.180);
//! - `/tour file <id>` shows a file of the data packs' folder `tour` (`pack-files`, an `identifier`
//!   argument; API 0.4.179), and its ids become the words the argument suggests;
//! - on the client, a HUD line counts ticks.

wit_bindgen::generate!({
    path: "../../wit",
    world: "suggestion-mod",
});

use exports::tachyon::api::handler::Guest;
use exports::tachyon::api::suggestion_handler::{Guest as Suggestions, Suggestion, SuggestionAsk};
use tachyon::api::commands::{
    ArgumentKind, ArgumentValue, CommandNode, CommandSpec, Invocation, MoreKind, MoreKindOf,
    ask_suggestions, register_typed, reply, set_suggestions,
};
use tachyon::api::events::{Event, EventKind, Outcome, subscribe};
use tachyon::api::game::{broadcast, player_by_name, players};
use tachyon::api::host::{Side, current_side};
use tachyon::api::hud::set_text;
use tachyon::api::log::{Level, write};
use tachyon::api::pack_files;
use tachyon::api::scheduler::schedule;
use tachyon::api::types::{ConfigEntry, Text};

fn node(
    parent: Option<u32>,
    name: &str,
    argument: Option<ArgumentKind>,
    executes: bool,
) -> CommandNode {
    CommandNode {
        parent,
        name: name.into(),
        argument,
        executes,
        permission: 0,
        suggestions: Vec::new(),
    }
}

struct Tour;

impl Guest for Tour {
    fn init(_: Vec<ConfigEntry>) -> Result<(), String> {
        subscribe(&[
            EventKind::ServerStarted,
            EventKind::Tick,
            EventKind::Chat,
            EventKind::EntityDamage,
            EventKind::EntityDeath,
            EventKind::ItemUse,
        ]);
        if current_side() == Side::Server {
            let spec = CommandSpec {
                nodes: vec![
                    node(None, "tour", None, false),
                    node(Some(0), "remind", None, false),
                    node(Some(1), "ticks", Some(ArgumentKind::Integer), true),
                    node(Some(0), "whois", None, false),
                    node(Some(3), "name", Some(ArgumentKind::Word), true),
                    node(Some(0), "file", None, false),
                    node(Some(5), "id", Some(ArgumentKind::Word), true),
                ],
                description: "A tour of the mod API".into(),
            };
            let id = MoreKindOf {
                node: 6,
                kind: MoreKind::Identifier,
            };
            register_typed(&spec, &[id])?;
            ask_suggestions(&["tour", "whois", "name"].map(String::from), true)?;
        }
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        match event {
            Event::ServerStarted => {
                write(Level::Info, "server started");
                Outcome::Pass
            }
            Event::Tick(tick) => {
                set_text(&format!("tour: tick {tick}"));
                Outcome::Pass
            }
            Event::Chat(chat) if chat.message.contains("spam") => Outcome::Cancel,
            Event::Chat(chat) => match chat.message.strip_prefix('!') {
                Some(rest) => Outcome::ReplaceMessage(rest.to_uppercase()),
                None => Outcome::Pass,
            },
            Event::EntityDamage(damage) if damage.cause == "minecraft:fall" => {
                Outcome::SetDamage(damage.amount / 2.0)
            }
            Event::EntityDeath(death) => {
                write(Level::Info, &format!("died: {}", death.victim.kind));
                Outcome::Pass
            }
            Event::ItemUse(used) if used.item.item == "minecraft:ender_pearl" => Outcome::Cancel,
            Event::Scheduled(tag) => {
                broadcast(&Text::Plain(format!("Reminder: {tag}")));
                Outcome::Pass
            }
            _ => Outcome::Pass,
        }
    }

    fn command(invocation: Invocation) -> Result<i32, String> {
        let argument = |name: &str| {
            invocation
                .arguments
                .iter()
                .find(|a| a.name == name)
                .map(|a| a.value.clone())
        };
        match invocation.path.get(1).map(String::as_str) {
            Some("remind") => {
                let Some(ArgumentValue::Integer(ticks)) = argument("ticks") else {
                    return Err("how many ticks?".into());
                };
                schedule(ticks.max(0) as u32, "tour");
                reply(&Text::Plain(format!("Reminding in {ticks} ticks")));
                Ok(ticks)
            }
            Some("whois") => {
                let Some(ArgumentValue::Text(name)) = argument("name") else {
                    return Err("whose?".into());
                };
                let player = player_by_name(&name).ok_or(format!("{name} is not online"))?;
                let p = player.position;
                reply(&Text::Plain(format!(
                    "{} is at {:.0} {:.0} {:.0} in {}",
                    player.name, p.x, p.y, p.z, player.dimension
                )));
                Ok(1)
            }
            Some("file") => {
                let Some(ArgumentValue::Text(id)) = argument("id") else {
                    return Err("which file?".into());
                };
                let ids = pack_files::list("tour");
                let path = ["tour", "file", "id"].map(String::from);
                set_suggestions(&path, &ids)?;
                let text = pack_files::read("tour", &id).ok_or(format!("no file {id}"))?;
                reply(&Text::Plain(format!("{id}: {text}")));
                Ok(ids.len() as i32)
            }
            _ => Err("try /tour remind <ticks>, /tour whois <name> or /tour file <id>".into()),
        }
    }
}

impl Suggestions for Tour {
    /// The names of the players online that start like what is typed, with where they are.
    fn suggest(ask: SuggestionAsk) -> Vec<Suggestion> {
        if ask.path != ["tour", "whois", "name"] {
            return Vec::new();
        }
        let typed = ask.typed.to_lowercase();
        let online = players().into_iter();
        let fits = online.filter(|p| p.name.to_lowercase().starts_with(&typed));
        fits.map(|p| Suggestion {
            tooltip: format!("in {}", p.dimension),
            text: p.name,
        })
        .collect()
    }
}

export!(Tour);
