//! Drake: a mount that flies the mod's own way (API 0.4.269), as the dragons of Forge mods that write their own
//! `travel`. Three things make it:
//!
//! - `steered = "code"` in `mod.toml`: a click asks the mod, the server half puts the player on the drake
//!   (`riding::ride`) and seats it on the saddle as the one who steers (`riding::set_seat`).
//! - The game moves a mount on the client of its rider, and so does [`Steers`] in the client half: before every tick
//!   it says where the drake looks, how fast it is and whether it walks or flies. The engine moves it, stops it at
//!   blocks and tells the server.
//! - What of its look goes on by itself, wings that spread and beat, the client half works out for every drake in
//!   sight (`mobs::set_variables`); the server tells only whether one flies. The model draws both between ticks, since
//!   `smooth` in `mod.toml` names them.
//!
//! Keys: forward goes where the player looks, jump goes up, sprint goes faster; on the ground it walks.

use std::collections::HashMap;

use tachyon_sdk::api::mobs::{self, Mob};
use tachyon_sdk::api::riding::{self, Seat};
use tachyon_sdk::prelude::*;

const KIND: &str = "drake:drake";
/// The saddle, from the feet of the drake: to its left, up and forward. A player's feet are 0.6 lower.
const SADDLE: Vec3 = Vec3 {
    x: 0.0,
    y: 1.55,
    z: -0.05,
};
/// What of its speed is left in the air after a tick, as with a happy ghast.
const AIR: Vec3 = Vec3 {
    x: 0.91,
    y: 0.91,
    z: 0.91,
};

/// The wings of a drake as this client shows them.
#[derive(Default)]
struct Wings {
    /// 0 folded, 1 spread.
    spread: f32,
    /// How far the beat is, in radians. It goes on and on: a number that is drawn between ticks must not jump back.
    flap: f32,
}

#[derive(Default)]
struct Drakes {
    wings: HashMap<String, Wings>,
}

impl Mod for Drakes {
    fn start(_: Config) -> Result<Self, String> {
        if current_side() == Side::Client {
            subscribe(&[EventKind::Tick]);
        }
        Ok(Self::default())
    }

    fn event(&mut self, event: Event) -> Outcome {
        if let Event::Tick(_) = event {
            self.beat();
        }
        Outcome::Pass
    }
}

impl Drakes {
    /// A tick of the wings of every drake this player sees.
    fn beat(&mut self) {
        let drakes = mobs::loaded(KIND);
        self.wings
            .retain(|uuid, _| drakes.iter().any(|drake| drake.uuid == *uuid));
        for drake in &drakes {
            let flies = mobs::variable(&drake.uuid, "flies").is_some_and(|flies| flies > 0.0);
            let wings = self.wings.entry(drake.uuid.clone()).or_default();
            wings.spread = (wings.spread + if flies { 0.1 } else { -0.1 }).clamp(0.0, 1.0);
            wings.flap += 0.35 * wings.spread;
            let values = [
                ("spread".to_owned(), wings.spread),
                ("flap".to_owned(), wings.flap),
            ];
            mobs::set_variables(&drake.uuid, &values);
        }
    }
}

impl Mobs for Drakes {
    /// On the server: who clicks a drake without a rider gets on.
    fn mob_clicked(&mut self, click: Click) -> Reaction {
        let (drake, player) = (&click.mob.uuid, &click.player.uuid);
        if !riding::passengers(drake).is_empty() || !riding::ride(player, drake) {
            return Reaction::Pass;
        }
        let saddle = Seat {
            at: SADDLE,
            steers: true,
            stays: false,
        };
        riding::set_seat(drake, player, Some(saddle));
        Reaction::Done
    }

    /// Tells the clients which drakes fly.
    fn tick_mobs(&mut self, drakes: Vec<Mob>) {
        for drake in &drakes {
            let flies = !drake.on_ground && !drake.in_water;
            let flies = flies && !riding::passengers(&drake.uuid).is_empty();
            mobs::set_variable(&drake.uuid, "flies", f32::from(u8::from(flies)));
        }
    }
}

impl Steers for Drakes {
    /// On the client of the rider.
    fn steer(&mut self, drake: SteeredMob) -> Option<SteerWay> {
        // Off the ground with a jump, and back on it when it comes down.
        let flies = drake.jump || !drake.on_ground && drake.in_water == 0.0;
        let mut velocity = drake.velocity;
        let going = if flies {
            let hurry = if drake.sprint { 1.6 } else { 1.0 };
            let push = drake.flying_speed * 0.1 * hurry;
            let (forward, left) = (f64::from(drake.forward), f64::from(drake.sideways) * 0.5);
            // Ahead is where the player looks, up and down too; to a side it slips.
            let (sin, cos) = f64::from(drake.look_yaw).to_radians().sin_cos();
            let (dive, level) = f64::from(drake.look_pitch).to_radians().sin_cos();
            velocity.x += push * (cos * left - sin * level * forward);
            velocity.z += push * (sin * left + cos * level * forward);
            velocity.y -= push * dive * forward;
            if drake.jump {
                velocity.y += push;
            } else if drake.forward == 0.0 {
                // It sinks slowly on its spread wings.
                velocity.y -= 0.01;
            }
            // Over what it runs into.
            if drake.blocked {
                velocity.y = velocity.y.max(0.15);
            }
            SteerGoing::Flies(AIR)
        } else {
            let hurry = if drake.sprint { 1.4 } else { 1.0 };
            let back = if drake.forward < 0.0 { 0.3 } else { 1.0 };
            SteerGoing::Walks(SteerWalk {
                input: Vec3 {
                    x: f64::from(drake.sideways) * 0.5,
                    y: 0.0,
                    z: f64::from(drake.forward) * back,
                },
                speed: drake.movement_speed as f32 * hurry,
            })
        };
        Some(SteerWay {
            yaw: drake.look_yaw,
            pitch: drake.look_pitch * 0.5,
            velocity,
            going,
            // The saddle rises with the back when the drake leans.
            seat: Some(Vec3 {
                y: SADDLE.y + f64::from(drake.look_pitch.abs()) * 0.001,
                ..SADDLE
            }),
        })
    }
}

tachyon_sdk::run!(Drakes, mobs, steers);
