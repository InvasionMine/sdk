//! Arsenal: projectiles and particles of the mod's own (API 0.4.18). All that flies is described in
//! mod.toml and needs no code. This code adds what the engine cannot know: a grenade throws
//! splinters around it, and `/volley` shoots without an item, with embers heavier than the staff's
//! (`projectiles::tune`, API 0.4.89). It also hears every hit before it is dealt and every arrow
//! about to hit (`Blows`, `Impacts`, API 0.4.179): a mob called `Dummy` is a training dummy that
//! takes half of each hit, stands its ground and says what it took, and a mob called `Shield` sends
//! arrows and projectiles back.

use std::f64::consts::TAU;

use tachyon_sdk::api::happenings::ProjectileHit;
use tachyon_sdk::api::projectiles::{Shot, Tuning};
use tachyon_sdk::prelude::*;

const EMBER: &str = "arsenal:ember";
const GRENADE: &str = "arsenal:grenade";
const SPLINTER: &str = "arsenal:splinter";

/// The names of the training dummy and of the mob that turns projectiles back.
const DUMMY: &str = "Dummy";
const SHIELD: &str = "Shield";

const SPLINTERS: u32 = 8;
const MOST_EMBERS: i32 = 32;
/// How far the embers of a volley miss the aim.
const VOLLEY_SPREAD: f32 = 8.0;

/// The embers of a volley fall like arrows and go through one they hit.
const VOLLEY: Tuning = Tuning {
    gravity: Some(0.05),
    inertia: Some(0.99),
    water_inertia: None,
    bounces: None,
    bounciness: None,
    pierces: Some(1),
    damage: None,
    lifetime: None,
};

struct Arsenal;

/// Splinters fly up and to all sides of where the grenade went off.
fn scatter(hit: &ProjectileHit) {
    let at = hit.point;
    for i in 0..SPLINTERS {
        let angle = f64::from(i) * TAU / f64::from(SPLINTERS);
        let shot = Shot {
            projectile: SPLINTER.into(),
            dimension: hit.projectile.dimension.clone(),
            position: Vec3::new(at.x, at.y + 0.3, at.z),
            direction: Vec3::new(angle.cos(), 0.8, angle.sin()),
            speed: None,
            spread: Some(3.0),
            // Whom the splinters hurt is the thrower's doing.
            shooter: hit.owner.as_ref().map(|owner| owner.uuid.clone()),
        };
        if let Err(e) = projectiles::shoot(&shot) {
            warn!("no splinter: {e}");
            return;
        }
    }
}

impl Mod for Arsenal {
    fn start(_: Config) -> Result<Self, String> {
        let grenades = Filter {
            blocks: Vec::new(),
            items: Vec::new(),
            entities: vec![GRENADE.into()],
        };
        happenings::watch_filtered(HappeningKind::ProjectileHit, &grenades);
        Command::new("volley", "Shoots embers where you look")
            .permission(2)
            .runs()
            .then(
                argument("count", ArgumentKind::Integer)
                    .permission(2)
                    .runs(),
            )
            .register()?;
        Ok(Self)
    }

    /// Mobs shoot as well: `/execute as @e[type=zombie] run volley`.
    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let shooter = call.entity.as_deref().ok_or("somebody has to shoot")?;
        let count = call.integer_at("count").unwrap_or(5).clamp(1, MOST_EMBERS);
        for _ in 0..count {
            let ember = projectiles::shoot_from(shooter, EMBER, None, Some(VOLLEY_SPREAD))?;
            projectiles::tune(&ember.uuid, VOLLEY);
        }
        Ok(count)
    }
}

impl Happenings for Arsenal {
    fn happened(&mut self, happening: Happening) -> Verdict {
        if let Happening::ProjectileHit(hit) = happening {
            // With a block it only jumps off: it goes off at somebody or with its fuse.
            if hit.block.is_none() {
                scatter(&hit);
            }
        }
        Verdict::Pass
    }
}

/// The training dummy.
impl Blows for Arsenal {
    fn damage(&mut self, blow: DamageBlow) -> BlowAnswer {
        if blow.victim.name != DUMMY {
            return BlowAnswer::Pass;
        }
        let took = blow.amount / 2.0;
        let said = format!("{DUMMY} took {took} of {} ({})", blow.amount, blow.cause);
        game::broadcast(&Text::Plain(said));
        BlowAnswer::Change(BlowChange {
            amount: took,
            knockback: 0.0,
            critical: blow.critical,
        })
    }
}

/// What turns projectiles back.
impl Impacts for Arsenal {
    fn impact(&mut self, impact: ShotImpact) -> ImpactAnswer {
        if impact.target.name != SHIELD {
            return ImpactAnswer::Hit;
        }
        let said = format!("{SHIELD} turned {} back", impact.projectile.kind);
        game::broadcast(&Text::Plain(said));
        ImpactAnswer::Reflect(None)
    }
}

tachyon_sdk::run!(Arsenal, happenings, blows, impacts);
