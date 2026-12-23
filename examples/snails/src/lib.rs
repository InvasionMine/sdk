//! Snails: a mob of the mod's own (API 0.4.3, the world `mob-mod`). `mod.toml` declares the kind,
//! its size, goals and where it lives; `assets/snails/models/entity/snail.mdl` is its model. The
//! code here is what no game mob does:
//!
//! - A hurt snail hides in its shell for five seconds: it stands still and takes a quarter of
//!   the damage.
//! - A snail fed with its food makes friends with the player and follows them. Every third meal
//!   it leaves a slime ball. Friend and meals are kept with the snail (`mobs.set-data`).
//! - A click with an empty hand opens what the snail carries under its shell, the menu `pack` of
//!   `mod.toml` (API 0.4.150); its button tells the snail to stay where it is.
//! - With bone meal in the first slot of its pack it fertilizes the ground it crawls on every five
//!   seconds: it uses the item itself, as a player would (`world.use-item`, API 0.4.166). It keeps as much
//!   as the picture in its pack says (`entity-menus.picture-at`, API 0.4.232).
//! - `/snails` counts the loaded snails and shells, `/snails keep <count>` tells every snail how much
//!   bone meal to keep.
//! - A snail or a shell that stands for one of a mod of Forge in a world of Minecraft 1.7.10
//!   (`[forge.entities]` of `mod.toml`, API 0.4.193) keeps the meals and the clicks it had there.
//!
//! The empty shell is a thing, not a mob (`like = "minecraft:interaction"`, API 0.4.68): the same
//! handlers get it, with health 0. It turns its opening to the nearest player in survival within
//! eight blocks (the model's variable `aim`), counts right clicks (kept with it) and wobbles at
//! left clicks, which do it no harm.
//!
//! `config/snails.toml`: `food = "minecraft:sweet_berries"`, `hide_ticks = 100`.

wit_bindgen::generate!({
    path: "../../wit",
    inline: "
        package mods:snails;
        world snails {
            include tachyon:api/mob-mod@0.4.0;
            include tachyon:api/entity-menu-mod@0.4.0;
            include tachyon:api/old-entity-mod@0.4.0;
        }
    ",
    world: "mods:snails/snails",
    generate_all,
});

use std::cell::{Cell, RefCell};

use exports::tachyon::api::entity_menu_handler::{Guest as MenuGuest, MenuPress};
use exports::tachyon::api::handler::Guest;
use exports::tachyon::api::mob_handler::{
    Arrival, Click, Death, Guest as MobGuest, Hit, Mob, Reaction,
};
use exports::tachyon::api::old_entity_handler::{Guest as OldEntityGuest, OldEntity};
use tachyon::api::commands::{
    ArgumentKind, ArgumentValue, CommandNode, CommandSpec, Invocation, register, reply,
};
use tachyon::api::events::{Event, Outcome};
use tachyon::api::inventory::{self, Owner};
use tachyon::api::machines::Picture;
use tachyon::api::types::{
    BlockPos, ConfigEntry, ConfigValue, Direction, GameMode, ItemStack, Text, Vec3,
};
use tachyon::api::{entities, entity_menus, game, mobs, world};

const KIND: &str = "snails:snail";
const SHELL: &str = "snails:shell";
const PACK: &str = "snails:pack";
/// The slot of the pack that is a picture.
const WISH: u32 = 4;

thread_local! {
    static FOOD: RefCell<String> = RefCell::new("minecraft:sweet_berries".into());
    static HIDE_TICKS: Cell<i64> = const { Cell::new(100) };
}

/// A number kept with a snail.
fn number(uuid: &str, key: &str) -> Option<i64> {
    let bytes = mobs::get_data(uuid, key)?;
    bytes.try_into().ok().map(i64::from_le_bytes)
}

fn set_number(uuid: &str, key: &str, value: i64) {
    let _ = mobs::set_data(uuid, key, &value.to_le_bytes());
}

/// A whole number in what Forge saved, which comes as the text of NBT: 5 of `{Clicks:5,Color:2b}`. A mod
/// with more to read takes `tachyon_sdk::snbt` of the SDK.
fn old_number(data: &str, key: &str) -> Option<i64> {
    let fields = data.trim_matches(['{', '}']).split(',');
    let mut fields = fields.filter_map(|field| field.split_once(':'));
    let (_, value) = fields.find(|(name, _)| *name == key)?;
    value.trim_end_matches(char::is_alphabetic).parse().ok()
}

fn friend(uuid: &str) -> Option<String> {
    String::from_utf8(mobs::get_data(uuid, "friend")?).ok()
}

/// Where a shell's opening looks at `to`, in degrees of the game's yaw from its own.
fn aim(shell: &Mob, to: Vec3) -> f32 {
    let (dx, dz) = (to.x - shell.position.x, to.z - shell.position.z);
    let yaw = dz.atan2(dx).to_degrees() as f32 - 90.0;
    (yaw - shell.rotation.yaw + 540.0).rem_euclid(360.0) - 180.0
}

