//! Furniture: seats (API 0.4.22). The chair of `mod.toml` needs no code: the engine seats a player
//! who clicks it with an empty hand. Stairs become benches here, by code: a click on the lower
//! half of a step with an empty hand seats the player with its back to the higher one. `/sit`
//! seats the player where it stands, or stands it up. A seat goes away when its player gets up,
//! and so does one on a block when the block is broken.

use tachyon_sdk::prelude::*;

const EMPTY: &str = "minecraft:air";

/// The value of a property in a block state as the world gives it:
/// `minecraft:oak_stairs[facing=east,half=bottom]`.
fn property<'a>(state: &'a str, name: &str) -> Option<&'a str> {
    let (_, properties) = state.trim_end_matches(']').split_once('[')?;
    let mut pairs = properties.split(',').filter_map(|p| p.split_once('='));
    pairs.find(|(key, _)| *key == name).map(|(_, value)| value)
}

/// The yaw of a player who looks that way.
fn yaw_of(facing: &str) -> Option<f32> {
    Some(match facing {
        "south" => 0.0,
        "west" => 90.0,
        "north" => 180.0,
        "east" => -90.0,
        _ => return None,
    })
}

/// Where a player sits on stairs and which way it looks: on the step, away from the higher half.
fn bench(state: &str, pos: BlockPos) -> Option<(Vec3, f32)> {
    if property(state, "half")? != "bottom" {
        return None;
    }
    let back = yaw_of(property(state, "facing")?)?;
    let seat = Vec3 {
        x: f64::from(pos.x) + 0.5,
        y: f64::from(pos.y) + 0.5,
        z: f64::from(pos.z) + 0.5,
    };
    Some((seat, back + 180.0))
}

struct Furniture;

impl Mod for Furniture {
    fn start(_: Config) -> Result<Self, String> {
        let stairs = Filter {
            blocks: vec!["#minecraft:stairs".into()],
            items: Vec::new(),
            entities: Vec::new(),
        };
        subscribe_filtered(EventKind::BlockInteract, &stairs);
        Command::new("sit", "Sits down where you stand")
            .runs()
            .register()?;
        Ok(Self)
    }

    fn event(&mut self, event: Event) -> Outcome {
        let Event::BlockInteract(click) = event else {
            return Outcome::Pass;
        };
        if click.hand != Hand::MainHand || click.item.item != EMPTY {
            return Outcome::Pass;
        }
        let Some(state) = world::get_block(&click.dimension, click.pos) else {
            return Outcome::Pass;
        };
        let Some((seat, yaw)) = bench(&state, click.pos) else {
            return Outcome::Pass;
        };
        match riding::sit(&click.player.uuid, seat, Some(yaw), true) {
            Ok(_) => Outcome::Cancel,
            Err(_) => Outcome::Pass,
        }
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let player = call.player.ok_or("only players sit")?;
        // Who sits gets up.
        if riding::vehicle(&player.uuid).is_some() {
            riding::dismount(&player.uuid);
            return Ok(0);
        }
        // On the ground, or on the block it stands on.
        riding::sit(&player.uuid, call.position, None, true)?;
        Ok(1)
    }
}

tachyon_sdk::run!(Furniture);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn players_sit_on_the_lower_step() {
        let at = BlockPos { x: 1, y: 64, z: -2 };
        let state =
            "minecraft:oak_stairs[facing=east,half=bottom,shape=straight,waterlogged=false]";
        let (seat, yaw) = bench(state, at).unwrap();
        assert_eq!((seat.x, seat.y, seat.z), (1.5, 64.5, -1.5));
        assert_eq!(yaw, 90.0);
        assert!(bench(&state.replace("bottom", "top"), at).is_none());
        assert!(bench("minecraft:stone", at).is_none());
    }
}
