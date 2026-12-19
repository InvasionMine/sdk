//! Wyrm: a mob made of several boxes (API 0.4.187, the world `mob-mod`), as the long beasts and the
//! bosses of Forge mods with `PartEntity`. `mod.toml` declares its parts (`[[entities.parts]]`):
//! a head that turns with its look, a back, a rear and a tail. Blows, arrows, blasts and clicks
//! on any of them reach the wyrm; the head takes twice the damage and the tail half by `damage` in
//! `mod.toml`, before `hurt` hears of the hit. The code here does what `mod.toml` cannot:
//!
//! - Every other tick it swings the rear and the tail from side to side (`mobs.set-part`), more
//!   while the wyrm walks, and tells the model how far (`sway`), so that the picture and the boxes
//!   move together.
//! - A hit on the head makes it flinch (`mobs.hit-part` says which part was struck); a hit on the
//!   tail makes it turn on whoever struck.
//! - A click on its head with rotten flesh feeds it: it heals and lets the player be.
//! - It shows a boss bar.
//! - `/wyrm` tells where the parts of the nearest wyrm are (`mobs.part-boxes`).

wit_bindgen::generate!({
    path: "../../wit",
    world: "mob-mod",
    generate_all,
});

use exports::tachyon::api::handler::Guest;
use exports::tachyon::api::mob_handler::{
    Arrival, Click, Death, Guest as MobGuest, Hit, Mob, Reaction,
};
use tachyon::api::commands::{CommandNode, CommandSpec, Invocation, register, reply};
use tachyon::api::entities;
use tachyon::api::events::{Event, Outcome};
use tachyon::api::inventory::{self, Owner};
use tachyon::api::mobs::{self, BossBar, MobPart, PartTurn};
use tachyon::api::types::{ConfigEntry, GameMode, Text, Vec3};

const KIND: &str = "wyrm:wyrm";

/// Where the rear and the tail hang behind the wyrm, as `mod.toml` has them: x to its left, y up,
/// z forward, with width and height.
const REAR: (f64, f64, f32, f32) = (-2.0, 0.0, 0.8, 0.7);
const TAIL: (f64, f64, f32, f32) = (-2.8, 0.0, 0.6, 0.5);

/// How far the tail swings to the left now, in blocks.
fn sway(wyrm: &Mob) -> f64 {
    let reach = if wyrm.walking { 0.5 } else { 0.15 };
    (f64::from(wyrm.age) * 0.2).sin() * reach
}

/// A part `side` blocks to the wyrm's left of where `mod.toml` has it.
fn swung((z, y, width, height): (f64, f64, f32, f32), side: f64) -> MobPart {
    MobPart {
        at: Vec3 { x: side, y, z },
        turn: PartTurn::Body,
        width,
        height,
    }
}

struct Wyrms;

impl MobGuest for Wyrms {
    fn appeared(wyrms: Vec<Arrival>) {
        for arrival in wyrms.iter().filter(|a| a.fresh) {
            // The bar is kept with the wyrm, so only a new one needs it.
            let bar = BossBar {
                color: 3,
                notches: 1,
                darken_sky: false,
                boss_music: false,
                fog: false,
                progress: None,
            };
            mobs::set_boss_bar(&arrival.mob.uuid, Some(bar));
        }
    }

    fn tick(wyrms: Vec<Mob>) {
        for wyrm in &wyrms {
            let side = sway(wyrm);
            // The rear follows the tail at half its swing.
            mobs::set_part(&wyrm.uuid, "rear", Some(swung(REAR, side * 0.4)));
            mobs::set_part(&wyrm.uuid, "tail", Some(swung(TAIL, side)));
            mobs::set_variable(&wyrm.uuid, "sway", side as f32);
        }
    }

    fn hurt(hit: Hit) -> f32 {
        let uuid = &hit.mob.uuid;
        // The damage has the part's share already: twice for the head, half for the tail.
        match mobs::hit_part(uuid).as_deref() {
            Some("head") => {
                mobs::play(uuid, "flinch");
            }
            Some("tail") => {
                if let Some(attacker) = &hit.attacker {
                    mobs::set_target(uuid, Some(attacker.uuid.as_str()));
                    mobs::look_at_entity(uuid, &attacker.uuid);
                }
            }
            _ => {}
        }
        hit.amount
    }

    fn interact(click: Click) -> Reaction {
        let uuid = &click.mob.uuid;
        let fed = click.item.item == "minecraft:rotten_flesh";
        if !fed || mobs::hit_part(uuid).as_deref() != Some("head") {
            return Reaction::Pass;
        }
        if click.player.game_mode != GameMode::Creative {
            inventory::take(
                &Owner::Entity(click.player.uuid.clone()),
                &click.item.item,
                1,
            );
        }
        let health = (click.mob.health + 10.0).min(click.mob.max_health);
        let _ = entities::set_health(uuid, health);
        if click.mob.target.as_deref() == Some(click.player.uuid.as_str()) {
            mobs::set_target(uuid, None);
        }
        mobs::play(uuid, "chomp");
        Reaction::Done
    }

    fn died(_: Death) {}
}

impl Guest for Wyrms {
    fn init(_: Vec<ConfigEntry>) -> Result<(), String> {
        register(&CommandSpec {
            nodes: vec![CommandNode {
                parent: None,
                name: "wyrm".into(),
                argument: None,
                executes: true,
                permission: 0,
                suggestions: Vec::new(),
            }],
            description: "Tells where the parts of the nearest wyrm are".into(),
        })
    }

    fn handle(_: Event) -> Outcome {
        Outcome::Pass
    }

    fn command(call: Invocation) -> Result<i32, String> {
        let here = call.position;
        let far = |m: &&Mob| {
            let (x, y, z) = (
                m.position.x - here.x,
                m.position.y - here.y,
                m.position.z - here.z,
            );
            x * x + y * y + z * z
        };
        let wyrms = mobs::loaded(KIND);
        let Some(nearest) = wyrms.iter().min_by(|a, b| far(a).total_cmp(&far(b))) else {
            reply(&Text::Plain("No wyrm is loaded".into()));
            return Ok(0);
        };
        let at = nearest.position;
        let mut lines = vec![format!("Wyrm at {:.1} {:.1} {:.1}:", at.x, at.y, at.z)];
        let boxes = mobs::part_boxes(&nearest.uuid);
        for b in &boxes {
            lines.push(format!(
                "  {}: {:.1} {:.1} {:.1} to {:.1} {:.1} {:.1}",
                b.name, b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z
            ));
        }
        reply(&Text::Plain(lines.join("\n")));
        Ok(boxes.len() as i32)
    }
}

export!(Wyrms);
