# tachyon-engine

Open parts of the engine of Tachyon, an independent client and server in Rust that is compatible with Minecraft: Java Edition. The engine uses them as they are here; the rest of it is closed.

- `nbt` reads and writes the binary format of Minecraft's saves and packets: files and the network form, modified UTF-8, limits on depth and size against hostile data. Equal compounds give equal bytes.
- `obj` reads Wavefront OBJ models as textured faces of four corners.
- `split` has maps for a world whose parts tick on several threads: every part reads what was there when they split up and keeps its own changes, which are merged afterwards in a fixed order.

```rust
use tachyon_engine::nbt::{Compound, Tag};

let mut player = Compound::new();
player.insert("Health".to_owned(), Tag::Float(20.0));
assert_eq!(player.get("Health"), Some(&Tag::Float(20.0)));
```

To write a mod you need [`tachyon-sdk`](https://crates.io/crates/tachyon-sdk) instead.

MIT. Not affiliated with, endorsed, sponsored or supported by Mojang AB or Microsoft. Minecraft is a trademark of Mojang AB.
