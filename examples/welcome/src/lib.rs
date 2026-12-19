//! Greets every player who joins with a chat line and a title. The texts come from
//! `config/welcome.toml`; `{player}` is replaced with the player's name.

wit_bindgen::generate!({
    path: "../../wit",
    world: "game-mod",
});

use std::sync::OnceLock;

use exports::tachyon::api::handler::Guest;
use tachyon::api::commands::Invocation;
use tachyon::api::events::{Event, EventKind, Outcome, subscribe};
use tachyon::api::game::{Title, send_message, send_title};
use tachyon::api::types::{ConfigEntry, ConfigValue, Text};

struct Settings {
    message: String,
    title: String,
    subtitle: String,
}

static SETTINGS: OnceLock<Settings> = OnceLock::new();

fn text(config: &[ConfigEntry], key: &str, default: &str) -> String {
    config
        .iter()
        .find(|entry| entry.key == key)
        .and_then(|entry| match &entry.value {
            ConfigValue::Text(text) => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| default.to_owned())
}

struct Welcome;

impl Guest for Welcome {
    fn init(config: Vec<ConfigEntry>) -> Result<(), String> {
        let settings = Settings {
            message: text(&config, "message", "Welcome to the server, {player}!"),
            title: text(&config, "title", "Welcome"),
            subtitle: text(&config, "subtitle", "{player}"),
        };
        SETTINGS
            .set(settings)
            .map_err(|_| "init ran twice".to_owned())?;
        subscribe(&[EventKind::PlayerJoin]);
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        if let (Event::PlayerJoin(player), Some(settings)) = (event, SETTINGS.get()) {
            let fill = |text: &str| Text::Plain(text.replace("{player}", &player.name));
            send_message(&player.uuid, &fill(&settings.message));
            send_title(
                &player.uuid,
                &Title {
                    title: fill(&settings.title),
                    subtitle: Some(fill(&settings.subtitle)),
                    fade_in: 10,
                    stay: 70,
                    fade_out: 20,
                },
            );
        }
        Outcome::Pass
    }

    fn command(_: Invocation) -> Result<i32, String> {
        Err("welcome has no commands".into())
    }
}

export!(Welcome);
