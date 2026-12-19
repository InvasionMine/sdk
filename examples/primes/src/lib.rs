//! Primes: long work that does not hold up the game (`background`, API 0.4.151). `/primes 5000000` gives
//! the number to a second copy of the mod on a thread of its own, and the player who asked hears the
//! answer when it is there. That copy knows nothing of the game, so the task has all it needs.

use std::collections::BTreeMap;

use tachyon_sdk::prelude::*;

#[derive(Default)]
struct Primes {
    /// Who waits, and for the primes below which number, by the number of the work.
    waits: BTreeMap<u64, (Option<String>, u32)>,
}

/// How many primes there are below a number: the sieve of Eratosthenes.
fn primes_below(end: u32) -> u32 {
    let end = end as usize;
    let mut crossed = vec![false; end];
    let mut count = 0;
    let mut next = 2;
    while next < end {
        let number = next;
        next += 1;
        if crossed[number] {
            continue;
        }
        count += 1;
        for multiple in (number.saturating_mul(number)..end).step_by(number) {
            crossed[multiple] = true;
        }
    }
    count
}

impl Mod for Primes {
    fn start(_: Config) -> Result<Self, String> {
        Command::new("primes", "Counts the prime numbers below a number")
            .then(argument("below", ArgumentKind::Integer).runs())
            .register()?;
        Ok(Self::default())
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let below = call.integer_at("below").ok_or("below which number?")?;
        let below = u32::try_from(below).map_err(|_| "not below 0")?;
        let number = background::start("count", &below.to_le_bytes())?;
        let player = call.player.as_ref().map(|player| player.uuid.clone());
        self.waits.insert(number, (player, below));
        reply(&"Counting...".into());
        Ok(1)
    }
}

impl Background for Primes {
    fn work(_: &str, task: Vec<u8>) -> Vec<u8> {
        let below = task.try_into().expect("the four bytes of a number");
        primes_below(u32::from_le_bytes(below)).to_le_bytes().into()
    }

    fn work_done(&mut self, number: u64, answer: Result<Vec<u8>, String>) {
        let Some((player, below)) = self.waits.remove(&number) else {
            return;
        };
        let said = match answer.map(|answer| answer.try_into()) {
            Ok(Ok(count)) => {
                let count = u32::from_le_bytes(count);
                format!("There are {count} primes below {below}")
            }
            Ok(Err(_)) => "What came of it is no number".to_owned(),
            Err(why) => format!("Too much to count: {why}"),
        };
        match player {
            Some(player) => game::send_message(&player, &said.into()),
            None => info!("{said}"),
        }
    }
}

tachyon_sdk::run!(Primes, background);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_primes_are_counted() {
        assert_eq!([0, 2, 3, 30].map(primes_below), [0, 0, 1, 10]);
        assert_eq!(primes_below(100_000), 9592);
    }
}
