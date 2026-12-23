//! Gear: items that do something (API 0.4.8). The engine holds the wand in use, keeps the charges,
//! opens the backpack and has the slots for rings (see mod.toml); this code says what a shot, a
//! hit and a sunny day do. What players wear in the slots shows on them without code (API 0.4.20);
//! `/ears` gives the layer `gear:ears` and takes it away; `/twitch` plays `twitch` in its script
//! with `mobs::play`, as for a mob's model (API 0.4.108). The right button with a stack on the
//! backpack, or with the backpack on a stack, stuffs it, as the bundles of the game (`stacking`, API
//! 0.4.157). An ice shard melts where it lies (`expiry`, API 0.4.232).

use tachyon_sdk::api::inventory::{Owner, Slot};
use tachyon_sdk::prelude::*;

const WAND: &str = "gear:wand";
const VEST: &str = "gear:vest";
const BACKPACK: &str = "gear:backpack";
/// The slot of the backpack's filter, after its 27.
const FILTER: i32 = 27;
const STASH: &str = "gear:stash";
const RING: &str = "gear:speed_ring";
const HAT: &str = "gear:top_hat";
const EARS: &str = "gear:ears";
const ICE: &str = "gear:ice_shard";
/// `lifespan` of the ice in mod.toml.
const ICE_LASTS: u32 = 40;

/// The chest among the slots of `/item`, and what the mouse carries.
const CHEST: i32 = 102;
const CURSOR: i32 = 499;
/// `max` of the wand's charge in mod.toml.
const WAND_CHARGE: i32 = 100;
/// Ticks of holding before the wand shoots, and after which it gets no stronger.
const DRAWN: u32 = 10;
const FULL: u32 = 30;
/// Charge of the wand for a shot and for a hit.
const SHOT: u32 = 10;
const HIT: u32 = 5;
/// How far it shoots.
const RANGE: f64 = 24.0;
/// Charge of the vest for a point of damage.
const PER_POINT: f32 = 20.0;
/// Charge the sun gives the vest in a second, and the vest gives the wand in half of one.
const SUN: i32 = 10;
const GIVEN: i32 = 2;

struct Gear {
    /// The damage type of shots.
    cause: String,
}

fn owner(uuid: &str) -> Owner {
    Owner::Entity(uuid.to_owned())
}

/// Where a player looks, one block long.
fn look(rotation: Rotation) -> Vec3 {
    let yaw = f64::from(rotation.yaw).to_radians();
    let pitch = f64::from(rotation.pitch).to_radians();
    Vec3::new(
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    )
}

fn along(from: Vec3, way: Vec3, far: f64) -> Vec3 {
    Vec3::new(
        from.x + way.x * far,
        from.y + way.y * far,
        from.z + way.z * far,
    )
}

/// How far along the ray something living is that the ray touches.
fn met(from: Vec3, way: Vec3, entity: &Entity) -> Option<f64> {
    entity.health?;
    let middle = Vec3::new(
        entity.position.x,
        entity.position.y + 0.8,
        entity.position.z,
    );
    let far =
        (middle.x - from.x) * way.x + (middle.y - from.y) * way.y + (middle.z - from.z) * way.z;
    (far > 0.0 && along(from, way, far).distance(middle) < 1.0).then_some(far)
}