fn distance(a: Vec3, b: Vec3) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

fn hide(uuid: &str) {
    set_number(uuid, "hidden_until", world::game_time() + HIDE_TICKS.get());
    mobs::set_goals(uuid, false);
    mobs::stop(uuid);
    mobs::set_variable(uuid, "hidden", 1.0);
    mobs::play(uuid, "hide");
}

fn come_out(uuid: &str) {
    mobs::remove_data(uuid, "hidden_until");
    mobs::set_goals(uuid, true);
    mobs::set_variable(uuid, "hidden", 0.0);
    mobs::play(uuid, "peek");
}

/// Whether a player told it to stay, with the button of its pack.
fn stays(uuid: &str) -> bool {
    entity_menus::value(uuid, PACK, "stay") == Some(1)
}

/// How much bone meal a player told it to keep, with the picture in its pack.
fn keeps(uuid: &str) -> i64 {
    entity_menus::picture_at(uuid, PACK, WISH).map_or(0, |wish| wish.amount)
}

/// Uses the bone meal of the pack on the block under the snail.
fn fertilize(snail: &Mob) {
    let slots = entity_menus::contents(&snail.uuid, PACK).unwrap_or_default();
    let Some(first) = slots.into_iter().find(|slot| slot.index == 0) else {
        return;
    };
    let meal = first.item;
    if meal.item != "minecraft:bone_meal" || i64::from(meal.count) <= keeps(&snail.uuid) {
        return;
    }
    let under = BlockPos {
        x: snail.position.x.floor() as i32,
        y: (snail.position.y - 0.5).floor() as i32,
        z: snail.position.z.floor() as i32,
    };
    if let Ok(Some(left)) = world::use_item(&snail.dimension, under, Direction::Up, &meal) {
        let _ = entity_menus::set_slot(&snail.uuid, PACK, 0, &left);
    }
}

/// Tells snails how much bone meal to keep.
fn keep(snails: &[Mob], count: i32) -> Result<i32, String> {
    let wish = (count > 0).then(|| Picture {
        item: Some(ItemStack {
            item: "minecraft:bone_meal".into(),
            count: 1,
            components: String::new(),
        }),
        fluid: None,
        amount: count.into(),
    });
    for snail in snails {
        entity_menus::set_pictures(&snail.uuid, PACK, &[(WISH, wish.clone())])?;
    }
    let kept: i64 = snails.iter().map(|snail| keeps(&snail.uuid)).sum();
    reply(&Text::Plain(format!("Snails keep {kept} bone meal")));
    Ok(kept as i32)
}

/// Keeps near the friend without stepping on their feet.
fn follow(snail: &Mob, friend: &str) {
    let Some(player) = entities::get(friend) else {
        return;
    };
    let away = distance(snail.position, player.position);
    if player.dimension != snail.dimension || away > 24.0 {
        return;
    }
    if away > 4.0 {
        mobs::walk_to_entity(&snail.uuid, friend, 1.5);
    } else if away < 2.5 && snail.walking {
        mobs::stop(&snail.uuid);
    }
    mobs::look_at_entity(&snail.uuid, friend);
}

struct Snails;

impl MobGuest for Snails {
    fn appeared(snails: Vec<Arrival>) {
        for arrival in snails.iter().filter(|a| a.fresh) {
            // Shells differ: the model script shows stripes where this is 1.
            let striped = arrival.mob.uuid.bytes().map(u32::from).sum::<u32>() % 2;
            mobs::set_variable(&arrival.mob.uuid, "striped", striped as f32);
        }
    }

    fn tick(snails: Vec<Mob>) {
        let now = world::game_time();
        for shell in snails.iter().filter(|m| m.kind == SHELL) {
            if let Some(player) = mobs::nearest_player(&shell.uuid, 8.0, false) {
                mobs::set_variable(&shell.uuid, "aim", aim(shell, player.position));
            }
        }
        for snail in snails.iter().filter(|m| m.kind == KIND) {
            // Its turn comes every 10 ticks (`tick` in mod.toml), not at a round time.
            if now % 100 < 10 {
                fertilize(snail);
            }
            match number(&snail.uuid, "hidden_until") {
                Some(until) if now >= until => come_out(&snail.uuid),
                Some(_) => {}
                None => {
                    if let Some(friend) = friend(&snail.uuid).filter(|_| !stays(&snail.uuid)) {
                        follow(snail, &friend);
                    }
                }
            }
        }
    }

    fn hurt(hit: Hit) -> f32 {
        let uuid = &hit.mob.uuid;
        if hit.mob.kind == SHELL {
            mobs::play(uuid, "knock");
            return 0.0;
        }
        let hidden = number(uuid, "hidden_until").is_some();
        hide(uuid);
        if hidden { hit.amount / 4.0 } else { hit.amount }
    }

