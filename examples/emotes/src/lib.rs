//! Emotes: animations of the player's own body (API 0.4.186), as the library playerAnimator plays them
//! for Better Combat and Emotecraft. The files lie in `assets/emotes/player_animation/` as such mods
//! bring them: `wave.json` in the format of Emotecraft, `moves.json` in that of Bedrock (GeckoLib)
//! with two animations. `/wave` waves once, `/dance` dances until `/emote stop`; a hit with a sword
//! (or `/slash`) swings it over the head, and the player sees its own arm and sword swing in first
//! person.
//! Everyone with mc-rust's client sees it; the game's client does not.

use mcr_mod::api::game::{BodyAnimation, BodyFirstPerson};
use mcr_mod::prelude::*;

/// The layer of emotes, under that of blows.
const EMOTE: &str = "emote";
const BLOW: &str = "blow";

struct Emotes;

/// An animation of this mod in a layer of its own.
fn animation(name: &str, layer: &str, priority: i32, fade: u32) -> BodyAnimation {
    BodyAnimation {
        animation: format!("emotes:{name}"),
        layer: layer.into(),
        priority,
        fade,
        speed: 1.0,
        mirrored: false,
        first_person: None,
    }
}

/// The blow over the head, in a layer over the emotes; the player sees its arm and what it holds
/// in that hand swing in first person too.
fn slash() -> BodyAnimation {
    BodyAnimation {
        speed: 1.25,
        first_person: Some(BodyFirstPerson {
            right_arm: true,
            left_arm: false,
            right_item: true,
            left_item: false,
        }),
        ..animation("slash", BLOW, 10, 2)
    }
}

impl Mod for Emotes {
    fn start(_config: Config) -> Result<Self, String> {
        // Players who hit something.
        subscribe(&[EventKind::EntityDamage]);
        Command::new("wave", "Waves your hand").runs().register()?;
        Command::new("dance", "Dances until /emote stop")
            .runs()
            .register()?;
        Command::new("slash", "Swings over your head, as a hit with a sword does")
            .runs()
            .register()?;
        Command::new("emote", "Ends your emote")
            .then(literal("stop").runs())
            .register()?;
        Ok(Self)
    }

    /// A hit with a sword swings it over the head, also in first person.
    fn event(&mut self, event: Event) -> Outcome {
        let Event::EntityDamage(hit) = event else {
            return Outcome::Pass;
        };
        let Some(player) = hit.attacker.and_then(|a| a.player) else {
            return Outcome::Pass;
        };
        // The hotbar slot of the main hand is its number among the slots of `/item`.
        let owner = inventory::Owner::Entity(player.uuid.clone());
        let held = inventory::get(&owner, player.selected_slot as i32);
        if !held.is_some_and(|stack| stack.item.ends_with("_sword")) {
            return Outcome::Pass;
        }
        if let Err(e) = game::play_body_animation(&player.uuid, &slash()) {
            warn!("no slash: {e}");
        }
        Outcome::Pass
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let player = call.player.ok_or("only players have a body")?;
        match call.command.as_str() {
            "wave" => game::play_body_animation(&player.uuid, &animation("wave", EMOTE, 0, 4))?,
            "dance" => game::play_body_animation(&player.uuid, &animation("dance", EMOTE, 0, 6))?,
            "slash" => game::play_body_animation(&player.uuid, &slash())?,
            _ => {
                let stopped = game::stop_body_animation(&player.uuid, EMOTE, 6);
                return Ok(i32::from(stopped));
            }
        }
        Ok(1)
    }
}

mcr_mod::run!(Emotes);
