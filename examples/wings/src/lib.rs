//! Wings: `/wings` lets a survival or adventure player fly as in creative mode, and takes it away
//! the second time (API 0.4.80). `game::set_flight` gives the flight; it is not saved, so the mod
//! keeps who has wings in its storage and gives them again in `player-join`.

use mcr_mod::prelude::*;

/// Blocks per tick, as in creative mode.
const SPEED: f32 = 0.05;

fn key(player: &str) -> String {
    format!("wings:{player}")
}

struct Wings;

impl Mod for Wings {
    fn start(_: Config) -> Result<Self, String> {
        subscribe(&[EventKind::PlayerJoin]);
        Command::new("wings", "Lets you fly, or lands you")
            .runs()
            .register()?;
        Ok(Self)
    }

    fn event(&mut self, event: Event) -> Outcome {
        if let Event::PlayerJoin(player) = event
            && storage::get(&key(&player.uuid)).is_some()
        {
            let _ = game::set_flight(&player.uuid, true, SPEED);
        }
        Outcome::Pass
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let player = call.player.ok_or("only players have wings")?;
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

mcr_mod::run!(Wings);