impl Gear {
    fn shoot(&self, item: &ItemUse) {
        let player = &item.player;
        let dimension = &player.dimension;
        let eyes = along(player.position, Vec3::new(0.0, 1.62, 0.0), 1.0);
        let way = look(player.rotation);
        let end = along(eyes, way, RANGE);
        let wall = world::raycast(dimension, eyes, end, false);
        let wall = wall.map_or(RANGE, |hit| eyes.distance(hit.point));
        let corner = |pick: fn(f64, f64) -> f64, more: f64| {
            let at = |a, b| pick(a, b) + more;
            Vec3::new(at(eyes.x, end.x), at(eyes.y, end.y), at(eyes.z, end.z))
        };
        let near = entities::in_box(
            dimension,
            corner(f64::min, -2.0),
            corner(f64::max, 2.0),
            &[],
        );
        let targets = near.iter().filter(|e| e.uuid != player.uuid);
        let target = targets
            .filter_map(|e| Some((met(eyes, way, e)?, e)))
            .filter(|(far, _)| *far < wall)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let far = target.map_or(wall, |(far, _)| far);
        let still = Vec3::new(0.0, 0.0, 0.0);
        for step in 1..=far as u32 {
            let at = along(eyes, way, f64::from(step));
            let _ = world::spawn_particles(dimension, at, "minecraft:witch", still, 0.0, 1);
        }
        let sound = "minecraft:entity.illusioner.cast_spell";
        world::play_sound(dimension, eyes, sound, "player", 1.0, 1.4);
        if let Some((_, target)) = target {
            let amount = 2.0 + item.ticks.min(FULL) as f32 / 5.0;
            let hurt = entities::damage(&target.uuid, amount, &self.cause, Some(&player.uuid));
            if let Err(e) = hurt {
                warn!("the wand does no damage: {e}");
            }
        }
    }
}

impl Mod for Gear {
    fn start(config: Config) -> Result<Self, String> {
        // All damage to players, to find the ones who wear a vest.
        let players = Filter {
            blocks: Vec::new(),
            items: Vec::new(),
            entities: vec!["minecraft:player".into()],
        };
        subscribe_filtered(EventKind::EntityDamage, &players);
        let worn = Filter {
            blocks: Vec::new(),
            items: vec![BACKPACK.into(), RING.into(), HAT.into()],
            entities: Vec::new(),
        };
        happenings::watch_filtered(HappeningKind::EquipmentChanged, &worn);
        subscribe(&[EventKind::ServerStarted]);
        Command::new("backpack", "Opens the backpack you wear")
            .runs()
            .register()?;
        Command::new("ears", "Gives you fox ears, or takes them away")
            .runs()
            .register()?;
        Command::new("twitch", "Twitches your fox ears")
            .runs()
            .register()?;
        Command::new(
            "stash",
            "Opens your stash; `/stash count` says how much lies there",
        )
        .runs()
        .then(literal("count").runs())
        .register()?;
        Ok(Self {
            cause: config.text("damage_type", "minecraft:indirect_magic"),
        })
    }

    /// The vest takes half of a hit, as far as its charge goes.
    fn event(&mut self, event: Event) -> Outcome {
        let hit = match event {
            Event::EntityDamage(hit) => hit,
            Event::ServerStarted => {
                // Only now there is a world to watch.
                if let Err(why) = lying::watch_expiring(&[ICE.into()]) {
                    warn!("the ice will not melt well: {why}");
                }
                return Outcome::Pass;
            }
            _ => return Outcome::Pass,
        };
        let wearer = owner(&hit.victim.uuid);
        let worn = inventory::get(&wearer, CHEST).is_some_and(|item| item.item == VEST);
        if !worn || hit.amount <= 0.0 {
            return Outcome::Pass;
        }
        let wanted = (hit.amount / 2.0 * PER_POINT).ceil() as i32;
        let spent = -items::add_charge(&wearer, CHEST, -wanted);
        match spent {
            0 => Outcome::Pass,
            _ => Outcome::SetDamage(hit.amount - spent as f32 / PER_POINT),
        }
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        if call.command == "ears" {
            let player = call.player.ok_or("only players have ears")?;
            let has = game::player_layers(&player.uuid).iter().any(|l| l == EARS);
            game::show_layer(&player.uuid, EARS, !has)?;
            let said = if has {
                "message.gear.ears_off"
            } else {
                "message.gear.ears_on"
            };
            reply(&Styled::translated(said, &[]).into());
            return Ok(1);
        }
        if call.command == "twitch" {
            // The input `twitch` of the ears' script counts the seconds since this (API 0.4.108).
            let player = call.player.ok_or("only players have ears")?;
            return Ok(i32::from(mobs::play(&player.uuid, "twitch")));
        }
        if call.command == "stash" {
            let player = call.player.as_ref().ok_or("only players have a stash")?;
            if call.has("count") {
                let slots = machines::player_menu_contents(&player.uuid, STASH).unwrap_or_default();
                let count: u32 = slots.iter().map(|slot| slot.item.count).sum();
                reply(&Styled::new(&format!("The stash holds {count}")).into());
                return Ok(count as i32);
            }
            return Ok(i32::from(machines::open_player_menu(&player.uuid, STASH)));
        }
        let player = call.player.ok_or("only players wear backpacks")?;
        let worn = items::worn(&player.uuid);
        let Some(backpack) = worn.iter().find(|slot| slot.item.item == BACKPACK) else {
            reply(&Styled::translated("message.gear.no_backpack", &[]).into());
            return Ok(0);
        };
        items::open(&player.uuid, backpack.index)?;
        Ok(1)
    }
}

