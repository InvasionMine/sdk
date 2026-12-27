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
//! is about to die lives on with half the health (`Event::EntityDeath` cancelled, API 0.4.172; of `/kill`
//! too since API 0.4.241).
//! `/shield` stops every hit on the player before it lands, with its push, its fire and its effects
//! (`Event::EntityDamage` cancelled, API 0.4.176), and `/swift` makes the player three times as fast in
//! the air (`game::set_air_speed`, API 0.4.176). `/jumps` gives two jumps in the air
//! (`game::set_air_jumps`, API 0.4.179), which `Motion::jumped` hears for their sound and slime, as the
//! double jump of Tinkers' Construct; `/bouncy` makes the player bounce off the ground as on slime
//! boots (`game::set_bounce`), with `Motion::landed` sparing the fall unless it sneaks; `/steady`
//! keeps the player's pace while it eats or draws a bow (`game::set_use_speed`). `/stride` pushes the
//! player while it walks forward, lets it step a block high and steer in the air, as the Boots of the
//! Traveller of Thaumcraft (`game::set_walk_push`, API 0.4.201), see a little wider as the speed shows
//! (`game::set_fov_shift`, API 0.4.229), and leap while it jumps with the sprint key
//! held and run faster while it sprints, as the quantum boots and leggings of IndustrialCraft
//! (`game::set_jump_push`, `game::set_sprint_push`, API 0.4.226). `/jetpack` makes whatever charged item the player
//! wears on the chest a jetpack that hovers (`game::set_jetpack`, API 0.4.226), and says so when the ground ends
//! the hovering. `/cruise` makes the flight of creative mode four times as fast (`game::set_fly_speed`,
//! API 0.4.244).

use tachyon_sdk::prelude::*;

