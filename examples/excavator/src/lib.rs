//! Excavator: a hammer that digs three by three (API 0.4.79).
//!
//! - When a player breaks a block with the hammer in the main hand (`block-break`), the mod
//!   breaks the eight blocks around it in the plane the player faces with `world::break_as`: as
//!   the player would with the hammer, so the hammer wears, its enchantments count and other
//!   mods may keep a block. What those blocks leave comes back to the mod, which smelts it and
//!   drops it where the block was. A sneaking player digs one block.
//! - `Dig::drops` smelts what comes out of ores that the player digs with the hammer themselves.
//! - `Dig::wear`: the hammer loses one point for the block the player digs, whatever Unbreaking
//!   or the block said. For the eight the mod breaks it wears as the game says: a mod does not
//!   hear what its own calls do.

use tachyon_sdk::prelude::*;

const HAMMER: &str = "excavator:hammer";

/// The main hand in `inventory`.
const MAIN_HAND: i32 = 98;

/// What a furnace makes of a raw ore.
fn smelted(item: &str) -> Option<&'static str> {
    match item {
        "minecraft:raw_iron" => Some("minecraft:iron_ingot"),
        "minecraft:raw_gold" => Some("minecraft:gold_ingot"),
        "minecraft:raw_copper" => Some("minecraft:copper_ingot"),
        _ => None,
    }
}

fn smelt(drops: Vec<ItemStack>) -> Vec<ItemStack> {
    drops
        .into_iter()
        .map(|stack| match smelted(&stack.item) {
            Some(item) => ItemStack {
                item: item.into(),
                ..stack
            },
            None => stack,
        })
        .collect()
}

fn holds_hammer(player: &Player) -> bool {
    let owner = inventory::Owner::Entity(player.uuid.clone());
    inventory::get(&owner, MAIN_HAND).is_some_and(|stack| stack.item == HAMMER)
}

/// The eight places around `pos` in the plane across the player's look.
fn around(pos: BlockPos, look: &Rotation) -> Vec<BlockPos> {
    let yaw = look.yaw.to_radians();
    let along_x = yaw.sin().abs() > yaw.cos().abs();
    let mut out = Vec::new();
    for a in -1..=1 {
        for b in -1..=1 {
            if a == 0 && b == 0 {
                continue;
            }
            let (x, y, z) = if look.pitch.abs() > 45.0 {
                (a, 0, b)
            } else if along_x {
                (0, a, b)
            } else {
                (a, b, 0)
            };
            out.push(BlockPos {
                x: pos.x + x,
                y: pos.y + y,
                z: pos.z + z,
            });
        }
    }
    out
}

struct Excavator {
    /// Blocks the hammer broke besides the one the player dug.
    dug: u64,
}

impl Mod for Excavator {
    fn start(_: Config) -> Result<Self, String> {
        subscribe(&[EventKind::BlockBreak]);
        Command::new("excavator", "Tells how many blocks hammers dug around")
            .runs()
            .register()?;
        Ok(Self { dug: 0 })
    }

    fn event(&mut self, event: Event) -> Outcome {
        let Event::BlockBreak(broken) = event else {
            return Outcome::Pass;
        };
        let player = &broken.player;
        if player.sneaking || !holds_hammer(player) {
            return Outcome::Pass;
        }
        for pos in around(broken.pos, &player.rotation) {
            let Some(left) = world::break_as(&player.uuid, pos) else {
                continue;
            };
            self.dug += 1;
            let center = Vec3 {
                x: f64::from(pos.x) + 0.5,
                y: f64::from(pos.y) + 0.5,
                z: f64::from(pos.z) + 0.5,
            };
            for stack in smelt(left) {
                let _ = world::drop_item(&broken.dimension, center, &stack);
            }
            // The hammer may have broken on the way.
            if !holds_hammer(player) {
                break;
            }
        }
        Outcome::Pass
    }

    fn command(&mut self, _: Invocation) -> Result<i32, String> {
        let said = format!("Hammers dug {} blocks around", self.dug);
        reply(&Styled::new(&said).into());
        Ok(i32::try_from(self.dug).unwrap_or(i32::MAX))
    }
}

impl Dig for Excavator {
    fn drops(&mut self, block: BrokenBlock) -> Option<Vec<ItemStack>> {
        (block.tool.item == HAMMER).then(|| smelt(block.drops))
    }

    fn wear(&mut self, wearing: Wearing) -> u32 {
        if wearing.item.item == HAMMER {
            1
        } else {
            wearing.amount
        }
    }
}

impl DigSpeed for Excavator {
    /// Nine blocks at once take three times as long as one.
    fn factor(&mut self, dig: DigStart) -> f32 {
        if dig.tool.item == HAMMER {
            1.0 / 3.0
        } else {
            1.0
        }
    }
}

tachyon_sdk::run!(Excavator, dig, dig_speed);
