//! Emotes: animations of the player's own body (API 0.4.186), as the library playerAnimator plays them
//! for Better Combat and Emotecraft. The files lie in `assets/emotes/player_animation/` as such mods
//! bring them: `wave.json` in the format of Emotecraft, `moves.json` in that of Bedrock (GeckoLib)
//! with two animations. `/wave` waves once, `/dance` dances until `/emote stop`; a hit with a sword
//! (or `/slash`) swings it over the head, and the player sees its own arm and sword swing in first
//! person.
//!
//! The blow does what Better Combat does to its attacks (API 0.4.189): the body and the arms lean with
//! the look up or down, in third person and in first person, and the head keeps looking where the
//! player looks. The key `G` (the client half) swings at once on the player's own client, without
//! waiting for the server, and asks the server half over the mod's channel to swing for everyone
//! else; the server's word of that swing does not start it again on the player's client.
//!
//! `/become wolf` and `/become bats` turn the player into another creature, a `[[forms]]` of `mod.toml` (API
//! next), and `/become me` back; `/skin <name>` has it wear the skin of a player.
//!
//! Everyone with tachyon's client sees it; the game's client does not.

use tachyon_sdk::api::game::{BodyAnimation, BodyFirstPerson, BodyLean, BodyOptions};
use tachyon_sdk::prelude::*;

/// The layer of emotes, under that of blows.
const EMOTE: &str = "emote";
const BLOW: &str = "blow";
/// The word for the player's own form and skin.
const ME: &str = "me";
/// What the client half asks of the server half over the channel.
const SWING: &[u8] = b"slash";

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

/// How the blow leans with the look, as Better Combat leans its attacks: in third person the whole
/// body turns back by three quarters of the look's pitch, the arms on by a quarter (so they follow
/// the look), the legs back to stand; in first person the whole body turns with the look, and moves
/// up and back while the player looks up, so the arm swings where the player looks. The head keeps
/// the look's pitch, not the animation's.
fn slash_options() -> BodyOptions {
    let none = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let lean = |part: &str, first_person: bool, pitch: f32, up: Vec3| BodyLean {
        part: part.into(),
        first_person,
        pitch,
        up,
        down: none,
    };
    BodyOptions {
        lean: vec![
            lean("body", false, -0.75, none),
            lean("rightArm", false, 0.25, none),
            lean("leftArm", false, 0.25, none),
            lean("rightLeg", false, -0.75, none),
            lean("leftLeg", false, -0.75, none),
            lean(
                "body",
                true,
                -1.0,
                Vec3 {
                    x: 0.0,
                    y: 0.5,
                    z: -1.0,
                },
            ),
        ],
        fade_ease: String::new(),
        off: vec!["head.pitch".into()],
        on: Vec::new(),
        speeds: Vec::new(),
    }
}

/// Swings for everyone, on the server.
fn swing(uuid: &str) -> Result<(), String> {
    game::play_body_animation_with(uuid, &slash(), &slash_options())
}

impl Mod for Emotes {
    fn start(_config: Config) -> Result<Self, String> {
        if current_side() == Side::Client {
            keys::register("slash", "key.keyboard.g", "Swing over your head")?;
            return Ok(Self);
        }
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
        let forms = argument("form", ArgumentKind::Word).suggest(&["wolf", "bats", ME]);
        Command::new("become", "Turns you into another creature")
            .then(forms.runs())
            .register()?;
        let name = argument("name", ArgumentKind::Word).runs();
        Command::new("skin", "Has you wear the skin of a player, or \"me\" your own")
            .then(name)
            .register()?;
        Ok(Self)
    }

    fn event(&mut self, event: Event) -> Outcome {
        match event {
            // A hit with a sword swings it over the head, also in first person.
            Event::EntityDamage(hit) => {
                let Some(player) = hit.attacker.and_then(|a| a.player) else {
                    return Outcome::Pass;
                };
                // The hotbar slot of the main hand is its number among the slots of `/item`.
                let owner = inventory::Owner::Entity(player.uuid.clone());
                let held = inventory::get(&owner, player.selected_slot as i32);
                if !held.is_some_and(|stack| stack.item.ends_with("_sword")) {
                    return Outcome::Pass;
                }
                if let Err(e) = swing(&player.uuid) {
                    warn!("no slash: {e}");
                }
            }
            // The client half: the key swings at once here, and the server swings for the rest.
            Event::KeyPressed(key) if key == "slash" => {
                let Some(me) = view::own_player() else {
                    return Outcome::Pass;
                };
                if let Err(e) = game::play_body_animation_with(&me.uuid, &slash(), &slash_options())
                {
                    warn!("no slash here: {e}");
                }
                channel::to_server(SWING);
            }
            // The server half: a client swung.
            Event::ChannelMessage(message) if message.payload == SWING => {
                if let Some(player) = message.player
                    && let Err(e) = swing(&player.uuid)
                {
                    warn!("no slash: {e}");
                }
            }
            _ => {}
        }
        Outcome::Pass
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let word = call.arguments.iter().find_map(|own| match &own.value {
            commands::ArgumentValue::Text(word) => Some(word.as_str()),
            _ => None,
        });
        let player = call.player.ok_or("only players have a body")?;
        match call.command.as_str() {
            "wave" => game::play_body_animation(&player.uuid, &animation("wave", EMOTE, 0, 4))?,
            "dance" => game::play_body_animation(&player.uuid, &animation("dance", EMOTE, 0, 6))?,
            "slash" => swing(&player.uuid)?,
            "become" => {
                forms::set(&player.uuid, word.filter(|form| *form != ME))?;
            }
            "skin" => {
                let skin = word.filter(|name| *name != ME).map(|name| forms::WornSkin {
                    name: name.into(),
                    skin: logins::fetch_skin(name),
                    name_tag: true,
                    own_model: false,
                });
                forms::wear_skin(&player.uuid, skin.as_ref());
            }
            _ => {
                let stopped = game::stop_body_animation(&player.uuid, EMOTE, 6);
                return Ok(i32::from(stopped));
            }
        }
        Ok(1)
    }
}

tachyon_sdk::run!(Emotes);
