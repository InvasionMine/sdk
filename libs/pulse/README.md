# tachyon-pulse

The steady tick of a game server, without dependencies: a fixed rate, late ticks made up, ticks that cannot be made up skipped, and the numbers players ask for: TPS and the time of a tick.

```rust
use std::time::Duration;
use tachyon_pulse::Pulse;

let mut pulse = Pulse::new(Duration::from_millis(5));
for _ in 0..3 {
    let beat = pulse.wait();
    if beat.skipped > 0 {
        eprintln!("can't keep up: {} ticks skipped", beat.skipped);
    }
    // The work of one tick.
}
println!("{:.1} TPS, {:?} a tick", pulse.stats().rate, pulse.stats().mean);
```

A loop that waits by other means, on a channel for example, calls `end`, `left` and `begin` instead of `wait`.

The server of Tachyon, Tachyon Pulse, is not in this crate. MIT.
