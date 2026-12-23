# cargo-tachyon

The tool for authors of mods for the Tachyon engine: starts a mod, packs it into one file, builds it again after every change, says what a Minecraft mod does before you port it, and carries its files over.

```sh
rustup target add wasm32-wasip2
cargo install cargo-tachyon

cargo tachyon new my_mod            # --client, --server or --both; --dir <folder>
cargo tachyon build my_mod          # makes my_mod/dist/my_mod-0.1.0.tachyonmod
cargo tachyon build my_mod --install <mods folder of the game>
cargo tachyon dev my_mod --install <mods folder of the game>
cargo tachyon update my_mod         # the newest tachyon-sdk that its Cargo.toml allows
cargo tachyon inspect lamps.jar     # a Minecraft mod, a jar or a folder with what a jar holds
cargo tachyon import lamps.jar --to my_mod
```

`dev` builds and installs the mod after every change of its files, until you stop it. A game or a server that runs with `--dev-mods` takes the new file over at once. This build is for you: a crash names files and lines, and the file is bigger. Give players what `build` makes.

`inspect` reads mods for Fabric, Quilt, NeoForge and Forge, the old ones with `mcmod.info` too. It tells the licence and what it lets a port take (a guess: read the licence itself), what the mod adds, which parts of the game it works with, what stands for them in Tachyon, and where the mod changes the game's code. It runs nothing of the mod and writes no files. Older mods call the game's classes `class_1799` or `m_41619_`; `--names 1.20.1` finds the tables of names that a launcher on your computer keeps for that version, and `--names <file>` reads one you have (Tiny, TSRG, CSV of MCP, Mojang's mappings). No such table is part of this tool.

`import` copies `assets/` and `data/` of such a mod into yours and puts what older versions wrote into the form of 26.3: names of folders, the namespace (your mod's id), recipes, tags, loot tables, predicates and loot modifiers, advancements, load conditions, structures, language files and textures of 1.12. It says what it could not renew and what it left out. `--only assets/lamps/textures` takes a part (more than one may be given), `--overwrite` replaces files your mod has already.

It copies nothing when the mod's licence does not plainly allow it. If the authors allowed it, say so: `--permission "Ann, by mail, 2026-12-23"`. That line goes into `CREDITS.md` with the authors and the licence, and the licence's text is put beside it. Files in the game's own namespace (`assets/minecraft`) are never copied. Code and models built in Java code are not carried over.

The mod uses [`tachyon-sdk`](https://crates.io/crates/tachyon-sdk) from crates.io. A mod without a `Cargo.toml` (data alone) is packed as it is. `mod.toml` is checked by the game when it loads the mod and by editors that know its schema, which the template names; `build` checks only what it needs. The guides and the examples are in the [SDK's repository](https://gitlab.com/invasion-mc/sdk).

What the template writes is yours to use under any licence. The tool is MIT. Not affiliated with, endorsed, sponsored or supported by Mojang AB or Microsoft.
