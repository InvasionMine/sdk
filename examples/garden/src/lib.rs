//! Garden: rich soil (API 0.4.78). The soil is `like` dirt, so the game treats it as dirt; with
//! `random_ticks = true` its random ticks also come here, and each one gives the block on top a
//! random tick of its own with `world::random_tick`: saplings, bamboo and grass on rich soil
//! grow about twice as fast. `/garden` tells how many ticks the soil gave since the server
//! started.

use mcr_mod::prelude::*;

struct Garden {
    /// Random ticks the soil gave what grows on it.
    given: u64,
}

impl Mod for Garden {
    fn start(_: Config) -> Result<Self, String> {
        Command::new("garden", "Tells how often rich soil helped things grow")
            .runs()
            .register()?;
        Ok(Self { given: 0 })
    }

    fn command(&mut self, _: Invocation) -> Result<i32, String> {
        let said = format!("Rich soil helped things grow {} times", self.given);
        reply(&Styled::new(&said).into());
        Ok(i32::try_from(self.given).unwrap_or(i32::MAX))
    }
}

impl Blocks for Garden {
    fn random_ticks(&mut self, ticks: Vec<RandomTick>) {
        for tick in ticks {
            let above = BlockPos {
                y: tick.pos.y + 1,
                ..tick.pos
            };
            if world::random_tick(&tick.dimension, above) {
                self.given += 1;
            }
        }
    }
}

mcr_mod::run!(Garden, blocks);
