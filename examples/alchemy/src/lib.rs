//! Alchemy: effects, potions, an attribute and a damage type of the mod's own (API 0.4.17). Most of
//! it is in mod.toml and data/; this code brings players back when `recall` ends and lets the
//! attribute `cold_guard` hold off the cold.

use tachyon_sdk::prelude::*;

const RECALL: &str = "alchemy:recall";
const COLD: &str = "alchemy:chill";
const COLD_GUARD: &str = "alchemy:cold_guard";

/// Where a player comes back to. It has to outlive a restart, as the effect does.
fn key(player: &str) -> String {
    format!("recall/{player}")
}

fn remember(entity: &Entity) {
    let Vec3 { x, y, z } = entity.position;
    let place = format!("{} {x} {y} {z}", entity.dimension);
    storage::set(&key(&entity.uuid), place.as_bytes());
}

fn remembered(player: &str) -> Option<(String, Vec3)> {
    let place = String::from_utf8(storage::get(&key(player))?).ok()?;
    let mut parts = place.split(' ');
    let dimension = parts.next()?.to_owned();
    let mut number = || parts.next()?.parse().ok();
    Some((dimension, Vec3::new(number()?, number()?, number()?)))
}

fn flash(dimension: &str, at: Vec3) {
    let middle = Vec3::new(at.x, at.y + 1.0, at.z);
    let wide = Vec3::new(0.3, 0.6, 0.3);
    let _ = world::spawn_particles(dimension, middle, "minecraft:portal", wide, 0.3, 40);
    let sound = "minecraft:entity.enderman.teleport";
    world::play_sound(dimension, at, sound, "player", 1.0, 1.0);
}

struct Alchemy;

impl Mod for Alchemy {
    fn start(_: Config) -> Result<Self, String> {
        let players = Filter {
            blocks: Vec::new(),
            items: Vec::new(),
            entities: vec!["minecraft:player".into()],
        };
        subscribe_filtered(EventKind::EntityDamage, &players);
        Ok(Self)
    }

    fn event(&mut self, event: Event) -> Outcome {
        let Event::EntityDamage(hit) = event else {
            return Outcome::Pass;
        };
        if hit.cause != COLD {
            return Outcome::Pass;
        }
        match entities::attribute(&hit.victim.uuid, COLD_GUARD) {
            Some(guard) if guard.value >= 1.0 => Outcome::Cancel,
            Some(guard) if guard.value > 0.0 => {
                Outcome::SetDamage(hit.amount * (1.0 - guard.value as f32))
            }
            _ => Outcome::Pass,
        }
    }
}

impl Effects for Alchemy {
    /// Only `recall` has `code = true`. A second potion makes the new place the one to return to.
    fn on_effects(&mut self, moments: Vec<EffectMoment>) {
        for moment in moments {
            let entity = &moment.entity;
            if moment.effect != RECALL || entity.player.is_none() {
                continue;
            }
            match moment.stage {
                EffectStage::Started => remember(entity),
                EffectStage::Acted => {}
                EffectStage::Ended => {
                    let Some((dimension, place)) = remembered(&entity.uuid) else {
                        continue;
                    };
                    storage::remove(&key(&entity.uuid));
                    flash(&entity.dimension, entity.position);
                    if entities::teleport(&entity.uuid, &dimension, place, None) {
                        flash(&dimension, place);
                    }
                }
            }
        }
    }
}

tachyon_sdk::run!(Alchemy, effects);