    fn interact(click: Click) -> Reaction {
        let uuid = &click.mob.uuid;
        if click.mob.kind == SHELL {
            let clicks = number(uuid, "clicks").unwrap_or(0) + 1;
            set_number(uuid, "clicks", clicks);
            let text = Text::Plain(format!("The shell was clicked {clicks} times"));
            game::send_action_bar(&click.player.uuid, &text);
            return Reaction::Done;
        }
        if click.item.count == 0 {
            return match entity_menus::open(&click.player.uuid, uuid, PACK) {
                true => Reaction::Done,
                false => Reaction::Pass,
            };
        }
        if FOOD.with_borrow(|food| click.item.item != *food) {
            return Reaction::Pass;
        }
        if click.player.game_mode != GameMode::Creative {
            let eater = Owner::Entity(click.player.uuid.clone());
            inventory::take(&eater, &click.item.item, 1);
        }
        let _ = mobs::set_data(uuid, "friend", click.player.uuid.as_bytes());
        let meals = number(uuid, "meals").unwrap_or(0) + 1;
        set_number(uuid, "meals", meals);
        if meals % 3 == 0 {
            let slime = ItemStack {
                item: "minecraft:slime_ball".into(),
                count: 1,
                components: String::new(),
            };
            let _ = world::drop_item(&click.mob.dimension, click.mob.position, &slime);
        }
        mobs::play(uuid, "eat");
        let above = Vec3 {
            y: click.mob.position.y + 0.8,
            ..click.mob.position
        };
        let spread = Vec3 {
            x: 0.2,
            y: 0.2,
            z: 0.2,
        };
        let heart = "minecraft:heart";
        let _ = world::spawn_particles(&click.mob.dimension, above, heart, spread, 0.0, 3);
        Reaction::Done
    }

    fn died(death: Death) {
        if let Some(friend) = friend(&death.mob.uuid) {
            let text = Text::Plain("Your snail is gone".into());
            game::send_action_bar(&friend, &text);
        }
    }
}

impl OldEntityGuest for Snails {
    /// They stand in the world already, and `appeared` comes after this.
    fn renew(entities: Vec<OldEntity>) -> Vec<bool> {
        let read = entities.iter().map(|old| {
            let (here, there) = match old.entity.kind.as_str() {
                SHELL => ("clicks", "Clicks"),
                KIND => ("meals", "Meals"),
                // The ball of slime has all that was worth keeping.
                _ => return true,
            };
            let number = old_number(&old.data, there);
            if let Some(number) = number {
                set_number(&old.entity.uuid, here, number);
            }
            // What says nothing to this version waits for another.
            number.is_some()
        });
        read.collect()
    }
}

impl MenuGuest for Snails {
    /// The button has switched `stay` already.
    fn pressed(press: MenuPress) {
        if stays(&press.entity) {
            mobs::stop(&press.entity);
            mobs::play(&press.entity, "eat");
        }
    }
}

impl Guest for Snails {
    fn init(config: Vec<ConfigEntry>) -> Result<(), String> {
        for entry in config {
            match (entry.key.as_str(), entry.value) {
                ("food", ConfigValue::Text(food)) => FOOD.set(food),
                ("hide_ticks", ConfigValue::Integer(ticks)) => HIDE_TICKS.set(ticks),
                _ => {}
            }
        }
        let node = |parent, name: &str, argument, executes| CommandNode {
            parent,
            name: name.into(),
            argument,
            executes,
            permission: 0,
            suggestions: Vec::new(),
        };
        register(&CommandSpec {
            nodes: vec![
                node(None, "snails", None, true),
                node(Some(0), "keep", None, false),
                node(Some(1), "count", Some(ArgumentKind::Integer), true),
            ],
            description: "Counts the loaded snails and shells, or tells snails what to keep".into(),
        })
    }

    fn handle(_: Event) -> Outcome {
        Outcome::Pass
    }

    fn command(invocation: Invocation) -> Result<i32, String> {
        let snails = mobs::loaded(KIND);
        let count = invocation.arguments.iter().find_map(|a| match a.value {
            ArgumentValue::Integer(n) => Some(n),
            _ => None,
        });
        if let Some(count) = count {
            return keep(&snails, count);
        }
        let friends = snails.iter().filter(|s| friend(&s.uuid).is_some()).count();
        let hidden = snails
            .iter()
            .filter(|s| mobs::variable(&s.uuid, "hidden") == Some(1.0))
            .count();
        let shells = mobs::loaded(SHELL);
        let clicks: i64 = shells
            .iter()
            .filter_map(|s| number(&s.uuid, "clicks"))
            .sum();
        reply(&Text::Plain(format!(
            "Snails: {}, with a friend: {friends}, hidden: {hidden}, shells: {}, clicked: {clicks}",
            snails.len(),
            shells.len()
        )));
        Ok(snails.len() as i32)
    }
}

export!(Snails);