/// Blocks per tick, as in creative mode.
const SPEED: f32 = 0.05;
/// The speed of `/cruise`.
const CRUISE: f32 = 0.2;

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
        Command::new("cruise", "Makes your creative flight fast, or as it was")
            .runs()
            .register()?;
        Command::new("stride", "Pushes you while you walk forward, or no more")
            .runs()
            .register()?;
        Command::new("jetpack", "Makes your charged vest a jetpack, or no more")
            .runs()
            .register()?;
        Command::new("jumps", "Lets you jump twice in the air, or no more")
            .runs()
            .register()?;
        Command::new("bouncy", "Makes you bounce off the ground, or no more")
            .runs()
            .register()?;
        Command::new(
            "steady",
            "Keeps your pace while you use an item, or no more",
        )
        .runs()
        .register()?;
        Ok(Self)
    }

    fn event(&mut self, event: Event) -> Outcome {
        if let Event::EntityDeath(death) = &event {
            return spare(&death.victim);
        }
        if let Event::Scheduled(tag) = &event {
            // The hovering of `/jetpack` ended on the ground.
            if let Some(player) = tag.strip_prefix("landed:") {
                game::send_message(player, &"You hover no more".into());
            }
            return Outcome::Pass;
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
            // Jumps, bounces and the pace are not saved either.
            if has("jumps", &player.uuid) {
                let _ = game::set_air_jumps(&player.uuid, AIR_JUMPS);
            }
            if has("bouncy", &player.uuid) {
                let _ = game::set_bounce(&player.uuid, Some(BOUNCE));
            }
            if has("steady", &player.uuid) {
                let _ = game::set_use_speed(&player.uuid, STEADY);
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
            "cruise" => return cruise(&player.uuid),
            "stride" => return stride(&player.uuid),
            "jetpack" => return jetpack(&player.uuid),
            "jumps" => return jumps(&player.uuid),
            "bouncy" => return bouncy(&player.uuid),
            "steady" => return steady(&player.uuid),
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

/// Makes the flight quick up and down, without a drift, with a drag of its own, lasting on the
/// ground and bent on the way down, or as it was.
fn dart(player: &str) -> Result<i32, String> {
    let key = format!("dart:{player}");
    let has = storage::get(&key).is_some();
    let ways = game::FlightWays {
        climb: 1.0,
        halts: true,
        stays: true,
    };
    game::set_flight_ways(player, (!has).then_some(ways))?;
    game::set_flight_keep(player, if has { 1.0 } else { 0.7 })?;
    game::set_flight_crouch(player, !has)?;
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

/// Pushes the player while it walks forward, as the Boots of the Traveller do, and while it jumps with the
/// sprint key held or sprints, as the quantum suit of IndustrialCraft does, or no more.
fn stride(player: &str) -> Result<i32, String> {
    let key = format!("stride:{player}");
    let has = storage::get(&key).is_some();
    let boots = game::WalkPush {
        ground: 0.055,
        water: 0.055 / 4.0,
        air: 0.05,
        step: 1.0,
    };
    game::set_walk_push(player, (!has).then_some(boots))?;
    game::set_fov_shift(player, if has { 0.0 } else { 0.05 })?;
    let leap = game::JumpPush {
        key: "key.sprint".into(),
        up: 0.3,
        fades: 0.75,
        sideways: 3.5,
    };
    game::set_jump_push(player, (!has).then_some(&leap))?;
    let run = game::SprintPush {
        ground: 0.22,
        water: 0.1,
        lift: 0.1,
    };
    game::set_sprint_push(player, (!has).then_some(run))?;
    if has {
        storage::remove(&key);
        reply(&Styled::new("You walk as before").into());
    } else {
        storage::set(&key, &[1]);
        reply(&Styled::new("You stride").into());
    }
    Ok(i32::from(!has))
}

/// Gives a jetpack fed by the charge of what the player wears on the chest, hovering at once, or takes
/// it away.
fn jetpack(player: &str) -> Result<i32, String> {
    let has = game::jetpack_of(player).is_some();
    let vest = game::Jetpack {
        slot: "armor.chest".into(),
        least: 0,
        power: 0.7,
        weak_below: 0.05,
        ceiling_divisor: 1.0,
        thrust: 0.15,
        hover_thrust: 1.0,
        hover: true,
        hover_up: 0.1,
        hover_down: 0.1,
        burns: 2,
        hover_burns: 1,
        // Sprinting it flies faster and burns five more.
        boost: Some(game::JetpackBoost {
            key: "key.sprint".into(),
            thrust: 0.1,
            hover_thrust: 0.1,
            hover_speed: 2.0,
            burns: 5,
        }),
        sound: Some("minecraft:block.beacon.ambient".into()),
        volume: 0.5,
        landed: Some(format!("landed:{player}")),
    };
    game::set_jetpack(player, (!has).then_some(&vest))?;
    let said = if has {
        "Your jetpack is off"
    } else {
        "You hover"
    };
    reply(&Styled::new(said).into());
    Ok(i32::from(!has))
}

/// Makes the player fast in the air, or as before.
fn cruise(player: &str) -> Result<i32, String> {
    let is_fast = game::flight_of(player).is_some_and(|own| own.speed == CRUISE);
    game::set_fly_speed(player, if is_fast { SPEED } else { CRUISE })?;
    let said = match is_fast {
        true => "Your flight is as it was",
        false => "Your flight is fast",
    };
    reply(&Styled::new(said).into());
    Ok(i32::from(!is_fast))
}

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

/// Switches a setting of a player kept under `name`: whether it is on now.
fn switch(name: &str, player: &str) -> bool {
    let key = format!("{name}:{player}");
    let had = storage::get(&key).is_some();
    if had {
        storage::remove(&key);
    } else {
        storage::set(&key, &[1]);
    }
    !had
}

fn has(name: &str, player: &str) -> bool {
    storage::get(&format!("{name}:{player}")).is_some()
}

/// Jumps in the air of `/jumps`.
const AIR_JUMPS: u32 = 2;

/// The bounce of `/bouncy`: that of the slime boots of Tinkers' Construct.
const BOUNCE: game::Bounce = game::Bounce {
    up: 0.9,
    keep: 0.975,
};

/// With `/steady` an item that slows to a fifth does not slow at all.
const STEADY: f32 = 5.0;

/// Gives two jumps in the air, or takes them away.
fn jumps(player: &str) -> Result<i32, String> {
    let on = switch("jumps", player);
    game::set_air_jumps(player, if on { AIR_JUMPS } else { 0 })?;
    let said = if on {
        "You jump twice in the air"
    } else {
        "Your jumps in the air are gone"
    };
    reply(&Styled::new(said).into());
    Ok(i32::from(on))
}

/// Makes the player bounce as on slime boots, or land as before.
fn bouncy(player: &str) -> Result<i32, String> {
    let on = switch("bouncy", player);
    game::set_bounce(player, on.then_some(BOUNCE))?;
    let said = if on {
        "You bounce"
    } else {
        "You land as before"
    };
    reply(&Styled::new(said).into());
    Ok(i32::from(on))
}

/// Keeps the pace while the player uses an item, or slows it as before.
fn steady(player: &str) -> Result<i32, String> {
    let on = switch("steady", player);
    game::set_use_speed(player, if on { STEADY } else { 1.0 })?;
    let said = if on {
        "You keep your pace"
    } else {
        "Items slow you as before"
    };
    reply(&Styled::new(said).into());
    Ok(i32::from(on))
}

impl Motion for Wings {
    /// A jump in the air sounds and leaves slime behind, as in Tinkers' Construct.
    fn jumped(&mut self, jump: Jump) {
        let Some(number) = jump.air_jump else {
            return;
        };
        let (dimension, at) = (&jump.player.dimension, jump.player.position);
        let sound = "minecraft:entity.slime.jump";
        world::play_sound(dimension, at, sound, "player", 0.5, 0.5);
        let spread = Vec3 {
            x: 0.25,
            y: 0.0,
            z: 0.25,
        };
        let _ = world::spawn_particles(dimension, at, "minecraft:item_slime", spread, 0.0, 4);
        let said = format!("Jump {number} in the air");
        game::send_message(&jump.player.uuid, &said.as_str().into());
    }

    /// A bouncing player is not hurt by the fall, and one who sneaks half as much.
    fn landed(&mut self, landing: Landing) -> f32 {
        if !has("bouncy", &landing.player.uuid) {
            return 1.0;
        }
        if landing.sneaking {
            return 0.5;
        }
        let (dimension, at) = (&landing.player.dimension, landing.player.position);
        world::play_sound(
            dimension,
            at,
            "minecraft:block.slime_block.fall",
            "player",
            1.0,
            1.0,
        );
        0.0
    }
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

tachyon_sdk::run!(Wings, motion);