impl Items for Gear {
    /// An empty wand is not even raised. The backpack opens by itself.
    fn item_used(&mut self, item: ItemUse) -> ItemReaction {
        if item.item.item != WAND || item.charge >= SHOT {
            return ItemReaction::Pass;
        }
        let text = Styled::translated("message.gear.empty", &[]).color("red");
        game::send_action_bar(&item.player.uuid, &text.into());
        ItemReaction::Refuse
    }

    fn item_held(&mut self, item: ItemUse) -> bool {
        let player = &item.player;
        let hand = along(player.position, Vec3::new(0.0, 1.2, 0.0), 1.0);
        let wide = Vec3::new(0.3, 0.3, 0.3);
        let count = 1 + item.ticks.min(FULL) / 5;
        let _ =
            world::spawn_particles(&player.dimension, hand, "minecraft:witch", wide, 0.0, count);
        true
    }

    fn item_ended(&mut self, item: ItemUse, ending: Ending) {
        if ending != Ending::Released || item.ticks < DRAWN {
            return;
        }
        let uuid = &item.player.uuid;
        items::add_charge(&owner(uuid), item.index, -(SHOT as i32));
        if let Err(e) = items::set_cooldown(uuid, WAND, 10) {
            warn!("{e}");
        }
        self.shoot(&item);
    }

    /// A hit with a charged wand hurts more.
    fn item_hit(&mut self, strike: Strike) -> f32 {
        if strike.item.item != WAND || strike.charge < HIT {
            return strike.amount;
        }
        let attacker = owner(&strike.attacker.uuid);
        items::add_charge(&attacker, strike.index, -(HIT as i32));
        strike.amount + 4.0
    }

    fn tick_items(&mut self, carried: Vec<Carried>) {
        for item in carried {
            let wearer = owner(&item.player);
            if item.item.item == VEST {
                let Some(player) = game::get_player(&item.player) else {
                    continue;
                };
                let head = player.position.block().offset(0, 1, 0);
                let light = world::light(&player.dimension, head);
                // What the sky gives now, not what it would give at noon.
                if light.is_some_and(|l| l.sky == 15 && l.brightness >= 12 && l.block < 12) {
                    items::add_charge(&wearer, item.index, SUN);
                }
            } else if item.item.item == WAND && item.charge < WAND_CHARGE as u32 {
                let vest = inventory::get(&wearer, CHEST);
                if vest.is_some_and(|vest| vest.item == VEST) {
                    let wanted = GIVEN.min(WAND_CHARGE - item.charge as i32);
                    let given = -items::add_charge(&wearer, CHEST, -wanted);
                    items::add_charge(&wearer, item.index, given);
                }
            }
        }
    }

