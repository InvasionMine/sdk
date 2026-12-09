//! Thirst: a number of the mod's own on a bar of its own (API 0.4.21), the way survival mods for
//! Forge and Fabric keep one. The server half counts the water of every player, keeps it in the
//! mod's storage and gives it to the player's client with `overlays::set_amount`. The client half
//! describes once how it looks: a row of drops above food and a line on F3. The engine draws them
//! every frame; the client half is not called again.

use std::collections::HashMap;

use mcr_mod::api::happenings::{Happening, HappeningKind, Verdict, watch};
use mcr_mod::api::overlays::{
    Bar, BarLayer, BarSide, DebugLine, Icons, Picture, Shape, Step, TexturePart,
};
use mcr_mod::prelude::*;

/// The mod's amounts: the water and whether the server counts it at all.
const WATER: &str = "water";
const ON: &str = "on";
/// Water a player has at most, and starts with.
const MOST: f32 = 20.0;
/// Water a second costs: all of it in about 13 minutes.
const COST: f32 = 0.025;
const DRIES: &str = "minecraft:slowness";

const TEXTURE: &str = "thirst:textures/hud.png";

/// What drinking or eating it gives.
fn water_of(item: &str) -> f32 {
    match item {
        "minecraft:potion" => 6.0,
        "minecraft:milk_bucket" => 4.0,
        "minecraft:honey_bottle" | "minecraft:melon_slice" => 2.0,
        "minecraft:mushroom_stew" | "minecraft:beetroot_soup" | "minecraft:rabbit_stew" => 2.0,
        "minecraft:suspicious_stew" => 2.0,
        _ => 0.0,
    }
}

fn key(uuid: &str) -> String {
    format!("water/{uuid}")
}

fn load(uuid: &str) -> f32 {
    let saved = storage::get(&key(uuid)).and_then(|bytes| bytes.try_into().ok());
    saved.map_or(MOST, f32::from_le_bytes)
}

/// The players' water, on the server.
struct Thirst {
    water: HashMap<String, f32>,
}

impl Thirst {
    fn give(&mut self, uuid: &str, water: f32) {
        let water = water.clamp(0.0, MOST);
        self.water.insert(uuid.to_owned(), water);
        // Kept with the world: the amount itself is gone when the player leaves.
        storage::set(&key(uuid), &water.to_le_bytes());
        if let Err(e) = overlays::set_amount(uuid, WATER, water) {
            warn!("{e}");
        }
    }

    fn second(&mut self) {
        for player in game::players() {
            if !matches!(player.game_mode, GameMode::Survival | GameMode::Adventure) {
                continue;
            }
            let Some(water) = self.water.get(&player.uuid).copied() else {
                continue;
            };
            self.give(&player.uuid, water - COST);
            if water <= COST {
                entities::add_effect(&player.uuid, DRIES, 40, 0, false);
            }
        }
    }
}

/// How the client shows it: ten empty drops, and over them the water there is.
fn show() -> Result<(), String> {
    let drop = |n: u32| Picture {
        id: TEXTURE.into(),
        part: Some(TexturePart {
            u: n * 9,
            v: 0,
            width: 27,
            height: 9,
        }),
        color: 0xFFFF_FFFF,
    };
    let step = |up_to, n| Step {
        up_to,
        picture: drop(n),
    };
    let layer = |end: &str, steps| BarLayer {
        bar: format!("thirst:{WATER}"),
        behind: false,
        start: None,
        end: end.into(),
        shape: Shape::Icons(Icons { back: None, steps }),
        when: Vec::new(),
        opacity: 1.0,
        pulse: false,
        shakes: false,
    };
    // Only where the server counts water: a server without the mod says nothing.
    overlays::set_bars(&[Bar {
        id: WATER.into(),
        side: BarSide::Right,
        when: vec![format!("thirst:{ON}")],
    }])?;
    overlays::set_bar_layers(&[
        layer("20", vec![step(1.0, 0)]),
        layer("thirst:water", vec![step(0.5, 1), step(1.0, 2)]),
    ])?;
    overlays::set_debug_lines(&[DebugLine {
        id: WATER.into(),
        text: "Thirst: {thirst:water:1} / 20".into(),
    }])
}

impl Mod for Thirst {
    fn start(_config: Config) -> Result<Self, String> {
        match current_side() {
            Side::Server => {
                subscribe(&[
                    EventKind::Tick,
                    EventKind::PlayerJoin,
                    EventKind::PlayerLeave,
                    EventKind::PlayerRespawn,
                ]);
                watch(&[HappeningKind::ItemConsumed]);
            }
            Side::Client => show()?,
        }
        Ok(Self {
            water: HashMap::new(),
        })
    }

    fn event(&mut self, event: Event) -> Outcome {
        match event {
            Event::Tick(tick) if tick % 20 == 0 => self.second(),
            Event::PlayerJoin(player) => {
                if let Err(e) = overlays::set_amount(&player.uuid, ON, 1.0) {
                    warn!("{e}");
                }
                self.give(&player.uuid, load(&player.uuid));
            }
            // Like hunger, thirst starts over after a death.
            Event::PlayerRespawn(player) => self.give(&player.uuid, MOST),
            Event::PlayerLeave(leave) => {
                self.water.remove(&leave.player.uuid);
            }
            _ => {}
        }
        Outcome::Pass
    }
}

impl Happenings for Thirst {
    fn happened(&mut self, happening: Happening) -> Verdict {
        if let Happening::ItemConsumed(drunk) = happening {
            let uuid = drunk.player.uuid;
            let gained = water_of(&drunk.item.item);
            if let Some(water) = self.water.get(&uuid).copied().filter(|_| gained > 0.0) {
                self.give(&uuid, water + gained);
            }
        }
        Verdict::Pass
    }
}

mcr_mod::run!(Thirst, happenings);
