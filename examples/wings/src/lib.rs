//! Wings: `/wings` lets a survival or adventure player fly as in creative mode, and takes it away
//! the second time (API 0.4.80). `game::set_flight` gives the flight; it is not saved, so the mod
//! keeps who has wings in its storage and gives them again in `player-join`. `/glide` lets a player
//! glide without elytra with `game::set_glide` (API 0.4.97): a jump in the air starts it; kept and
//! given again in the same way. `/gliding` tells how the player glides (`game::glide_of`).

use mcr_mod::prelude::*;

/// Blocks per tick, as in creative mode.
const SPEED: f32 = 0.05;

fn key(player: &str) -> String {
    format!("wings:{player}")
}

fn glide_key(player: &str) -> String {
    format!("glide:{player}")
}

struct Wings;

impl Mod for Wings {
    fn start(_: Config) -> Result<Self, String> {
        subscribe(&[EventKind::PlayerJoin]);
        Command::new("wings", "Lets you fly, or lands you")
            .runs()
            .register()?;
        Command::new("glide", "Lets you glide without elytra, or takes it away")
            .runs()
            .register()?;
        Command::new("gliding", "Tells how you glide")
            .runs()
            .register()?;
        Ok(Self)
    }

    fn event(&mut self, event: Event) -> Outcome {
        if let Event::PlayerJoin(player) = event {
            if storage::get(&key(&player.uuid)).is_some() {
                let _ = game::set_flight(&player.uuid, true, SPEED);
            }
            if storage::get(&glide_key(&player.uuid)).is_some() {
                let _ = game::set_glide(&player.uuid, true);
            }
        }
        Outcome::Pass
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let player = call.player.ok_or("only players have wings")?;
        match call.command.as_str() {
            "glide" => return glide(&player.uuid),
            "gliding" => return gliding(&player.uuid),
            _ => {}
        }
        let has = storage::get(&key(&player.uuid)).is_some();
        game::set_flight(&player.uuid, !has, SPEED)?;
        if has {
            storage::remove(&key(&player.uuid));
            reply(&Styled::new("Your wings are gone").into());
        } else {
            storage::set(&key(&player.uuid), &[1]);
            reply(&Styled::new("You have wings: jump twice to fly").into());
        }
        Ok(i32::from(!has))
    }
}

/// Gives gliding without elytra, or takes it away.
fn glide(player: &str) -> Result<i32, String> {
    let has = storage::get(&glide_key(player)).is_some();
    game::set_glide(player, !has)?;
    if has {
        storage::remove(&glide_key(player));
        reply(&Styled::new("You glide no more").into());
    } else {
        storage::set(&glide_key(player), &[1]);
        reply(&Styled::new("You glide: jump in the air").into());
    }
    Ok(i32::from(!has))
}

/// Tells how the player glides.
fn gliding(player: &str) -> Result<i32, String> {
    let glide = game::glide_of(player).ok_or("no such player")?;
    let said = format!(
        "May glide: {}, gliding: {}, given: {}",
        glide.allowed, glide.gliding, glide.given
    );
    reply(&Styled::new(&said).into());
    Ok(i32::from(glide.gliding))
}

mcr_mod::run!(Wings);
