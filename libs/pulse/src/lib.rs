//! The steady tick of a game server.
//!
//! A server ticks at a fixed rate, 20 times a second for example. A tick that takes too long makes the next ones
//! follow at once until the lost time is made up. When too much is lost, catching up would only make it worse: the
//! missed ticks are skipped. [`Pulse`] does this and measures the rate and the time of the ticks.
//!
//! ```
//! use std::time::Duration;
//! use tachyon_pulse::Pulse;
//!
//! let mut pulse = Pulse::new(Duration::from_millis(5));
//! for _ in 0..3 {
//!     let beat = pulse.wait();
//!     if beat.skipped > 0 {
//!         eprintln!("can't keep up: {} ticks skipped", beat.skipped);
//!     }
//!     // The work of one tick.
//! }
//! println!("{:.1} TPS, {:?} a tick", pulse.stats().rate, pulse.stats().mean);
//! ```

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// How many ticks [`Stats`] look back.
const KEPT: usize = 100;

/// A tick begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Beat {
    /// Counted from 0. Skipped ticks are not counted.
    pub number: u64,
    /// How long after its time the tick begins.
    pub late: Duration,
    /// The ticks given up right before this one.
    pub skipped: u64,
}

/// The last ticks, up to 100.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stats {
    /// Ticks in a second, from beginning to beginning. 0 before the second tick.
    pub rate: f64,
    /// The time the work of a tick took on average.
    pub mean: Duration,
    /// 95 of 100 ticks took no longer.
    pub p95: Duration,
    /// The longest tick.
    pub max: Duration,
}

/// Says when the next tick is due. Keeps no thread: call [`Pulse::wait`] at the start of every tick.
#[derive(Debug, Clone)]
pub struct Pulse {
    period: Duration,
    patience: Duration,
    /// When the next tick is due; the first one is due at once.
    next: Option<Instant>,
    number: u64,
    /// The tick that runs now.
    began: Option<Instant>,
    begins: VecDeque<Instant>,
    took: VecDeque<Duration>,
}

impl Pulse {
    /// A tick every `period`, which is at least a nanosecond. More than two seconds of delay are given up.
    pub fn new(period: Duration) -> Self {
        Self {
            period: period.max(Duration::from_nanos(1)),
            patience: Duration::from_secs(2),
            next: None,
            number: 0,
            began: None,
            begins: VecDeque::with_capacity(KEPT),
            took: VecDeque::with_capacity(KEPT),
        }
    }

    /// How much delay is made up; what is over it is skipped.
    #[must_use]
    pub fn patience(mut self, patience: Duration) -> Self {
        self.patience = patience;
        self
    }

    /// Changes the rate from the tick after the next one on.
    pub fn set_period(&mut self, period: Duration) {
        self.period = period.max(Duration::from_nanos(1));
    }

    pub fn period(&self) -> Duration {
        self.period
    }

    /// Ends the tick that runs, sleeps until the next one is due and begins it.
    pub fn wait(&mut self) -> Beat {
        let now = Instant::now();
        self.end(now);
        let left = self.left(now);
        if !left.is_zero() {
            std::thread::sleep(left);
        }
        self.begin(Instant::now())
    }

    /// Ends the tick that runs, for a loop that waits by other means, on a channel for example. Then wait for
    /// [`Pulse::left`] and call [`Pulse::begin`].
    pub fn end(&mut self, now: Instant) {
        if let Some(began) = self.began.take() {
            keep(&mut self.took, now.saturating_duration_since(began));
        }
    }

    /// The time until the next tick is due; nothing when it is due already.
    pub fn left(&self, now: Instant) -> Duration {
        self.next
            .map_or(Duration::ZERO, |next| next.saturating_duration_since(now))
    }

    /// Begins a tick at `now`, whether it is due or not.
    pub fn begin(&mut self, now: Instant) -> Beat {
        self.end(now);
        let due = self.next.unwrap_or(now);
        let late = now.saturating_duration_since(due);
        let (due, skipped) = match late > self.patience {
            true => (now, (late.as_nanos() / self.period.as_nanos()) as u64),
            false => (due, 0),
        };
        self.next = Some(due + self.period);
        self.began = Some(now);
        keep(&mut self.begins, now);
        let number = self.number;
        self.number += 1;
        Beat {
            number,
            late,
            skipped,
        }
    }

    /// The rate and the times of the last ticks. The one that runs now is not in the times yet.
    pub fn stats(&self) -> Stats {
        let mut stats = Stats::default();
        if let (Some(first), Some(last)) = (self.begins.front(), self.begins.back()) {
            let span = last.saturating_duration_since(*first).as_secs_f64();
            if span > 0.0 {
                stats.rate = (self.begins.len() - 1) as f64 / span;
            }
        }
        let mut took: Vec<Duration> = self.took.iter().copied().collect();
        took.sort_unstable();
        if let Some(longest) = took.last() {
            stats.max = *longest;
            stats.mean = took.iter().sum::<Duration>() / took.len() as u32;
            stats.p95 = took[(took.len() * 95).div_ceil(100) - 1];
        }
        stats
    }
}

fn keep<T>(all: &mut VecDeque<T>, one: T) {
    if all.len() == KEPT {
        all.pop_front();
    }
    all.push_back(one);
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn lost_time_is_made_up() {
        let start = Instant::now();
        let mut pulse = Pulse::new(ms(50));
        assert_eq!(pulse.left(start), Duration::ZERO);
        assert_eq!(pulse.begin(start).number, 0);
        pulse.end(start + ms(10));
        assert_eq!(pulse.left(start + ms(10)), ms(40));
        // The second tick takes 120 ms: the third and the fourth are late, the fifth is on time.
        pulse.begin(start + ms(50));
        let third = pulse.begin(start + ms(170));
        assert_eq!((third.late, third.skipped), (ms(70), 0));
        let fourth = pulse.begin(start + ms(175));
        assert_eq!(fourth.late, ms(25));
        assert_eq!(pulse.left(start + ms(180)), ms(20));
    }

    #[test]
    fn what_cannot_be_made_up_is_skipped() {
        let start = Instant::now();
        let mut pulse = Pulse::new(ms(50)).patience(ms(500));
        pulse.begin(start);
        let beat = pulse.begin(start + ms(1050));
        assert_eq!((beat.number, beat.late, beat.skipped), (1, ms(1000), 20));
        assert_eq!(pulse.left(start + ms(1050)), ms(50));
    }

    #[test]
    fn the_stats_tell_rate_and_times() {
        let start = Instant::now();
        let mut pulse = Pulse::new(ms(50));
        assert_eq!(pulse.stats(), Stats::default());
        for i in 0..200 {
            let at = start + ms(50) * i;
            pulse.begin(at);
            pulse.end(at + if i % 10 == 0 { ms(30) } else { ms(10) });
        }
        let stats = pulse.stats();
        assert!((stats.rate - 20.0).abs() < 1e-6, "{stats:?}");
        assert_eq!((stats.mean, stats.p95, stats.max), (ms(12), ms(30), ms(30)));
    }

    #[test]
    fn it_waits_until_the_tick_is_due() {
        let mut pulse = Pulse::new(ms(5));
        let start = Instant::now();
        for _ in 0..4 {
            pulse.wait();
        }
        assert!(start.elapsed() >= ms(15));
    }
}
