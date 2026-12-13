//! Wings: `/wings` lets a survival or adventure player fly as in creative mode, and takes it away
//! the second time (API 0.4.80). `game::set_flight` gives the flight; it is not saved, so the mod
//! keeps who has wings in its storage and gives them again in `player-join`. `/glide` lets a player
//! glide without elytra with `game::set_glide` (API 0.4.97): a jump in the air starts it; kept and
//! given again in the same way. `/gliding` tells how the player glides (`game::glide_of`).
//! `/climb` lets a player climb walls as spiders do with `game::set_climb` (API 0.4.98): pushing
//! against a wall takes them up, sneaking holds them there; kept and given again in the same way.
//! `/climbing` tells how the player climbs (`game::climb_of`).

use mcr_mod::prelude::*;

/// Blocks per tick, as in creative mode.
const SPEED: f32 = 0.05;

/// Blocks per tick up a wall, about as fast as up a ladder.
const CLIMB_SPEED: f32 = 0.12;

fn key(player: &str) -> String {
    format!("wings:{player}")
}

fn glide_key(player: &str) -> String {
    format!("glide:{player}")
}

fn climb_key(player: &str) -> String {
    format!("climb:{player}")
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
        Command::new("climb", "Lets you climb walls, or takes it away")
            .runs()
            .register()?;
        Command::new("climbing", "Tells how you climb")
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
            if storage::get(&climb_key(&player.uuid)).is_some() {
                let _ = game::set_climb(&player.uuid, CLIMB_SPEED);
            }
        }
        Outcome::Pass
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let player = call.player.ok_or("only players have wings")?;
        match call.command.as_str() {
            "glide" => return glide(&player.uuid),
            "gliding" => return gliding(&player.uuid),
            "climb" => return climb(&player.uuid),
            "climbing" => return climbing(&player.uuid),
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

/// Gives climbing walls, or takes it away.
fn climb(player: &str) -> Result<i32, String> {
    let has = storage::get(&climb_key(player)).is_some();
    game::set_climb(player, if has { 0.0 } else { CLIMB_SPEED })?;
    if has {
        storage::remove(&climb_key(player));
        reply(&Styled::new("You climb no more").into());
    } else {
        storage::set(&climb_key(player), &[1]);
        reply(&Styled::new("You climb: walk against a wall, sneak to hold on").into());
    }
    Ok(i32::from(!has))
}

/// Tells how the player climbs.
fn climbing(player: &str) -> Result<i32, String> {
    let climb = game::climb_of(player).ok_or("no such player")?;
    let said = format!("Climb speed: {}, climbing: {}", climb.speed, climb.climbing);
    reply(&Styled::new(&said).into());
    Ok(i32::from(climb.climbing))
}

mcr_mod::run!(Wings);
