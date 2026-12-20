# cargo-tachyon

Starts a mod for the Tachyon engine and packs it into one file.

```sh
rustup target add wasm32-wasip2
cargo install cargo-tachyon

cargo tachyon new my_mod            # --client, --server or --both; --dir <folder>
cargo tachyon build my_mod          # makes my_mod/dist/my_mod-0.1.0.tachyonmod
cargo tachyon build my_mod --install <mods folder of the game>
```

The mod uses [`tachyon-sdk`](https://crates.io/crates/tachyon-sdk) from crates.io. A mod without a `Cargo.toml` (data alone) is packed as it is. `mod.toml` is checked by the game when it loads the mod and by editors that know its schema, which the template names; `build` checks only what it needs. The guides and the examples are in the [SDK's repository](https://gitlab.com/invasion-mc/sdk).

What the template writes is yours to use under any licence. The tool is MIT. Not affiliated with, endorsed, sponsored or supported by Mojang AB or Microsoft.