    /// "sort" of the backpack; "order" switches its number `order` by itself.
    fn item_pressed(&mut self, press: ItemPress) {
        if press.button != "sort" {
            return;
        }
        let wearer = owner(&press.player.uuid);
        let Some(mut inside) = items::contents(&wearer, press.index) else {
            return;
        };
        // The filter is a picture: it stays where it is.
        let first = inside.iter().find(|slot| slot.index == FILTER);
        let first = first.map(|slot| slot.item.item.clone());
        inside.retain(|slot| slot.index != FILTER);
        let by_count = items::value(&wearer, press.index, "order") == Some(1);
        inside.sort_by(|a, b| {
            let later = |slot: &Slot| first.as_ref() != Some(&slot.item.item);
            let name = a.item.item.cmp(&b.item.item);
            let count = b.item.count.cmp(&a.item.count);
            let order = if by_count {
                count.then(name)
            } else {
                name.then(count)
            };
            later(a).cmp(&later(b)).then(order)
        });
        let nothing = ItemStack::empty();
        for slot in &inside {
            let _ = items::set_content(&wearer, press.index, slot.index, &nothing);
        }
        for slot in inside {
            // Equal stacks become one, so there is always room.
            let _ = items::insert(&wearer, press.index, &slot.item);
        }
    }
}

impl Happenings for Gear {
    /// The engine is silent when something goes into the extra slots.
    fn happened(&mut self, happening: Happening) -> Verdict {
        if let Happening::EquipmentChanged(change) = happening
            && change.slot.starts_with("worn.")
            && !change.after.is_empty()
        {
            let sound = match change.after.item.as_str() {
                BACKPACK => "minecraft:item.armor.equip_leather",
                _ => "minecraft:item.armor.equip_gold",
            };
            let wearer = change.wearer;
            world::play_sound(
                &wearer.dimension,
                wearer.position,
                sound,
                "player",
                1.0,
                1.0,
            );
        }
        Verdict::Pass
    }
}

impl Stacking for Gear {
    /// The stack goes into the backpack as far as there is room, the mouse or the slot keeps the rest.
    fn stack_clicked(&mut self, click: StackClick) -> Option<Stacked> {
        let (bag, stack) = match click.by_held {
            true => (&click.held, &click.there),
            false => (&click.there, &click.held),
        };
        if bag.item != BACKPACK || !click.secondary || stack.is_empty() {
            return None;
        }
        let wearer = owner(&click.player);
        let index = if click.by_held { CURSOR } else { click.index? };
        let left = items::insert(&wearer, index, stack).ok()?;
        let bag = inventory::get(&wearer, index)?;
        let rest = stack.with_count(left);
        let sound = match left < stack.count {
            true => "minecraft:item.bundle.insert",
            false => "minecraft:item.bundle.insert_fail",
        };
        if let Some(player) = game::get_player(&click.player) {
            let at = player.position;
            world::play_sound(&player.dimension, at, sound, "player", 0.8, 1.0);
        }
        Some(match click.by_held {
            true => Stacked {
                held: bag,
                there: rest,
            },
            false => Stacked {
                held: rest,
                there: bag,
            },
        })
    }
}

impl Expiry for Gear {
    /// The ice melts, one after another: those that are left lie on, and the last leaves water.
    fn things_expire(&mut self, things: Vec<LyingThing>) -> Vec<u32> {
        let melts = |ice: LyingThing| {
            if ice.item.count > 1 && entities::take_item(&ice.uuid, 1, false).is_some() {
                return ICE_LASTS;
            }
            let at = ice.position.block();
            if world::get_block(&ice.dimension, at).as_deref() == Some("minecraft:air") {
                let _ = world::set_block(&ice.dimension, at, "minecraft:water");
            }
            0
        };
        things.into_iter().map(melts).collect()
    }
}

tachyon_sdk::run!(Gear, items, happenings, stacking, expiry);
