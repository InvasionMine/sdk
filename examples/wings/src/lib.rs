//! Wings: `/wings` lets a survival or adventure player fly as in creative mode, and takes it away
//! the second time (API 0.4.80). `game::set_flight` gives the flight; it is not saved, so the mod
//! keeps who has wings in its storage and gives them again in `player-join`. `/glide` lets a player
//! glide without elytra with `game::set_glide` (API 0.4.97): a jump in the air starts it; kept and
//! given again in the same way. `/gliding` tells how the player glides (`game::glide_of`).
//! `/climb` lets a player climb walls as spiders do with `game::set_climb` (API 0.4.98): pushing
//! against a wall takes them up, sneaking holds them there; kept and given again in the same way.
//! `/climbing` tells how the player climbs (`game::climb_of`). `/fly` starts and ends the flight
//! without the double jump (`game::set_flying`, API 0.4.172), `/dart` makes it quick up and down and
//! stops it without a drift (`game::set_flight_ways`, API 0.4.172), and with `/undying` a player who
//! is about to die lives on with half the health (`Event::EntityDeath` cancelled, API 0.4.172).
//! `/shield` stops every hit on the player before it lands, with its push, its fire and its effects
//! (`Event::EntityDamage` cancelled, API 0.4.176), and `/swift` makes the player three times as fast in
//! the air (`game::set_air_speed`, API 0.4.176).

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

fn undying_key(player: &str) -> String {
    format!("undying:{player}")
}

fn shield_key(player: &str) -> String {
    format!("shield:{player}")
}

struct Wings;

impl Mod for Wings {
    fn start(_: Config) -> Result<Self, String> {
        subscribe(&[EventKind::PlayerJoin, EventKind::EntityDeath]);
        let players = Filter {
            blocks: Vec::new(),
            items: Vec::new(),
            entities: vec!["minecraft:player".into()],
        };
        subscribe_filtered(EventKind::EntityDamage, &players);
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
        Command::new("fly", "Starts your flight, or ends it")
            .runs()
            .register()?;
        Command::new("dart", "Makes your flight quick and exact, or as it was")
            .runs()
            .register()?;
        Command::new("undying", "Keeps you from death, or no more")
            .runs()
            .register()?;
        Command::new("shield", "Stops every hit on you, or no more")
            .runs()
            .register()?;
        Command::new("swift", "Makes you fast in the air, or as you were")
            .runs()
            .register()?;
        Ok(Self)
    }

    fn event(&mut self, event: Event) -> Outcome {
        if let Event::EntityDeath(death) = &event {
            return spare(&death.victim);
        }
        if let Event::EntityDamage(hit) = &event {
            return stop(&hit.victim.uuid, hit.amount, &hit.cause);
        }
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
            "fly" => return fly(&player.uuid),
            "dart" => return dart(&player.uuid),
            "undying" => return undying(&player.uuid),
            "shield" => return shield(&player.uuid),
            "swift" => return swift(&player.uuid),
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

/// Starts the flight of a player who may fly, or ends it.
fn fly(player: &str) -> Result<i32, String> {
    let flies = game::flight_of(player).is_some_and(|f| f.flying);
    let flies = game::set_flying(player, !flies)?;
    reply(&Styled::new(if flies { "You fly" } else { "You do not fly" }).into());
    Ok(i32::from(flies))
}

/// Makes the flight quick up and down, without a drift and lasting on the ground, or as it was.
fn dart(player: &str) -> Result<i32, String> {
    let key = format!("dart:{player}");
    let has = storage::get(&key).is_some();
    let ways = game::FlightWays {
        climb: 1.0,
        halts: true,
        stays: true,
    };
    game::set_flight_ways(player, (!has).then_some(ways))?;
    if has {
        storage::remove(&key);
        reply(&Styled::new("You fly as before").into());
    } else {
        storage::set(&key, &[1]);
        reply(&Styled::new("You dart").into());
    }
    Ok(i32::from(!has))
}

/// Switches the protection from death.
fn undying(player: &str) -> Result<i32, String> {
    let key = undying_key(player);
    let has = storage::get(&key).is_some();
    if has {
        storage::remove(&key);
        reply(&Styled::new("You may die again").into());
    } else {
        storage::set(&key, &[1]);
        reply(&Styled::new("You do not die").into());
    }
    Ok(i32::from(!has))
}

/// Switches the shield.
fn shield(player: &str) -> Result<i32, String> {
    let key = shield_key(player);
    let has = storage::get(&key).is_some();
    if has {
        storage::remove(&key);
        reply(&Styled::new("Your shield is gone").into());
    } else {
        storage::set(&key, &[1]);
        reply(&Styled::new("You have a shield").into());
    }
    Ok(i32::from(!has))
}

/// Stops a hit on a player with `/shield`, and says how hard it was before the armour.
fn stop(player: &str, amount: f32, cause: &str) -> Outcome {
    if storage::get(&shield_key(player)).is_none() {
        return Outcome::Pass;
    }
    let said = format!("Your shield stops {amount} of {cause}");
    game::send_message(player, &said.as_str().into());
    Outcome::Cancel
}

/// Makes the player fast in the air, or as before.
fn swift(player: &str) -> Result<i32, String> {
    let key = format!("swift:{player}");
    let has = storage::get(&key).is_some();
    game::set_air_speed(player, if has { 1.0 } else { 3.0 })?;
    if has {
        storage::remove(&key);
        reply(&Styled::new("You jump as before").into());
    } else {
        storage::set(&key, &[1]);
        reply(&Styled::new("You are swift in the air").into());
    }
    Ok(i32::from(!has))
}

/// Keeps a player with `/undying` from a death that is about to come.
fn spare(entity: &Entity) -> Outcome {
    let key = undying_key(&entity.uuid);
    if entity.kind != "minecraft:player" || storage::get(&key).is_none() {
        return Outcome::Pass;
    }
    let _ = entities::set_health(&entity.uuid, 10.0);
    Outcome::Cancel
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
