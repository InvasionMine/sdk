# tachyon-client

Asks a Minecraft: Java Edition server for what the server list shows: description, players, version, icon and latency. For sites, bots and monitoring. It blocks, has one dependency (`serde_json`) and limits what a server may send in size and time.

```rust,no_run
use std::time::Duration;

let status = tachyon_client::status("localhost:25565", Duration::from_secs(5))?;
println!("{}: {}/{} players", status.description, status.online, status.max);
# Ok::<(), tachyon_client::Error>(())
```

Not there: SRV records (name the port), the ping of 1.6 and before, joining a server. The game's client of Tachyon is not in this crate.

MIT. Not affiliated with, endorsed, sponsored or supported by Mojang AB or Microsoft. Minecraft is a trademark of Mojang AB.
