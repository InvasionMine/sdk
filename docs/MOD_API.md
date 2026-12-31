# Справочник API модов: `tachyon:api@0.4.0`

Создан из файлов WIT в `wit`; правьте их, а не этот. Описания — из комментариев WIT.

Official Tachyon mod API, version 0.4.  A mod is a WebAssembly component (wasm32-wasip2) that targets the `game-mod` world. The same component may run on the server, on the client or on both; calls that make no sense on one side are ignored there. Components built for older versions of the API do not run.  The package is the folder: this file holds the common interfaces, every other file one topic (`machines.wit`, `mobs.wit`, `client.wit`...), and `worlds.wit` the worlds. A mod with several optional handlers builds its own world from theirs, for example `world my-mod { include tachyon:api/machine-mod@0.4.0; include tachyon:api/mob-mod@0.4.0; }`; the SDK does that by itself. Bindings take the folder, not one file of it.  Calls into the game act at once: a query sees the world as it is at that moment, with every change this mod made before it, and a change is done (or refused) when the call returns. Other mods get the events a change causes before the call returns; the mod that made the change does not get them. During `init` there is no world yet: queries find nothing and changes are refused. One call into a mod may ask the game 100000 times at most.  Positions come with a dimension (`minecraft:overworld`, `minecraft:the_nether`, `minecraft:the_end`). NBT and item components cross the API as SNBT text, as in commands (`{Health:20.0f}`); entities and players are named by their UUID.

## Интерфейс `types`

### `type identifier = string`

`namespace:path`, for example `minecraft:diamond`; without a namespace it is `minecraft`.

### record `block-pos`

- `x: s32`
- `y: s32`
- `z: s32`

### record `vec3`

- `x: f64`
- `y: f64`
- `z: f64`

### record `rotation`

- `yaw: f32` — Degrees, 0 faces south (+z), 90 faces west.
- `pitch: f32` — Degrees, -90 looks up, 90 looks down.

### enum `side`

- `client`
- `server`

### enum `game-mode`

- `survival`
- `creative`
- `adventure`
- `spectator`

### enum `hand`

- `main-hand`
- `off-hand`

### enum `direction`

- `down`
- `up`
- `north`
- `south`
- `west`
- `east`

### record `player`

A player as they were when the event or query was answered.

- `uuid: string` — Hyphenated UUID, for example `069a79f4-44e9-4726-a5be-fca90e38aaf5`.
- `network-id: s32` — The entity id in this server session.
- `name: string`
- `position: vec3`
- `rotation: rotation`
- `dimension: identifier` — `minecraft:overworld`, `minecraft:the_nether`, ...
- `game-mode: game-mode`
- `health: f32`
- `food: s32` — 0 to 20.
- `experience-level: s32`
- `sneaking: bool` — The key to sneak is down, in flight and in water too.
- `selected-slot: u32` — The hotbar slot in the main hand, 0 to 8.
- `permission: u8` — Command permission level, 0 (everyone) to 4 (owner).

### record `entity`

An entity: a mob, a player or anything else.

- `uuid: string`
- `network-id: s32` — The entity's id in this server session.
- `kind: identifier` — `minecraft:zombie`, `minecraft:player`, ...
- `name: string` — The custom name, the player's name or the name of the kind.
- `player: option<player>` — Set when the entity is a player.
- `dimension: identifier`
- `position: vec3`
- `rotation: rotation`
- `velocity: vec3` — Blocks per tick.
- `health: option<f32>` — Only living entities have health.

### record `item-stack`

- `item: identifier` — The item, or a mod's own item (`ruby:ruby`). An empty slot is `minecraft:air`.
- `count: u32`
- `components: string` — The components the stack sets itself as an SNBT compound, `{"minecraft:damage":5}`; empty without any.

### variant `text`

Text for players.

- `plain(string)` — As it is; `§` formatting codes work as in the game.
- `formatted(string)` — A text component as SNBT or JSON: `{"text":"Hi","color":"gold"}`. Text that is not a valid component is shown as it is.

### variant `config-value`

A value from the mod's config file, `config/<mod id>.toml`.

- `text(string)`
- `integer(s64)`
- `number(f64)`
- `boolean(bool)`

### record `config-entry`

Nested tables become dotted keys (`region.min`), array items get their index (`spawn.0`, `spawn.1`).

- `key: string`
- `value: config-value`

## Интерфейс `log`

### enum `level`

- `trace`
- `debug`
- `info`
- `warn`
- `error`

### `write: func(level: level, message: string)`

Writes a line to the game's log, prefixed with the mod id.

## Интерфейс `host`

### `current-side: func() -> side`

Whether this instance runs inside the client or the server.

### `api-version: func() -> string`

Version of the API the engine provides, for example "0.4.0".

### `mod-id: func() -> string`

This mod's id from `mod.toml`.

### `current-tick: func() -> u64`

Ticks since the server started; on the client, client ticks since the game started.

## Интерфейс `storage`

Mod data kept by the engine instead of the instance's memory. The server saves it with the world (`data/tachyon/mods/<mod id>.dat`), so it survives restarts and hot reloads.

### `get: func(key: string) -> option<list<u8>>`

### `set: func(key: string, value: list<u8>)`

### `remove: func(key: string)`

### `keys: func(prefix: string) -> list<string>`

Keys that start with `prefix`, sorted.

### `block-get: func(dimension: identifier, pos: block-pos, key: string) -> option<list<u8>>`

Values attached to one block position of a dimension. They stay when the block changes.

### `block-set: func(dimension: identifier, pos: block-pos, key: string, value: list<u8>)`

### `block-remove: func(dimension: identifier, pos: block-pos, key: string)`

### `saved-data: func(dimension: option<identifier>, id: identifier) -> option<string>`

What somebody else left with the world, as the text of NBT (API 0.4.162): the file `data/<namespace>/<path>.dat` of a dimension, or of the whole world without one. A port reads here once what the mod it was ported from kept there (`SavedData`), and from then on keeps its own with `set`. None without such a file, for one that is no NBT or longer than 32 MiB as text, and for ids of `minecraft` and `tachyon`: what those hold the engine has in memory. On the server only.

### `old-player-file: func(name: string, extension: string) -> option<string>`

What a mod of Minecraft 1.7.10 kept of a player in a file of its own beside that of the game (API 0.4.232), `playerdata/<name>.<extension>` of a world with mods of Forge, as the text of NBT. The things in it are those of now. Most mods took the name of the player (`Steve.thaum`), some the UUID. The file stays there, so the mod notes whom it has read. None where there is no such file or it is no NBT, for the game's own `dat`, in every other world and on the client.

### `write-export: func(path: string, body: string) -> result<string, string>`

Writes UTF-8 text to this mod's folder `exports/<mod id>` under the configuration directory on the running side (API 0.4.270). Returns the absolute file path. Relative paths may contain lower-case letters, digits, underscores, hyphens, dots and slashes. Each file is replaced once the new text is whole. At most 64 MiB per file.

### `clear-export-folder: func(path: string) -> result<bool, string>`

Removes a subdirectory and its contents from the caller's export folder (API 0.4.270). Uses the path syntax of `write-export`. An absent subdirectory returns false.

## Интерфейс `scheduler`

Delayed work. Tasks live in the engine, not in the instance.

### `schedule: func(ticks: u32, tag: string)`

Sends `event.scheduled(tag)` to this mod after `ticks` server ticks (0 counts as 1).

### `repeat: func(ticks: u32, tag: string)`

Sends `event.scheduled(tag)` every `ticks` server ticks (0 counts as 1) until cancelled.

### `cancel: func(tag: string) -> u32`

Drops this mod's pending tasks with the tag, repeating ones too, and returns how many there were.

### `at-age: func(entity: string, age: u32, tag: string) -> bool`

API 0.4.194: sends `event.scheduled(tag)` to this mod once an entity (not a player) has ticked `age` times since it appeared or was loaded, right after that tick; an age it has reached already counts as its next tick. Unlike `schedule` the task is saved with the entity and waits while its chunk does not tick: the fuse of a projectile that flies through a restart. The age begins anew when the entity is loaded or comes to another dimension, and the task then comes after the ticks that were left. At most 64 for one entity, and it is gone with the entity. False when it is not there, when there are too many, and on a client.

### `age-of: func(entity: string) -> option<u32>`

API 0.4.194: how many ticks an entity has lived since it appeared or was loaded (`tickCount`). None when it is not there.

## Интерфейс `background`

Work that takes too long for a tick: a search, a plan, a big table (API 0.4.151). A second copy of the mod does it on a thread of its own, while the game goes on. A mod that uses it is built for the world `background-mod`.

### `start: func(kind: string, task: list<u8>) -> result<u64, string>`

Gives `task` to `background-handler.work` of the second copy: the number of the work, under which `background-handler.done` hears what came of it in one of the next ticks. Works of one mod are done one after another, in their order. Refused: a mod without the handler, a task of more than 8 MiB, and while 64 works wait for their end. Reloading the mod drops them.

### `cancel: func(number: u64) -> bool`

The mod does not wait for a work any more: it is not begun, or goes on to its end and is not told of. False when there is none of this number under way.

## Интерфейс `background-handler`

An optional export beside `background` (API 0.4.151).

### `work: func(kind: string, task: list<u8>) -> list<u8>`

Does a work, in the second copy of the mod. That one starts with the first work, without `init`; it has no world, and a call of any function of the API ends the work with an error. So all it needs has to be in `task`. What it keeps in memory is there for the next works, as long as none ends with an error. It may take a hundred times the instructions of a call in the game, and answers with 8 MiB at most.

### `done: func(number: u64, answer: result<list<u8>, string>)`

What came of a work, in the mod itself: the answer of `work`, or why there is none.

## Интерфейс `mods`

Other mods. Since 0.3.

### `version: func(id: string) -> option<string>`

The version of a loaded and running mod, or none. That of a mod without code too, while it is installed and on (API 0.4.244): as it was when this mod started.

### `send: func(target: string, kind: string, payload: list<u8>) -> bool`

Queues a message for a mod on the same side (another one or this one). It arrives as `event.mod-message` right after the current call returns, in the same tick. Returns false when the mod does not run. At most 64 KiB of payload.

### `call: func(target: string, kind: string, payload: list<u8>) -> result<list<u8>, string>`

Asks a mod on the same side and waits for its answer; the mod gets `event.mod-call`. Fails when the mod does not run, was built for an API before 0.4, refuses, does not answer, or is itself waiting for this call to end. At most 4 MiB each way (API 0.4.244; 64 KiB before). Since 0.4.

### `running: func() -> list<string>`

Ids of the running mods, sorted. Since 0.4.

### `name: func(id: string) -> option<string>`

The display name (`name` in `mod.toml`) of a running mod, or none (API 0.4.227).

## Интерфейс `permissions`

Permission nodes `<mod id>.<name>`. Since 0.3.

### `declare: func(name: string, level: u8) -> result<_, string>`

Declares a node with the permission level that has it by default (0 everyone, 2 operators, 4 the owner). Valid only during `init`. The server owner can change the level in the mod's config: `[permissions]` with `name = level`, also while the server runs. A part of a command goes behind a node with `commands.require-permission` (API 0.4.229).

### `check: func(player: string, name: string) -> bool`

Whether an online player has one of this mod's nodes. Undeclared nodes need level 4. A grant (`set-grants`) decides before the level does (since 0.4.94).

### record `declared-permission`

A node some running mod declared (API 0.4.94).

- `node: string` — The full node, `<mod id>.<name>`.
- `level: u8` — The level that has it when no grant decides.

### record `grant`

A node given to or taken from one player (API 0.4.94).

- `node: string` — A full node (`vanish.use`), every node of a mod (`vanish.*`) or every node (`*`).
- `value: bool` — True gives it, false takes it away even from a level that would have it.

### `has: func(player: string, node: string) -> bool`

Whether an online player has any mod's node, by its full name `<mod id>.<name>`: a grant decides first, else the player's level against the node's declared level (4 for a node no running mod declared). Since 0.4.94.

### `declared: func() -> list<declared-permission>`

Every node the running mods declared, sorted. Since 0.4.94.

### `set-grants: func(player: string, grants: list<grant>)`

Replaces the grants of a player, online or not; an empty list removes them. The most specific grant that matches a node decides (a full node before `<mod>.*` before `*`; false wins a tie). The server keeps them until it stops: a permissions mod sets them again at `server-started`. Only for permission mods: one mod at a time should own them. The command list of an online player follows at once where parts of commands are behind nodes (`commands.require-permission`, API 0.4.229). Since 0.4.94.

### `set-level: func(player: string, level: option<u8>)`

Gives a player, online or not, a command permission level from mods (0 to 4), or takes it away (`none`). The player has the higher of it and their level from the operator list: it never lowers an operator. The command list of an online player changes at once. Kept until the server stops. Since 0.4.94.

### `level-of: func(player: string) -> u8`

The command permission level of a player, online or not (API 0.4.226): that from the operator list or the higher one `set-level` gave. 0 for one nobody knows, and on the client.

## Интерфейс `channel`

Bytes between the client half and the server half of the same mod (custom payload channel `<mod id>:main`). The engine only carries bytes; how they are encoded is up to the mod. At most 32 KiB per message. Since 0.3.

### `to-client: func(player: string, payload: list<u8>)`

Server: sends to this mod on one player's client; ignored when that client does not run the mod. Ignored on the client.

### `to-server: func(payload: list<u8>)`

Client: sends to this mod on the server. Ignored on the server. The server knows by then which slot of the hotbar the player holds, though it was picked in this very frame (API 0.4.259).

## Интерфейс `settings`

The mod's config file, `config/<mod id>.toml`, while the mod runs: what `init` got, with the changes made since. The engine looks at the file once a second, so what the player changes on the settings screen and what the owner of a server writes into the file counts at once, on either side; `settings-handler` tells the mod. Since 0.4.5.

### `all: func() -> list<config-entry>`

Every value of the file and the defaults of the settings `mod.toml` declares. Those of a mod whose code this one is (`code_of`, API 0.4.230) come after them, as `<its id>:<key>`; `get`, `set` and `settings-handler` know them by that name too.

### `get: func(key: string) -> option<config-value>`

### `set: func(key: string, value: config-value) -> result<_, string>`

Changes a value and writes it into the file; comments and the other values stay. Refused when a setting that `mod.toml` declares cannot have the value. Numbers outside the range become its nearer end.

## Интерфейс `settings-handler`

An optional export: hears when values of the config file changed (not by `settings.set` of the same mod). Settings with `restart = true` wait for the next start. Since 0.4.5.

### `settings-changed: func(changed: list<config-entry>)`

The changed values as they are now.

## Интерфейс `handler`

Functions every mod component exports.

### `init: func(config: list<config-entry>) -> result<_, string>`

Called once after loading with the mod's config: register commands, keys and permissions and subscribe here.

### `handle: func(event: event) -> outcome`

An event the mod subscribed to.

### `command: func(invocation: invocation) -> result<s32, string>`

One of the mod's commands. `ok` carries the result (as `execute store result` sees it), `err` is shown to whoever ran it as a failure: plain text, or since API 0.4.194 a text component as JSON (`{"translate": "command.arms.no_tool"}`).

## Интерфейс `pack-files`

The JSON files of the data packs, for data of the mod's own that the game does not read itself: the materials and modifiers of a tool mod, say (API 0.4.179). A folder is a path below `data/<namespace>/`, such as `tinkering/materials/definition`, and the id of a file is its namespace and its path below the folder without `.json`: `data/tconstruct/tinkering/materials/definition/wood.json` is `tconstruct:wood`. The packs are the server's: the game's data lowest, then those of mods and of the world in their order, as `/datapack list` shows them. A file whose load conditions do not hold (`neoforge:conditions` and the like) is not there. `/reload` reads them again, and `data-reload-handler` tells.  On the client the same folders hold what the server's packs have of the folders the mod sends to clients (`client_data` in `mod.toml`): they come when the player joins and again after `/reload`, and `data-reload-handler` tells there too. Empty on a server without the mod.

### record `pack-file`

- `id: identifier`
- `text: string` — The text of the file.

### `list: func(folder: string) -> list<identifier>`

The ids of the files of a folder, of every namespace, sorted. A folder is up to 256 characters of `a-z 0-9 _ - . /`; a broken one has no files.

### `read: func(folder: string, id: identifier) -> option<string>`

A file, from the highest pack that has it.

### `copies: func(folder: string, id: identifier) -> list<string>`

Every copy of a file, from the lowest pack to the highest: for data whose copies add up, as those of tags do.

### `files: func(folder: string) -> list<pack-file>`

Every file of a folder, each from the highest pack that has it, by id. At most 64 MiB of text in one answer; files past that are left out, and the log says so.

### `stacked: func(folder: string) -> list<pack-file>`

Every copy of every file of a folder: by id, the copies of one id from the lowest pack to the highest. The same limit as for `files`.

### record `made-text`

API 0.4.195: a file of a pack the mod makes.

- `path: string` — `data/<namespace>/...` with the ending of its name, in small letters, digits and `_-.`.
- `text: string`

### `make-pack: func(name: string, description: string, files: list<made-text>) -> result<string, string>`

API 0.4.195: writes files into a data pack of the mod's own, a folder `name` (64 letters, digits, `_` and `-`) of `datapacks` of the world, with its `pack.mcmeta`: the folder it lies in. More files come to those of earlier calls; `/reload` reads them. A new pack is turned on by the first `/reload` and stands over the packs that are on, those of mods too, unless the owner of the world turned it off. Refused for a folder the mod did not make, a path that is none, more than 4096 files or 64 MiB in one call, a world that is not saved, and on the client.

## Интерфейс `game`

Players and the server. On the client queries answer from what the server sent to that client (the dimension of its player, what is loaded and tracked around it) and changes are ignored, here and in `world`, `entities`, `inventory` and `registries`.

### record `title`

- `title: text`
- `subtitle: option<text>` — None leaves the subtitle out.
- `fade-in: u32` — Ticks; the game's defaults are 10, 70 and 20.
- `stay: u32`
- `fade-out: u32`

### record `command-source`

Who runs a command and where.

- `dimension: identifier`
- `position: vec3`
- `entity: option<string>` — UUID of the entity that counts as `@s`.
- `permission: u8` — Permission level, 0 to 4.

### record `flight`

How a player flies (API 0.4.80).

- `allowed: bool` — May fly now: in creative or spectator mode, or by a mod.
- `flying: bool`
- `speed: f32` — Blocks per tick its client flies at; 0.05 in creative mode.

### record `glide`

How a player glides (API 0.4.97).

- `allowed: bool` — May glide now: wears elytra, has a glider in a slot of a mod that acts as the chest, or a mod lets them (`set-glide`).
- `gliding: bool`
- `given: bool` — A mod lets them glide without a glider.

### record `climb`

How a player climbs walls (API 0.4.98).

- `speed: f32` — Blocks a tick a mod lets them climb at (`set-climb`); 0 when none does.
- `climbing: bool` — Climbs a wall now: pushes against it with the grant, neither flying nor gliding.

### record `command-result`

- `success: bool` — Whether any part of the command succeeded.
- `value: s32` — The command's result, as `execute store result` sees it.
- `output: string` — What the command answered, as plain text, a line per message.

### `players: func() -> list<player>`

Players online, in every dimension.

### `get-player: func(uuid: string) -> option<player>`

### `player-by-name: func(name: string) -> option<player>`

### `known-name: func(uuid: string) -> option<string>`

The name of a player by the UUID, also of one who is not online (API 0.4.237): the server remembers who joined within a month (`usercache.json`), so a mod names the owner of a tamed wolf. None for a UUID it does not know: the server never asks Mojang. On the client only players online.

### `send-message: func(player: string, text: text)`

A system chat line for one player.

### `broadcast: func(text: text)`

A system chat line for everyone.

### `send-title: func(player: string, title: title)`

### `send-action-bar: func(player: string, text: text)`

### `give-item: func(player: string, item: item-stack) -> result<_, string>`

Puts items into the player's inventory; what does not fit drops at their feet. At most 6400 at once: with more nobody gets anything, and the answer is an error (before API 0.4.229 the rest was lost without a word).

### `throw-item: func(player: string, item: item-stack) -> result<_, string>`

Throws a stack out in front of a player, as the game does with what is left in a menu that closes (API 0.4.158). On the server only.

### `set-game-mode: func(player: string, mode: game-mode) -> bool`

Whether the mode changed.

### `add-experience: func(player: string, amount: s32, levels: bool)`

Adds experience points, or whole levels; negative amounts take away.

### `is-owner: func(player: string) -> bool`

Whether the world is this player's own: a single-player world, open to others or not, and the one who started it (`isSingleplayerOwner`, API 0.4.244). Nobody's is on a server of its own, and on the client.

### record `player-experience`

A player's experience (API 0.4.227).

- `level: s32`
- `progress: f32` — Progress toward the next level, 0 to 1.
- `total: s32` — Total experience points.

### `experience-of: func(player: string) -> option<player-experience>`

A player's experience level, bar progress and total points (API 0.4.227). On the server for any online player by UUID; on the client for its own player only.

### `set-experience: func(player: string, experience: player-experience) -> result<_, string>`

Sets the experience of an online player to these three as they are, as the game's own setters do (API 0.4.229): no sound, no tune of a new level, and the client hears it in the game's packet of experience within the tick. An error for a level or a total below 0, a progress that is not 0 or more and below 1, or a player that is not online. On the server only.

### `team-of: func(member: string) -> option<string>`

The name of the scoreboard team that `member` belongs to (API 0.4.227): an online player's UUID (resolved to their name) or any scoreboard entry name (including offline players). None when not in a team, and on the client.

### `team-spares-its-own: func(member: string) -> bool`

Whether the scoreboard team of `member`, named as for `team-of`, lets nobody in it hurt another (`/team modify … friendlyFire false`, API 0.4.259). A mod whose shots deal damage of their own asks it as the game does for its own blows. False without a team, and on the client.

### `run-command: func(command: string, source: option<command-source>) -> command-result`

Runs a command; without a source, as the server with permission level 4 at the world spawn. It runs at once and returns its result even when called in the middle of another command (from a function or a hook a command set off), like Minecraft's `dispatcher.execute`: it does not wait in that command's queue and does not count against its `max_command_sequence_length`.

### `run-command-as: func(command: string, source: command-source, name: string, tells-operators: bool) -> tuple<command-result, u32>`

The same for a machine that runs commands, under its own name (API 0.4.244): `/say` and `/msg` speak as `name`. With `tells-operators` the operators read what the command did, as they do for a command block: as long as the game rule `command_block_output` is on. With the result, how many executions of the command succeeded.

### `run-command-block: func(dimension: identifier, pos: block-pos) -> option<s32>`

Runs the command block there with the command in it, whatever its redstone and its mode say (`BaseCommandBlock.performCommand`, API 0.4.244): its last output, its success count and the game rule `command_blocks_work` are as when it runs by itself. How many of its executions succeeded; none where no command block stands or the chunk is not loaded. It runs once a tick: asked again, it answers what it had.

### `select-entities: func(selector: string, source: option<command-source>) -> result<list<entity>, string>`

The entities a selector finds (`@e[type=cow,distance=..5]`), a name of a player or a UUID, seen from a source, as a command with it would (API 0.4.244). An error says what is wrong with the selector. On the server only.

### `plain: func(text: text) -> string`

A text without its looks, as `Component.getString` (API 0.4.244): translations in English, of the game and of mods, on the server, and in the language of the player on the client.

### `show-layer: func(player: string, layer: identifier, shown: bool) -> result<bool, string>`

Gives a player a layer over its model (`[[player_layers]]` of any mod) or takes it away; whether that changed anything (API 0.4.20). Players keep their layers in their file, and everyone with Tachyon's client sees them. Nothing on a client.

### `player-layers: func(player: string) -> list<identifier>`

The layers a player has, in the order it got them (API 0.4.20).

### record `body-animation`

How a player's body plays an animation (API 0.4.186), as the library playerAnimator plays them for Better Combat, Emotecraft and other mods: the head, body, arms and legs of the player's model, the things in its hands and the whole body move as the animation says.

- `animation: identifier` — `<mod>:<name>` of an animation of a file in `assets/<mod>/player_animations/` (or the older `player_animation/`), in the format of Emotecraft or of Bedrock (GeckoLib): the `name` of one of Emotecraft, a name in `animations` of one of Bedrock, in small letters.
- `layer: string` — A layer, 1 to 32 of `a-z 0-9 _`, of this mod, or `<mod>:<layer>` of any: a new animation in a layer replaces the one that plays there, with the fade; those of other layers play at the same time. A player has at most 16 layers.
- `priority: s32` — Where two layers move the same part, the one with the higher priority wins, of any mod.
- `fade: u32` — Ticks, 0 to 200, the body takes to go over from what it did to this animation; 0 at once.
- `speed: f32` — How fast it plays, 0.01 to 100: 1 as written, 2 twice as fast.
- `mirrored: bool` — Right and left swapped: a blow of the left hand, a left-handed player.
- `first-person: option<body-first-person>` — What the player itself sees of it in first person; with none it sees the hands of the game, as without the animation.

### record `body-first-person`

What a player sees in first person of an animation of its body (API 0.4.186): the arms and the things in hand of its model where the animation puts them, in place of the hands of the game. Those not shown are not drawn at all.

- `right-arm: bool`
- `left-arm: bool`
- `right-item: bool`
- `left-item: bool`

### record `body-playing`

An animation a player's body plays now (API 0.4.186).

- `layer: identifier` — `<mod>:<layer>`.
- `animation: body-animation` — As it was started; its `layer` is the full one.
- `ticks: u32` — Ticks since it started.
- `length: option<u32>` — Ticks it lasts at its speed, the fade back at its end included; none while it lasts until it is stopped (it loops or holds its last frame).
- `stopping: bool` — It was stopped and fades away.

### `play-body-animation: func(player: string, animation: body-animation) -> result<_, string>`

Starts an animation of a player's body for everyone with Tachyon's client, the player too (API 0.4.186): the server tells them, and their clients put it on the model of the player, in third person and, with `first-person`, on the arms the player sees. The game's client sees nothing. An animation that does not loop ends by itself; one that loops plays until `stop-body-animation`. Animations end when the player respawns; through other dimensions they go on. Not saved.  On a client (API 0.4.189) it starts an animation of the client's own player at once, on this client only, without waiting for the server, as Better Combat starts an attack: the mod's server half starts the same one for everyone else (the mod tells it over `channel`). When the server then tells of the same start (the same animation, speed and side, started no earlier than this one), this client keeps playing its own, it does not start it again; it waits for that 5 seconds from the start, also when the animation is over. One the server does not tell of plays to its end here, as long as the server says nothing else in its layer. It replaces what played in its layer, as on the server; an animation of another player is refused.

### `stop-body-animation: func(player: string, layer: string, fade: u32) -> bool`

Ends the animation of a layer (as in `body-animation`), going back over `fade` ticks to what the body does without it; whether one played there (API 0.4.186). On a client (API 0.4.189) it ends it on the own player there at once, a start of this client or one of the server; the server does not hear of it, and a stop is never taken back by what the server says later.

### `body-animations: func(player: string) -> list<body-playing>`

What a player's body plays now, of all mods, by priority from the lowest (API 0.4.186). On a client (API 0.4.189), of the own player and of the players it sees, as this client plays them.

### record `body-options`

More of how a body plays an animation (API 0.4.189), for `play-body-animation-with`: what Better Combat does to its attacks with the modifiers of playerAnimator.

- `lean: list<body-lean>` — Parts that lean with the player's look up and down while it plays, as Better Combat turns the body and the arms of an attack with an `AdjustmentModifier`.
- `fade-ease: string` — The curve of the fade into it and of the fade of its stop: a name as the files of animations give it (`linear`, `easeInOutSine`, `easeOutQuad`, `constant`…), in any case, a name nobody knows a straight line; empty for `inOutSine`, as without options.
- `off: list<string>` — Axes it leaves to the game and to the layers under it although it has keys for them, as Better Combat leaves the legs to the game while the player walks and the head's pitch to the look: a part by playerAnimator's name (`rightLeg`, all its axes), a part and an axis (`head.pitch`; `x`, `y`, `z`, `pitch`, `yaw`, `roll`, `scaleX`, `scaleY`, `scaleZ`) or a part and `offset`, `rotation` or `scale`. The parts: `head`, `torso`, `rightArm`, `leftArm`, `rightLeg`, `leftLeg`, `body` (the whole player), `rightItem`, `leftItem`.
- `on: list<string>` — Axes it holds even without keys, named as in `off`: they come from what the body does to the part's rest by the first key and stay there to the end, as `fullyEnablePart(true)`. Those of `off` stay off.
- `speeds: list<body-speed>` — How its speed changes as it plays, as Better Combat's `TransmissionSpeedModifier`: from `after` real ticks after its start on it plays at `speed`; before the first step at the `speed` of the animation. At most 16.

### record `body-lean`

A part that leans with the player's look (API 0.4.189). It comes in with the animation by its first key and goes with its fade back after the last; while the layer goes over from another animation, it is whole; a stop takes it away in a straight line over its fade. A mirrored animation leans the part of the other side, a move across the other way.

- `part: string` — The part, by playerAnimator's name as in `off` of `body-options`.
- `first-person: bool` — In what the player itself sees in first person (an animation with `first-person`); else in third person, as everyone sees the player.
- `pitch: f32` — Turns about x by this share of the look's pitch, -8 to 8: 1 turns the part as far as the player looks down or up, as the game turns the head; negative the other way.
- `up: vec3` — Moves the part by this times the sine of how far the player looks up, nothing while it looks level or down: pixels of the model with y down (of `body`, blocks), at most 64.
- `down: vec3` — The same while it looks down.

### record `body-speed`

A step of the speed of an animation (API 0.4.189).

- `after: f32` — Real ticks after the start, 0 to 72000.
- `speed: f32` — 0.01 to 100, as `speed` of `body-animation`.

### `play-body-animation-with: func(player: string, animation: body-animation, options: body-options) -> result<_, string>`

`play-body-animation` with more of how it plays (API 0.4.189). The options go to everyone the animation goes to; `body-animations` does not list them.

### `set-flight: func(player: string, allowed: bool, speed: f32) -> result<_, string>`

Lets a player in survival or adventure mode fly as in creative mode (a double jump takes off, falls do not hurt) at `speed` blocks per tick (0.05 in creative mode, at most 1), or with `allowed` false takes it away and lands them. Since API 0.4.243 every mod gives and takes a flight of its own: a player lands when no mod gives one, and of several the fastest counts. Before, there was one for all mods, and the last call counted. It lasts through game modes and dimensions until the mod takes it away or the player leaves; it is not saved, so give it again when the player joins. Creative and spectator players fly as always. On the server only. Since 0.4.80.

### `flight-of: func(player: string) -> option<flight>`

How a player flies; none when the player is not on the server. Since 0.4.80.

### `set-flying: func(player: string, flying: bool) -> result<bool, string>`

Starts or ends a player's flight now, as the double jump does; whether the player flies after it (API 0.4.172). Only who may fly starts (`flight-of`); one who stands on the ground is lifted off it. A dead player does not fly, a spectator always does. On the server only.

### record `flight-ways`

How a player flies otherwise than in creative mode (API 0.4.172).

- `climb: f32` — Blocks a tick it goes up and down while the key for it is held, 0 to 4: at once and whatever the speed of `set-flight` is. 0 leaves that as in creative mode.
- `halts: bool` — Stops where it is when no key is held: the sideways speed halves every tick.
- `stays: bool` — Neither the ground nor a double jump ends the flight; `set-flying` does.

### `set-flight-ways: func(player: string, ways: option<flight-ways>) -> result<_, string>`

Changes how a player flies, by the flight of mods and in creative mode, or with none lets it be as in the game (API 0.4.172). Spectators fly as always. Only Tachyon's client flies so: the game's own flies as ever. Every mod gives its own (API 0.4.243): of several the last given counts, and taking it away leaves those of the others. It lasts until the mod takes it away or the player leaves, also when `set-flight` takes the flight; it is not saved, so give it again when the player joins. On the server only.

### `set-fly-speed: func(player: string, speed: f32) -> result<_, string>`

How fast a player flies in creative and spectator mode (API 0.4.244), as `setFlyingSpeed` of `Abilities` in the game for Java: 0.05 as in the game, 0 or more, in the same measure as the `speed` of `set-flight`, which counts for its own flight. The game's own client flies so too. It is kept with the player when it leaves, and a death ends it, as in the game. On the server only.

### `set-air-speed: func(player: string, times: f32) -> result<_, string>`

How many times faster than in the game a player speeds up in the air while it jumps or falls (API 0.4.176): 1 as in the game, 0 to 10, so that a fast one is as fast in a jump as on the ground. Flight, gliding, swimming and the height of jumps stay as they are. Only Tachyon's client moves so: the game's own moves as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### record `walk-push`

What a player gets while it walks forward, as the Boots of the Traveller of Thaumcraft 4 give it in Minecraft 1.7.10 (API 0.4.201). Like the boots, it goes by the forward key of the tick before.

- `ground: f32` — Added to its speed along its look, in blocks a tick, in each tick on the ground out of water; the boots: 0.055. The speed attribute and the field of view stay as they are.
- `water: f32` — The same in water; the boots: a quarter of `ground`.
- `air: f32` — How fast it speeds up in the air, in place of the game's 0.02 (0.026 sprinting); the boots: 0.05. 0 leaves the game's.
- `step: f32` — How high it steps from the tick it walks forward without the sneak key until it holds the sneak key, never lower than its step height attribute; the boots: 1. 0 leaves the attribute.

### `set-walk-push: func(player: string, push: option<walk-push>) -> result<_, string>`

Gives a player a push while it walks forward (`walk-push`), or with none takes it away (API 0.4.201). Each number is 0 to 10. Not while it flies or rides. Only Tachyon's client walks so: the game's own walks as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### record `jump-push`

What a player gets while it jumps with a key more held, as the boots of the quantum suit of IndustrialCraft 2 give it in Minecraft 1.12.2 (API 0.4.226): from the tick after the jump on, as long as both keys are held and it rises, out of water. Letting go ends it until it stands on the ground again.

- `key: string` — The key: a binding of this mod (`keys.register`), of another with its id (`ic2:boost`), or one of the game by its name in the options (`key.sprint`). Not heard while a screen is open.
- `up: f32` — Added to its speed up in the first of these ticks, in blocks a tick, 0 to 10; the boots: 0.3.
- `fades: f32` — What is left of that from tick to tick, 0 to 1; the boots: 0.75.
- `sideways: f32` — How many times as fast it gets sideways in the first tick, 0 to 10; the boots: 3.5, 1 leaves its speed.

### `set-jump-push: func(player: string, push: option<jump-push>) -> result<_, string>`

Gives a player a push while it jumps with a key held (`jump-push`), or with none takes it away (API 0.4.226); in the middle of a jump that ends the push at once. What it costs the mod takes itself, as in `motion-handler.jumped`. Only Tachyon's client jumps so: the game's own jumps as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### record `sprint-push`

What a player gets while it sprints with the forward key held, as the leggings of the quantum suit of IndustrialCraft 2 give it in Minecraft 1.12.2 (API 0.4.226). It goes by the keys of the same tick and acts from the tick the sprint begins; in the air it does nothing, nor in flight, through water as well (API 0.4.260).

- `ground: f32` — Added to its speed along its look, in blocks a tick, in each tick on the ground out of water; the leggings: 0.22. The speed attribute and the field of view stay as they are.
- `water: f32` — The same in water, whether it stands there or swims; the leggings: 0.1.
- `lift: f32` — Added to its speed up in water while it holds the jump key as well; the leggings: 0.1.

### `set-sprint-push: func(player: string, push: option<sprint-push>) -> result<_, string>`

Gives a player a push while it sprints (`sprint-push`), or with none takes it away (API 0.4.226). Each number is 0 to 10. Give it for as long as it may act, not when a sprint begins: then no tick of one is lost on the way to the client. Only Tachyon's client runs so: the game's own runs as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### record `key-push`

What a player gets by the keys of movement, as the infinity boots of Avaritia give it in Minecraft 1.12.2 (API 0.4.231). It acts on the ground, in water and in flight, not in a jump or a fall, and goes by the keys of the tick before.

- `forward: f32` — Added to its speed along its look with the forward key, in blocks a tick; the boots: 0.15.
- `back: f32` — The other way with the key for back; the boots: 0.045.
- `sideways: f32` — To the side with the keys for left and right; the boots: 0.075.
- `flying: f32` — All of them times this while it flies; the boots: 1.1, 0 does nothing in flight.
- `sneaking: f32` — All of them times this while it holds the sneak key; the boots: 0.1.

### `set-key-push: func(player: string, push: option<key-push>) -> result<_, string>`

Gives a player a push by the keys of movement (`key-push`), or with none takes it away (API 0.4.231). Each number is 0 to 10. The speed attribute and the field of view stay as they are. Only Tachyon's client moves so: the game's own moves as ever. Every mod gives its own (API 0.4.260): they add up, and none takes away only that of the mod itself; before, the last call of any mod counted. It lasts until the mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### `set-air-jumps: func(player: string, jumps: u32) -> result<_, string>`

Lets a player jump again in the air, `jumps` times until it stands on the ground again, as the double jump of Tinkers' Construct does (API 0.4.179): each as high as a jump from the ground, with the push of a sprint, and it tires as one; not on a ladder, in water or lava, while it flies, glides or rides. 0 takes it away; at most 16. Tachyon's client jumps at once when the key goes down; the game's own is told the motion by the server and jumps a moment later. `motion-handler.jumped` tells of each jump, for its sound and particles. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### `set-use-speed: func(player: string, times: f32) -> result<_, string>`

How many times as fast as the item says a player walks while it uses one, eats, draws a bow or holds up a shield (API 0.4.179): 1 as in the game, 0 to 5, never faster than without the item. With 5 an item that slows to a fifth does not slow at all, as the attribute `use_item_speed` of Tinkers' Construct does. Not while it rides. Only Tachyon's client walks so: the game's own walks as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### record `bounce`

How a player bounces off the ground (API 0.4.179), as on the slime boots of Tinkers' Construct.

- `up: f32` — The part of the speed of the fall it goes back up with, 0 to 1: 0.9 in Tinkers'.
- `keep: f32` — The part of its speed sideways it keeps each tick in the air after a bounce, 0.5 to 1, where the air itself would leave it 0.91: 0.975 in Tinkers'. A bounce starts with the speed sideways it landed with grown by `1 / keep`, and keeps it so until the player stands still in the air or has stood on the ground for 7 ticks.

### `set-bounce: func(player: string, bounce: option<bounce>) -> result<_, string>`

Lets a player bounce off the ground, or with none lands it as in the game (API 0.4.179): a landing at 0.3 blocks a tick or faster, or after a fall of 3 blocks or more, sends it back up on the next tick, unless it sneaks. The fall still hurts as it would: `motion-handler.landed` spares it. Only Tachyon's client bounces so: the game's own lands as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### `set-speed-cap: func(player: string, cap: option<f32>) -> result<_, string>`

Caps the speed of a player sideways, in blocks a tick, 0 to 100, or with none lets it be as in the game (API 0.4.223), as the `Player speed cap` of Draconic Evolution for 1.7.10: at the start of each tick, on the ground or in flight, a speed `s` above the cap loses `s - cap` times itself. Only Tachyon's client moves so: the game's own moves as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves, also in other dimensions; it is not saved, so give it again when the player joins. On the server only.

### `set-flight-keep: func(player: string, keep: f32) -> result<_, string>`

What part of its speed sideways a player keeps each tick while it flies, 0 to 1 (API 0.4.232): a drag of its own besides that of the air, 0.91, or of the ground when the flight stays on it (`flight-ways.stays`). 1 is as in the game. The speed is multiplied before the keys push, so a flight of the speed `a` (`set-flight`) goes at about `a / (1 - 0.91 * keep)` blocks a tick, and starts and stops sooner than in creative mode: the hover harness of Thaumcraft 4 keeps 0.7. Spectators fly as always. Only Tachyon's client flies so: the game's own flies as ever. Every mod gives its own (API 0.4.243): of several the last given counts, and a 1 leaves those of the others. It lasts until the mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### `set-flight-crouch: func(player: string, crouches: bool) -> result<_, string>`

Whether a player looks like one that crouches while it flies with the sneak key held, down as a rule, by the flight of mods and in creative mode (API 0.4.241): every flight of 1.7.10 looked so, while in the game now who flies always stands straight. Others see it, also in the game's own client, and it sees itself so from outside in Tachyon's. That is all: its box, its eyes and its speed stay as they are in flight. Spectators never crouch. Every mod asks for itself (API 0.4.243): the player crouches while any mod wants it. It lasts until the mod changes it or the player leaves, also when `set-flight` takes the flight; it is not saved, so give it again when the player joins. On the server only.

### `set-lying: func(player: string, lies: bool) -> result<_, string>`

Whether a player lies wherever it is (API 0.4.259), as one that crawls under a low ceiling: by the pose `SWIMMING`, as `setForcedPose` of NeoForge takes it. It is 0.6 blocks high with its eyes at 0.4, goes as slowly as one that sneaks and does not begin to run. Others see it, also in the game's own client; in Tachyon's the player itself lies down as soon as the message is there. A client of the game goes on standing for itself. Every mod asks for itself: the player lies while any mod wants it. Spectators never do. It lasts until the mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### `latency-of: func(player: string) -> option<u32>`

How long a message goes to a player and back, in milliseconds (API 0.4.259), as the list of players shows it: for what has to know where others stood on the screen of who shot. None for no player online, and on the client.

### `forbid-flight: func(player: string, except: option<list<string>>) -> result<_, string>`

Keeps a player from flying (API 0.4.257), as a place where nobody flies does: the flight that mods give (`set-flight`) ends and does not start, but for those of the mods `except`; elytra and `set-glide` do not open; the jetpacks of mods (`set-jetpack`) but those of `except` do not work and burn nothing; `jump-lift` of `set-motion-tweaks` lifts nobody, and `view.move-player` in its client neither lifts it in the air nor slows its fall. What the mods gave stays given and works again once it is allowed. What the mod itself gives is forbidden too, unless it names itself. In creative mode and for spectators all goes on. Every mod forbids for itself, and what one of them forbids is forbidden: none takes it back. It lasts, also in other dimensions, until then, until the mod stops or the player leaves; it is not saved, so say it again when the player joins or comes. At most 64 mods in `except`. On the server only.

### `wake-up: func(player: string) -> bool`

Gets a player out of bed (API 0.4.266), as the button of the sleep screen. False when they do not sleep. On the server only.

### record `fluid-walk`

The fluids a player stands on the top of (API 0.4.229), as the Evertide and Volcanite amulets of ProjectE let it.

- `water: bool` — Water, and what the player's body feels as water.
- `lava: bool` — Lava, and what the player's body feels as lava.

### `set-fluid-walk: func(player: string, walk: option<fluid-walk>) -> result<_, string>`

Lets a player stand and walk on the top of water or lava, or with none lets it sink as in the game (API 0.4.229), as `CommonInternalAbilities` of ProjectE does: at the end of each of its ticks, if the block 0.35 above its feet is air and the block under that one holds such a fluid, its speed up and down becomes 0, its fall ends without harm and it stands as on the ground. So it stays where the end of a tick finds it, from 0.35 below the top of the block of the fluid to 0.65 above it, and walks there as on the ground; a jump lifts it by one move (0.42 blocks), where the same rule holds it, as in ProjectE. The sneak key lets it sink. Not for spectators or while it rides; flight goes on. Only Tachyon's client walks so: the game's own sinks as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves, also in other dimensions; it is not saved, so give it again when the player joins. On the server only.

### record `motion-tweaks`

How a mod changes the way a player moves in the air (API 0.4.229), as the gem boots and the gem leggings of ProjectE do. Each part at its neutral value, 0 where it adds and 1 where it multiplies, changes nothing.

- `jump-lift: f64` — Added to the speed up, in blocks a tick, 0 to 1, in each tick the jump key is held while the player does not fly, on the ground too, where a jump goes higher and so takes its place: 0.1 for the boots.
- `fall-factor: f64` — What the speed down is multiplied by in each tick in the air in which the player does not go up, in flight too, 0 to 1: 0.9 for the boots.
- `air-back-factor: f64` — What the speed sideways is multiplied by in each tick in the air without flight after a tick in which the player walked backwards, 0 to 1: 0.9 for the boots.
- `air-forward-factor: f64` — The same after a tick in which it walked forwards, 0 to 2, while its whole speed is under `air-forward-limit`: 1.1 for the boots.
- `air-forward-limit: f64` — In blocks a tick, 0 to 100: the square root of 3 for the boots.
- `sneak-dive: f32` — Added to the speed down, in blocks a tick, 0 to 4, in each tick in the air the sneak key is held, in flight too, while the player falls slower than `dive-limit`: 0.32 for the leggings, in single precision as there.
- `dive-limit: f64` — In blocks a tick, 0 to 100: 8 for the leggings.
- `dive-after-jump: u32` — The ticks after a jump as from the ground in which the sneak key does not dive yet, 0 to 200: 5 for the leggings.

### `set-motion-tweaks: func(player: string, tweaks: option<motion-tweaks>) -> result<_, string>`

Changes how a player moves in the air (`motion-tweaks`), or with none lets it move as in the game (API 0.4.229), as the gem boots and leggings of ProjectE do in their tick as armour: in each tick, after the keys are read and before the player moves, first the jump key lifts it, a fall slows, and the forward or back key of the tick before speeds it up or slows it down sideways; then the sneak key dives. In the air is off the ground after the move of the tick before, in water and while it glides too. Not for spectators or while it rides. A fall still hurts as it would: `motion-handler.landed` spares it. The server checks the moves as ever: one too long for a tick, as the game counts it, goes back. Only Tachyon's client moves so: the game's own moves as ever. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves, also in other dimensions; it is not saved, so give it again when the player joins. On the server only.

### record `heavy-walk`

How heavy boots move a player in water (API 0.4.244), each part 0 to 2.

- `jump: f64` — Added to the speed up, in blocks a tick, when the jump key is held on the bottom.
- `sink: f64` — Added to the speed down, in blocks a tick, in every other tick.
- `stride: f64` — What the speed sideways is multiplied by in each tick the player walks forwards or aside without sneaking, while it is under `stride-below`, in blocks a tick.
- `stride-below: f64`
- `lava: option<heavy-lava>` — What the boots do in lava; with none they do nothing there.

### record `heavy-lava`

How heavy boots move a player in lava (API 0.4.244), each part 0 to 2: what its speed becomes after each move, before the lava slows it.

- `stride: f64` — What the speed sideways is multiplied by, and what it is on the ground in a sprint.
- `sprint-stride: f64`
- `rise: f64` — What a speed up is multiplied by off the ground. A fall gets faster by 2.5 less twice its speed.
- `jump: f64` — The speed up of a jump off the bottom, and of one with the eyes in lava, in blocks a tick.
- `jump-deep: f64`

### `set-heavy-walk: func(uuid: string, walk: option<heavy-walk>) -> result<_, string>`

Lets a player or a mob walk on the bottom of water instead of floating and swimming, or with none lets it move as in the game (API 0.4.244): in each tick in water, after the keys are read and before the player moves. It neither sprints nor begins to swim there and hears no sounds of being under water; one that swims already goes on. Not for spectators, in flight or while it rides. Only Tachyon's client walks so. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. A mob is moved by the server, whatever client looks at it; give it again when `equipment-changed` comes for a loaded mob (`living.watch-first-outfits`). On the server only.

### record `tread`

What the ground and water do to who walks (API 0.4.269).

- `free: bool` — No block slows the player, lowers its jump, lets it slide or holds it as a cobweb does: soul sand, honey, ice, slime and berry bushes are as stone and air to it.
- `water: bool` — Still water carries it, half a block above the bottom of its top block, as lava carries a strider: it walks and jumps there as on land, and a fall ends there without harm. It sinks while it sneaks, and from more than 0.4 blocks of water it comes up only by swimming. It sprints there only with `free`.

### `set-tread: func(player: string, tread: option<tread>) -> result<_, string>`

Changes what slows a player and what holds it, or with none lets it walk as in the game (API 0.4.269): the boots of a mod nothing holds back, and those that walk on water. Only Tachyon's client walks so. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves, also in other dimensions; it is not saved, so give it again when the player joins. On the server only.

### `set-walk-tiring: func(player: string, times: f32) -> result<_, string>`

How many times as much as in the game the ways and the jumps of a player tire it (API 0.4.269), 0 to 100: 0.5 for one who gets twice as far on a meal, 1 as in the game. What it does besides, digging, fights and healing, tires as ever. One for all mods: the last call counts. It lasts and ends as `set-tread`. On the server only.

### record `jetpack-boost`

What a key more gives a jetpack while the player holds it and there is fuel for it (API 0.4.226).

- `key: string` — The key: a binding of this mod (`keys.register`), of another with its id (`ic2:boost`), or one of the game by its name in the options (`key.sprint`). Not heard while a screen is open.
- `thrust: f32` — Added to the push forward, rising and hovering; it raises its speed as well. 0 to 10.
- `hover-thrust: f32`
- `hover-speed: f32` — How many times as fast it rises and sinks hovering, 0 to 10.
- `burns: u32` — What each use of it burns in the air, and the least fuel it works with: the push forward is one, rising and sinking hovering one each.

### record `jetpack`

A jetpack a player wears, reckoned as `JetpackLogic` of IndustrialCraft 2 for Minecraft 1.12.2 does (API 0.4.226). It works in each tick while the jump key is held, and while it hovers, and spares the player the fall. Hovering stops rising and falling; the jump and the sneak key then move it up and down.

- `slot: string` — Where the item with its fuel is, as `equipment-changed` names it: `armor.chest`, `armor.head`, `weapon.offhand`. The fuel is the charge of the item (`[items.charge]`), or without one the fluid in it (`[items.fluid]`). The engine burns it, and no call into the mod is made.
- `least: u32` — With less fuel than this it does nothing; 0 for any.
- `power: f32` — A fifth of it is added to the speed up each tick, up to 0.6 blocks a tick; 0 to 10.
- `weak-below: f32` — The share of its fuel, 0 to 1, below which the power falls with what is left.
- `ceiling-divisor: f32` — It climbs to the top of the world divided by this, 0.1 to 10, weaker over the last 25 blocks.
- `thrust: f32` — How strongly the forward key pushes, 0 to 10: rising, and hovering.
- `hover-thrust: f32`
- `hover: bool` — Whether it hovers now.
- `hover-up: f32` — How fast it rises and sinks hovering, in blocks a tick, 0 to 10.
- `hover-down: f32`
- `burns: u32` — What it burns in each tick of work in the air: rising, and hovering.
- `hover-burns: u32`
- `boost: option<jetpack-boost>`
- `sound: option<string>` — The sound that goes on while it works, for its wearer alone, and its volume, 0 to 10.
- `volume: f32`
- `landed: option<string>` — When a hovering player stands on the ground, `hover` goes off, and with this the mod gets `event.scheduled` with this tag at once.

### `set-jetpack: func(player: string, jetpack: option<jetpack>) -> result<_, string>`

Gives a player a jetpack, or with none takes away the one this mod gave (API 0.4.226). A player has one: the last given counts. Tachyon's client moves by it at once, with the keys it holds; the game's own client does not fly with it. It lasts until a mod changes it or the player leaves, also in other dimensions; it is not saved, so give it again when the player joins. While the slot holds nothing with fuel it does nothing. On the server only.

### `jetpack-of: func(player: string) -> option<jetpack>`

The jetpack this mod gave a player, with `hover` as it is now; none without one (API 0.4.226). On the server only.

### `shake-camera: func(player: string, strength: f32, ticks: u32) -> result<_, string>`

Shakes the player's view, as a blast nearby or the steps of something huge do (API 0.4.173): it turns by up to `strength` degrees (0 to 20) to all sides and comes to rest over `ticks` (1 to 1200). Shakes add up. Only the picture moves: where the player looks and aims stays. The player's option for distortion effects makes it less, down to nothing, and only Tachyon's client shows it. On the server only.

### `set-fov-shift: func(player: string, shift: f32) -> result<_, string>`

Makes a player see wider or narrower (API 0.4.229), as `ComputeFovModifierEvent` of Forge and `NeoForge` lets mods: `shift`, -1 to 1, is added to the factor of the field of view (1 standing, 1.15 sprinting) after the game worked it out, times the player's option for its effects, as the game's own changes are. Boots that double the speed widen it to 1.5, and -0.5 takes that back. The view eases to it as to any change and stays within 0.1 and 1.5 times the option for the field of view; through a spyglass nothing changes. 0 takes it away. Only Tachyon's client sees so. One for all mods: the last call counts. It lasts until a mod changes it or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### `set-glide: func(player: string, allowed: bool) -> result<_, string>`

Lets a player glide as with elytra without wearing any, as Elytrians of Origins do, or with `allowed` false takes it away (a glide that only it allowed ends with the next tick). A jump in the air starts the glide, as with elytra; nothing wears. One grant for all mods: the last call counts. It lasts through game modes and dimensions until a mod takes it away or the player leaves; it is not saved, so give it again when the player joins. On the server only. Since 0.4.97.

### `set-gliding: func(player: string, gliding: bool) -> result<bool, string>`

Starts or ends a player's glide now; whether the player glides after it. A glide starts only when the player may glide (`glide-of`), is in the air, not in water or lava, not flying and on no ladder. On the server only. Since 0.4.97.

### `glide-of: func(player: string) -> option<glide>`

How a player glides; none when the player is not on the server. Since 0.4.97.

### `set-climb: func(player: string, speed: f32) -> result<_, string>`

Lets a player climb any wall as spiders do, as the arachnids of Origins do: pushing against a wall takes them up at `speed` blocks a tick (0.12 is about as fast as a ladder; at most 1), sneaking holds them on it, and they fall off as soon as they stop pushing. On the wall the fall ends, as on a ladder. Speed 0 takes it away. One grant for all mods: the last call counts. It lasts through game modes and dimensions until a mod takes it away or the player leaves; it is not saved, so give it again when the player joins. Players of the game's own client climb too: the server tells their client the motion. On the server only. Since 0.4.98.

### record `fog`

Fog that closes in on one player (API 0.4.150).

- `color: option<u32>` — `0xRRGGBB`; without it the fog keeps the colour it has there.
- `start: f32` — Where it begins and where nothing is seen behind it, in blocks from the eyes: `start` -64 to 512, `end` above it, 1 to 1024. Where the world's own fog is nearer, that counts.
- `end: f32`
- `hides-sky: bool` — The sky with the sun and the stars is gone behind it, as behind the fog of a boss.
- `ticks: u32` — Ticks until it is all there, from the fog before, and as many until it is gone: 0 to 1200.

### `set-fog: func(player: string, fog: option<fog>) -> result<_, string>`

Closes fog in on a player, or with none lets it go (API 0.4.150). Only the player sees it, and only with Tachyon's client; nothing of the game changes. Under water, in lava and with blindness or darkness their own fog counts. One for all mods: the last call counts. It lasts through dimensions until a mod takes it away or the player leaves; it is not saved, so give it again when the player joins. On the server only.

### `look-through: func(player: string, entity: option<string>, ticks: u32) -> bool`

A player sees through the eyes of another entity of its dimension for `ticks` (API 0.4.266), at most 72000, or with none through its own again: a scrying orb, a familiar. Only the picture goes there, with the look of the entity and without the hands: the body stays where it is, walks by its keys and is seen there, and an item in use stays in use. The next call begins the time anew, so whoever calls it every second with 60 ticks ends it by saying nothing. It ends as well when the entity is gone or the player dies, leaves or changes the dimension, and does nothing while the client does not have the entity: no chunks are sent for it. Only with Tachyon's client, and not for a spectator who looks through somebody already. False when one of the two is not there.

### `climb-of: func(player: string) -> option<climb>`

How a player climbs walls; none when the player is not on the server. Since 0.4.98.

### `advancement-done: func(player: string, advancement: identifier, criterion: option<string>) -> option<bool>`

Whether an online player completed an advancement, or with `criterion` one criterion of it, as the selector option `advancements=` sees it (API 0.4.85). `none` when there is no such player online, advancement or criterion. Nothing on a client.

### `award-advancement: func(player: string, advancement: identifier, criterion: option<string>, granted: bool) -> result<bool, string>`

Grants an online player an advancement, or takes it back (`granted` false), as `/advancement grant|revoke <player> only <advancement> [<criterion>]` does: all its criteria, or with `criterion` that one. The toast, the chat line and the rewards come as from the command. Whether anything changed; an error for no such player, advancement or criterion, and on a client (API 0.4.85).

### `item-trigger: func(player: string, trigger: identifier, item: item-stack) -> result<_, string>`

API 0.4.191: fires a trigger of the game's advancements that takes one item, for an online player, as the game does when that happens with an item of its own: `minecraft:shot_crossbow` (a crossbow of a mod shot), `minecraft:using_item`, `minecraft:consume_item`, `minecraft:filled_bucket`, `minecraft:used_totem`. The item conditions of the criteria are tested against `item`, item predicates of mods too. An error for another trigger, an item nobody knows, no such player online, and on a client.

### `placed-trigger: func(player: string, at: block-pos, item: item-stack) -> result<_, string>`

API 0.4.244: fires `minecraft:placed_block` of the game's advancements for an online player, for a block or a fluid the mod put into the player's dimension by itself: `at` is where it is by now, `item` what it came from. A block an item of the game or `[[blocks]]` places does so without this. An error for an item nobody knows, no such player online, and on a client.

### `use-up-click: func(player: string, hand: hand, swing: bool) -> bool`

Uses up the click the player makes now, as an item or a block of the game does when its use worked (API 0.4.123): the other hand and the item's own use do not come after it, and with `swing` the arm swings, also on the player's own screen. Call it while a `block-interact`, `entity-interact` or `item-use` of the click is handled, and cancel the event; a cancelled click on a block then counts as a use of the item (`minecraft:item_used_on_block`). It holds for the clicks of this tick and the next one. False, and nothing happens, at any other time (since API 0.4.125), for a player that is not online and on the client. API 0.4.244: also inside `mob-handler.interact`, `item-handler.used`, `use-on-handler.use-on` and `click-handler.bare-use-on`. The handler answers `done` (`true`) as ever, and the arm does what `swing` says: with `false` the click is used up and the arm stays still, as after `InteractionResult.CONSUME`.

### record `crafted-by-player`

Something the code of a mod made for a player, as AE2's terminals craft (API 0.4.135).

- `recipe: option<identifier>` — The recipe that made it, if one did: it counts for the advancements of recipes.
- `result: item-stack`
- `ingredients: list<item-stack>` — What went into it.

### `crafted-by: func(player: string, made: crafted-by-player) -> bool`

Counts what the code of a mod made for a player as if the player had crafted it (API 0.4.135): the statistic of crafted items and the advancements that wait for crafted items and recipes, at the end of the tick as for the game's own crafting; the recipe book is left as it is. False for a player that is not online, and on the client.

### `award-recipes: func(player: string, recipes: list<identifier>) -> result<u32, string>`

Unlocks recipes in the recipe book of a player (API 0.4.229), as their own crafting and `/recipe give` do: the client shows them as new, and advancements that wait for an unlocked recipe hear of it. How many the player did not have yet. A recipe the book does not show, a special one for example, is passed over. Refused for an id no recipe of the data has, for a player that is not online, and on the client.

### `knows-recipe: func(player: string, recipe: identifier) -> bool`

Whether a player has a recipe in their recipe book (API 0.4.229). False for a player that is not online, and on the client.

### `may-craft: func(player: string, recipe: identifier) -> bool`

Whether a player may craft a recipe (API 0.4.229), as the grids of the game ask before they show what comes out: every recipe, unless the game rule `limited_crafting` is on; then those of their recipe book and those that cannot be unlocked, special ones and those of code (`crafting-handler`). An id no recipe of the data has counts as one of code. False for a player that is not online, and on the client.

### `hide-player: func(player: string, hidden: bool) -> bool`

Hides a player from everyone else, or shows them again: they vanish from the world and the tab list, and their joining and leaving are not announced while hidden. They still see others and can be reached by commands. Works for an offline player too: they join hidden. The server forgets it on restart. Whether it changed anything. Since 0.4.91.

### `is-hidden: func(player: string) -> bool`

Whether `hide-player` is hiding this player now. Since 0.4.91.

### `set-tab-list: func(player: string, header: text, footer: text)`

Sets the header above and the footer below one player's player list; empty text clears a line. Since 0.4.91.

### `set-list-name: func(player: string, name: option<text>)`

Sets the name shown for a player in everyone's player list, or clears it (`none`) back to their real name. It stays while the player is online, also for players who join later. Since 0.4.91.

### `award-stat: func(player: string, kind: identifier, stat: identifier, amount: s32) -> result<_, string>`

Adds to a statistic of a player (API 0.4.179), as the game does when it counts: `kind` is the type of statistic (`minecraft:custom`, `minecraft:used`, `minecraft:mined`, `minecraft:killed`), `stat` what of it (`minecraft:jump`, `minecraft:diamond_pickaxe`); objectives that count it follow. A negative amount takes away, never below 0. An error for a player who is not online, an unknown type and, but for `minecraft:custom`, what is no item, block or entity of the type's registry. On the server only.

### `stat-of: func(player: string, kind: identifier, stat: identifier) -> option<s32>`

How often the game has counted something for a player who is online (API 0.4.244), named as in `award-stat`: `minecraft:custom` and `minecraft:deaths`; 0 for what it never counted. None for a player who is not online, and on the client.

### `left-handed: func(player: string) -> bool`

Whether the main hand of a player is the left one, by their settings (API 0.4.244): a shot leaves on that side. False for a player who is not online, and on the client (`left-handed` of the client).

### `scores-of: func(objective: string) -> option<list<tuple<string, s32>>>`

All scores of an objective of the scoreboard (API 0.4.244), of players who are not online too, by the names it knows them by, in the order of those. None without such an objective, and on the client.

### `set-criterion: func(entity: string, criterion: identifier, value: s32) -> result<u32, string>`

Sets the score a player or an entity has in every objective of the scoreboard that counts a criterion of this mod (API 0.4.229), one of `[[criteria]]` in its `mod.toml`: an objective made with `/scoreboard objectives add wealth mymod:worth` counts `worth`, as others count `health`. `entity` is the UUID of a player who is online or of an entity that is loaded, in any dimension; `criterion` is the id as in `mod.toml`, or with the mod's id before it.  Returns how many objectives count it: with 0 nothing changed. An objective made later has no score before the next call, so a mod calls this again now and then or whenever its number changes. `read_only` of the criterion binds commands, not this function. An error for a criterion the mod does not declare and when nobody is there with this UUID. On the server only.

### `add-to-criterion: func(entity: string, criterion: identifier, amount: s32) -> result<u32, string>`

Adds to that score (API 0.4.229), from 0 where there is none yet, as the game counts deaths; past the bounds of 32 bits it goes round, as the game's do. The rest is as for `set-criterion`.

### record `clock-time`

API 0.4.194: a moment by the clock and the time zone of the machine the mod runs on.

- `year: s32`
- `month: u8` — 1 to 12.
- `day: u8` — 1 to 31.
- `hour: u8`
- `minute: u8`
- `second: u8`

### `local-time: func() -> clock-time`

API 0.4.194: what the clock of the server says, or of the player's machine on a client: as `LocalDate.now` of Java, for what happens on a day of the year.

### `local-time-at: func(seconds: s64) -> clock-time`

What the same clock says at a moment (API 0.4.244), in seconds since the beginning of 1970 by UTC: a date that was kept, as the player reads it, with the summer time of that day.

## Интерфейс `registries`

The game's registries and tags, data packs included; items and blocks that mods declared are there too. Those with `like` are in tags as well, those with `base` in none. `registry` is `minecraft:block`, `minecraft:item`, `minecraft:entity_type`, `minecraft:worldgen/biome`, ...

### `exists: func(registry: identifier, id: identifier) -> bool`

### `ids: func(registry: identifier) -> list<identifier>`

Includes named data-pack tables under `minecraft:loot_table` on the server (API 0.4.270).

### `ids-with: func(registry: identifier, any: list<string>) -> list<identifier>`

The ids of `ids` that have one of these texts in them, in the same order (API 0.4.253): `_log` for whatever is called a log. With many mods `ids` copies ten thousand names of items, which is felt in a tick.

### `tag: func(registry: identifier, tag: identifier) -> list<identifier>`

Members of a tag, written with or without `#`.

### `in-tag: func(registry: identifier, tag: identifier, id: identifier) -> bool`

### `tags-of: func(registry: identifier, id: identifier) -> list<identifier>`

Every tag of `registry` that holds `id`, without `#` and sorted (API 0.4.227); empty for what is in none and for what nobody knows. A client has what its server sent (API 0.4.229), so a tooltip may ask it for the item under the mouse.

### `max-level: func(enchantment: identifier) -> option<u32>`

The highest level an enchantment has by itself, its `max_level` (API 0.4.195); none for one nobody knows.

### `tags: func(registry: identifier) -> list<identifier>`

Every tag of a registry, without `#` and sorted: the game's, those of data packs and of mods, also the empty ones (API 0.4.229). A client has what its server sent.

### `like-of: func(registry: identifier, id: identifier) -> option<identifier>`

What a block, an item or a kind of entity of a mod is `like` (API 0.4.229): the block of the game it behaves as, `minecraft:wheat` for a crop. Tags tell what a data pack says of a block, this what the engine makes of it, so a mod that knows the game's plants knows those of other mods too. `registry` is `minecraft:block`, `minecraft:item` or `minecraft:entity_type`, projectiles among the last. None for what is of the game itself, for a block with `base` and for what nobody knows. The same while the server runs. On the client too.

### `number-of: func(registry: identifier, id: identifier) -> option<s32>`

The number packets call an entry of a registry by, of those the server sends its clients: songs, biomes, kinds of damage (API 0.4.244). For `world.level-event` 1010, which plays the song `minecraft:jukebox_song` with this number at a block. None for a registry of another kind and for what nobody knows. The same while the server runs. On the server only.

## Интерфейс `food`

What food does and how hungry players are. Since 0.4.10.

### record `food-value`

What eating one item does.

- `nutrition: s32` — Food points; 20 fill the bar.
- `saturation: f32`
- `can-always-eat: bool` — Can be eaten with a full food bar.
- `harmful: bool` — One of the effects it can give is harmful: rotten flesh, raw chicken.
- `regeneration: f32` — Health that the regeneration effect it can give restores until it ends.

### record `hunger`

- `food: s32` — 0 to 20.
- `saturation: f32` — At most `food`.
- `exhaustion: f32` — More than 4 costs a point of saturation, or of food without any.
- `natural-regeneration: bool` — The game rule: health comes back by itself with 18 or more food.

### `value-of: func(item: item-stack) -> option<food-value>`

`none` for what cannot be eaten. Since 0.4.75 with the changes of mods (`change-value`) for everyone; on the client with those of its own player as well.

### `hunger-of: func(player: string) -> option<hunger>`

On the server of any player online, on the client only of its own player. The client knows exhaustion and the game rule only if a mod shows something with `overlays` and the server sends them: ours does, and servers with the AppleSkin mod. Elsewhere they are 0 and true.

### record `food-change`

What eating gives in place of what the item says.

- `nutrition: s32` — Food points; may be 0 or less, which takes food away.
- `saturation: f32` — Added to saturation, which stays at most the food level.

### `change-value: func(item: identifier, player: option<string>, change: option<food-change>) -> result<_, string>`

Changes what eating `item` gives: for the player of that UUID while it is online, or with `none` for everyone until the server stops. A player's own change beats everyone's; `none` as `change` takes it back. Only nutrition and saturation change, and only of items that can be eaten already: whether and how long they are eaten, their effects and what is left of them stay. Any mod sees and changes the same values; the last change wins. Nothing is saved: a mod sets them again when it starts and when a player joins. Our clients learn them and show them in tooltips and on the bars of `overlays`; clients of the game see the food bar the server fills. At most 1024 for everyone and 1024 of one player. On the server only. Since 0.4.75.

### `value-for: func(item: item-stack, player: string) -> option<food-value>`

`value-of` for one player, with its own changes; on the client only of its own player. Since 0.4.75.

### `set-hunger: func(player: string, food: s32, saturation: f32, exhaustion: f32) -> result<_, string>`

Sets a player's food (0 to 20), saturation (0 to the food) and exhaustion (0 to 40, as the game counts it); what lies beyond is cut to the edge. The bar shows it at once; health then comes back or goes as the game rules say. On the server only. Since 0.4.77.

## Интерфейс `item-predicate-handler`

Item predicates of advancements that the code of a mod tests (API 0.4.190), as the `ItemPredicate`s of Forge mods with their own serializers: in the conditions of the game's triggers (`minecraft:inventory_changed`, `minecraft:consume_item` and the others) an item predicate with a `type` in the namespace of the mod (`{"type": "tconstruct:tool_stack", "predicate": {...}}`) is asked of the mod. The other fields of the predicate (`items`, `count`, `components`) count as well. Without a mod of the namespace that exports the handler the `type` is passed over, as the game passes over fields it does not know. Only the criteria a player has not got yet are tested. The handler runs without the world, as `crafting-handler` does; a mod busy in a call of its own is not asked, and its predicates fail until the next change. A trigger of the mod's own, which the game does not have, the mod fires itself with `game.award-advancement`.

### `matches: func(kind: identifier, json: string, stack: item-stack) -> bool`

Whether a stack passes. `kind` is the predicate's `type`, `json` the whole predicate.

## Интерфейс `world`

Blocks and everything else that has a place. Blocks are only read and changed in loaded chunks.

### enum `heightmap`

- `world-surface` — The highest block that is not air.
- `ocean-floor` — The highest solid block.
- `motion-blocking` — The highest block that is solid or holds a fluid.
- `motion-blocking-no-leaves` — The same without leaves.

### record `random-state`

Where a random of the game's features stands (API 0.4.269), see `feature-random`: the two halves of its xoroshiro128++, and the second of the last two gaussians when nobody has taken it yet.

- `low: s64`
- `high: s64`
- `spare: option<f64>`

### record `light-level`

- `block: u8` — Light of torches, lava and the like, 0 to 15.
- `sky: u8` — Sky light before the time of day darkens it, 0 to 15.
- `brightness: u8` — What the game's mechanics see now: the brighter of block light and darkened sky light.

### record `block-area`

Blocks of a box.

- `palette: list<string>` — The different blocks in the box.
- `blocks: list<u16>` — Indices into the palette: x changes fastest, then z, then y, from the lowest corner.

### record `placed-block`

A block and where it stands (API 0.4.260).

- `pos: block-pos`
- `block: string` — As `get-block` says it.

### record `block-change`

- `pos: block-pos`
- `block: string`

### record `ray-hit`

- `pos: block-pos`
- `face: direction` — The side of the block the ray entered.
- `point: vec3`
- `block: string`

### `dimensions: func() -> list<identifier>`

The dimensions of the world.

### `game-rule: func(name: string) -> option<string>`

The value of a game rule as `/gamerule` shows it, `3` or `true` (API 0.4.226): `random_tick_speed`, `mob_griefing`, with or without `minecraft:`. None for one nobody knows and on the client.

### `game-time: func() -> s64`

Ticks the world has run.

### record `tick-pace`

How fast the game goes, by `/tick rate` and `/tick freeze`.

- `rate: f32` — Ticks in a second the game aims at, 20 at first; not how many it manages.
- `frozen: bool` — `/tick freeze` holds the world, also while `/tick step` lets some ticks pass.

### `tick-pace-now: func() -> tick-pace`

How fast the game goes now (API 0.4.237), on the server and on the client, which the server tells. A mod that shows a time in seconds divides ticks by `rate`.

### `day-time: func(dimension: identifier) -> s64`

Ticks of the dimension's day clock (a day has 24000); 0 in dimensions without one.

### `add-day-time: func(dimension: identifier, ticks: u32) -> bool`

API 0.4.204. Advance the dimension's day clock, keeping partial ticks. False without a clock. Does not advance game-time, scheduled ticks or entity ages.

### `set-day-time: func(dimension: identifier, time: s64) -> bool`

Sets the dimension's day clock to `time` ticks, as `/time set` does (API 0.4.229): the partial tick is dropped, and every player, in any dimension, is told the clock's new time at once. Dimensions whose types name the same clock see the new time too. A negative `time` counts as 0. It sets the clock whether the game rule `advance_time` is on or not (`game-rule` tells). False without a clock, and on the client. Does not change game-time, scheduled ticks or entity ages.

### record `air-point`

A point of a smooth curve over the heights of a dimension: the value there and how much it grows with each block up.

- `height: f64`
- `value: f64`
- `slope: f64`

### record `breath-band`

Up to a height, itself included, one breathes or does not.

- `up-to: s32`
- `breathable: bool`

### record `dimension-air`

What a dimension does to everything in it (API 0.4.244). A curve goes through its points, which go up by height, and stays as it is at the last ones beyond them; one without points is 1 everywhere.

- `weight: list<air-point>` — What the gravity of every entity is times, those of players, items and arrows alike.
- `drag: list<air-point>` — How far the air holds back living things that are off the ground: 1 as in the game, 0 not at all.
- `free-until: option<f64>` — Who is faster than that, in blocks a second, is held back as in the game whatever `drag` says.
- `fall: f32` — What the distance of a fall is times, for the damage it does.
- `breath: list<breath-band>` — From below; above the last one breathes. Where one does not, everything that lives runs out of air as under water, fish and those with a potion of water breathing as well. Only creative players and spectators do not.

### `set-air: func(dimension: identifier, air: option<dimension-air>) -> result<_, string>`

What the air of a dimension is like from now on, for all players of this server at once; none is as in the game (API 0.4.244). The last mod that says it has the say. It is not saved: say it when the mod starts. An error is a dimension nobody knows, heights that do not go up, and the client.  Players of our client fall and drift by the same rules there and on the server. A client of the game is told of another gravity and air drag of its own player as it goes up and down. Living bodies have `dimension_physics` for theirs; a dry place may have air of its own, `physics.set-dry-air`.

### record `place-air`

- `weight: f64`
- `gravity: option<f64>` — The gravity of everything there instead, from a dry place.
- `drag: f64`
- `fall: f32`
- `breathable: bool`

### `air-at: func(dimension: identifier, points: list<vec3>) -> list<place-air>`

What the air is like at points of a dimension, as entities there feel it (API 0.4.244); all 1 and breathable without a mod that says otherwise. Empty for a dimension that is not loaded, on the client for all but the one it is in.

### `is-loaded: func(dimension: identifier, pos: block-pos) -> bool`

### `is-ticking: func(dimension: identifier, pos: block-pos) -> bool`

Whether the chunk is loaded and near enough to a player, or held by a chunk loader, for its entities to have their ticks (API 0.4.244), as `isPositionEntityTicking`. What a mod moves by itself across the world is put there as an entity or a body when this is true, and taken away when it is not. False on the client and in the calls that build chunks.

### `get-block: func(dimension: identifier, pos: block-pos) -> option<string>`

The block state, `minecraft:oak_stairs[facing=east,half=bottom,...]`, or the id of a mod's block (`ruby:ruby_block`). None where nothing is loaded.

### `get-blocks: func(dimension: identifier, from: block-pos, to: block-pos) -> result<block-area, string>`

Every block of a box with both corners, at most 32768. Fails when a part is not loaded.

### `blocks-with-data: func(dimension: identifier, from: block-pos, to: block-pos) -> result<list<placed-block>, string>`

The blocks of a box that have a block entity (API 0.4.260): chests, furnaces and signs of the game, and the machines of mods, as `getBlockEntities` of a chunk lists them. The box may be of any height and as wide as 32 chunks each way: only sections that have such blocks are looked through. What is not loaded is left out. In no order, at most 32768 of them. An error for a larger box, for a dimension that is not loaded and on the client.

### `set-block: func(dimension: identifier, pos: block-pos, block: string) -> result<bool, string>`

Sets a block: a state (properties left out have their defaults), a state with data as in `/setblock` (`minecraft:chest{...}`) or a block a mod declared. Whether the world changed.

### `change-block: func(dimension: identifier, pos: block-pos, block: string) -> result<bool, string>`

Changes a block as the code of the game does (`setBlockAndUpdate`, API 0.4.194): `set-block` is the command `/setblock`, after which the neighbours hear that the new block changed, here they hear of the one that was there. Frosted ice melts of a change of frosted ice beside it, so a walker that freezes water block by block needs this one. What the old block held falls out, as when it breaks, unless the new one is the same block or keeps it, as a copper chest that weathers does; and half a door or half a copper chest stays the block asked for, whatever its other half is (before API 0.4.229 what was inside was gone, and the half became what the other half is). Whether the world changed; on the server only.

### `change-block-keeping-data: func(dimension: identifier, pos: block-pos, block: string) -> result<bool, string>`

Replaces a block and retains its saved data when both blocks have the same block entity type (API 0.4.270). Uses the requested state. Other replacements work as `change-block`. Accepts a state without inline NBT. Server only.

### `change-block-still: func(dimension: identifier, pos: block-pos, block: string) -> result<bool, string>`

The same without what the new block does on being put there (API 0.4.226): water and lava stand where they are until a block beside them changes, as the still ones of Minecraft before 1.13, and lava does not harden of the water beside it.

### enum `quiet-way`

What a block does on being put there by `change-block-quietly` (API 0.4.244).

- `acts` — All it does by the code of the game (`onPlace`): sand falls, a fluid flows after its usual time, a redstone torch powers what is around it.
- `fluids-wait` — The same, but a fluid waits for `wake-fluids` or a change beside it.
- `rests` — Nothing: a rail keeps the shape it was given. It only hears that the block below it changed, so one that cannot stay drops and a powered rail looks for its power.

### `change-block-quietly: func(dimension: identifier, pos: block-pos, block: string, way: quiet-way) -> result<bool, string>`

Changes a block so that nothing around it hears of it (`setBlock` with the flags 18, API 0.4.244): clients see it, no block beside it is updated or changes its shape, and a fluid beside the place does not begin to flow. A mod drains a lake or fills one block by block and has it flow with `wake-fluids` when it is done; a schematic stands as it was drawn. What the old block held falls out as with `change-block`. Properties left out have their defaults. Whether the world changed; on the server only.

### record `lifted-block`

A block `lift-block` took out of the world (API 0.4.260).

- `block: string` — Its state, as `get-block` tells it.
- `data: option<string>` — What it held, as SNBT without a place; none for a block without data. `block` with this behind it is what `set-block` takes.

### `lift-block: func(dimension: identifier, pos: block-pos) -> result<option<lifted-block>, string>`

Takes a block out of the world with all it holds, as a player lifts one with `carrying` (API 0.4.260): nothing drops, open windows close, what stood in water leaves water, and the blocks around hear of it. A machine of another mod says first what it has not told yet, and that mod hears `removed` with `machines.lifted`, so it drops nothing either; a mod that lifts a machine of its own tells its numbers itself before that. Half a door or a bed goes alone, and the other half breaks as always. None for air and for a block on its way with a piston; refused where nothing is loaded. On the server only.

### `wake-fluids: func(dimension: identifier, from: block-pos, to: block-pos, within: u32) -> result<u32, string>`

Every fluid in a box with both corners, waterlogged blocks too, flows on by itself after 0 to `within` - 1 ticks, each after a number of its own (`scheduleTick`, API 0.4.244): what `change-block-quietly` left hanging spreads or dries up. One that was to flow anyway does so when it was to. What is not loaded is left out. How many got such a tick. At most 33554432 blocks a call, and `within` is 1 to 72000; refused for more and for a dimension that is not loaded. On the server only.

### `set-blocks: func(dimension: identifier, changes: list<block-change>) -> result<u32, string>`

Sets many blocks in order, at most 32768; how many changed. Stops at the first one that fails; the ones before it stay.

### record `block-column`

A vertical span in one column, from bottom to top, both inclusive. API 0.4.204.

- `bottom: block-pos`
- `top-y: s32`

### `clear-columns: func(dimension: identifier, center: vec3, columns: list<block-column>) -> result<u32, string>`

Erases the breakable blocks in a set of columns without drops, as for an implosion. No damage or sound. Skips air, unloaded positions, the protected spawn and positions outside the border. Mods may spare blocks through the blast happening at center. At most 32768 positions including overlaps. Returns how many changed. API 0.4.204.

### record `blown-column`

A vertical span in one column, from bottom to top, both inclusive, that an explosion takes (API 0.4.226).

- `bottom: block-pos`
- `top-y: s32`
- `loot: bool` — Whether its blocks leave drops.

### enum `ray-way`

What a block does to the rays of `cast-blast` that come to it (API 0.4.226).

- `breaks` — It breaks, unless the ray has less strength than the block absorbs: that ray ends before it.
- `stands` — A ray needs the strength too, but the block stays: air.
- `lets-through` — Every ray goes on and the block stays.

### record `ray-matter`

A kind of block for the rays of `cast-blast` (API 0.4.226).

- `block: string` — As `get-block` and `block-kinds` name it.
- `absorbs: f64` — How much strength a ray loses in it, for a step of one block.
- `way: ray-way`

### record `ray-splits`

Hard blocks a ray came through throw rays of their own into random directions (API 0.4.226).

- `above: f64` — Those that absorb more than that, at least 1. Not those that let every ray through.
- `rays: u32` — How many rays each time, 1 to 8.
- `share: f64` — The part of what the block absorbs they begin with, up to 0.5.
- `random: u64` — The state of the random numbers, xorshift64* (shifts 12, 25, 27, the upper 32 bits of the product with 0x2545f4914f6cdd1d); every ray takes one for the angle around and one for that from above. The answer has the state after them.

### record `ray-samples`

Which steps of the rays from the middle to tell about (API 0.4.226): those near one of some points, creatures for one.

- `points: list<vec3>` — At most 65536.
- `within: f64`
- `rays: u32` — Of every so many rays, around and from above, one is looked at.
- `steps: u32` — Every which step of it, from `first` on. The middle is step 0.
- `first: u32`
- `least: f64` — While the ray has at least that strength.

### record `ray-blast`

An explosion by rays (API 0.4.226).

- `center: vec3`
- `power: f64` — What each ray begins with, up to 1000.
- `steps: u32` — The rays from straight up to straight down, 1 to 1024; twice as many go around.
- `reach: u32` — How far from the middle along each axis rays go at least, up to 256.
- `matter: list<ray-matter>` — Every kind of block there; a ray ends at others.
- `lost-above: f64` — A block that a ray with more strength than that breaks leaves no drops.
- `splits: option<ray-splits>`
- `samples: option<ray-samples>`

### record `ray-sample`

A ray near a point (API 0.4.226).

- `at: vec3`
- `step: u32`
- `power: f64` — The strength it came with.

### record `ray-outcome`

What the rays of an explosion did (API 0.4.226).

- `columns: list<blown-column>` — The blocks that break, for `blow-columns`.
- `samples: list<ray-sample>` — In the order of the rays: from above for each angle around.
- `random: u64` — The state of the random numbers after them; 0 without `splits`.

### `block-kinds: func(dimension: identifier, from: block-pos, to: block-pos) -> result<list<string>, string>`

The kinds of blocks in a box (API 0.4.226), up to 1024 blocks along each axis. Parts that are not loaded are left out, and there may be some that stand just beside it or no longer. On the client since API 0.4.269, for the dimension it is in.

### `cast-blast: func(dimension: identifier, blast: ray-blast) -> result<ray-outcome, string>`

Finds out what an explosion breaks (API 0.4.226) and changes nothing yet: rays go from the middle in all directions, a step of one block at a time, and lose strength in what they go through. All of them see the world as it is now, and they end where nothing is loaded. The engine does it with native code on all threads, so that a mod can let hundreds of thousands of rays go in a tick. On the server only.

### `blow-columns: func(dimension: identifier, center: vec3, columns: list<blown-column>, drop-rate: f32, gather: u32) -> result<u32, string>`

Takes blocks out of the world as an explosion does (API 0.4.226), for mods that find out themselves which blocks theirs reaches: TNT is lit, containers spill what they hold, ores, hives and machines hear of it, neighbours too. Of the drops of the columns with `loot` each stack falls with the odds `drop-rate`, 0 to 1; what falls in the same square of `gather` by `gather` blocks (1 to 16) lies there together, as high as the highest of it. No damage to entities, no sound and no particles. Skips air, what cannot be broken, unloaded positions, the protected spawn and positions outside the border. Mods may spare blocks through the blast happening at `center`. At most 262144 positions including overlaps. Returns how many went. On the server only.

### `break-block: func(dimension: identifier, pos: block-pos, drops: bool) -> bool`

Breaks a block with its effects. With `drops` its loot falls and a container spills what it holds; without, both are gone. False for air.

### `block-loot: func(dimension: identifier, pos: block-pos, tool: item-stack, player: option<string>) -> option<list<item-stack>>`

What a block would drop if `tool` broke it, by its loot table, without breaking it (API 0.4.122); with `player`, as that player breaking it (what tables ask of the one who breaks it). What a container holds is not in it. `none` for a tool the game does not know, where nothing is loaded and on the client.

### `loot-of: func(dimension: identifier, pos: block-pos, state: string, tool: item-stack, player: option<string>) -> option<list<item-stack>>`

What a block in the given state would drop if it stood at a place and `tool` broke it (API 0.4.260), whatever stands there now: for a block that hides another one and gives it back when it breaks. By its loot table alone, as `block-loot` otherwise: the table does not know what a block entity held. `none` for a state or a tool the game does not know, where nothing is loaded and on the client.

### `roll-loot: func(dimension: identifier, position: vec3, table: identifier) -> option<list<item-stack>>`

What one roll of a loot table gives at a place (API 0.4.244), as a machine that fishes or digs by itself gets it: the table knows the place, so the biome counts, and nothing else, neither tool nor luck nor who asks. Nothing is dropped. `none` for a table no pack has, where nothing is loaded and on the client.

### `loot-pool-count: func(table: identifier) -> option<u32>`

The number of pools in the loaded loot table (API 0.4.270). An empty table has zero pools. None for a missing table or on the client.

### `roll-mob-loot: func(dimension: identifier, position: vec3, kind: identifier, table: option<identifier>) -> option<list<item-stack>>`

Rolls a loot table for a freshly constructed living entity killed by a simulated player with an empty hand (API 0.4.270). With no table, uses the type's default. No entity is added to the world and no items are dropped. None for an unknown or non-creatable living type or dimension, an unloaded position, or on the client.

### `roll-fishing: func(dimension: identifier, position: vec3, rod: item-stack, treasure: bool) -> option<list<item-stack>>`

What `rod` would catch with its bobber at a place (API 0.4.244), for a net or a machine that fishes by itself: one roll of the game's fishing table, which knows the place, the rod and its Luck of the Sea, and no angler. Whether there is water at all is for the mod to look at. With `treasure` there may be some, too, as long as the water around is open as the game asks it for a bobber (five blocks wide, two deep and two of air above); without, there never is. Nothing is dropped. `none` for a rod the game does not know, where nothing is loaded and on the client.

### `block-experience: func(dimension: identifier, pos: block-pos, tool: item-stack) -> option<u32>`

The experience a block gives a player who digs it out with `tool`, without breaking it (API 0.4.178): for experience what `block-loot` is for things. Ores draw another amount each time, so ask once for each block; Silk Touch leaves nothing but that of a spawner and of a natural creaking heart. As in `block-loot` nobody asks whether the tool is the right one: in the game a spawner gives none to who digs it without a pickaxe. 0 for a block that gives none; `none` for a tool the game does not know, where nothing is loaded and on the client.

### `remove-block: func(dimension: identifier, pos: block-pos) -> bool`

Removes a block as breaking it does, with its sound, particles and game event, and lets a container spill what it holds, but drops none of the block's own loot (API 0.4.122): what the annihilation plane of AE2 does after it took the loot with `block-loot`. False for air, a place that is not loaded and on the client.

### `break-as: func(player: string, pos: block-pos) -> option<list<item-stack>>`

Breaks a block as the player would by digging it out with what they hold in the main hand, in the player's dimension and at any distance (a hammer that digs three by three). Other mods hear `block-break` and may keep the block, and their `dig-handler` hears the drops and the wear; the mod that asks hears none of its own. A block that needs the right tool leaves nothing without it, enchantments count, the tool wears, experience falls and the statistic counts as from digging. What the block leaves comes back here and does not fall: drop it with `drop-item` or give it. What a container in it held falls. In creative mode nothing is left and nothing wears. None when nothing broke: air, water, lava, bedrock and the like, a chunk not loaded, a player who is not on the server, is dead or may not build (adventure, spectator), or a mod kept the block. On the server only. Since 0.4.79. The player sees and hears it break, as others do; not twice when it is the very block of the `block-break` the mod hears now, which their client has shown (API 0.4.238).

### `break-many-as: func(player: string, positions: list<block-pos>) -> list<option<list<item-stack>>>`

`break-as` for many blocks in one call (API 0.4.190), in their order, at most 1024: what each left, none for one that did not break. Each block breaks as with `break-as`, so the tool wears by each and one that broke on the way digs the rest as the hand does. Cheaper than a call a block: the area of a hammer of three by three, the vein of a vein hammer.

### record `area-ways`

How `break-area-as` breaks (API 0.4.231).

- `quiet: bool` — Without the crumbs and the sound of each block, for anybody.
- `experience: bool` — Whether ores and the like give their experience.
- `unbreakable: bool` — Blocks nothing digs (bedrock) go too. They leave what their loot table says: bedrock nothing.

### record `area-kind`

What all blocks of one kind of an area left.

- `block: identifier`
- `broken: u32` — How many of them broke.
- `drops: list<item-stack>` — Like things together, each `count` maybe more than a stack holds.

### `break-area-as: func(player: string, positions: list<block-pos>, ways: area-ways) -> list<area-kind>`

Breaks an area at once (API 0.4.231): `break-as` for at most 32768 blocks, told by the kinds of blocks that broke and not block by block, so a tool that takes thousands of them hears a short answer. Air, water and what may not go are passed over. Nothing for more blocks than that. On the server only.

### `brush-as: func(player: string, pos: block-pos, face: direction) -> option<bool>`

One stroke of a brush on a block, as the player would with a brush, from the side `face` (API 0.4.190): suspicious sand and gravel lose a layer of dust with their sound, the first stroke rolls what is inside, the last one lets it out. None for a block a brush does nothing to, a player who is not on the server and on the client; whether the block is brushed off. The mod wears its tool itself.

### `place-as: func(player: string, pos: block-pos, block: string) -> result<bool, string>`

Places a block, a state as in `set-block`, as the player would with an item of it (API 0.4.146), in the player's dimension and at any distance: where a block can be put (air, grass, water), the player may build there (`may-build`) and nobody stands in its way. Other mods hear `block-place` and may keep it from happening or have another block put there; the mod that asks hears none of its own. The sound and the game event of placing come with it. No item is used up: what it costs the mod takes itself. Whether a block was placed; refused for a block nobody knows. On the server only.

### `may-place-as: func(player: string, pos: block-pos, block: string) -> result<option<string>, string>`

Checks the same placement rules and mod vetoes as place-as (API 0.4.270). Does not place a block. Returns the accepted state, including any replacement from a mod. The listener runs on each call, including any later place-as. Server only.

### `change-as: func(player: string, pos: block-pos, block: string) -> result<bool, string>`

Changes a block for a player (API 0.4.229), as a tool does that turns one block into another: as `change-block`, in the player's dimension and at any distance, if the player may build there (`may-build`) and no other mod keeps it from happening. Those hear `block-place`, and one may have another block put there; the mod that asks hears none of its own. Unlike `place-as` it asks neither whether the block that stands there makes room nor whether somebody is in the way, and no sound and no game event come with it. Whether the player could break the old block `may-break` tells. Whether the world changed; refused for a block nobody knows. On the server only.

### `place-item: func(dimension: identifier, pos: block-pos, toward: direction, item: item-stack, simulate: bool) -> result<bool, string>`

Places the block of an item with nobody behind it (API 0.4.149), as the formation plane of AE2 and machines that build do: at `pos`, as somebody would who looks toward `toward` and clicks the near face of the place. What is in the item comes with it, its charge and its name, and so do the sound and the game event. Nothing happens where another block stands or somebody is in the way, where the block cannot stay, with an item that has no block and with blocks for operators. With `simulate` it only says whether it would be placed. No item is used up. Whether a block was placed; refused for an item nobody knows. On the server only.

### record `placing-look`

How somebody who is not there clicks to place a block (API 0.4.244).

- `face: direction` — The face they click of whatever is at the place itself.
- `point: vec3` — Where they click it, in the block: 0 to 1 along each axis.
- `yaw: f32` — Which way they look, in degrees as a player's: a carved pumpkin turns its face to them.
- `pitch: f32`

### `place-item-looking: func(dimension: identifier, pos: block-pos, look: placing-look, item: item-stack, simulate: bool) -> result<bool, string>`

`place-item` for somebody who clicks and looks as `look` says (API 0.4.244), as the hand of a machine that has a player of its own in Minecraft for Java. On the server only.

### `click-as: func(player: string, hand: hand, pos: block-pos, face: direction, point: vec3, only-block: bool) -> bool`

A right click of a player on a block (API 0.4.194), as if their client had sent it, at any distance and in the player's dimension: the event `block-interact` for other mods, the block, then the item in `hand`; what comes of it costs the player what it costs in the game, and the arm swings. `face` and `point`, in world coordinates, are where they click. With `only-block` only the block itself answers, as a chest that opens or a bush that gives its berries: neither the event nor the item, and the arm rests; since API 0.4.269 also for a player who sneaks with something in hand. The mod that asks is busy and hears nothing of it: what its own items and blocks do with the click it does itself, before or after it asks (before API 0.4.195 such a click was done again in the next tick). Whether something came of it. On the server only.

### record `stand-in`

Somebody who is not there (API 0.4.244).

- `uuid: string` — Of the player the machine belongs to, or one of your own: mods that guard places see it.
- `name: string`
- `sneaking: bool`
- `reach: f64` — How far a bucket or a boat looks for water, in blocks: 4.5 for a player.

### enum `click-part`

What of a block and an item may answer a click (API 0.4.244).

- `whole` — The block, then the item, as when a player clicks.
- `block` — Only the block, with the item and then as with an empty hand.
- `block-with-item` — Only what the block does with the item: a cauldron, a campfire, a jukebox with a record. No door opens and no lever turns.
- `item` — Only what the item does to the block, as for somebody who sneaks: a block is placed, a hoe tills.
- `block-heard` — As `block`, but the other mods hear the click first (`block-interact`), so that a block that does its work there does it: for a machine that uses its item on the block by itself, or not at all.

### record `stand-in-click`

- `pos: block-pos`
- `face: direction`
- `point: vec3` — In world coordinates.
- `part: click-part`

### record `stand-in-entity`

- `uuid: string`
- `point: vec3` — In world coordinates.

### variant `stand-in-use`

- `block(stand-in-click)`
- `entity(stand-in-entity)` — A right click on an entity: a sheep is shorn, a cow milked, an animal fed. A mob takes them for the player of their UUID: that one's pets sit and stand up for them, and whom they tame is that one's. They get on nothing and hold no lead.
- `air` — The item is used where they look: a bucket, a boat, an egg.

### record `stand-in-deed`

One try of `act-as`.

- `position: vec3` — Where the eyes are.
- `yaw: f32`
- `pitch: f32`
- `what: stand-in-use`

### record `stand-in-done`

- `done: option<u32>` — The deed something came of; those after it were not tried. None when nothing came of any.
- `items: list<item-stack>` — The slots as they are now, and after them what they got and no slot had room for.

### `act-as: func(dimension: identifier, who: stand-in, items: list<item-stack>, deeds: list<stand-in-deed>) -> result<stand-in-done, string>`

Somebody who is not there does what a player does, for a machine that acts like one (API 0.4.244): the fake player of Forge. They have `items` in their slots, at most 36, and hold the first; what it costs a player it costs them. The deeds are tried one after another until something comes of one. Nobody sees them, they are in nobody's way, win no advancements and open no windows: a block that would only open one did nothing. Other mods hear of what they do as of a player's doings. The mod that asks is busy and hears nothing of it, as with `click-as`. Refused for a dimension not loaded, an item nobody knows, a wrong UUID and more than 36 slots. On the server only.

### record `stand-in-mob-deed`

One direct mob interaction from the eyes of a temporary player (API 0.4.270).

- `position: vec3`
- `yaw: f32`
- `pitch: f32`
- `target: string`

### `act-as-mob: func(dimension: identifier, who: stand-in, items: list<item-stack>, deed: stand-in-mob-deed) -> result<stand-in-done, string>`

Runs a mob's own interaction with a temporary player's first held stack (API 0.4.270). Uses the same inventory and eye coordinates as act-as. Bypasses the outer click, name tags, spawn eggs and item-side fallback. Server only.

### `may-break-as-stand-in: func(dimension: identifier, who: stand-in, pos: block-pos, tool: item-stack) -> result<bool, string>`

Runs may-break for a temporary player holding tool (API 0.4.270). Other mods can veto the break. Nothing is broken. Server only.

### `may-mob-grief: func(uuid: string) -> bool`

Checks the mob griefing game rule and sends `mob-grief` to other mods (API 0.4.270). False for players, missing entities and on the client. Changes no blocks.

### `break-quietly-as-stand-in: func(dimension: identifier, who: stand-in, pos: block-pos, tool: item-stack) -> result<option<list<item-stack>>, string>`

Quietly breaks a block as a temporary player holding tool (API 0.4.270). Checks protection and other mods once. Returns the drops instead of spawning them. No break sound, particles or experience. None if refused. Server only.

### `may-place-as-stand-in: func(dimension: identifier, who: stand-in, pos: block-pos, block: string) -> result<option<string>, string>`

Runs may-place-as for a temporary player (API 0.4.270). Returns the accepted state after mod vetoes and replacements. Nothing is placed. Server only.

### `shear-block: func(player: string, pos: block-pos, face: direction) -> bool`

What shears do to a block (API 0.4.194), as if the player clicked the side `face` of it with them, whatever it holds: a pumpkin is carved and gives its seeds, a full hive or nest its honeycombs, and its bees come out angry unless a campfire smokes below. No item wears and no statistic counts; the tool is the asking mod's. Whether there was something to shear. On the server only.

### `shear-block-as-stand-in: func(dimension: identifier, who: stand-in, pos: block-pos, face: direction, tool: item-stack) -> result<bool, string>`

Shears a pumpkin, hive or nest with this stack in a temporary player's hand (API 0.4.270). Drops are spawned using the supplied shears. No wear or statistics. Server only.

### `press-block: func(dimension: identifier, pos: block-pos) -> bool`

Presses a block with nobody behind it (API 0.4.232), as an empty hand would: a lever, a button, a repeater, a comparator or a note block answers, a door, a trapdoor or a fence gate that opens by hand swings, a jukebox lets its record out. Blocks that open a menu or need a player, and blocks of mods that hear clicks, do nothing. Whether something happened. On the server only.

### `hit-block: func(dimension: identifier, pos: block-pos) -> bool`

Hits a block with nobody behind it (API 0.4.244), as somebody who begins to dig it (`BlockState.attack`): a note block plays, redstone ore lights up, a dragon egg goes elsewhere. Nothing is dug (`dig-part-with` and `dig-with` do that), and blocks of mods that hear the blows of players hear nothing. Whether it was one of those three. On the server only.

### `shoot-block: func(dimension: identifier, pos: block-pos, face: direction, point: vec3, shooter: option<string>) -> bool`

A shot of the mod that is no entity strikes a block at `point` of its side `face` (API 0.4.259), as `onProjectileHit` of the game tells the block: a target gives its signal and counts for `shooter`, a bell rings where it can swing, a big dripleaf tips, amethyst chimes. As with every shot that is not one of `#minecraft:impact_projectiles`, a decorated pot and a chorus flower stay whole. `shooter` is the UUID of who shot. The advancement for the bull's eye asks for an entity and does not come. False where nothing is loaded. On the server only.

### `use-item: func(dimension: identifier, pos: block-pos, face: direction, item: item-stack) -> result<option<item-stack>, string>`

Uses an item on a block with nobody behind it (API 0.4.166), for a mob that works with what it holds and for anything else without slots: what `machines.use-on` does with the item of a slot. A hoe, an axe or a shovel changes the block and wears, a bucket pours or fills, flint and steel lights, bone meal grows, shears and a brush work as in a dispenser, honeycomb waxes copper; a bucket only alone. A spawn egg lets out its mob, an armor stand stands up and a firework rocket goes up (API 0.4.174). `face` is the face of the block it is used on. What the stack became, to put back where it came from (air when it is used up or broke); none when nothing happened. Refused for an item nobody knows. On the server only.

### `transformed: func(dimension: identifier, pos: block-pos, face: direction, item: item-stack) -> option<string>`

The block a player's use of an item on the side `face` of a block would leave there (API 0.4.229), reckoned as the game's `useOn` does it but not done: nothing changes, nothing wears or is used up, nothing is heard or seen, and the game's random numbers stay as they were. Tried in the game's order: an item of the tag `minecraft:douses_campfires` puts out a lit campfire; honeycomb waxes copper; shears stop a growing plant (kelp, cave vines, weeping and twisting vines); an item with the component `block_transformer` (the game's axe, shovel and hoe, or an item of a mod with one) strips, scrapes and unwaxes, makes a path or tills, as its transformer has it, so not on a side it refuses nor where it wants air above; flint and steel or a fire charge lights a campfire, a candle or a candle cake. In the game what a block itself does at a click (a door or a chest opens) comes first unless the player sneaks; of that only the campfire's is reckoned here. The new state, as `minecraft:farmland[moisture=0]`; none when the item does nothing of these to the block itself (bone meal, a block it would place, a fire it would set beside), for an item nobody knows, where nothing is loaded, and on the client.

### record `dug`

What a block left to a tool, and the tool after it.

- `drops: list<item-stack>`
- `tool: item-stack` — Worn by the block; air when it broke.

### `dig-with: func(dimension: identifier, pos: block-pos, tool: item-stack) -> result<option<dug>, string>`

Breaks a block with a tool, or with air for an empty hand, with nobody behind it (API 0.4.166): what `machines.dig` does with the tool of a slot. The enchantments of the tool count, and a block that needs the right tool leaves nothing without it. What it leaves comes back here and does not fall; what a container in it held falls. None when the block does not break: air, fluids, bedrock and the like, a chunk not loaded. Refused for an item nobody knows. On the server only.

### `after-dig: func(dimension: identifier, pos: block-pos, block: string, tool: item-stack) -> result<_, string>`

What comes after a player broke this block with this tool, and `dig-with` leaves out: ores, sculk and spawners drop their experience if the tool is the right one, an infested block lets its silverfish out. `block` is the state that was there, as in `get-block`. Refused for a block or an item nobody knows. On the server only. API 0.4.244.

### `dig-part-with: func(dimension: identifier, pos: block-pos, tool: item-stack) -> result<option<f32>, string>`

How much of a block that tool digs in a tick, 1 being all of it (API 0.4.244): what `machines.dig-part` tells of the tool of a slot, for one that lies in no slot, as that of a machine on a moving structure. Air for an empty hand. None where `dig-with` breaks nothing. Refused for an item nobody knows. On the server only.

### `set-cracks: func(dimension: identifier, pos: block-pos, stage: option<u8>) -> bool`

Shows how far a block is dug through (API 0.4.168), as the cracks of a player who mines it: 0 to 9, none to take them away. For tools and machines that take their time; the block itself does not change. Players within 32 blocks see it. The cracks go away by themselves 20 seconds after the last call; when the block is gone, take them away. One picture a block, and those of players beside it. False for another number and where nothing is loaded. On the server only.

### `take-source: func(dimension: identifier, pos: block-pos, simulate: bool) -> option<identifier>`

Takes a source of a fluid out of the world as an empty bucket does (API 0.4.149), water out of a block that stands in it as well: the fluid, of which that is a bucket. With `simulate` it stays there. None where no source is. On the server only.

### enum `poured`

What became of a source a mod puts into the world (API 0.4.149).

- `refused` — It does not go there: something is in the way, or the same source is there already.
- `stands` — It is there now.
- `steams` — It was water in a place where that steams away.

### `put-source: func(dimension: identifier, pos: block-pos, fluid: identifier, simulate: bool) -> result<poured, string>`

Puts a source of a fluid into the world as a dispenser empties a bucket (API 0.4.149): into air, into what gives way to fluids, and water into a block that can stand in it. Fluids of mods as well, if they flow in the world. The game event comes with it, sounds do not. With `simulate` nothing changes, and `stands` says that it would go there. An error for a fluid nobody knows and for one that is in tanks only. On the server only.

### `fluid-number-at: func(dimension: identifier, pos: block-pos) -> s32`

The fluid in a block by its number (API 0.4.182), as `networks.fluids` numbers fluids, with its data: a fluid of a mod that lies there with data, as a potion poured out of its bucket, has the number of that fluid with data (`networks.data-of` tells what it is), others their own; sources and the fluid that flows from them alike. 0 where no fluid is, where nothing is loaded and on the client. For `touch-handler`: which potion somebody stands in.

### `take-source-number: func(dimension: identifier, pos: block-pos, simulate: bool) -> option<s32>`

As `take-source`, but the fluid by its number, with its data (API 0.4.182).

### `put-source-number: func(dimension: identifier, pos: block-pos, fluid: s32, simulate: bool) -> result<poured, string>`

As `put-source`, but the fluid by its number (API 0.4.182): a fluid with data lies there with it and flows on with it.

### record `flowing`

How the fluid in a block flows, for `flows` (API 0.4.244).

- `fluid: s32` — The number of the fluid, as `fluid-number-at` tells it; 0 where none is.
- `push: vec3` — The way it pushes what floats in it, one block long (`FluidState.getFlow`): from high to low, and down beside a wall it falls along. All zeros for a fluid that stands still.

### `flows: func(dimension: identifier, places: list<block-pos>) -> list<flowing>`

How the fluid flows in each of these blocks (API 0.4.244), in their order: what a water wheel goes by. A bubble column does not flow by itself: `get-block` tells it. Fluid 0 without a push where no fluid is, where nothing is loaded and on the client. At most 4096 blocks in a call; the rest get no answer.

### `is-free: func(dimension: identifier, pos: block-pos, boxes: list<tuple<vec3, vec3>>) -> bool`

Whether nobody who keeps blocks from being built, a player, a mob, a boat, stands in these boxes of the block at `pos` (API 0.4.146): each the corners of the least and the most pixels, 0 to 16, as in `machines.set-part-boxes`. For blocks whose shape the mod makes: ask before you place or change one. False where nothing is loaded. On the server only.

### `outline: func(dimension: identifier, pos: block-pos) -> list<tuple<vec3, vec3>>`

The boxes of the outline of the block at `pos` (API 0.4.195), which the crosshair finds: each the corners of the least and the most pixels, 0 to 16. None for air, for fluids, for blocks without an outline and where nothing is loaded. On the client as well (API 0.4.229; before that none), for one who looks with the thing the player holds, as the crosshair does: scaffolding is a whole block with scaffolding in the hand. So a preview draws each block by its own shape.

### `collision: func(dimension: identifier, pos: block-pos) -> list<tuple<vec3, vec3>>`

The boxes things bump into in the block at `pos` (API 0.4.229), measured as those of `outline`: a fence is a block and a half high, a torch, grass and water have none. They are those `raycast-solid` stops at: scaffolding has the ones somebody stands on, powder snow none. None where nothing is loaded. On the client as well. With `is-free` a mod asks whether a block like this one would have room elsewhere.

### `block-data: func(dimension: identifier, pos: block-pos, path: string) -> option<string>`

Data of the block entity as SNBT: all of it with an empty path, or what an NBT path (`Items[0].id`) finds first.

### `merge-block-data: func(dimension: identifier, pos: block-pos, data: string) -> result<_, string>`

Merges an SNBT compound into the block entity's data, as `/data merge block` does.

### `set-container-name: func(dimension: identifier, pos: block-pos, name: option<text>) -> bool`

Sets the custom title of a nameable vanilla container, or clears it with none (API 0.4.270). The title is used when the container next opens. Server only.

### `dye-sign: func(dimension: identifier, pos: block-pos, viewer: vec3, colour: string) -> bool`

Applies a dye colour directly to the side of a sign facing `viewer` (API 0.4.270). Uses the sign's rotation and a dye name such as `light_blue`. Plays the dye sound if the colour changed. Server only.

### `biome: func(dimension: identifier, pos: block-pos) -> option<identifier>`

### `set-biome: func(dimension: identifier, from: block-pos, to: block-pos, biome: identifier, replaces: list<identifier>) -> result<u32, string>`

Makes the land from one corner to the other another biome (API 0.4.166), as `/fillbiome` does: taint that creeps, land that is cleansed. Biomes lie in cells of 4×4×4 blocks, so whole cells change, those of both corners too; at most 32768 cells in a call. With `replaces`, ids and `#tags` of biomes, only cells with one of those change. How many cells changed; players who see them hear of it at once, in one packet a call, so many cells in one call are better than many calls. Refused for a biome nobody knows and where a chunk is not loaded. On the server only. `place` of `feature-handler` may ask it as well (API 0.4.232): the cells change with the blocks of the feature, `biome` tells the old one until then, and only biomes the dimension's generator has are known there: those of its biome source and of `[[world_biomes]]`.

### `leave-entity: func(dimension: identifier, pos: vec3, entity: string) -> result<_, string>`

Leaves an entity in the land that `place` of `feature-handler` puts a feature on (API 0.4.269): the wraith of a graveyard, the ravens of a monolith. `entity` is its type and what it is saved as, `minecraft:armor_stand{Rotation:[90f,0f]}`; a mob stays there for good only with `PersistenceRequired:1b`. It comes into the world with the chunk, and only if the feature puts blocks. At most 256 for one place, in the nine chunks around it. One that grows from a sapling leaves none. Anywhere else it is refused: `entities.spawn` is for that.

### `generated-biome: func(dimension: identifier, pos: block-pos) -> option<identifier>`

The biome the world's generator puts into the cell of 4×4×4 blocks a place is in (API 0.4.232), whatever stands there now: what a land that was changed was before (`getBiomeGenAt` of 1.7.10, `BiomeSource.getNoiseBiome`). In a world made by another version it is what today's generator would put. None for a dimension that is not there and one without a generator, and on the client. Works in `place` of `feature-handler` too.

### `generated-height: func(dimension: identifier, x: s32, z: s32, heightmap: heightmap) -> option<s32>`

The y above the highest block of a column that counts for the heightmap, as the generator's noise makes it, before its surface, caves, structures and features, whatever stands there now and whether or not it is loaded (API 0.4.244; `ChunkGenerator.getBaseHeight` of the game). It is worked out anew on every call, so keep what you ask for again. None for a dimension that is not there and one without a generator, and on the client. Works in `place` of `feature-handler` and in `carve` of `carver-handler` too, for any column of their dimension.

### `terrain-height: func(dimension: identifier, x: s32, z: s32, heightmap: heightmap) -> option<s32>`

The y above the highest block of a column as the land was before anything was put on it (API 0.4.269): with its surface and its caves, without structures, trees and what else came later (`WORLD_SURFACE_WG` and `OCEAN_FLOOR_WG` of the game). Only `world-surface` and `ocean-floor` are kept, and only code that puts something on the land may ask: `place` of `feature-handler` and `build` of `layout-handler`, for the chunks around them. None for the others and everywhere else: the game forgets it when a chunk is done.

### `feature-random: func() -> option<random-state>`

Where the random that the game draws the features of a chunk from stands (API 0.4.269), while `place` of `feature-handler` runs; none everywhere else. A feature of the game goes on drawing from it, and its placement draws the next place after that. A mod whose feature has to stand block for block where the one of the original does, with everything after it, takes the state, draws as the original does (`WorldgenRandom`: every number of the high bits of xoroshiro128++) and gives it back with `leave-feature-random`. For the rest `random` of `feature-place` is enough.

### `leave-feature-random: func(state: random-state)`

Gives the random back as the feature leaves it (API 0.4.269), also of a feature that puts nothing. Without it the game goes on as if the feature had drawn one number. Does nothing outside `place` of `feature-handler`.

### `seed: func() -> s64`

The seed of the world, one for all its dimensions (API 0.4.244): for code that has to find the same places as the generator of a mod did, as a structure's (`RandomSpreadStructurePlacement`) or an ore vein's. 0 on the client, which is not told.

### `world-type: func() -> option<string>`

The kind of world of a mod this one was made as, its full id (`[[world_types]]`, API 0.4.244). None for a world of the game's own kinds, and on the client.

### `light: func(dimension: identifier, pos: block-pos) -> option<light-level>`

The light as the last tick left it: a lamp set in this tick shines from the next one on, as for the game's own mechanics.

### `height: func(dimension: identifier, x: s32, z: s32, heightmap: heightmap) -> option<s32>`

The y above the highest block of a column that counts for the heightmap.

### `raycast: func(dimension: identifier, from: vec3, to: vec3, fluids: bool) -> option<ray-hit>`

The first block whose outline a line meets, at most 256 blocks long. `fluids` also stops at fluid sources, as high as they stand in their block; on the client they filled all of it before (API 0.4.229). Ends without a hit where nothing is loaded.

### `raycast-fluids: func(dimension: identifier, from: vec3, to: vec3) -> option<ray-hit>`

As `raycast` with `fluids`, but it also stops at a fluid that is not a source, however little of it there is, as the entropy manipulator of AE2 aims (API 0.4.122): the first block outline or fluid the line meets. On the client as well (API 0.4.229; before that none).

### `raycast-solid: func(dimension: identifier, from: vec3, to: vec3) -> option<ray-hit>`

As `raycast` without `fluids`, but it stops at what things bump into, not at outlines, as shots do (API 0.4.158): it goes through grass, torches and signs, and over the bottom slab of a block. On the client as well (API 0.4.229; before that none).

### record `sweep-way`

A way something of the mod goes in this tick, for `sweep` (API 0.4.244).

- `from: vec3`
- `to: vec3`

### record `swept-entity`

Somebody beside a way (API 0.4.244).

- `uuid: string`
- `kind: identifier`
- `low: vec3` — The corners of the box, as `entities.boxes` tells it.
- `high: vec3`

### record `swept`

What is on a way, for `sweep` (API 0.4.244).

- `loaded: bool` — Whether the chunk it begins in is loaded. Nothing else is told of a way that begins where nothing is.
- `fluid: s32` — The fluid it begins in, as `fluid-number-at` tells it.
- `solid: option<ray-hit>` — What `raycast-solid` finds on it.
- `wet: option<ray-hit>` — What `raycast-fluids` finds on it.
- `entities: list<swept-entity>` — Those a shot can hit (`Entity.canBeHitByProjectile`: neither the dead nor things that lie around nor spectators) whose boxes touch the box around the way, that box being as much wider on every side as `near` says. At most 256.

### `sweep: func(dimension: identifier, ways: list<sweep-way>, near: f64) -> list<swept>`

What shots, grains and the like of the mod meet in this tick, all of them in one call (API 0.4.244): for each way what `raycast-solid`, `raycast-fluids`, `fluid-number-at` and a look at the entities around would tell one by one. At most 4096 ways, each at most 256 blocks long; the rest get no answer. `near` is from 0 to 16. An empty list on the client and for a dimension that is not there.

### `can-stay: func(dimension: identifier, pos: block-pos, block: string) -> result<bool, string>`

Whether a block, a state as in `set-block`, could stay at a place (API 0.4.194): a torch needs a wall, a flower earth. It says nothing of what is there now. Refused for a block nobody knows; false where nothing is loaded. On the server only.

### record `placing`

What a click with the item of a block would come to (API 0.4.229), for `placing-of`.

- `pos: block-pos` — Where the block would go: the place of the clicked block if that makes room for it, as grass and a single snow layer do for any block and a slab for one of its kind, else the place before the clicked face.
- `takes-clicked: bool` — The clicked block makes room for it (`BlockPlaceContext.replacingClickedOnBlock`).
- `room: bool` — What is at `pos` makes room for it (`BlockPlaceContext.canPlace`).
- `state: option<string>` — The state the block would take there (`Block.getStateForPlacement`), as `get-block` writes it, by the clicked face and point, by where the player looks and by what is around: the axis of a log, the half of a slab, the sides a fence joins. None when it has none there, as a ladder without a wall and a bed without room for its other half.

### `placing-of: func(player: string, item: identifier, pos: block-pos, face: direction, point: vec3) -> option<placing>`

What would come of a click of a player with an item that places a block, at any distance and in the player's dimension (API 0.4.229): `pos` is the clicked block, `face` its side and `point` the place on it, in world coordinates. The player need not hold the item. Nothing is placed, and these are not asked: whether the block can stay there (`can-stay`; a flower on stone has a state all the same), whether somebody is in its way (`is-free`), whether the player may build (`may-build`). A torch or a sign answers as the block that stands, not as the one on a wall. For tools that build for a player: put the state there with `change-as` or `place-as`. None for an item without a block, for a player who is not there, where nothing is loaded and on the client.

### record `portal-way`

Where a portal leads.

- `dimension: identifier`
- `position: vec3` — The feet of who comes out, in a portal there; the platform of the End, the outer islands.
- `turn: f32` — Degrees they turn on the way: 90 or -90 when the two portals stand across each other.

### `portal-way-of: func(dimension: identifier, pos: block-pos, width: f32, height: f32) -> option<portal-way>`

Where the portal block at `pos` would take what stands in the middle of it and is so wide and high (API 0.4.244), as the game works it out when something goes (`getPortalDestination`): nether portals and those of mods, end portals and end gateways. A portal on the other side is looked for and, as in a trip, built where there is none; the chunk there is loaded and stays so for 15 seconds. Nobody goes, and `portal-handler` is not asked. None where no portal is, and where it takes nobody. On the server only.

### `fire-at: func(dimension: identifier, pos: block-pos) -> option<string>`

The fire flint and steel would light at a place (API 0.4.194): soul fire on soul sand, fire that holds on to what burns beside it, and, in an empty frame, the fire that becomes a portal once it is set (API 0.4.229). None where none can burn, the place is not air or nothing is loaded. Set it with `set-block`. On the server only.

### `light-tnt: func(dimension: identifier, pos: block-pos, by: option<string>) -> bool`

Lights the TNT at a place, the game's or a mod's (API 0.4.194): the block goes, lit TNT that belongs to `by`, a UUID, stands there. False where no TNT is, and when the game rule `tnt_explodes` is off. On the server only.

### `age-copper: func(dimension: identifier, pos: block-pos, simulate: bool) -> bool`

Copper without wax, the game's or a mod's with `[blocks.weathers]`, ages as by a random tick that comes to it (API 0.4.194): whether it becomes older depends on the copper around. Whether such copper is there; with `simulate` nothing changes. On the server only.

### `push-row: func(dimension: identifier, pos: block-pos, toward: direction, pull: bool, simulate: bool) -> bool`

Moves a row of blocks by one as a piston does (API 0.4.194), without one: the block at `pos` and up to 11 behind it toward `toward`, with the things on them, unless something that does not move is in the way; what breaks under a piston at the end breaks. Slime and honey pull nothing along. `pull` only says from which side it is seen to be moved: glazed terracotta is pushed, not pulled. Whether it moves; with `simulate` nothing changes. No sound. On the server only.

### `is-sturdy: func(dimension: identifier, pos: block-pos, face: direction) -> option<bool>`

Whether a face of the block at a place is whole, so that a torch, a lever or a painting holds on to it (API 0.4.158): that of stone, of the lower side of a bottom slab, not that of a fence. None where nothing is loaded. On the server only.

### `holds-middle: func(dimension: identifier, pos: block-pos, face: direction) -> option<bool>`

Whether the middle of a face of the block at a place holds something small, as the top of a fence holds a torch (`Block.canSupportCenter`, API 0.4.244). None where nothing is loaded. On the server only.

### record `block-facts`

What a block state is, wherever it stands. Since API 0.4.109.

- `hardness: f32` — How long it takes to dig, as the game counts it: 1.5 for stone, 50 for obsidian, 0 for what breaks at once, -1 for what nobody breaks (bedrock).
- `blast-resistance: f32` — How much of an explosion it stands: 6 for stone, 1200 for obsidian.
- `needs-tool: bool` — It drops anything only when dug with the right tool (stone needs a pickaxe).
- `replaceable: bool` — A block put here takes its place, as on air, grass, water or a snow layer.
- `light: u8` — The light it gives, 0 to 15.
- `has-data: bool` — It has a block entity, data of its own (a chest, a furnace, a sign).
- `properties: list<tuple<string, string>>` — Its properties in this state, name and value, in the game's order.

### record `dimension-bounds`

Where a dimension's blocks can be. Since API 0.4.109.

- `min-y: s32` — The lowest y, -64 in the overworld.
- `height: u32` — How many layers of blocks there are from it up, 384 in the overworld.

### record `dimension-facts`

What the type of a dimension (its `dimension_type` file) says of it, as the engine goes by it (API 0.4.229), for `dimension-info`. The yes-or-no attributes are the values the type gives them: a biome or a timeline may say otherwise at a place or an hour.

- `dimension-type: identifier` — The id of its type: `minecraft:overworld`, `minecraft:the_nether`, `minecraft:the_end` or that of a pack.
- `has-skylight: bool` — Sky light reaches it (`has_skylight`): the overworld and the End, not the Nether.
- `has-ceiling: bool` — A roof of bedrock hangs over it (`has_ceiling`): the Nether.
- `has-fixed-time: bool` — Its time stands still, neither day nor night (`has_fixed_time`): the Nether and the End.
- `water-evaporates: bool` — Water poured there boils away and ice that breaks leaves none (`minecraft:gameplay/water_evaporates`; `ultraWarm` of older versions): the Nether.
- `fast-lava: bool` — Lava flows faster and farther (`minecraft:gameplay/fast_lava`): the Nether.
- `respawn-anchor-works: bool` — A respawn anchor sets the spawn and does not explode (`minecraft:gameplay/respawn_anchor_works`): the Nether.
- `piglins-zombify: bool` — Piglins and hoglins turn into zombified ones (`minecraft:gameplay/piglins_zombify`): not in the Nether.
- `can-start-raid: bool` — A raid can start there (`minecraft:gameplay/can_start_raid`): not in the Nether.
- `coordinate-scale: f64` — Its blocks per block of the overworld on a trip through a portal (`coordinate_scale`): 8 in the Nether, 1 in the overworld and the End.
- `ambient-light: f32` — How bright it is there without light (`ambient_light`): 0 in the overworld, 0.1 in the Nether, 0.25 in the End.
- `min-y: s32` — The lowest y (`min_y`) and how many layers of blocks there are from it up (`height`), as `bounds` tells while it is loaded.
- `height: u32`
- `logical-height: u32` — How many layers from the lowest up it uses for travel (`logical_height`), as `logical-height` tells.

### `block-info: func(state: string) -> option<block-facts>`

What a block state is: written as in `get-block`, properties left out with their defaults, or the id of a block a mod declared. None for a block nobody knows. On the server; on the client as well (API 0.4.194), at first only for states written out with all properties, as `get-block` gives them, since API 0.4.244 for any. Since API 0.4.109.

### enum `state-flip`

How a block is flipped, seen from above (API 0.4.244): `left-right` swaps north and south, `front-back` west and east.

- `none`
- `left-right`
- `front-back`

### `turned-state: func(state: string, flip: state-flip, quarters: u32) -> option<string>`

A block state as it is in a build that is flipped and then turned (`BlockState.mirror` and `BlockState.rotate`, API 0.4.244), as structures of the game and `moving.put-back` turn theirs: `quarters` clockwise, seen from above. Sides, axes, rails, hinges and the corners of stairs go along; what stands upright stays so. For a block nobody knows none. The state and the side as for `block-info`.

### `bookshelves: func(dimension: identifier, pos: block-pos) -> option<s32>`

API 0.4.204. Enchanting power as an enchanting table here sees it, in whole bookshelves, including mod blocks and obstructed lines of sight. None without a loaded position.

### `can-survive: func(dimension: identifier, pos: block-pos, state: string) -> option<bool>`

Whether `state` can stay at `pos` by the game's support rules (API 0.4.270). Nothing is placed. None for an unknown state, an unloaded position or dimension, or on the client.

### `crop-age: func(state: string) -> option<tuple<u32, u32>>`

Current age and ripe age of a crop state (API 0.4.270). None for other states and on the client.

### `crop-state-at-age: func(state: string, age: u32) -> option<string>`

The named crop state with its age changed (API 0.4.270). None for an invalid age or state.

### `blocks-motion: func(state: string) -> option<bool>`

Whether a block state stops what moves and what flows (API 0.4.194), as stone, a slab and a fence do, and a torch, a flower, a rail and cobweb do not (`BlockState.blocksMotion`): water washes the others away. The state and the side as for `block-info`.

### enum `push-reaction`

What a piston does to a block (`PushReaction`, API 0.4.244).

- `push-pull` — It moves with the piston, there and back.
- `popped` — It breaks when it is pushed, and cannot be pulled: a torch, a pumpkin.
- `immovable` — It never moves and stops the piston: obsidian, a block with data.
- `push` — It is pushed and never pulled: glazed terracotta.

### `push-reaction-of: func(state: string) -> option<push-reaction>`

What a piston does to a block state (API 0.4.244). A block that cannot be broken at all is `push-pull` here as in the game; pistons look at its hardness besides. None for a block nobody knows. The state and the side as for `block-info`.

### `occludes: func(state: string) -> option<bool>`

Whether a block state hides what is behind it (`BlockState.canOcclude`, API 0.4.199): stone, logs and also slabs and stairs by their shape do; leaves, glass, fences, plants and air do not. The state and the side as for `block-info`.

### `full-block: func(state: string) -> option<bool>`

Whether the outline of a block state is the whole block (`Block.isShapeFullBlock`, API 0.4.217): stone, glass and leaves are; slabs, stairs, fences and plants are not. The state and the side as for `block-info`; on the client since API 0.4.232, before that always none.

### `ignited-by-lava: func(state: string) -> option<bool>`

Whether lava sets a block state on fire (`BlockState.ignitedByLava`, API 0.4.244): planks, logs, leaves and wool do; stone does not. It is not how readily fire eats it. The state and the side as for `block-info`.

### record `state-shape`

The boxes of a block state, for `shape-of`: each the corners of the least and the most pixels, 0 to 16.

- `outline: list<tuple<vec3, vec3>>` — What the crosshair finds (`getShape`), as `outline` gives it.
- `collision: list<tuple<vec3, vec3>>` — What things bump into (`getCollisionShape`), as `collision` gives it.

### `shape-of: func(state: string) -> option<state-shape>`

The boxes of a block state wherever it stands (API 0.4.244), as at the place 0 0 0 with nothing around it: a block nobody has put down yet can be asked for its shape. What a machine makes of its own shape (`machines.set-part-boxes`) is not in it. None for a block nobody knows. The state and the side as for `block-info`. Works in `place` of `feature-handler` and in `build` of `layout-handler` too (API 0.4.269).

### `map-color: func(state: string) -> option<u8>`

The number of the colour a block state has on maps (`MapColor.id`, API 0.4.244), 0 to 63: 0 is none, 1 is grass. A colour of `map-colors` is this times 4 and a brightness. The state and the side as for `block-info`; none on the client.

### record `block-traits`

What a block does to who walks on it and to fire (API 0.4.237), for `traits-of`.

- `speed-factor: f32` — How fast one walks on it, 1 for most blocks, 0.4 on soul sand and honey.
- `jump-factor: f32` — How high one jumps from it, 1 for most blocks, 0.5 from honey.
- `ignite-odds: u32` — How easily it catches fire from fire next to it, and how soon fire eats it (`FireBlock.getIgniteOdds` and `getBurnOdds`): 5 and 20 for planks, 0 and 0 for what never burns and in a waterlogged state.
- `burn-odds: u32`

### `traits-of: func(state: string) -> option<block-traits>`

What a block state does to walking and to fire (API 0.4.237). The state and the side as for `block-info`.

### record `block-sounds`

The sounds of a block, its `SoundType` (API 0.4.146).

- `volume: f32`
- `pitch: f32`
- `broken: identifier` — When it breaks. The game plays this and `placed` a little different: at half the volume and a half, and at four fifths of the pitch.
- `step: identifier`
- `placed: identifier`
- `hit: identifier` — Each hit while it is dug, at an eighth of the volume and a bit, at half the pitch.
- `fall: identifier`

### `sounds-of: func(state: string) -> option<block-sounds>`

The sounds of a block state, written as for `block-info` (API 0.4.146). None for a block nobody knows. On the client too (API 0.4.244).

### `block-properties: func(block: identifier) -> list<tuple<string, list<string>>>`

The properties of a block and all values of each, in the game's order (API 0.4.146): `axis` with `x`, `y`, `z` for a log. Empty for a block without any and for one nobody knows. On the client too (API 0.4.244).

### `bounds: func(dimension: identifier) -> option<dimension-bounds>`

Where the blocks of a dimension can be; none for a dimension that is not loaded. On the server; on the client as well (API 0.4.197), for the dimension its player is in. Since API 0.4.109.

### `logical-height: func(dimension: identifier) -> option<u32>`

How many layers from the lowest up a dimension uses for travel (`logical_height`, API 0.4.197): 384 in the overworld, 128 in the Nether, whose blocks go up to 256. Portals stand no higher, and chorus fruit takes nobody above it. None for one that is not loaded, and on the client for other dimensions than its player's.

### `sea-level: func(dimension: identifier) -> option<s32>`

The sea level of a dimension (API 0.4.194), 63 in the overworld; none for one that is not loaded. On the server only.

### `dimension-info: func(dimension: identifier) -> option<dimension-facts>`

What the type of a dimension says of it (API 0.4.229), whether anything of it is loaded or not; none for a dimension the world does not have. On the server only.

### `inside-border: func(dimension: identifier, pos: block-pos) -> bool`

Whether a block is inside the world border (API 0.4.194). On the server only.

### record `border`

The world border of a dimension, as it is in this tick.

- `center-x: f64`
- `center-z: f64`
- `size: f64` — How many blocks it is wide.

### `border-of: func(dimension: identifier) -> option<border>`

Where the world border of a dimension is (API 0.4.244), whether the dimension is loaded or not; none for one the world does not have. On the client of the one it is in.

### `may-build: func(player: string, dimension: identifier, pos: block-pos) -> bool`

Whether a player may change the block at `pos` as when building: not in adventure or spectator mode, not near the world's spawn while that is protected (`spawn-protection`, not for operators) and inside the world border. False for a player who is not on the server. Tools of mods that change blocks for a player ask this first. On the server only. Since API 0.4.109.

### `may-break: func(player: string, positions: list<block-pos>) -> list<bool>`

Whether a player could break the blocks at these places of their dimension right now, as far as the player, the place and other mods go (API 0.4.229); an answer for each place in its order, at most 1024. The player breaks blocks at all: no spectator, in adventure mode only what the tool in the main hand may break, in creative mode with no sword, with a debug stick never; blocks of operators only an operator. The place is loaded, inside the world border and not in the protected spawn. Then other mods hear `block-break`, as if the block broke now, and may keep it; the mod that asks hears none of its own. How hard a block is is not asked, nor whether there is one. This is what Forge's mods ask with `BlockEvent.BreakEvent` before they change a block for a player in a way of their own; `break-as` and `break-many-as` ask it themselves. No for a player who is not there and for more places. On the server only.

### `may-change: func(player: option<string>, dimension: identifier, pos: block-pos) -> bool`

Whether the world lets what belongs to a player change the block at `pos` (API 0.4.174), whatever the player does meanwhile: not near the world's spawn while that is protected (`spawn-protection`, not for operators) and inside the world border. `player` is a UUID, as `machines.owner-of` gives it; the player may be gone from the server. None is nobody, who is no operator. Machines that break or place blocks ask this first. On the server only.

### `may-spawn: func(dimension: identifier, position: vec3, kind: identifier) -> result<bool, string>`

Whether a mob of `kind` could come out of a spawner with its feet at `position` (API 0.4.177), as the game's spawner asks before it lets one out: room for its box, no liquid where it would stand unless it lives in one, no creature in its way, the rules of its kind (light for monsters, grass for animals, water for fish) and peaceful difficulty for monsters. It takes a number from the level's random, as the spawner does. Refused for a kind nobody knows and a chunk not loaded. On the server only.

### `play-sound: func(dimension: identifier, position: vec3, sound: identifier, category: string, volume: f32, pitch: f32)`

Plays a sound for the players near enough to hear it. `category` is one of the game's sound sources: `master`, `block`, `hostile`, `player`, ...

### `play-sound-to: func(player: string, sound: identifier, category: string, volume: f32, pitch: f32) -> bool`

A sound only this player hears, where they stand (API 0.4.197), as that of a thing done in a menu. `player` is a UUID. False when there is no such player. On the server only.

### `level-event: func(dimension: identifier, pos: block-pos, event: s32, data: s32) -> bool`

What clients show and play at a block by one of the game's own numbers (API 0.4.194), as `Level.levelEvent`: 2001 a broken block, 3003 wax, 3005 an axe that scrapes. `data` is what the number takes, 0 for most. Players within 64 blocks get it. False where nothing is loaded. On the server only.

### `show-broken: func(dimension: identifier, pos: block-pos, block: string) -> result<_, string>`

The particles and the sound of a block that breaks, a state as in `set-block`, at a place, though nothing breaks (API 0.4.194). Refused for a block nobody knows. On the server only.

### `show-broken-to-others: func(player: string, pos: block-pos, block: string) -> result<_, string>`

The same for everybody near a player but that one, whose client shows the blocks it digs by itself (API 0.4.244): `Block.spawnDestroyParticles` with a player. `pos` is a place of the world they are in.

### variant `sound-place`

Where a sound that goes on is heard from (API 0.4.173).

- `at(vec3)`
- `entity(string)` — The UUID of an entity or a player it goes with.

### record `sound-loop`

A sound that goes on (API 0.4.173).

- `sound: identifier`
- `category: string` — As for `play-sound`.
- `volume: f32` — 0 to 16. It is fainter farther away, as any sound: at 1 it is heard 16 blocks far or as far as `attenuation_distance` in `sounds.json` says, and louder ones farther.
- `pitch: f32` — 0.5 to 2: an octave down to an octave up.
- `range: f32` — Players within so many blocks are told of it, 1 to 256: at least as far as it is heard.

### `set-sound-loop: func(name: string, dimension: identifier, place: sound-place, sound: sound-loop, ticks: u32) -> result<_, string>`

Starts a sound that goes on until it is stopped, such as the hum of a reactor, or changes the one of this name, each mod having names of its own (API 0.4.173). Place, volume and pitch may change at any time: volume and pitch get there in `ticks`, and a new sound grows from nothing in them. Another `sound` or `category` begins anew. Players who come near later hear it too. It ends with `stop-sound-loop`, with the mod, and when its entity is gone; it is not saved, so start it again when the server starts. At most 256 a mod. Only Tachyon's client plays it. On a client as well (API 0.4.244): then only its own player hears it, `range` does nothing, `dimension` is the one the player is in, and it ends when they leave that.

### `set-moving-sound: func(name: string, dimension: identifier, place: sound-place, sound: sound-loop, ticks: u32) -> result<_, string>`

Plays a sound once that goes with its place (API 0.4.229), as the game's sounds that move and do not repeat (`AbstractTickableSoundInstance`): the wind of a shot, the engine of what drives by. Otherwise it is as `set-sound-loop`, whose names, limit and `stop-sound-loop` it shares: the same call again changes the place, the volume and the pitch of the sound while it plays. It ends as soon as its entity is gone; a player who comes near later, or gets to see the entity later, hears it from its beginning. The server does not know when it is over: a sound at a place counts as one of the mod's until `stop-sound-loop`, and the same name plays anew after that. Only Tachyon's client plays it. On a client as well, as `set-sound-loop` (API 0.4.244).

### `set-sound-loop-to: func(player: string, name: string, sound: sound-loop, ticks: u32) -> result<_, string>`

As `set-sound-loop`, but only this player hears it, and it goes with them (API 0.4.226): the motor of a tool in the hand, which in mods for old versions only the client of its holder played. `player` is a UUID; the names are those of `set-sound-loop`, and `stop-sound-loop` ends it. On the server only.

### `stop-sound-loop: func(name: string, ticks: u32) -> bool`

Ends a sound of this mod that goes on, fading it out in `ticks`; whether there was one (API 0.4.173). On a client one that was started there (API 0.4.244).

### `game-event: func(dimension: identifier, event: identifier, position: vec3, source: option<string>) -> bool`

Posts a game event (`minecraft:block_destroy`, `step`, `eat`...) at a place, as the game does when something happens there (API 0.4.122): sculk sensors, wardens and other listeners hear it. `source` is the UUID of the player that made it, if a player did; shriekers answer only players. False for an event the game does not know and a place that is not loaded. On the server only.

### enum `blast-blocks`

What an explosion does to blocks, as `Level.ExplosionInteraction` of the game (API 0.4.131). The game rules decide the rest as for explosions of the game: `mob_griefing`, and whether blocks drop all their loot or one in so many (`block_explosion_drop_decay`, `mob_explosion_drop_decay`, `tnt_explosion_drop_decay`).

- `none` — Blocks stay.
- `block` — As a bed or a respawn anchor.
- `mob` — As a creeper: blocks stay without `mob_griefing`.
- `tnt` — As TNT.
- `trigger` — Blocks stay, but buttons, levers, doors, bells and candles react, as to a wind charge.

### record `blast`

An explosion of a mod (API 0.4.131), as `Level.explode`.

- `dimension: identifier`
- `center: vec3`
- `power: f32` — Its power, from 0 to 128: 4 for TNT, 3 for a creeper. It says how far the blast hurts and pushes entities and, without `blocks`, how far its rays break blocks.
- `fire: bool` — Fire on some of the blocks it reaches, as a ghast's fireball.
- `interaction: blast-blocks`
- `source: option<string>` — The UUID of the entity that explodes: its own blast spares it, and the damage is its, or its owner's, as for TNT that a player lit.
- `blocks: option<list<block-pos>>` — The blocks it breaks in place of those its rays find, at most 4096, as AE2's tiny TNT does. Their loot falls as the interaction says, TNT among them is lit, and other mods hear them in the happening `blast` and may spare some.

### `explode: func(blast: blast) -> result<_, string>`

Lets an explosion go off, with the sound and particles of one of the game, for the players near (API 0.4.131). Mods hear the event `explosion` first and may stop it or change its power. Refused: a power past 128 or not a number, more than 4096 blocks, a source that is no UUID, a centre outside the world or not loaded. On the server only.

### `explode-quietly: func(blast: blast) -> result<_, string>`

As `explode`, but without the sound and the particles of the game, for a mod that has its own (API 0.4.159). The players near are not told of the blast, so its push does not reach those it only pushes; one it hurts is thrown all the same, as their motion goes out to them after any hit.

### record `blast-hurt`

What an explosion does to entities in place of the game's (API 0.4.190).

- `damage: f32` — The damage at the centre: at a strength `s` of the blast (`1 - distance / (2 power)` times how much of the entity it sees) it deals `(s² + s) / 2 × damage + 1`, where the game takes seven times the diameter. 0 hurts nobody.
- `knockback: f32` — The push times the game's, -16 to 16; below 0 pulls in.
- `cause: option<identifier>` — The damage type, `minecraft:explosion` of the game without.

### `explode-hurting: func(blast: blast, hurt: blast-hurt) -> result<_, string>`

As `explode`, with its own damage, push and damage type (API 0.4.190), as the `CustomExplosion` of Tinkers' Construct. With `blocks` a mod breaks a sphere or any shape it reckons.

### `explode-capped: func(blast: blast, max-damage: f32) -> result<_, string>`

Uses the normal blast damage, truncated to whole points and capped (API 0.4.270). The cap is finite and nonnegative. It does not change block damage or knockback. Server only.

### variant `firework-motion`

Rocket motion under a mod's control (API 0.4.270).

- `rise(vec3)`
- `shot(tuple<vec3, vec3, f32, f32>)`
- `attached(string)`

### `launch-firework: func(dimension: identifier, rocket: item-stack, motion: firework-motion, owner: option<string>) -> result<string, string>`

Launches a firework from an item stack without consuming it (API 0.4.270). Shot fields are position, direction, speed and spread. Attached follows a living target UUID. Owner is an optional local entity UUID. Returns the new rocket UUID. Server only.

### `wind-burst: func(dimension: identifier, center: vec3, radius: f32, knockback: f32, source: option<string>, charge: bool) -> result<_, string>`

A wind charge burst without damage or block destruction (API 0.4.270). Uses wind-charge resistance, trigger reactions, gust particles and the wind charge sound. Radius is positive and at most 128, knockback is finite from 0 to 16. Source is a local entity excluded from the push, or none. With charge, items and attachments are spared as by a wind charge. Server only.

### record `blast-ways`

How a blast of `explode-with` goes off (API 0.4.191).

- `quiet: bool` — Without the sound and the particles of the game, as `explode-quietly`.
- `hurt: option<blast-hurt>` — Its own damage and push, as `explode-hurting`; the game's without.
- `whole-loot: bool` — The blocks it breaks drop all their loot, whatever the game rules `*_explosion_drop_decay` say: `DESTROY` of the game before 1.21.2, which mods of that time took (the EFLN of Tinkers' Construct).

### `explode-with: func(blast: blast, ways: blast-ways) -> result<_, string>`

An explosion as `explode`, gone off in the ways told (API 0.4.191).

### `explode-soon: func(blast: blast, ways: blast-ways) -> result<_, string>`

As `explode-with`, but the blast goes off when the mods' part of the tick is over, as the blow of `entities.strike-soon` lands (API 0.4.232): the mod that asked hears of it as of any other, in `event.explosion`, its `hurt-handler`, its armour and `event.entity-damage`. It is checked at once. Nothing goes off when its centre is not loaded any more by then; a source that is gone is left out. On the server only.

### `hold-open: func(dimension: identifier, pos: block-pos, ticks: u32) -> result<bool, string>`

The lid of a container stands open for `ticks` (1 to 1200), as if somebody looked in (API 0.4.232): a chest of any kind, both halves of a double one, an ender chest, a barrel, a shulker box and a machine with `[machines.lid]`. It is heard to open unless it stood open, and to shut when the time is over and nobody looks in; a trapped chest gives its signal. A second call sets the time anew, 0 lets go at once. A golem of a mod that takes from a chest shows it so (`IInventory.openInventory` of old mods). False where nothing has a lid or the block is not loaded; the time is not saved. On the server only.

### `explode-gathering: func(blast: blast, ways: blast-ways) -> result<list<item-stack>, string>`

An explosion as `explode-with` whose blocks drop nothing where they stood (API 0.4.229): their loot comes back here, as the nova catalyst of ProjectE gathers it, for a mod to let it fall at one place with `drop-item`, put it into an inventory or count its worth. Stacks of the same item and components are one, in the order they first came, and a count may be past the size of a stack (`drop-item` and `put-item` take at most 6400 a call: put more in parts). The loot is rolled as for `explode-with`, with `whole-loot` or the decay of the game rules. Nothing else comes out of the blocks: no experience of ores, spawners, sculk or a creaking heart, even with a player behind the blast, and no silverfish of infested blocks. What a container held still falls where it stood, and TNT among the blocks is lit. Empty when no block broke: an interaction `none` or `trigger`, `mob` without `mob_griefing`, a mod that stopped the blast in its event `explosion`. Refused as `explode`; on the server only.

### record `block-box`

A box of blocks in a dimension: its lowest corner and how many blocks it is along x, y and z (API 0.4.142).

- `dimension: identifier`
- `min: block-pos`
- `size: block-pos`

### record `block-turn`

A block that turned into another one (API 0.4.244).

- `pos: block-pos`
- `before: string`
- `after: string`

### `watch-changes: func(dimension: identifier, boxes: list<tuple<block-pos, block-pos>>)`

The boxes of blocks this mod looks at in a dimension (API 0.4.244), by the lowest and the highest block of each and in place of those it named there before: at most 4096, none ends it. Every change of a block within them is kept for `take-changes`, whoever made it and however: a player, a command, a mod, a move of many blocks at once. For what is made of many blocks, as the envelope of a balloon, and has to know which of them went. Without boxes nothing is kept. Boxes are forgotten when the mod stops. On the server only.

### `take-changes: func(dimension: identifier) -> option<list<block-turn>>`

What changed in those boxes of a dimension since the last call, in its order (API 0.4.244); a block that changed twice is there twice. None when it was more than 65536: read the place anew.

### `swap: func(a: block-box, b: block-box, keep: option<identifier>) -> result<_, string>`

Swaps what is in two boxes of the same size (API 0.4.142): blocks with their data, what is scheduled for them, and the entities in them, which keep their place in their box. The boxes may be in two dimensions, as the spatial IO port of AE2 swaps a region with its plot. Blocks of the tag `keep` (`ae2:blacklisted/spatial`) stay where they are on both sides, and nothing comes into their places. It happens at the end of this tick, once every dimension had its own, with the chunks of both boxes loaded for it. Refused: boxes of another size, more than 128 blocks along a side, reaching out of the world or meeting each other, or a dimension that is not there. On the server only.

### record `swap-rules`

What a swap does beside swapping (API 0.4.154).

- `keep: option<identifier>` — Blocks of this tag stay where they are on both sides, and nothing comes into their places.
- `blank: option<identifier>` — A block that counts as nothing: where one was, air comes out on the other side. For a dimension filled with a block of its own, as AE2 fills the one its plots are in.
- `wall: option<identifier>` — A block the second box is walled in with, one block thick all around it, before anything moves.

### `swap-with: func(a: block-box, b: block-box, rules: swap-rules) -> result<_, string>`

The same as `swap` with more rules (API 0.4.154). Also refused: a block nobody knows, and a wall that reaches out of the world.

### `spawn-particles: func(dimension: identifier, position: vec3, particle: string, spread: vec3, speed: f32, count: u32) -> result<_, string>`

Shows particles to the players who are near. `particle` is written as in `/particle`: `minecraft:flame` or `minecraft:dust{color:[1.0,0.0,0.0],scale:1.0}`. A particle type of a mod takes `color` and `scale`, and since 0.4.61 `lifetime` (ticks), `gravity`, `friction`, `alpha`, `spin` (degrees a tick) and `to_color` in place of what its declaration says: `magic:spark{lifetime:40,gravity:-0.1,to_color:[0.2,0.4,1.0]}`. With `item` (API 0.4.174) it shows a bit of the picture of that thing in place of its own, as crumbs of food do: `magic:crumb{item:"minecraft:bread"}`. Bits of a stack whose picture depends on its components are asked for as in `/particle`: `minecraft:item{item:{id:"minecraft:potion",components:{...}}}`; on the client this works since API 0.4.244.

### `spawn-particles-far: func(dimension: identifier, position: vec3, particle: string, spread: vec3, speed: f32, count: u32, distance: f32) -> result<_, string>`

The same, shown to the players within `distance` blocks (1 to 512; `spawn-particles` is seen from 32), also when their settings show fewer particles (API 0.4.176). On the client it is how far the player may be.

### `spawn-particles-to: func(player: string, position: vec3, particle: string, spread: vec3, speed: f32, count: u32) -> result<_, string>`

The same as `spawn-particles`, shown only to one player in their own dimension, when they are within 32 blocks (API 0.4.222): as `/particle ... normal <player>`, or particles that only the client of whoever clicked spawned in mods of old versions. `player` is a UUID. On the server only.

### `spawn-particles-each: func(dimension: identifier, particle: string, flights: list<tuple<vec3, vec3>>) -> result<_, string>`

Particles of one kind, each from a place of its own and with a speed of its own, in blocks a tick (API 0.4.244): the same as `spawn-particles` with `count` 0 and `speed` 1 for each place and `spread`, in one call for all of them. At most 4096.

### `drop-item: func(dimension: identifier, position: vec3, item: item-stack) -> result<_, string>`

Drops a stack as an item entity, which hops off some way and lets nobody pick it up for 10 ticks, as what a block drops. At most 6400 items at once: with more nothing drops, and the answer is an error (before API 0.4.229 the rest was lost without a word).

### `put-item: func(dimension: identifier, position: vec3, item: item-stack, motion: option<vec3>, delay: u32) -> result<u32, string>`

Puts a stack into the world as `new ItemEntity(...)` of a mod does (API 0.4.229): it flies with `motion`, in blocks a tick, or hops off as from `drop-item` without one, and may be picked up after `delay` ticks, with 0 at once (from 32767 on never, as `PickupDelay` of the game). A stack larger than the item allows lies as several. Works above and below the heights of the world too, where `drop-item` refuses; the chunk must be loaded. The answer is how many items it put, at most 6400 a call: the rest stays with the mod. On the server only.

### `dispense-item: func(dimension: identifier, pos: block-pos, facing: direction, item: item-stack) -> result<_, string>`

A stack flies out of the front of a dispenser at `pos` that faces `facing`, as one that no behaviour takes (`DefaultDispenseItemBehavior.spawnItem`, API 0.4.226): for a `dispense-handler` that throws something else than its item. The block need not be a dispenser. An error in a place that is not loaded. On the server only.

### `fire-dispenser: func(dimension: identifier, pos: block-pos, facing: direction, item: item-stack) -> result<option<list<item-stack>>, string>`

A dispenser at `pos` that faces `facing` fires with this stack in it, though the block need not be a dispenser (API 0.4.244): an arrow flies, a bucket pours, a boat stands there, with the sounds and smoke of the game and after `dispense-handler` of the mods. For a dispenser carried by something that moves. The answer is what is in it after that: what is left of the stack first, then what came to be of it besides (a filled bucket); none for an item without a behaviour, which would just fly out: nothing happened then, see `dispense-item`. An error in a place that is not loaded. On the server only.

### `force-chunk: func(dimension: identifier, x: s32, z: s32, keep: bool) -> result<bool, string>`

Keeps a chunk loaded and ticking with nobody near, as `/forceload` does, or lets it go (`keep` false). `x` and `z` count chunks: a block's divided by 16, rounded down. The chunk stays held across restarts until the mod lets it go or is taken out of the server; while any mod or `/forceload` holds it, it stays. A mod holds at most 4096. Whether that changed anything. Ignored on the client. Since 0.4.19.

### `force-chunk-ticket: func(dimension: identifier, x: s32, z: s32, ticket: string, keep: bool) -> result<bool, string>`

Keeps a chunk loaded and ticking on behalf of a named ticket of this mod (API 0.4.270). A chunk stays held until all of its tickets and ordinary holds are released. Persistent; the mod uses the same ticket again to release it, such as a player UUID. Ticket names have 1–128 ASCII letters, digits, underscores, hyphens, dots, slashes or colons. At most 4096 ticket–dimension–chunk entries per mod. Chunk coordinates must be within ±1,875,000. Returns whether the ticket changed. Server only.

### `keep-chunk-ticket: func(dimension: identifier, x: s32, z: s32, ticket: string, keep: bool) -> result<bool, string>`

Holds or releases a named loading ticket without enabling simulation by itself (API 0.4.270). A player or a ticking ticket can still make it tick. Names and persistence are as in `force-chunk-ticket`, with a shared quota. The two kinds of ticket are independent. Returns whether this ticket changed. Server only.

### `forced-chunks: func(dimension: identifier) -> list<tuple<s32, s32>>`

The chunks of a dimension the mod keeps loaded. Since 0.4.19.

### `spawn-in-chunk: func(dimension: identifier, x: s32, z: s32, on: bool) -> result<bool, string>`

Has mobs spawn by themselves in a chunk this mod keeps loaded also while no player is near enough for that (API 0.4.174), as they do around players, or ends that (`on` false); whether that changed anything. The rest stays as in the game: someone has to be in the dimension, the caps count, and monsters farther than 128 blocks from all players vanish at once, so it is animals that come. It is kept across restarts and goes when the mod lets the chunk go. An error for a chunk the mod does not hold. Ignored on the client.

### `random-tick: func(dimension: identifier, pos: block-pos) -> bool`

Gives a block a random tick out of turn, as the game's random ticks do: crops and saplings grow, ice melts, grass spreads, and a block of a mod with `random_ticks` is told to its mod in `block-handler`. For what makes things grow faster. Whether the block is loaded. Ignored on the client. Since 0.4.78.

### record `random-tick-skip`

What `random-tick-area` leaves alone (API 0.4.229). Each class is the game's, and blocks of mods go by the block they are like.

- `blocks: list<string>` — Ids and `#tags` of blocks: `minecraft:ice`, `#projecte:blacklist/time_watch`.
- `fluids: bool` — Water and lava themselves (`LiquidBlock`); not what is only waterlogged.
- `bonemealable: bool` — Blocks bone meal works on (`BonemealableBlock`), whether it would now or not: crops, stems, sweet berry bushes, cocoa, saplings, mangrove propagules, azaleas, mushrooms, fungi, grass blocks, short grass, ferns, the tall flowers, seagrass, sea pickles, rooted dirt, pink petals and wildflowers, cave vines, kelp, twisting and weeping vines, bamboo and its sapling, dripleaves, glow lichen, moss and pale moss blocks, nylium, netherrack, pitcher and torchflower crops, bushes, firefly bushes, dry grass, mangrove leaves, pale hanging moss, pale moss carpets and shelf mushrooms, and grass of a mod that grows plants with bone meal.
- `plants: bool` — Plants as Forge's `IPlantable` has them: what grows on its ground (`VegetationBlock`, `BushBlock` before 1.21.5) — crops, saplings and mangrove propagules, flowers, short and tall grass, ferns, dead bushes and dry grass, mushrooms, fungi, roots, nether sprouts, nether wart, stems with and without their fruit, sweet berry bushes, bushes, azaleas, lily pads, seagrass and tall seagrass, sea pickles, leaf litter, cactus flowers, small dripleaves, pitcher crops and the tall flowers — and sugar cane and cactus. Not kelp, vines, bamboo, cocoa or chorus.

### `random-tick-area: func(dimension: identifier, from: block-pos, to: block-pos, times: u32, skip: random-tick-skip) -> result<u32, string>`

Random ticks out of turn for the blocks of a box (API 0.4.229), `times` in a row for each, as the watch of flowing time of ProjectE gives them around its holder. Only blocks that take random ticks get them (crops and saplings, ice, grass, leaves, lava, blocks of mods with `random_ticks`), and not those `skip` names; each tick is as `random-tick` gives it, so mods hear those of their blocks in `block-handler`. A block that became another one gets the rest while that one takes random ticks and is not skipped either. The box goes from `from` to `to`, both included, at most 32768 blocks; places that are not loaded are left out. How many blocks got ticks. Refused for a bigger box, `times` not from 1 to 64 and a dimension that is not loaded. On the server only.

### `keep-farmland-wet: func(dimension: identifier, source: block-pos, area: option<tuple<block-pos, block-pos>>) -> result<_, string>`

Farmland in a box is wet as if water were beside it (API 0.4.244), for the block of a mod at `source`: what the irrigation tower of Create: Ratatouille does eight blocks around. The game looks at it when farmland takes a random tick, so it costs the mod nothing in between. The box goes from the first place to the second, both included, at most 32768 blocks. It takes the place of the box `source` had before, and without one farmland there dries again. It is not saved and does not end with the block: a mod says it when its block is loaded, and takes it back when the block goes. An error for a bigger box and for a dimension that is not loaded. On the server only.

### `random-tick-places: func(dimension: identifier, places: list<block-pos>, times: u32) -> result<u32, string>`

Random ticks out of turn for the blocks at a list of places (API 0.4.229), `times` in a row for each, in one call where `random-tick` would take one a place: the torch and the watch of ProjectE give up to 100000 a tick. Each place is as in `random-tick-area` without `skip`: only a block that takes random ticks gets them, it is read again before each, as it may have grown, become another block or gone, and places that are not loaded are left out. A place listed twice gets its ticks twice. How many of the places got ticks. At most 32768 places and 64 ticks each a call; refused for more, for `times` 0 and for a dimension that is not loaded. On the server only.

### `tick-places: func(dimension: identifier, places: list<block-pos>, times: u32) -> result<u32, string>`

Scheduled ticks out of turn for the blocks at a list of places (API 0.4.229), `times` in a row for each, as if `schedule-tick` had come due: frosted ice melts by them, a repeater switches, a dispenser fires, a block of a mod is told as `schedule-tick` says. A tick that waits at the place stays and comes as well, where `schedule-tick` puts none beside it. They stop when another block stands there. Command blocks get none, and fluids have theirs apart: these do not make them flow. How many of the places got ticks; those that are not loaded get none. The limits are those of `random-tick-places`. On the server only.

### `tick-block-entities: func(dimension: identifier, from: block-pos, to: block-pos, times: u32, skip: list<string>) -> result<u32, string>`

Ticks out of turn for the block entities of a box (API 0.4.229), `times` in a row for each, as in their own turns: what the watch of flowing time of ProjectE does to machines near it. Furnaces, blast furnaces and smokers cook, brewing stands brew, hoppers move items, and crafters, campfires, daylight detectors, jukeboxes, the blocks of sculk, beacons, conduits and spawners (while `spawner_blocks_work` is on) tick; only those whose chunks tick now. Blocks moving with pistons, the lids of shulker boxes, end gateways, trial spawners, vaults, creaking hearts and hives have no ticks out of turn, and neither have the machines of mods: their mods tick them. `skip` names ids and `#tags` of block entity types left alone (`minecraft:hopper`, `#projecte:blacklist/time_watch`). The box is as for `random-tick-area`. How many block entities ticked. Refused as `random-tick-area`. On the server only.

### `bone-meal: func(dimension: identifier, pos: block-pos, simulate: bool) -> option<bool>`

Bone meal from code on the block at a place (API 0.4.229), as a block that grows by itself is asked to (`isValidBonemealTarget`, then `performBonemeal`): what the harvest goddess band of ProjectE does around its holder. None when the block does not grow from bone meal at all (it is no `BonemealableBlock`: stone, air) or nothing is loaded there; false when it has nowhere to grow (a grown crop, a sweet berry bush full of berries, grass under a block); true when it grew, and with `simulate` when it would grow, while nothing changes and no random number is drawn. Never the game's chance of bone meal (`isBonemealSuccess`: a sapling or an azalea 45 in 100, a mushroom or a fungus 40): a sapling goes a stage on, or tries to become a tree, every time. Crops grow 2 to 5 stages, grass spreads grass and flowers around. No item is used up and no particles show: a mod that wants them sends level event 1505 itself (`level-event`). A block of a mod goes by the block it is `like`. None on the client.

### `apply-bone-meal: func(dimension: identifier, pos: block-pos) -> bool`

Applies bone meal as `BoneMealItem.growCrop` (API 0.4.270), including the game's chance. True for a valid target even when the roll fails. False for an invalid target, an unloaded position or dimension, and on the client. No items are consumed and no particles are sent. Use `bone-meal` with `simulate` to check the target without changing it.

### `advance-sapling: func(dimension: identifier, pos: block-pos) -> bool`

Advances a sapling one stage or attempts its configured tree (API 0.4.270). Returns whether it changed. False for other blocks, unloaded positions and on the client.

### `imagined-tree: func(dimension: identifier, pos: block-pos) -> option<list<tuple<block-pos, string>>>`

The blocks of the tree the sapling at a place would become if nothing stood in its way, with what is below it as the ground (API 0.4.244), as Create's tree fertilizer asks: saplings like it beside it make a big one, places of saplings are `minecraft:air` unless the trunk stands there, and nothing changes in the world. Another tree each tick. Empty for a sapling that is no tree alone (dark oak); none for a block that is no sapling of the game or of a mod (`[blocks.grows]`), where nothing is loaded, for the first seconds of a world that generates nothing, and on the client.

### `grow-water-plants: func(dimension: identifier, pos: block-pos, side: option<direction>) -> bool`

Bone meal into water as the game puts it there (API 0.4.229, `growWaterPlant`): `pos` is a whole source of water, `side` the face of the block clicked beside it, none as from a dispenser. Seagrass grows around on what holds it, now and then into tall seagrass, and in the biomes of warm oceans corals (first a wall fan on a sideways `side`). Whether anything was placed: in deep water, with no ground within reach, nothing is, where the game would use up the bone meal all the same. No particles: level event 1505 is the mod's to send. False where nothing is loaded, for water that is not a whole source, and on the client.

### `apply-bone-meal-in-water: func(dimension: identifier, pos: block-pos, side: option<direction>) -> bool`

Applies bone meal as `BoneMealItem.growWaterPlant` (API 0.4.270). True for a whole water source even where no plant can take root. False for other blocks, unloaded positions or dimensions, and on the client. No items are consumed and no particles are sent.

### `schedule-tick: func(dimension: identifier, pos: block-pos, delay: u32) -> bool`

Has the block at a place tick after `delay` ticks (1 to 72000), as the game's scheduled ticks (`scheduleTick`), API 0.4.190: frosted ice melts by them, observers pulse. A block of a mod with `random_ticks` or `neighbors` is told in `block-handler` like a random tick (since API 0.4.226). The tick goes to whatever block is there by then only if it is the same kind. Whether the place is loaded; ignored on the client. A block of a mod whose `like` has scheduled ticks of its own (leaves, sand, a redstone lamp) does those of `like` with it, one that measures the light (`light_signal`) measures it, and the mod does not hear of it.

### `newcomers: func() -> list<u32>`

While `block-handler.random-ticks` runs: which of its ticks, counted from 0, are of blocks with `neighbors` that came themselves, and nothing they hear of has changed beside them since (API 0.4.244), as `onPlace` of the game against `neighborChanged`. One that came with a change beside it is not among them. Empty at any other time and on the client.

### flags `tick-cause`

Why a block ticks (API 0.4.266); more than one of them may be true of it.

- `random` — A random tick picked it (`random_ticks`).
- `beside` — Something changed beside it (`neighbors`), as `neighborChanged` of the game.
- `due` — The tick `schedule-tick` asked for was due, as `tick`.
- `came` — It came itself (`neighbors`), as `onPlace`.
- `gone` — Another block took its place (`hears_gone`), as `onRemove`; the tick has the state it had.

### `tick-reasons: func() -> list<tick-cause>`

While `block-handler.random-ticks` runs: why each of its ticks is there, in their order (API 0.4.266). Empty at any other time and on the client.

### record `weather-state`

The weather of a dimension (API 0.4.190).

- `raining: bool`
- `thundering: bool`

### `weather: func(dimension: identifier) -> option<weather-state>`

The weather of a dimension now (API 0.4.190), none for one that is not loaded. On the client it is known of the dimension its player is in (API 0.4.244), as `Level.isRaining` there: rain counts from a strength of 0.2 on, thunder from 0.9.

### `set-weather: func(dimension: identifier, raining: option<bool>, thundering: option<bool>) -> bool`

Turns rain or thunder on or off without touching the timers of the weather (API 0.4.222), as `WorldInfo.setRaining` and `setThundering` of old versions did: what was left of the time to the next change goes on, so the game may change it back then. `none` leaves it as it is. A clear spell of `/weather clear` ends when rain or thunder is turned on, and the game then draws how long it lasts. The weather is the overworld's, as in the game; false for a dimension that is not loaded and on the client.

### record `weather-clock`

The clock behind the weather (API 0.4.229), in ticks, as `weather.dat` keeps it.

- `clear: u32` — What is left of a clear spell of `/weather clear`; 0 without one. While it lasts, the game turns rain and thunder off every tick.
- `rain: u32` — How long until rain turns on or off. At 0 the game draws a new time in its next tick.
- `thunder: u32` — The same for thunder.
- `raining: bool` — Whether it rains by the clock. What is seen of it fades in and out over 100 ticks, so `weather` may say otherwise.
- `thundering: bool` — Whether it thunders by the clock; without rain nothing is seen of it.

### `weather-clock-of: func(dimension: identifier) -> option<weather-clock>`

The clock of the weather in a dimension (API 0.4.229): that of the overworld, whose weather all dimensions share. None for a dimension that is not loaded and on the client.

### `set-weather-clock: func(dimension: identifier, to: weather-clock) -> bool`

Sets the clock as it is given (API 0.4.229), as `setRainTime`, `setThunderTime`, `setRaining` and `setThundering` of `ServerLevelData` did: a rain of ten minutes is `raining` with `rain` 12000. Unlike with `set-weather` a clear spell stays unless `clear` is 0. Times past 2147483647 count as that. In old versions the level data of the other dimensions ignored these setters: a mod that is to stay so asks only in the overworld. False for a dimension that is not loaded and on the client.

### `raining-at: func(dimension: identifier, pos: block-pos) -> bool`

Whether rain falls on a block now (`isRainingAt`, API 0.4.190): it rains, nothing above blocks it, and the biome has rain there rather than snow. False on the client.

### `strike-lightning: func(dimension: identifier, position: vec3, cause: option<string>, visual-only: bool) -> result<string, string>`

A bolt of lightning at a place, as `/summon minecraft:lightning_bolt` (API 0.4.229), where the game would not draw it to a lightning rod: it lights fires on normal and hard, burns and hurts what is near, which may turn into another mob, strikes the block under it (a rod there is powered, copper gets clean), and players within 256 blocks see and hear it. With `visual-only` it lights nothing and hurts nobody (`setVisualOnly`). `cause` is an online player as `setCause` makes it: whatever the bolt strikes counts for its advancement trigger `channeled_lightning`, while the player is in the bolt's dimension; the bolt hurts on nobody's behalf all the same. The UUID of the bolt; an error for a dimension or a chunk that is not loaded, a place outside the world, or a `cause` that is no player online. On the server only.

### `bolt-spares: func(bolt: string, who: list<string>, items: bool) -> bool`

Whom a bolt of lightning leaves alone (API 0.4.269), as a mod for NeoForge does by cancelling `EntityStruckByLightningEvent`: entities with these UUIDs, players among them, neither burn nor get hurt nor turn into others, and with `items` no item on the ground and no experience orb does. It takes the place of what was asked for this bolt before. Call it right after `strike-lightning`, or from `lightning-handler` for any other bolt: the bolt hits nobody before that. Its fires burn everybody. False for a bolt that is not there, and on the client.

### `apply-lightning: func(dimension: identifier, bolt: string, targets: list<string>) -> result<u32, string>`

Applies `Entity.thunderHit` to selected living entities using a bolt before its first tick (API 0.4.264). Pass its UUID from `strike-lightning` or `lightning-spawn-handler`. Dead, absent and repeated targets are skipped. A visual-only bolt hits nobody. At most 1024 target UUIDs. Returns how many entities the call reached. On the server only.

### `apply-lightning-with-damage: func(dimension: identifier, bolt: string, targets: list<string>, damage: f32) -> result<u32, string>`

Like apply-lightning with custom base damage (API 0.4.270). Special reactions such as transformation or a turtle's death still follow the entity type. Server only.

### `lightning-rod-near: func(dimension: identifier, pos: block-pos) -> option<block-pos>`

The place above the lightning rod that would draw a bolt of the game coming down at `pos` (API 0.4.244), `ServerLevel.findLightningRod`: the nearest within 128 blocks with nothing on top of it. `strike-lightning` there powers it. None where there is none, and on the client.

### `temperature: func(dimension: identifier, pos: block-pos) -> option<f32>`

How warm the biome is at a block, lower higher up (`Biome.getTemperature`, API 0.4.190): below 0.15 it snows and water freezes. None where nothing is loaded; on the client since API 0.4.197.

### `downfall: func(dimension: identifier, pos: block-pos) -> option<f32>`

How wet the biome at a block is (`Biome.getRainfall` of old versions, `downfall` in its file, API 0.4.226): 0 to 1, the same at any height. None where nothing is loaded.

### enum `difficulty`

The configured game difficulty (API 0.4.270).

- `peaceful`
- `easy`
- `normal`
- `hard`

### `difficulty-of: func(dimension: identifier) -> option<difficulty>`

The difficulty of a loaded dimension (API 0.4.270). None on the client.

### `create-or-extend-raid: func(player: string, pos: block-pos, waves: option<u32>) -> option<s32>`

Creates or extends a raid at `pos` in the player's dimension (API 0.4.270). Uses the player's Raid Omen if present. `waves` sets 1 to 7 base waves; none keeps the raid's count. A count below the number already spawned is ignored. Returns the raid ID, or none if refused, the player is absent or on the client.

### record `place-difficulty`

How hard a place is (`DifficultyInstance`, API 0.4.191): by it the game dresses and arms the mobs that appear there.

- `effective: f32` — The difficulty of the world (0 peaceful to 3 hard), grown by how long players stayed in the chunk, how old the world is and the moon: 0 to 6.75.
- `special: f32` — `getSpecialMultiplier`: 0 up to an effective 2, 1 from 4, linear between. The chances of the equipment of a new mob and of its enchantments go by it.

### `local-difficulty: func(dimension: identifier, pos: block-pos) -> option<place-difficulty>`

The difficulty at a block (API 0.4.191), as a mob that appears there gets it. None where nothing is loaded, and on the client.

### `set-passers: func(dimension: identifier, places: list<block-pos>, players: option<list<string>>) -> result<u32, string>`

Lets only these players walk through the blocks at `places` as if they were not there, up to 32768 in a call; with none of `players` nobody does any more (API 0.4.266). As `getCollisionShape` of a mod that asks who comes: the wall of light its maker leaves through. Others, mobs and things meet the boxes the blocks have. It holds while the same block stands there, whatever its state, until a mod changes it or the server stops; it is not saved: say it again when the block's chunk is loaded. Player's own client in Tachyon knows of it at once, the game's own runs into the block. How many of the places it was: those not loaded are left out. On the server only.

### `hear-all-block-hits: func()`

Has `block-hit-handler` hear the hits of players on every block, those of the game and of other mods as well (API 0.4.266), as `PlayerInteractEvent.LeftClickBlock` of Forge and `AttackBlockCallback` of Fabric: whoever takes one keeps the player from digging. The mod of the block is asked first, then these in load order, until one takes it. In creative mode the client breaks the block at once and gets it back. Valid only during `init`.

### record `village`

A village as the villagers make it (API 0.4.266): 26.3 has no list of them, raids too find theirs so.

- `center: block-pos` — The middle of the beds, jobs and bells its villagers have taken.
- `radius: u32` — Blocks from there to the farthest of these, 32 at least.
- `homes: u32` — Beds that belong to somebody.
- `villagers: u32` — Villagers within the radius now, in loaded chunks.

### `village-near: func(dimension: identifier, pos: block-pos, distance: u32) -> option<village>`

The village with a bed, a job or a bell of a villager nearest to a place, at most `distance` blocks away, 128 at most (API 0.4.266), as `findNearestVillage` of old versions; what belongs to it lies within 64 blocks of that one. What nobody has taken yet makes no village: villagers of a new one do in their first day. None on the client. What players are worth there `living.reputation-of` tells for each villager.

### `structures-at: func(dimension: identifier, pos: block-pos) -> list<identifier>`

The structures with a piece that holds the place (a village, a fortress), as the `location_check` of advancements and loot sees them: only those whose start chunk is loaded. Empty on the client and where nothing is loaded. Since 0.4.80. Works in `place` of `feature-handler` since API 0.4.232.

### record `structure-start`

A structure that starts in a chunk (API 0.4.232).

- `structure: identifier` — `minecraft:desert_pyramid`, or one of a mod.
- `from: block-pos` — The lowest and the highest corner of all its pieces, both within it.
- `to: block-pos`
- `first-from: block-pos` — The corners of its first piece: of a temple the whole of it, of a village the middle.
- `first-to: block-pos`

### `structure-starts: func(dimension: identifier, chunk-x: s32, chunk-z: s32) -> list<structure-start>`

The structures that start in a chunk (API 0.4.232), by its chunk coordinates, as `StructureStart` of the chunk has them: a desert temple is known by its start chunk, whatever chunks its blocks reach. Empty where the chunk is not loaded and on the client. Works in `place` of `feature-handler` for the nine chunks there are, whose structures of earlier steps stand already.

### `locate-structure: func(dimension: identifier, target: identifier, tag: bool, origin: block-pos, radius: u32) -> option<tuple<identifier, block-pos>>`

Polls a background search for a structure by ID or tag (API 0.4.270). Returns the ID and map location once ready. Repeat with the same arguments on a later tick; none can also mean no match. Radius is in placement grid cells, up to 100. Includes referenced starts. Use request-structure-search to receive one explicit reply. Server only.

### `locate-unreferenced-structure: func(dimension: identifier, target: identifier, tag: bool, origin: block-pos, radius: u32) -> option<tuple<identifier, block-pos>>`

Like locate-structure with skipExisting (API 0.4.270). Polls a background search that skips referenced starts. The server loads and marks the selected start before making the result available. Server only.

### record `structure-search`

A background search, with the same radius and target as `locate-structure` (API 0.4.270).

- `dimension: identifier`
- `target: identifier`
- `tag: bool`
- `origin: block-pos`
- `radius: u32`
- `skip-existing: bool`

### `request-structure-search: func(request: string, search: structure-search) -> result<_, string>`

Queues a structure search on a worker (API 0.4.270). The server sends `structure-search-finished` only to the requesting mod. The request ID must be unique among that mod's pending searches. With `skip-existing`, the server marks the found start before replying.

### `structure-center: func(dimension: identifier, kind: identifier, map-location: block-pos) -> option<block-pos>`

The centre of the structure start in the chunk of a map location (API 0.4.270). Uses the inclusive bounds of all pieces. Returns the map location if the loaded chunk has no matching start. None if unloaded, the inputs are invalid, or called on the client.

### record `structure-piece`

A piece of a structure (API 0.4.266).

- `structure: identifier` — The structure it belongs to: `minecraft:village_plains`.
- `template: option<identifier>` — The template of a piece of a pool, `minecraft:village/plains/streets/straight_01`; of several in one the first. None for a piece the game builds by code and for one that places a feature.
- `from: block-pos` — The corners of its box, both inclusive.
- `to: block-pos`
- `turn: u8` — Quarter turns clockwise it was placed with, 0 to 3; 0 without a template.

### `structure-pieces: func(dimension: identifier, chunk-x: s32, chunk-z: s32) -> list<structure-piece>`

The pieces of the structures that start in a chunk, in the order they were made (API 0.4.266), as `Children` of a `StructureStart`: the streets of a village, the rooms of a fortress. By chunk coordinates, as `structure-starts`, and where that answers.

### `old-block: func(number: u32, data: u32) -> option<string>`

The block state that stands now for a block of a world of Minecraft 1.7.10 with mods of Forge, by the number it had there and its data value, 0 to 15 (API 0.4.232): `minecraft:spruce_log[axis=x]`, and for a block of a mod what `[forge.blocks]` of the mods here has for it. Old blocks that stand in for another one keep it so, a hole in a wall or a ward, and `Forge` in `old-data-handler` has it as it was. None for a number that was no block there or that nobody has anything for, in every other world and on the client.

### `create-map: func(dimension: identifier, x: s32, z: s32, scale: u8, locked: bool) -> result<s32, string>`

A new map of the game, the `minecraft:map_id` of a `minecraft:filled_map`, of the dimension around `x`, `z` at `scale` 0 (a block a pixel) to 4. A `locked` one is like a map locked at a cartography table: the world does not draw on it, so a picture of a mod stays. It is saved with the world's maps. Fails on the client and for a dimension that is not there. Since 0.4.90.

### `hold-map: func(player: string, map-id: s32, ticks: u32) -> bool`

The player has a map as if it were in the off hand, for `ticks` from now (API 0.4.194), wherever it is: the land around is drawn on it and their client gets what changes, as of a map in a helmet. Ask again before the time is over. False for no such map and no such player.

### `paint-map: func(map-id: s32, x: u8, y: u8, width: u8, colors: list<u8>) -> bool`

Paints colours on a map, row after row from `x`, `y`, `width` to a row: map colours of the game, the base colour times four and the shade (0 to 3); 0 is see-through. Players who hold it or see it in a frame get the change. False for no such map or a rectangle that leaves the 128 by 128 or is cut short. Since 0.4.90.

### record `map-mark`

A mark of a mod on a map of the game (API 0.4.244).

- `sprite: identifier` — `mymod:mine`, the picture `assets/mymod/textures/map/decorations/mine.png`.
- `x: f64` — Where it is in the world.
- `z: f64`
- `size: f32` — How wide it is, in pixels of the map: 1 to 64, the game's own are 8.
- `name: option<text>` — Written under it.
- `name-size: f32` — How large the name is, a pixel of the font to a pixel of the map at 1; 0 is as the game writes the names of banners, small and no wider than 25 pixels.

### `mark-map: func(map-id: s32, key: string, mark: option<map-mark>) -> result<bool, string>`

Puts a mark on a map under a key of this mod, in place of the one it had, or takes it away with `none` (API 0.4.244), as a map clicked on a banner has the banner. It is saved with the map and shows in the hand and in a frame, to our clients only. False for no such map, for a place off the map, for a map with 256 marks and markers and when there is none to take away, and on the client. Fails for a size or an id that can not be.

### `center-map: func(map-id: s32, x: s32, z: s32) -> bool`

Puts the middle of a map at this very place (API 0.4.269): a new one has it on the grid of the game's maps. What is drawn on it stays where it is on the paper. False for no such map and on the client.

### record `map-heights`

The heights a map shows, for `bound-map` (API 0.4.269).

- `low: f64` — The lowest place that is on it.
- `high: f64` — The lowest above it.

### `bound-map: func(map-id: s32, heights: option<map-heights>) -> bool`

Whose feet are out of these heights has the round mark of who is off the map, in place of the arrow (API 0.4.269): a map of one floor of a maze. Saved with the map; `none` takes it back. False for no such map and on the client.

### `own-map: func(map-id: s32, only-mods: bool) -> bool`

Whether only mods draw on a map (API 0.4.269): the land around who holds it stays off it, held as an item of the game and by `hold-map` too. Saved with the map. False for no such map and on the client.

### record `map-facts`

What a map is of, for `map-info` (API 0.4.269).

- `dimension: identifier`
- `x: s32` — The block in the middle.
- `z: s32`
- `scale: u8` — A pixel is `1 << scale` blocks wide.
- `locked: bool` — Locked on a cartography table, or made so: it does not change any more.
- `heights: option<map-heights>` — As `bound-map` set them.

### `map-info: func(map-id: s32) -> option<map-facts>`

What a map is of (API 0.4.269). None for no such map and on the client.

### `map-colors: func(map-id: s32) -> option<list<u8>>`

The 128 by 128 colours of a map, row after row; none for no such map. Since 0.4.90.

### `map-banners: func(map-id: s32) -> option<list<block-pos>>`

The banners marked on a map (API 0.4.244), by their blocks. None for no such map and on the client.

### record `map-land`

The land a map of the game shows (API 0.4.260).

- `dimension: identifier`
- `x: s32` — Its middle.
- `z: s32`
- `scale: u8` — 0 to 4: a pixel is two to the power of it blocks wide, and the map 128 pixels.

### `map-land-of: func(map-id: s32) -> option<map-land>`

Which land a map shows, by its `minecraft:map_id` (API 0.4.260). None for no such map and on the client.

### `world-spawn: func() -> option<tuple<identifier, block-pos>>`

Where the world sets new players down (API 0.4.244), as `/setworldspawn` sets it: the dimension and the block. On the server; none on the client, whose compasses know it by themselves. Code that makes the land may ask it too (API 0.4.269): `place` of `feature-handler`, `carve` of `carver-handler`, `lay` and `build` of `layout-handler`. There it is 0, 0, 0 of the overworld while a new world has none yet, as in the game.

### record `biome-facts`

Climate facts of a biome definition (API 0.4.227).

- `temperature: f32`
- `downfall: f32`
- `has-precipitation: bool`

### record `biome-search`

Parameters for a native asynchronous spiral biome search (API 0.4.227).

- `dimension: identifier`
- `biome: identifier`
- `start: block-pos`
- `sample-space: u32` — Horizontal spacing between samples, in blocks (1 to 1024).
- `max-radius: u32` — Maximum horizontal distance from `start`, in blocks (1 to 100000).
- `max-samples: u32` — Maximum number of horizontal samples (1 to 1000000).
- `exclude: list<block-pos>` — Previous positions of the same biome; candidates connected to any of these are skipped.

### variant `biome-search-state`

Outcome or progress of a native asynchronous biome search (API 0.4.227).

- `running(tuple<u32, u32>)` — Still searching: current radius reached and samples checked so far.
- `found(tuple<block-pos, u32>)` — Found a matching biome at this position after so many samples.
- `not-found(tuple<u32, u32>)` — Exhausted the radius or sample limit: final radius and samples checked.
- `cancelled` — Cancelled or the dimension stopped.

### `biome-info: func(biome: identifier) -> option<biome-facts>`

Climate facts of a biome by id; none for one nobody knows (API 0.4.227).

### record `biome-creature`

One weighted entry of a biome's creature spawn list (API 0.4.270).

- `kind: identifier`
- `weight: s32`

### `biome-creatures: func(dimension: identifier, pos: block-pos) -> list<biome-creature>`

The biome's CREATURE list at this position, before structure overrides (API 0.4.270). Empty for unloaded chunks, unknown dimensions and on the client.

### `dimension-biomes: func(dimension: identifier) -> list<identifier>`

Every biome that `dimension`'s generator can produce, sorted (API 0.4.227). Empty on the client.

### `find-safe-y: func(dimension: identifier, x: s32, z: s32) -> option<s32>`

Finds a safe standing height at `(x, z)` in `dimension` by searching outward from sea level for two free blocks above a solid block, loading the column if needed; none when the dimension is not loaded or on the client (API 0.4.227).

### `start-biome-search: func(search: biome-search) -> result<u64, string>`

Starts a native asynchronous spiral biome search on a background thread and returns its handle (API 0.4.227). On the server only. All searches of the server share half of its cores, so one may wait for its turn, and at most 32 of a mod run at once.

### `poll-biome-search: func(handle: u64) -> option<biome-search-state>`

Polls a biome search started with `start-biome-search` without blocking (API 0.4.227). Removes the handle once a final state (`found`, `not-found`, `cancelled`) is returned.

### `cancel-biome-search: func(handle: u64) -> bool`

Cancels a running biome search; whether a running search was cancelled (API 0.4.227).

### record `biome-map`

The biomes of many columns, as `poll-biome-map` has them (API 0.4.244).

- `biomes: list<identifier>` — Each one that is there, once.
- `cells: list<u16>` — Which of them each column has: all of `xs` for the first of `zs`, then for the next one.

### `start-biome-map: func(dimension: identifier, y: s32, xs: list<s32>, zs: list<s32>) -> result<u64, string>`

Asks what `generated-biome` tells for the height `y` in every column of `xs` and `zs`, all at once and on another thread, and returns the handle for `poll-biome-map` (API 0.4.244): for maps of a world. There are at most 262144 columns, and at most 32 maps and searches of a mod run at once; they share half of the server's cores with the biome searches. On the server only.

### `start-ragged-biome-map: func(dimension: identifier, y: s32, xs: list<s32>, zs: list<s32>) -> result<u64, string>`

The same as `biome` has them for a place in a land that is there (API 0.4.269), with the ragged edges of the biomes in place of the cells of four blocks: the magic map of the Twilight Forest.

### `poll-biome-map: func(handle: u64) -> result<option<biome-map>, string>`

The biomes once they are there, nothing before (API 0.4.244). The handle is gone after that. An error for a handle that is not there and for a dimension without a generator.

## Интерфейс `lightning-handler`

Optional, on the server (API 0.4.244): hears where lightning strikes, as a mod for Forge or NeoForge does with a mixin into `LightningBolt.powerLightningRod`: blocks that a bolt charges. The world `lightning-mod`. Every mod that exports it hears it, in load order.

### record `bolt`

A bolt that came down: of a thunderstorm, a trident, a command or `world.strike-lightning`.

- `uuid: string` — Its UUID, the one `world.strike-lightning` gave.
- `dimension: identifier`
- `position: vec3` — Where its foot is.
- `struck: block-pos` — The block it strikes, the one under its foot (`getStrikePosition`). A lightning rod there has its signal already, and copper is clean.
- `visual-only: bool` — It lights nothing and hurts nobody.

### `struck: func(bolt: bolt)`

Once for each bolt, in its first tick, before it burns and hurts what is near.

## Интерфейс `lightning-spawn-handler`

Optional, on the server (API 0.4.264): hears when a lightning bolt enters the world, like `EntityJoinLevelEvent` for `LightningBolt`. The world is `lightning-spawn-mod`.

### record `bolt-spawn`

- `uuid: string` — The same UUID as in `lightning-handler` and the result of `world.strike-lightning`.
- `dimension: identifier`
- `position: vec3` — The entity's position. Floor each coordinate to get the block containing its foot.
- `visual-only: bool`

### `spawned: func(bolt: bolt-spawn)`

Once when a bolt is added, before its first tick. It cannot be cancelled here. As with other synchronous events, mods already in a call skip this notification.

## Интерфейс `entities`

Entities by UUID; players are entities too.

### record `attribute-value`

- `value: f64` — With every modifier.
- `base: f64`

### enum `modifier-operation`

- `add-value`
- `add-multiplied-base`
- `add-multiplied-total`

### `get: func(uuid: string) -> option<entity>`

### `in-box: func(dimension: identifier, min: vec3, max: vec3, kinds: list<string>) -> list<entity>`

Entities whose box touches the given one. `kinds` holds entity ids and `#tags`; an empty list finds every kind.

### `boxes: func(uuids: list<string>) -> list<option<tuple<vec3, vec3>>>`

The boxes of entities and players by their UUIDs, the lower and the upper corner, as the game moves, collides and hits with them (API 0.4.122); `none` for one that is not there. At most 1024 at once, the rest come back as `none`. On the client as well (API 0.4.237): entities in sight and this player, in the pose they are in, by the places the server last told.

### `steps-of: func(uuids: list<string>) -> list<option<vec3>>`

How far entities went in their last tick, by their UUIDs, in blocks (API 0.4.259): the place they are at less the one they were at when the tick began, as `position() - xOld` of the game tells it. It is not the velocity, which is what they are about to go and of a walking mob is less. Of a player it is the step its client made last, as `known-movement`. For shots that lead or trail their target by it. `none` for one that is not there. At most 1024 at once, the rest come back as `none`. On the server only.

### record `sight`

Where an entity or a player looks (API 0.4.158).

- `eye: vec3` — Its eyes, lower for one that sneaks, swims or glides.
- `way: vec3` — The way it looks, one block long: the eyes and a piece of this are what `world.raycast` takes.

### `sight-of: func(uuid: string) -> option<sight>`

Where an entity or a player looks from and which way (API 0.4.158), for tools that work on what their holder looks at. None for one that is not there. On the client as well (API 0.4.237): for entities in sight, and for this player the eyes of the body, also while the camera is behind it.

### `spawn: func(dimension: identifier, kind: identifier, position: vec3, data: string) -> result<entity, string>`

Adds an entity, as `/summon` does; `data` is an SNBT compound or empty.

### `remove: func(uuid: string) -> bool`

Takes an entity out of the world without a death. Players refuse.

### `take-item: func(uuid: string, count: u32, simulate: bool) -> option<item-stack>`

Takes things out of a stack that lies in the world (API 0.4.149), `count` of them at most: the stack with as many as there were. When none are left the entity goes. With `simulate` all stay there. None for what is no item or is not there any more. For machines that gather what lies around them; `in-box` finds it, and `machines.watch-items` says when to look. On the server only.

### `replace-item: func(uuid: string, item: item-stack) -> result<_, string>`

API 0.4.264: replaces a dropped item's stack, preserving the entity, position, motion, age and pickup delay. The new stack must be nonempty and fit in one stack. Refused if the entity is gone or is not a dropped item. On the server only.

### variant `anger`

Which of those a machine struck go for it (API 0.4.244), as for a player who stands there: those of the game that strike back do, and call their like. They come as near as they can, cannot hurt it, and forget it as they do a player they lost, or when the block it struck from is gone.

- `nobody`
- `all-but(list<identifier>)` — All but those of these kinds of entities of the game.

### `hit-with: func(uuid: string, origin: block-pos, weapon: item-stack, anger: anger) -> result<option<item-stack>, string>`

Hits an entity as `machines.strike` does with the item of a slot, but with a weapon that lies in no slot, as that of a machine on a moving structure (API 0.4.244): a player's blow at full strength by one who is in the block `origin`, at most 16 blocks away along each axis. What the weapon became, to put back where it came from (air when it broke); none when it did not hurt. Unlike that one it hits players too, as another player does: not those in creative mode, nor any with `pvp` off; and armor stands, which a second hit soon after breaks. Refused for an item nobody or kind of entity. On the server only.

### record `swing`

A weapon a machine swings around itself (API 0.4.244).

- `origin: vec3` — Where the feet of the one who swings it are.
- `yaw: f32` — Which way they look, in degrees: that way fly those the sweep hits.
- `weapon: item-stack`
- `anger: anger`

### `sweep-with: func(uuid: string, swing: swing) -> result<option<item-stack>, string>`

`hit-with` and with it the sweep of a player's sword (API 0.4.244): everyone else who lives around the struck one, 1 block to the sides and 0.25 up and down, and is less than 3 blocks from `origin`, is hit with 1 and as much of the damage as `minecraft:sweeping_damage_ratio` of the weapon says; the hits count as a player's, too. It always sweeps: whether the weapon is one that does, the mod knows. Players and armor stands are spared. The answer is that of `hit-with`. On the server only.

### `experience-reward: func(uuid: string) -> option<u32>`

The experience a mob leaves when a player kills it, before the enchantments of the player (`getExperienceReward`, API 0.4.244): animals have another amount each time, babies of them none. For machines that kill and make something of it themselves; the mob may be dead already, as long as it is there. None for a player, for what does not live, and on the client.

### `slain-loot: func(uuid: string) -> option<list<item-stack>>`

What a mob would leave by its loot table if a player killed it now with an empty hand (API 0.4.244), without harm to it: what `world.block-loot` is for blocks. For machines that take a mob away and keep what it is worth. The answer may be empty, by the table. What the mob wears is not in it, and mods with loot code do not hear of it. None for those who leave nothing whatever their table says, as at a death: babies of animals, and anybody while the game rule `mob_drops` is off. None also for a player, for what does not live, and on the client.

### `slain-loot-with: func(uuid: string, weapon: item-stack) -> option<list<item-stack>>`

Rolls slain-loot with the supplied weapon in the simulated player's main hand (API 0.4.270). The entity and weapon are left intact. None for an unknown weapon or when slain-loot would be unavailable. Server only.

### `use-item: func(uuid: string, item: item-stack) -> result<option<item-stack>, string>`

Uses an item on an entity with nobody behind it (API 0.4.166), for a mob that works with what it holds: what `machines.use-on-entity` does with the item of a slot, as a player's right click. It feeds animals, which then breed, heal or grow up, milks, shears, saddles, dyes and names; a bucket or a bowl fills only alone. What the stack became, to put back where it came from (air when it is used up or broke); none when nothing happened, and for players, armor stands, merchants and animals that only a player tames. Refused for an item nobody knows. On the server only.

### `eat: func(player: string, item: item-stack) -> result<option<item-stack>, string>`

A player eats or drinks one of a stack that is in no hand of theirs, at once, as at the end of using it (API 0.4.244): hunger, effects, sounds, statistics and the cooldown of the item, for machines that feed players. What the stack became (air, or its bowl or bottle when it was the last one; what more is left over the player gets); in creative mode it stays as it is. None when nothing happened: a food for one who is not hungry and may not always eat it, an item nobody eats or drinks, a player who is dead or not there. Refused for an item nobody knows. On the server only.

### `shearable: func(entity: string) -> bool`

Whether shears would take something off an entity now, as the game asks (`readyForShearing`, API 0.4.229): a grown sheep with its wool, a grown mooshroom, a bogged with its mushrooms, a snow golem with its pumpkin, a copper golem with a flower on its antenna, a sulfur cube with a block inside. False for anything else, for what is not there, and on the client.

### `shear: func(entity: string, by: option<string>) -> result<list<item-stack>, string>`

Shears an entity as the game's shears do (API 0.4.229): its sound, the sheep without its wool, the mooshroom a cow, the game event `shear`; but what comes off comes back here instead of falling: what the game's shearing loot table gives for it, rolled as with plain shears (the wool of the sheep's colour), or what it carried (a copper golem's flower, a sulfur cube's block). `by` is the online player who shears: the sound is in the category of players, the game event is theirs and a sulfur cube's block counts for their trigger `player_sheared_equipment`, as when they click with shears; without it the sound is in the category of blocks, as from a dispenser, and the event is nobody's. No tool wears, no lead is cut, nothing the mob wears comes off. An error when the entity is not there or is a player, has nothing to shear (`shearable`), or `by` is no player online. On the server only.

### `shear-with: func(entity: string, by: option<string>, tool: item-stack) -> result<list<item-stack>, string>`

Like `shear`, but rolls the loot using these shears and their components (API 0.4.270). The caller keeps the tool and decides where the drops go. Server only.

### `interact-as: func(player: string, target: string, hand: hand, point: vec3) -> bool`

A right click of a player on an entity (API 0.4.194), as if their client had sent it, at any distance: the event `entity-interact` for other mods, then the entity with what is in `hand`, or with an empty hand; it costs the player what it costs in the game, and the arm swings. `point` is where they click, in world coordinates. The mod that asks is busy and hears nothing of it: what its own item does with the click it does itself (before API 0.4.195 such a click was done again in the next tick). Whether something came of it. On the server only.

### `kill: func(uuid: string) -> bool`

Kills an entity, as `/kill` does.

### `teleport: func(uuid: string, dimension: identifier, position: vec3, rotation: option<rotation>) -> bool`

Moves an entity. Players go to another dimension after the current event's work; other entities (since 0.4.88) at once, with what rides them, at rest, as `/tp` moves them. Without a rotation it keeps looking where it looked. API 0.4.213: players who ride an entity moved within its dimension stay on it and see it there at once, and it is false, with everybody where they were, when the other dimension cannot be loaded.

### `teleport-fixed: func(uuid: string, dimension: identifier, position: vec3, rotation: option<rotation>) -> bool`

As `teleport` with a fixed destination (API 0.4.270). The `teleport-handler` may veto a living entity's move; any replacement destination it suggests is disregarded. Other entities use the given destination directly. Server only.

### `ground-falling-block: func(uuid: string) -> option<block-pos>`

Makes a falling block land now, including over air (API 0.4.270). Uses the current cell, placement rules and the carried block entity data. Returns the placed cell or none if the block did not land. Server only.

### `watch-falling-block-hits: func(uuid: string, enabled: bool, source: option<string>) -> bool`

Starts or stops reporting targets crossed by a falling block, including before landing (API 0.4.270). Reports at most one new target each tick, through `falling-block-hit`. The optional source in the same dimension is excluded. Each target is reported once until reporting is restarted. The setting is transient. Server only.

### `set-falling-block-drop: func(uuid: string, stack: option<item-stack>) -> bool`

Overrides the item a falling block drops if it cannot be placed (API 0.4.270). Use none to restore its normal drop. The entity's custom data keeps the stack and components across vanilla saves. The drop still obeys DropItem and the entity-drops game rule. Server only.

### `is-enemy: func(uuid: string) -> bool`

Whether a present entity belongs to the Enemy class, including rules of its mod type (API 0.4.270). False for players, missing entities and on the client.

### `is-projectile: func(uuid: string) -> bool`

Whether a present entity is a projectile (API 0.4.270). False for a missing entity or on the client.

### `set-velocity: func(uuid: string, velocity: vec3) -> bool`

Sets the velocity in blocks per tick. A player's own client moves it, and takes the velocity when the server's message comes, a moment after the call: a jump in the air feels smooth with `game.set-air-jumps`, which Tachyon's client does at once by itself.

### `add-velocity: func(uuid: string, delta: vec3) -> bool`

Adds `delta` to the velocity, in blocks per tick (API 0.4.201), as the game's `push` does: a pull or a push of every tick that leaves the entity's own motion be. A player's own client adds it to the velocity it has when the server's message comes (the knockback of an `explode` packet without a sound, so the game's clients take it too), and its jumps and falls go on as they were; `set-velocity` would put back the velocity of a moment ago. A player that a mod throws up with either of the two is not taken for one who flies without leave (API 0.4.232): it may be kept in the air as long as the mod likes. On the server only.

### `set-fall-distance: func(uuid: string, blocks: f64) -> bool`

Sets how far an entity or a player has fallen so far, in blocks (API 0.4.229), as a mod of the game writes `fallDistance`: 0 begins the fall anew, and it lands unhurt if the ground is near. Nothing moves by it, and what falls on falls on from there. False for what is not there, for less than 0 and for what is no number. On the server only. A player whose fall is taken away with 0 is not taken for one who flies without leave (API 0.4.244): called at least every three seconds, a mod may keep it in the air.

### `let-through: func(uuid: string, block: option<block-pos>) -> bool`

API 0.4.244: a block an entity goes through from now on, whatever its boxes, as a block of the game answers `getCollisionShape` by who asks: what a crusher has caught. It takes the place of the one named before, and none ends it. It is forgotten when the entity unloads. A player's own client moves them: the server then lets them through, and the client half of the mod says the same with `view.pass-through`. False for what is not there. On the server only.

### `turn-along: func(uuid: string, yaw: f32) -> bool`

API 0.4.244: turns an entity by so many degrees to the right, below 0 to the left, as a floor that turns under it does: a creature with its head and its body, wherever its head looked. In this tick a creature then stands on no ground (`setOnGround(false)`): what slides over that floor slides on as in the air. It is as if it had been idle for 20 ticks, so it does not think itself forgotten. Called in every tick for as long as it stands there. False for what is not there, for what is no number and for players, whom their own client turns (`view.turn-player`). On the server only.

### `hold-head: func(uuid: string, yaw: option<f32>) -> bool`

API 0.4.244: turns the head of a creature to a yaw, as `setYHeadRot` of the game, and holds it there: after each of its ticks the head is there again, whatever it looks at, and its body follows as it follows a head that looks aside. None lets go of it. It is forgotten when the creature unloads. False for what is not there, for what has no head, for what is no number and for players. On the server only.

### `damage: func(uuid: string, amount: f32, cause: identifier, attacker: option<string>) -> result<bool, string>`

Hurts an entity with a damage type (`minecraft:magic`); whether the hit landed.

### `data: func(uuid: string, path: string) -> option<string>`

The entity's data as SNBT: all of it with an empty path, or what an NBT path (`active_effects[0].id`) finds first. On the client (API 0.4.215) what the client knows of it, under the names of its save data: the fields its look reads from the synced data (variants, `VillagerData`, `Age` of a baby, `Sheared`...), `Health`, `CustomName` as plain text, `TicksFrozen`, what it holds and wears in `equipment`, the `Item` of an item or a frame, and the synced `attributes` with their base; not what only the server keeps. Since API 0.4.237 also there: the stacks with their counts and components (before, the id alone), the `item` of an item display, `Invisible` and `Glowing` where the entity is so for any reason, an effect too, `ItemRotation` and `Facing` of a frame, the block of a falling block (`BlockState`), a block display and lit TNT (`block_state`) or in the hands of an enderman (`carriedBlockState`), always as `{id, properties}`, and `Passengers` with nothing but `id` and `UUID` of each, players too. `Health` is there for everything alive: of what the server told nothing, all that its kind has. This player's own data is not told.

### `merge-data: func(uuid: string, data: string) -> result<_, string>`

Merges an SNBT compound into the entity's data, as `/data merge entity` does. Players refuse. `DeathLootTable` and `DeathLootTableSeed` name the loot of a living mob since API 0.4.269.

### `given-data: func(uuid: string) -> option<string>`

What an entity of a mod was given that the game has no name for, as an SNBT compound: the other keys of `/summon`, `/data merge entity`, a spawner, a spawn egg, a structure or a world an original of the mod saved (`{AgeTicks:240000,Gender:1b}`), for the mod to read under the names it knows. Told once: what was read is gone, and it is not saved. Read it when the entity appears. API 0.4.269.

### `set-custom-data: func(uuid: string, data: option<string>) -> result<_, string>`

API 0.4.260: what the entity keeps under `data` (`Entity.customData`), an SNBT compound in place of all that was there; none clears it. It changes nothing else of the entity. Players refuse.

### `attribute: func(uuid: string, attribute: identifier) -> option<attribute-value>`

On the client (API 0.4.215) the attributes the server syncs to clients: `max_health`, `armor`, `movement_speed`, `jump_strength`, `scale`... of every entity the client sees.

### `set-attribute-base: func(uuid: string, attribute: identifier, value: f64) -> bool`

### `add-attribute-modifier: func(uuid: string, attribute: identifier, id: identifier, amount: f64, operation: modifier-operation) -> bool`

Adds a modifier under its own id; false when the entity has one with this id.

### `remove-attribute-modifier: func(uuid: string, attribute: identifier, id: identifier) -> bool`

### `add-effect: func(uuid: string, effect: identifier, ticks: s32, amplifier: u8, particles: bool) -> bool`

Gives an effect for `ticks` (-1 has no end); whether it took.

### `instant-effect: func(uuid: string, effect: identifier, amplifier: u8, scale: f64, source: option<string>) -> result<_, string>`

What an instant effect (instant health, instant damage, saturation, one of a mod) does at once, at `scale` of its strength (1 a potion drunk), as a splash potion of `source` would (API 0.4.190): the damage is indirect magic of `source`, plain magic without one; the undead heal from harm. An error for an effect that is not instant, an entity that is not there or does not live, and on the client.

### `remove-effect: func(uuid: string, effect: option<identifier>) -> bool`

Takes one effect away, or all of them.

### `add-tag: func(uuid: string, tag: string) -> bool`

Command tags (`/tag`).

### `remove-tag: func(uuid: string, tag: string) -> bool`

### `has-tag: func(uuid: string, tag: string) -> bool`

API 0.4.229: during `projectile-hit` this knows the impacting shot too, even when marked for removal.

### `set-health: func(uuid: string, health: f32) -> result<_, string>`

Sets the health of a living entity or a player: more than 0, at most its maximum (`minecraft:max_health`). Absorption stays. To kill there are `damage` and `kill`; the dead and what does not live refuse. Clients of players see it at once. On the server only. Since 0.4.77.

### `absorption: func(uuid: string) -> option<f32>`

Current absorption in health points of a living entity or player (API 0.4.270). None for a missing entity, a non-living entity, or on the client.

### `set-absorption: func(uuid: string, amount: f32) -> bool`

Sets absorption in health points (API 0.4.270), capped by minecraft:max_absorption. Requires a finite nonnegative amount and a living, alive target on the server.

### `set-air: func(uuid: string, air: s32) -> result<_, string>`

Sets the air of a living entity or a player, in ticks: 0 to 300, as much as a full row of bubbles. Under water it runs out from there, as in the game. On the server only. Since 0.4.77.

### `set-fire: func(uuid: string, ticks: s32) -> result<_, string>`

Sets an entity or a player on fire for so many ticks, as fire and lava do (API 0.4.122): a longer fire it has stays, Fire Protection shortens the fire of living ones, and frost on them melts. 0 or less puts the fire out. On the server only.

### `teleport-randomly: func(uuid: string, diameter: f64, sound: option<identifier>) -> result<bool, string>`

Takes a player or a living entity to firm ground nearby, as chorus fruit does (API 0.4.190): up to 16 tries within half of `diameter` blocks each way (1 to 128; chorus fruit's is 16), down to the first ground where its body fits without touching a block or a liquid. Off the vehicle first; `teleport-handler` of mods hears it as chorus fruit. `sound` is heard where it lands, chorus fruit's without it. False when no try found a place. On the server only.

### `rest-from-portals: func(uuid: string) -> bool`

Portals leave an entity or a player alone until it has stepped out of them for a while, as after going through one (`setPortalCooldown`, API 0.4.244): for who was brought beside a portal by a mod. It holds through a `teleport` that was asked for before it. False when there is no such entity. On the server only.

### `tame: func(uuid: string, owner: string) -> result<_, string>`

Tames an animal for an owner, without a player at hand (API 0.4.102): wolves, cats and parrots, horses, donkeys, mules, llamas and their skeleton and zombie kin, nautiluses, and animals of mods with the goal `follow_owner` (API 0.4.244). `owner` is a UUID: a player on the server or not, or anything a mod chooses; the pet follows, sits and defends as for its player when that player is there. A tame animal passes to the new owner. As the game's taming does, a wolf gets 40 health, and those around see hearts; no advancement is given. On the server only.

### `owner-of: func(uuid: string) -> option<string>`

The UUID of the owner of a tame animal; none when it is wild, is no such animal or is not there (API 0.4.102). A tame horse without an owner says none as well. Nothing on a client.

### `start-breeding: func(uuid: string) -> bool`

Puts a living adult animal in love for 600 ticks if it can breed now (API 0.4.270). Sends hearts and attributes the breeding to no player. Returns false for a missing or ineligible animal and on the client.

### `leash-holder: func(uuid: string) -> option<string>`

The UUID of the entity or player that holds `uuid` on a lead (API 0.4.227); none when it is not leashed, is not there, or on the client.

### `set-leash: func(uuid: string, holder: option<string>) -> bool`

Ties `uuid` to `holder` on a lead without consuming or dropping a lead, or unties it with none (API 0.4.227). Both must exist in the same dimension; false when `uuid` cannot be leashed or either entity is missing, and on the client.

### record `blow`

One blow of `strike` (API 0.4.179).

- `amount: f32` — Half hearts, before armour, shields and the difficulty.
- `cause: identifier` — The damage type: `minecraft:player_attack`, `minecraft:magic`.
- `attacker: option<string>` — The UUID of who is to blame: the player whose weapon it is, the shooter of a thrown tool.
- `direct: option<string>` — The UUID of what struck when it is not the attacker itself: a projectile, a thrown tool.
- `through-cooldown: bool` — It lands although the victim is still spared after an earlier hit (`hurt-cooldown`), as the extra targets of a scythe or a sweep of Tinkers' Construct do: the time is over for it, and it is not taken for a part of the last hit.
- `cooldown: option<u32>` — The ticks the victim is spared after it, instead of the 20 of the game (of which the first 10 count); none keeps the game's. Daggers of Tinkers' Construct spare for less.
- `knockback: f32` — How hard it pushes the victim away from `direct` or the attacker, on top of the push of every hit: as `minecraft:attack_knockback` of a blow by hand, half of it in blocks; 0 none.

### `strike: func(uuid: string, blow: blow) -> result<bool, string>`

Hurts an entity or a player with one blow (API 0.4.179): as `damage`, with who struck it with what, past the time it is spared after another hit, for how long it is spared after this one, and how hard it is pushed. Mods hear of it as of any hit (`event.entity-damage` with `direct`). Whether it landed. On the server only.

### `strike-soon: func(uuid: string, blow: blow) -> result<_, string>`

As `strike`, but the blow lands when the mods' part of the tick is over: at the end of this one when the mod is asked in its tick, else of the next (API 0.4.232). A mod is not asked anything while a call of its own runs, so its `hurt-handler`, its armour and its subscribers of `event.entity-damage` hear nothing of its own `strike` and `damage`; of this blow they hear as of any other. The ids are checked at once. Nothing lands when the victim is gone by then; an attacker or `direct` that is gone is left out. On the server only.

### `hurt-cooldown: func(uuid: string) -> option<u32>`

The ticks an entity or a player is still spared after its last hit (`invulnerableTime`, API 0.4.179): 20 just after one; while more than 10 are left another hit lands only for what it has above the last one. None for what is not there or does not live, and on the client.

### `fire-immune: func(kind: identifier) -> bool`

Whether entities of a kind do not burn (`fireImmune` of the entity type, API 0.4.194): the blaze, the wither, a mob of a mod with `fire_immune`. False for a kind nobody knows.

### record `kind-facts`

What an entity type is (API 0.4.232).

- `category: string` — `monster`, `creature`, `ambient`, `axolotls`, `underground_water_creature`, `water_creature`, `water_ambient` or `misc` (`MobCategory`); of a mob of a mod the `category` it declares.
- `enemy: bool` — An enemy of players (`Enemy`, `IMob` of 1.7.10): every monster, slimes and ghasts too. Undead mounts and the sulfur cube are none, though their category is `monster`; a mob of a mod that declares the category `monster` is one.
- `animal: bool` — An animal that breeds (`Animal`, `EntityAnimal`): a cow, a wolf, a horse.
- `living: bool` — It lives (`LivingEntity`): a mob, a player, an armour stand; not a boat nor an arrow.

### `facts-of: func(kind: identifier) -> option<kind-facts>`

What an entity type is, the game's or one of any mod (API 0.4.232): whom a guard hunts and a butcher spares, where 1.7.10 asks `instanceof EntityMob` and `EntityAnimal`. None for a kind nobody knows. On the client too.

### flags `kind-traits`

What a kind of entity is by the classes and interfaces of the game, which mods written in Java ask for with `instanceof` (API 0.4.229).

- `living` — `LivingEntity`: it has health. Players, armor stands and mannequins too.
- `mob` — `Mob`: what lives and has a mind of its own, so none of those three.
- `enemy` — `Enemy`: what golems, snow golems and conduits hunt. Slimes, magma cubes, ghasts, phantoms, shulkers, hoglins and the dragon are enemies and no `monster`. The sulfur cube, the camel husk, the zombie horse and the zombie nautilus are no enemies, though they spawn as monsters do.
- `monster` — `Monster`: the enemies built on that class.
- `animal` — `Animal`: what breeds, the undead mounts too.
- `ageable` — `AgeableMob`: animals, villagers and traders, squids, dolphins, slimes and other cubes.
- `tameable` — `TamableAnimal`: wolves, cats, parrots and nautiluses; not horses, llamas and camels.
- `projectile` — `Projectile`: arrows, tridents, snowballs, fireballs, potions, fishing bobbers, rockets.
- `vehicle` — `VehicleEntity`: boats, rafts and minecarts.

### `traits-of: func(kind: identifier) -> option<kind-traits>`

What a kind of entity is (API 0.4.229), one of the game or of a mod: `minecraft:zombie`. One of a mod is what the kind it is `like` is; but one with a `category` of its own is an enemy and a monster when that is `monster`, and else neither. None for a kind nobody knows. On the client too.

### `set-hurt-cooldown: func(uuid: string, ticks: u32) -> bool`

Sets that time (API 0.4.179), 200 at most: 0 lets the next hit land in full at once. False for what is not there or does not live, and on the client.

### `invulnerable-time: func(uuid: string) -> option<u32>`

The ticks nothing at all hurts an entity or a player yet (`invulnerableTime` of the game since 26.x, which is not the time after a hit: that is `hurt-cooldown`). While it lasts mobs do not take it for an enemy (`canBeSeenAsEnemy`), so those that were after it give up. None for what is not there. On the server only. API 0.4.269.

### `set-invulnerable-time: func(uuid: string, ticks: u32) -> bool`

Sets that time, 200 at most: for a shield of a mod that broke and leaves a moment of peace. False for what is not there, and on the client. API 0.4.269.

### `attack: func(player: string, target: string, hand: hand) -> result<bool, string>`

A player attacks `target` as with the attack key, with what `hand` holds (API 0.4.179), for the off-hand blows of Tinkers' Construct: the attribute modifiers of that item for the main hand take the place of those of the main hand's, its enchantments act, it sweeps and hits critically as the game decides, wears, and the hand swings for everyone. The strength of the blow comes from that hand's own time since its last blow: the main hand's is the game's, the off hand's the engine keeps (both are full again after `1 / attack_speed` seconds). How far the player reaches the mod decides: the target may be up to 64 blocks away. Whether it hurt; an error for one who is not online, dead or a spectator, a target that is gone, in another dimension, farther away, the player itself or an item, an arrow or a trident. On the server only.

### record `dig-state`

The block a player digs (API 0.4.179).

- `dimension: identifier`
- `pos: block-pos`
- `face: direction` — The side the player hits.
- `progress: f32` — How far it is broken, from 0 to 1, as the game counts it each tick: its cracks show the tenths of it.
- `ticks: u32` — Ticks since the player started on it.

### `digging: func(player: string) -> option<dig-state>`

What a player digs now, on the server (API 0.4.179): none while it digs nothing, and in creative mode, which breaks at once. On the client (API 0.4.215) what its own player digs, as the client counts it; `ticks` is 0 there (before API 0.4.237 the client always said none). With `world.set-cracks` a mod shows the cracks of an area tool on the blocks around; `happenings.digging` says when digging starts and stops.

### `dig-speed: func(player: string, pos: block-pos) -> option<f32>`

How fast a player digs the block at `pos` of its own dimension now (API 0.4.218), as the game's `Player.getDestroySpeed`, the `originalSpeed` of Forge's `BreakSpeed`: the speed of the held tool on the block, mining efficiency, haste and fatigue, the attributes `minecraft:block_break_speed` and `minecraft:submerged_mining_speed`, and a fifth off the ground; without the factor of the mods' `dig-speed-handler`. A `dig-speed-handler` asks it to add to the speed rather than multiply it. None for a player who is not online, for air, and on the client.

### `frozen: func(uuid: string) -> option<u32>`

How long an entity or a player has been freezing, in ticks (`TicksFrozen`, API 0.4.179): 140 is frozen through, which slows and hurts. None for what is not there, and on the client.

### `set-frozen: func(uuid: string, ticks: u32) -> result<_, string>`

Sets it (API 0.4.179), as powder snow does, of players too: what is out of powder snow thaws by 2 a tick. Values above 140 hold longer. On the server only.

### `fall-distance: func(uuid: string) -> option<f64>`

How far an entity or a player has fallen since it last stood, in blocks (`fallDistance`, API 0.4.232): what the landing hurts it for; `set-fall-distance` changes it. 0 for who stands, swims, climbs or flies; none for what is not there, and on the client.

### `show-only-to: func(uuid: string, players: option<list<string>>) -> bool`

Shows an entity to these players alone, by UUID (API 0.4.232), from the next tick on: the clients of the others never hear of it, any client, so they neither see nor hit it. An empty list hides it from everybody, `none` shows it to all again. It lives, acts and is heard as before, and what it does to others stays. The entity keeps the list, in saves too. At most 64 players, the rest are left out. False for what is not there, for a player (`game.hide-player`) and on the client.

### `shown-only-to: func(uuid: string) -> option<list<string>>`

The players `show-only-to` shows it to; none when everyone sees it, and on the client.

### flags `entity-states`

What an entity or a player is doing now (API 0.4.190), as the game knows it every tick.

- `on-ground` — Stands on something.
- `burning` — Burns: its fire ticks are above 0.
- `fall-flying` — Glides with an elytra or as a mod lets it.
- `no-gravity`
- `baby`
- `sprinting`
- `swimming`
- `crouching` — A player sneaks.
- `in-water` — Touches water.
- `eyes-in-water`
- `in-lava`
- `in-powder-snow`
- `using-item` — Holds an item in use: eats, draws a bow, raises a shield.
- `blocking` — A raised shield that blocks already.
- `passenger` — Rides something.
- `invisible`
- `glowing` — Has an outline: the effect or `Glowing`.

### `states: func(uuid: string) -> option<entity-states>`

The states of an entity or a player (API 0.4.190) in one cheap call: what `data` would tell of `OnGround`, `Fire`, `FallFlying` and the like without making its whole saved data (that of a player holds the whole inventory), and what saved data does not hold: sprinting, swimming, the fluids it is in, an item in use. None for what is not there, and on the client.

### `known-movement: func(uuid: string) -> option<vec3>`

API 0.4.191: what a shot takes along of the motion of whoever shoots it, in blocks a tick, as `getKnownMovement` of the game gives it to `shootFromRotation`: of a player the step its client made in the last tick (the server's velocity of a player is not its walk), of a player that rides what carries it, of others their velocity. None for what is not there, and on the client.

### `swinging: func(uuid: string) -> bool`

Whether an entity or a player swings an arm now (API 0.4.229), as the server of the game counts it (`swinging`): from the tick of the swing, 7 ticks in all; fewer with haste, more with mining fatigue, and as many as the item says after a blow with one that has its own (`minecraft:attack_animation`). Digging swings all the time. False for what does not live or is not there, and on the client.

### `walking: func(uuid: string) -> bool`

Whether a mob walks by itself now (API 0.4.251), as its own mind has it (`zza` or `xxa` is not 0): not when it is only pushed or carried. False for players, whose steps their own clients take, for what does not live or is not there, and on the client.

### `deflect: func(uuid: string, direction: vec3) -> bool`

Strikes a projectile back (API 0.4.251), as a blow of a player does (`Projectile.deflect` with `AIM_DEFLECT`): what is in the tag `minecraft:redirectable_projectile`, the fireball of a ghast and a wind charge, flies along `direction` from now on, gathers speed anew and counts as the shot of a player who is not there: a ghast dies of its own fireball. For machines that hit what is before them. False when it is something else, is not there, is a player's wind charge in its first five ticks, when `direction` is no direction, and on the client.

### `spin-attack: func(player: string, ticks: u32) -> bool`

API 0.4.194: a player spins for `ticks` as with a trident of Riptide (`startAutoSpinAttack` of 1.20), and strikes the first living thing it touches as with a click: with what it holds in the main hand. It does not move by that: give it a velocity. Every client sees the spin. 0 ends one. False for nobody online and for more than 1200 ticks; nothing on a client.

### `spin-attack-with: func(player: string, ticks: u32, damage: f32, off-hand: bool) -> bool`

API 0.4.269: a player spins for `ticks` with what is in a hand, as `startAutoSpinAttack(ticks, damage, stack)` of 1.21 has them do for a trident of Riptide: the first living thing they touch is struck for `damage` (8 for a trident) and the enchantments of what spins, and they bounce off it. It does not move them by that: give them a velocity before, and lift them off the ground with `move-by`, for the ground would slow them. Every client sees the spin; `spin-attack` with 0 ends it. False for nobody online, for no ticks and more than 1200, and for damage below zero; nothing on a client.

### `move-by: func(uuid: string, delta: vec3) -> option<vec3>`

API 0.4.194: moves an entity by `delta` at once, as far as blocks let it (`Entity.move`): a player's client hears of it. Gives how far it went; none when it is not there, is further than 16 blocks, and on a client.

### `snap-knockback: func(uuid: string, step: option<f64>) -> bool`

API 0.4.194: knockback pushes the entity only in directions `step` radians apart, counted from south, the nearest to the one it would have (`RestrictAngleModule` of Tinkers' Construct); none: as ever. Kept while the entity is loaded or the player online, not saved. False when it is not there, for a step not above 0, and on a client.

### `display-name-of: func(uuid: string) -> option<text>`

An entity or a player as chat names it (API 0.4.229), the game's `Entity.getDisplayName`: the name of the player, or the one somebody gave the entity, or that of its kind, with the prefix, the suffix and the colour of its team (`/team`). A click with Shift puts the player's name or the entity's UUID into the line being typed, a click on a player starts a `/tell` to them, and with advanced tooltips (F3+H) the name tells under the mouse who that is. A text component to put into a message (`with` of a `translate`), as the game's commands name whom they changed. None for what is not there, and on the client.

## Интерфейс `inventory`

Slots of entities and of block containers, numbered as `/item` numbers them: 0 to 53 a container (a player's hotbar is 0 to 8, the rest of the inventory 9 to 35), 98 and 99 the main and the off hand, 100 to 103 feet, legs, chest and head, 200 to 226 the ender chest.

### record `block-ref`

- `dimension: identifier`
- `pos: block-pos`

### variant `owner`

- `entity(string)` — UUID of a player or another entity.
- `block(block-ref)` — A chest, a furnace or another container.

### record `slot`

- `index: s32`
- `item: item-stack`

### `slot-index: func(name: string) -> option<s32>`

The number behind a slot name of `/item`: `armor.head`, `weapon.offhand`, `container.5`.

### `size: func(container: block-ref) -> option<u32>`

Slots of a block container; none when the block is not one.

### `contents: func(owner: owner) -> list<slot>`

The slots that hold something: a container's, a player's inventory with armor and off hand, or what a mob holds, wears and carries. A player's ender chest is not among them: `get` reads its slots by their numbers, 200 to 226.

### `get: func(owner: owner, index: s32) -> option<item-stack>`

None when there is no such slot; an empty slot holds `minecraft:air`.

### `set: func(owner: owner, index: s32, item: item-stack) -> result<bool, string>`

Replaces what a slot holds; whether the slot took it. What is put on sounds as in the game, but not the same item with other data: that is changed where it is worn, in silence (API 0.4.229).

### `insert: func(owner: owner, item: item-stack) -> result<u32, string>`

Adds a stack to a container or a player's inventory; how many did not fit. A `count` over the largest stack is spread over the slots: two bows take two.

### `take: func(owner: owner, item: string, count: u32) -> u32`

Takes up to `count` items with an id or a `#tag` out of a container or a player's inventory and off hand (armor stays on); how many it took. A mod's item matches its own id only.

### `slot-to-pick: func(player: string) -> option<u32>`

The hotbar slot, 0 to 8, a picked block goes to, as the game chooses it: the next empty one from the selected slot on, else the next that holds nothing enchanted, else the selected one. None when the player is not online. On the server only. API 0.4.230.

### `select-slot: func(player: string, slot: u32) -> bool`

Selects a slot of a player's hotbar, 0 to 8, on the player's screen too; whether it did. A player who carries something in both arms (`carrying`) keeps the slot. On the server only. API 0.4.230.

### record `block-face`

A face of a block with a container, as a hopper or a pipe reaches the container from there: a furnace takes what it smelts from above and fuel from the sides and gives what it made below, a double chest is both halves, and a machine of a mod keeps the rules of its slots and faces. Since API 0.4.111.

- `block: block-ref`
- `face: direction` — The face of the block that a hopper is at: `up` for one above.

### `slots-at: func(at: block-face) -> option<list<slot>>`

The slots a hopper at this face reaches, with what they hold, empty ones too, numbered as in `get`. None when the block is no container or its chunk is not loaded. On the server only. Since API 0.4.111.

### `contents-at: func(at: block-face, takeable: bool) -> option<list<item-stack>>`

All that the slots a hopper at this face reaches hold, every item once, however many there are in however many slots (API 0.4.148): for a mod that counts what is in a container. The same item with other components is another one. With `takeable` only what a hopper there takes out. None when the block is no container or its chunk is not loaded. On the server only.

### `insert-at: func(at: block-face, item: item-stack, simulate: bool) -> result<u32, string>`

Puts as much of a stack in as a hopper at this face would put: into the slots it reaches that take the item (a furnace's fuel slot takes only fuel, a shulker box no shulker box), filling stacks of the same item before empty slots. How many went in; with `simulate` nothing changes and the answer is how many would. On the server only. Since API 0.4.111.

### `take-at: func(at: block-face, item: item-stack, count: u32, simulate: bool) -> result<item-stack, string>`

Takes up to `count` items like `item`, with all its components, out of the slots this face reaches that let them go, as a hopper under a furnace takes only what it made: the stack it took, of count 0 when nothing. With `simulate` nothing changes. On the server only. Since API 0.4.111.

### record `slot-range`

Slots of a container for `move-items` (API 0.4.244).

- `block: block-ref`
- `face: option<direction>` — The side they are reached through, as in `block-face`; `none` reaches all slots past the rules of the sides, as code of the block itself does.
- `first: u32` — Where in the list of `slots-at` to begin, from 0.
- `count: option<u32>` — How many slots, going round to the beginning; `none` for all.
- `vehicle: option<string>` — A minecart or a boat with a chest or a hopper by its UUID: its slots, and not those of the block. It is in the dimension of `block`; `face` says nothing then.

### variant `moving`

What came of `move-items` (API 0.4.244).

- `moved(u32)`
- `nothing` — Nothing comes out of these slots.
- `no-room` — There is no room for it.

### `move-items: func(from: slot-range, to: slot-range, most: u32) -> result<moving, string>`

Moves items from slots of one container into slots of another, or of the same one, as code of a mod moves them between two `IItemHandler` of Forge: up to `most` of the first item that comes out, and no more than a stack of it. Each slot keeps its rules as with `take-at` and `insert-at`; the slots of `to` are filled in their order. On the server only. API 0.4.244.

### `slot-limits: func(of: slot-range) -> option<list<u32>>`

How many items each of these slots takes at most, whatever they are: `getSlotLimit` of Forge. None when the block is no container or its chunk is not loaded. On the server only. API 0.4.244.

### `changes: func(container: block-ref) -> option<u64>`

A number that is another whenever what the container holds is another (the items, counts and components of all its slots), so that a mod that keeps an index of a container reads its slots again only then. None when the block is no container or its chunk is not loaded. On the server only. Since API 0.4.111.

### `revision: func(container: block-ref) -> option<u64>`

A number that is another once somebody put something into the container or took something out: `changes` without a look at the slots, for a mod that asks often (API 0.4.147). Another container at the same place, or other data in it, makes it another one too; what a mod answers in `machine-settle-handler` does not count. None when the block is no container, its chunk is not loaded, or only a look can tell: for a furnace, a brewing stand and a chest that nobody looked into yet; then ask `changes`. On the server only.

### `is-store: func(container: block-ref) -> bool`

Whether a machine of a mod stands there that only keeps things, as a chest does (API 0.4.244): every slot of its `mod.toml` takes and gives anything through all sides, a stack at most, and it has no recipes, process, generator, drawers, upgrades or `gates`. For a mod that carries containers of others off with what is in them and has nobody to ask. False for containers of the game, for other machines and where nothing is loaded. On the server only.

## Интерфейс `inventory-handler`

Optional, on the server (API 0.4.134): the containers of this mod's machines with `inventory = true` in `mod.toml`, whose slots the mod's code keeps and answers for itself, as a mod for NeoForge or Fabric gives its block an item handler of its own (`IItemHandler`, `Storage<ItemVariant>`). Hoppers, pipes, droppers, the faces of machines and `inventory` of other mods reach such a container through these calls, each in the middle of the move that asks. The world `inventory-mod`.

### record `holder`

The container that is asked.

- `dimension: identifier`
- `pos: block-pos`
- `face: option<direction>` — The face of the block it is reached through: `up` for a hopper above it; none for the calls of `inventory` that name no face.

### `slots: func(at: holder) -> list<item-stack>`

What its slots hold at that face, empty ones as `minecraft:air`, at most 256: hoppers and pipes take from these, by their places in the list.

### `insert: func(at: holder, item: item-stack, simulate: bool) -> item-stack`

Puts as much of `item` in as the container takes: what is left of it. With `simulate` nothing changes and the answer is what would be left.

### `take: func(at: holder, slot: u32, count: u32, simulate: bool) -> item-stack`

Takes up to `count` of what the slot at its place in `slots` holds: what came out, of count 0 when nothing. With `simulate` nothing changes.

## Интерфейс `effects`

Status effects of players and mobs, on the server. `entities` gives them and takes them away. An effect of the mod's own is an entry of `[[effects]]` in `mod.toml`: the engine keeps it, shows it, changes attributes with it, heals and hurts. Code is for what it does besides. Since 0.4.17.

### record `status`

An effect somebody has.

- `effect: identifier`
- `amplifier: s32` — 0 is level I.
- `duration: s32` — The ticks left; -1 has no end.
- `ambient: bool` — From a beacon or a conduit: its particles are faint.
- `particles: bool` — It has particles.
- `icon: bool` — The player sees its icon.

### enum `stage`

- `started` — Somebody got it, or the one they had became stronger or longer.
- `acted` — It did what it does: at once for an instant effect, else every `every` ticks of `[effects.act]`.
- `ended` — It ran out or was taken away. Nobody hears this of those who died or left the world: for them there is `event.entity-death`.

### record `moment`

- `entity: entity` — Who has the effect, as they are now.
- `effect: identifier`
- `amplifier: s32` — 0 is level I.
- `duration: s32` — The ticks that were left; -1 has no end. When it `ended`: 0 if it ran out, else what was left of it when it was taken away.
- `stage: stage`

### record `potion-effect`

One effect of a potion (API 0.4.194).

- `effect: identifier`
- `amplifier: s32` — 0 is level I.
- `duration: s32` — In ticks; -1 has no end.
- `ambient: bool`
- `particles: bool`
- `icon: bool`
- `instant: bool` — It acts at once and has no time, as healing.

### record `potion-facts`

What is in a potion (API 0.4.194).

- `name: string` — The name of the potion in translations: `swiftness` for `minecraft:strong_swiftness`; empty for one that is only effects of its own.
- `color: u32` — `0xRRGGBB`, as the bottle shows it.
- `effects: list<potion-effect>` — Those of the potion, then those the stack adds.

### enum `effect-category`

How the game sorts an effect, as `MobEffectCategory` (API 0.4.222).

- `beneficial` — Good for whoever has it: speed, regeneration.
- `harmful` — Bad for whoever has it: poison, slowness. What armour or food that clears bad effects takes away (`isBadEffect` of old versions).
- `neutral` — Neither: glowing and the omens.

### `category-of: func(effect: identifier) -> option<effect-category>`

The category of an effect of the game or of a mod's `[[effects]]` (API 0.4.222); none for one nobody knows. On the server and the client.

### `of-potion: func(item: item-stack) -> option<potion-facts>`

What is in the `minecraft:potion_contents` of a stack of any item (API 0.4.194), a bottle, a tipped arrow, `{"minecraft:potion_contents":{potion:"minecraft:healing"}}` on a stick. None without it and for a potion nobody knows. On the client too since API 0.4.244, on the server only before.

### `of-entity: func(uuid: string) -> list<status>`

The effects an entity has. On the client those of its own player (since API 0.4.194), none of others.

### `watch: func(effects: list<identifier>)`

Has `effect-handler` hear when these effects of the game or of other mods start and end. The mod's own need `code = true` in `mod.toml` instead. Valid only during `init`.

### `ward: func(uuid: string, effect: identifier, ticks: s32) -> bool`

Keeps `effect` off the entity, as if it were immune: it loses the effect now and gets it from nobody until the ward ends. `ticks` is how long, -1 with no end; 0 lifts the ward. Instant effects of the game (healing, harming) still act, as on the immune in the game. False when there is no such entity or effect, or for 0 when there was no ward. Wards are kept while the server runs and are not saved with the world. Since 0.4.56.

### `ward-new: func(uuid: string, effect: identifier, ticks: s32) -> bool`

As `ward`, but an effect the entity has already runs to its end (API 0.4.194), as when Forge mods refuse `MobEffectEvent.Applicable`: nobody gives it again while the ward lasts.

### `set-duration: func(uuid: string, effect: identifier, ticks: s32) -> bool`

Makes an effect an entity has last `ticks` from now, -1 with no end, shorter or longer than before, where `entities.add-effect` takes only a longer one (API 0.4.179): a weaker one that waits behind it stays as it was. The player who has it sees the new time at once. False when it has no such effect, and for 0 and less than -1: `entities.remove-effect` takes one away. Nothing on a client.

### `spare-from-milk: func(uuid: string, effect: identifier, ticks: s32) -> bool`

Milk and anything else that clears all effects (`clear_all_effects` of a consumed item) leaves `effect` of the player alone for `ticks`, -1 with no end; 0 lifts it (API 0.4.191). Forge's effects whose curative items are only the armor that gave them, or none at all, port so. It is about the entity, not the effect it has now: give the time the effect lasts. Mobs keep it from milk too and it is saved with the entity since API 0.4.194. False when there is no such entity or effect, or for 0 when nothing was spared. Nothing on a client.

### `milk-takes: func(uuid: string, effect: identifier) -> bool`

API 0.4.194: whether milk would take `effect` from the entity if it has it: not one with `milk = false`, nor one spared by `spare-from-milk`. For food of a mod that cures as milk does. False when there is no such entity or effect, and on a client.

### `hear-loaded: func()`

Has `effect-handler` also hear `started` of effects somebody came with (API 0.4.266): a player who joins, a mob that is loaded; and of the weaker one that takes over when a stronger one ran out. For the same effects as ever: those with `code = true` and those of `watch`. Valid only during `init`.

## Интерфейс `effect-handler`

An optional export: hears what happens to effects. Since 0.4.17.

### `on-effects: func(moments: list<moment>)`

What happened in the last tick to the mod's own effects with `code = true` and to those it watches, in all dimensions: one call, with at most 1024 at a time. Ticks in which nothing happened bring no call.

## Интерфейс `lying`

Things that lie in the world as items, for mods that make something of them (API 0.4.159): what soaks in a fluid, what an explosion hits. A mod says which items it minds, and its `lying-handler` hears of them. On the server; a mod with this is built for the world `lying-mod`.

### record `thing`

A thing that lies there.

- `uuid: string`
- `dimension: identifier`
- `position: vec3`
- `item: item-stack`
- `fluid: option<identifier>` — The fluid its middle is in, by the id of its source: `minecraft:water`, or one of a mod. None outside fluids.

### `watch: func(soaking: list<string>, blasted: list<string>) -> result<_, string>`

Says which items the handler hears of, ids and `#tags`: those of `soaking` while they are in a fluid, those of `blasted` when an explosion hits them. Each call takes the place of what the mod said before. Tags are looked up now: say it again after `/reload` (`data-reload-handler`). Refused: what is neither an id nor a tag, more than 4096 in a list, and while the mod starts, when there is no world yet: say it at `server-started`.

### `watch-expiring: func(items: list<string>) -> result<_, string>`

Says of which items the `expiry-handler` of the mod hears when their time in the world is up (API 0.4.232), ids and `#tags`, as `watch` takes them, and as late as that. Each call takes the place of what the mod said before.

### record `moving-thing`

A thing that lies there and how it moves (API 0.4.244).

- `thing: thing`
- `velocity: vec3` — In blocks a tick.
- `fallen: f32` — How many blocks it has fallen so far.

### `watch-each-tick: func(items: list<string>) -> result<_, string>`

Says of which items the `lying-tick-handler` of the mod hears in every tick (API 0.4.244), ids and `#tags`, as `watch` takes them, and as late as that. Each call takes the place of what the mod said before.

### `in-box: func(dimension: identifier, min: vec3, max: vec3) -> list<thing>`

The things whose boxes reach into a box, at most 1024. `entities.take-item` takes of them.

### `ready-in: func(dimension: identifier, min: vec3, max: vec3) -> list<thing>`

The same without those nobody may pick up yet (API 0.4.244): what a player just threw or a block just dropped has a delay, and a machine that gathers like a player leaves it alone so long.

### `attract: func(player: string, items: u32, experience: u32, ignored: list<identifier>) -> u32`

API 0.4.205. Pull nearby item stacks and experience orbs to a player in one server pass. Each radius (0 disables, maximum 64) is the half-width of a cube around the feet. Excludes permanent and other players' drops and up to 4096 named items. Clears normal pickup delays and motion. Up to 1024 entities per call. Returns the number of item stacks moved, not the number accepted. Pickup rules and experience hooks still apply.

### `touch: func(player: string, things: list<string>) -> u32`

A player touches things wherever they lie (API 0.4.230), as if they stood on them: those of the UUIDs that may be picked up now go into the inventory, by way of `pickup-handler`, at the end of the tick. A thing whose pickup delay runs, or that is another player's, stays. How many things there were, at most 1024. A magnet that moves nothing: `in-box` says what is near.

### variant `pickup-actor`

A player acting in the dimension, or a temporary player for a caster (API 0.4.270).

- `player(string)`
- `temporary(stand-in)`

### `prepare-item-pickup: func(dimension: identifier, who: pickup-actor, uuid: string, clear-delay: bool) -> result<option<thing>, string>`

Checks the `happenings.item-picked-up` veto before a mod transfers a dropped stack (API 0.4.270). A mod supplies the destination later, so this check does not require room in the player's inventory or check the drop's owner. `clear-delay` removes the pickup delay before the check. Returns the live stack after listeners, or none if refused or absent. Server only.

### `report-item-pickup: func(who: pickup-actor, before: thing) -> result<bool, string>`

Reports an item pickup to listeners after the mod moved part or all of `before` (API 0.4.270). Pass the exact snapshot and the same actor from this mod's successful `prepare-item-pickup` in the same server tick. Reads the remaining count from the world. Returns false if the count did not decrease or the remaining stack changed into a different item. A successful report consumes the preparation. Server only.

### `collect-orbs: func(player: string, orbs: list<string>) -> u32`

Queues collection of up to 1024 experience orbs by UUID in the player's dimension (API 0.4.270). Each grants its value once, even if merged, and is consumed without moving it. No contact cooldown or Mending. Both experience hooks can veto. Returns how many eligible orbs were queued, not how many are granted. Server only.

### `quietly: func()`

For `pickup-handler.take` alone (API 0.4.230): when the mod takes all of the stack it hears of now, the thing just goes away. Without this it flies to the player with the sound of picking up, as if it had come into the inventory.

### `blast-damage: func(uuid: string) -> f32`

Damage this explosion would inflict on one of the watched things in the current lying-handler.blasted call. Zero outside the call and for any other UUID. API 0.4.204.

## Интерфейс `lying-handler`

An optional export: hears of things that lie in the world, those the mod watches with `lying.watch` (API 0.4.159).

### `soaking: func(things: list<thing>)`

The things of `soaking` that are in a fluid, once a tick and dimension, at most 1024; no call without such things. How long they are there the mod counts itself, by their UUIDs.

### `blasted: func(things: list<thing>) -> list<string>`

An explosion reaches things of `blasted`, which still lie there. The UUIDs of those it does not hurt: of what the mod made something else, say. All others it hurts as ever.

## Интерфейс `lying-tick-handler`

An optional export, on the server (API 0.4.244): hears in every tick of things that lie in the world, those the mod watches with `lying.watch-each-tick` (`Item.onEntityItemUpdate` of Forge and NeoForge): what floats, glows or becomes another thing by what is around it. A mod that exports it is built for the world `lying-tick-mod`.

### `ticked: func(things: list<moving-thing>)`

The watched things of one dimension, once a tick, at most 1024; no call without such things.

## Интерфейс `expiry-handler`

An optional export, on the server (API 0.4.232): hears of things whose time in the world is up, those the mod watches with `lying.watch-expiring`, before they vanish (`ItemExpireEvent` of Forge): salts that dissolve, ice that melts. A thing lies for 6000 ticks, one with `lifespan` in its `[[items]]` for so many. A mod that exports it is built for the world `expiry-mod`.

### `expired: func(things: list<thing>) -> list<u32>`

Things of one dimension that are about to vanish, at most 1024: for how many ticks more each of them stays, in their order. 0, and none in the list, lets it go. After those ticks the mod hears of it again.

## Интерфейс `old-entity-handler`

An optional export, on the server (API 0.4.193): what Forge saved of the entities of a mod of Minecraft 1.7.10, for the mod that says in `[forge.entities]` of `mod.toml` what stands for them now. The engine has brought over what every entity has (where it stands, its name, health, attributes, effects, what it wears and who rides it), and into an entity of the game also what the game knows of the rest. All of that rest is in the data of the new entity under the key `Forge` until the mod has read it here. A mod that exports it is built for the world `old-entity-mod`.

### record `old-entity`

An entity that stands for one of a mod of Forge.

- `entity: entity` — As it is in the world: the mod changes it with `entities`, `mobs` and `inventory`.
- `name: string` — The name it was saved under: `Thaumcraft.Golem`.
- `data: string` — What only its mod knew of it, as the text of NBT with the keys Forge saved it under. The things in it are those of now.

### `renew: func(entities: list<old-entity>) -> list<bool>`

Such entities came with their chunk, at most 256 at a time, all of one dimension. They stand in the world, and `mob-handler` has not heard yet that they appeared. For each, in their order, whether the mod has read it: the engine forgets `Forge` then. The others keep it and come here again the next time their chunk is loaded. An entity Forge saved nothing more of than every entity has does not come here.

## Интерфейс `projectiles`

Projectiles of `[[projectiles]]` in `mod.toml`, shot by code, on the server. The engine flies them and does what the entry says when they hit. Items, dispensers and mobs shoot them without code. Who wants to hear of hits watches `projectile-hit` of `happenings`. Since 0.4.18.

### record `shot`

- `projectile: identifier` — The full id of an entry of this or another mod: `arms:bolt`.
- `dimension: identifier`
- `position: vec3`
- `direction: vec3` — Where it flies to. The length does not matter, but it must have one.
- `speed: option<f32>` — Blocks a tick; what `mod.toml` says when absent.
- `spread: option<f32>` — How far it may miss the aim; what `mod.toml` says when absent.
- `shooter: option<string>` — The UUID of who is to blame for what it does. It does not hit them while it leaves them.

### `shoot: func(shot: shot) -> result<entity, string>`

Shoots one. An error says what is wrong: an id nobody declared, a place that is not loaded. The sound of the launch is heard where it starts.

### `shoot-from: func(shooter: string, projectile: identifier, speed: option<f32>, spread: option<f32>) -> result<entity, string>`

Shoots one from before the eyes of a player or a mob to where they look, with their own motion added, as a click with an item does. It costs them nothing.

### `home-on: func(projectile: string, target: option<string>) -> bool`

Sends a flying projectile with `homing` after `target`, which must be in its dimension, or with none after the nearest it sees. False when it does not home, is gone or the target is not there. Since 0.4.54. API 0.4.229: one like an arrow too; with none it looks at once, whatever its `every`.

### `go-off-near: func(projectile: string, target: option<string>, distance: f64, after: u32) -> bool`

Makes a flying projectile of `[[projectiles]]` like a snowball go off near `target` without striking it, as a fuse does (API 0.4.210): within a block of its feet, or as soon as it begins to move away from them less than `distance` blocks off, 0 to 64, but not in the first `after` ticks of its flight. Mods hear `projectile-hit` without a target. With no target it goes near everybody again. Not saved. False when it is gone or like an arrow, the target is not in its dimension, the distance is out of range, and on the client.

### `set-fuse: func(projectile: string, ticks: u32) -> bool`

Makes a flying projectile of `[[projectiles]]` like a snowball go off in so many ticks, whatever the `fuse` of its entry says and even after water put it out (API 0.4.226). Not saved. False when it is gone or like an arrow, and on the client.

### `fly-through: func(projectile: string, ticks: u32) -> bool`

For so many ticks from now a flying projectile of `[[projectiles]]` goes through blocks, whatever the `through_blocks` of its entry says (API 0.4.269); 0 makes it meet them from now on. For what comes back to its thrower through walls after it struck something. It still hits whom it meets. Not saved. False when it is gone or like an arrow, and on the client.

### record `tuning`

What one flying projectile of `[[projectiles]]` does otherwise than its entry says, as the fields of the same names; what is absent stays as it was. Since 0.4.89.

- `gravity: option<f32>` — Blocks a tick it falls faster with every tick; below zero it rises.
- `inertia: option<f32>` — The part of its speed it keeps a tick in the air and in water, 0 to 1.
- `water-inertia: option<f32>`
- `bounces: option<u32>` — How often it still jumps off blocks, and the part of its speed it keeps then (0 to 1). Arrows never bounce.
- `bounciness: option<f32>`
- `pierces: option<u8>` — Through how many entities it goes, at most 127.
- `damage: option<f32>` — Half hearts; of an arrow times its speed, as in `mod.toml`.
- `lifetime: option<u32>` — Ticks in flight, counted from its launch, until it is gone.

### `tune: func(projectile: string, tuning: tuning) -> bool`

Changes one flying projectile of `[[projectiles]]`, of any mod, for the rest of its flight: how heavy it is, how it bounces, how many it goes through, what it does to what it hits. Not saved: after a restart it flies as its entry says. False when there is no such projectile or a value is out of range. Since 0.4.89. With API 0.4.190 an arrow of the game takes `damage` (its base damage, which the bow's draw multiplies) and `pierces` too; the rest is left for it.

### record `carried`

A stack a projectile carries (API 0.4.179): a thrown tool, a shuriken, an arrow with components of its own. It flies as that stack: clients show it with all its components, its enchantments act on what it hits as those of a weapon, and `happenings` name it in `carried`.

- `item: item-stack` — One item, whatever the count says.
- `pickup: bool` — The stack comes back: one like a snowball leaves it where it hits, a block or somebody; one like an arrow is picked up where it sticks (in creative mode it gives nothing back, as arrows do). Without it the stack is gone with the projectile.
- `bounces-off: bool` — Of one like an arrow: after it hurt what it hit it bounces off and falls, as a trident does, instead of being gone.
- `returns: u8` — Of one like an arrow: the level of Loyalty it comes back to its shooter with, as a trident does, once it hit somebody or stuck in a block for 4 ticks; 0 never. On its way back it flies through everything, and a player who shot it takes it as it arrives, whatever `pickup` says; a mob's is gone at the mob. Where the shooter is gone or dead it falls as an item with `pickup`. Since API 0.4.180 the stack, `pickup`, `bounces-off` and `returns` are saved with the projectile, as a trident keeps its item and Loyalty: after a restart or a chunk loaded again it is the same, and one that had hit flies back anew.

### `shoot-carrying: func(shot: shot, carried: carried) -> result<entity, string>`

`shoot` with a stack (API 0.4.179).

### `shoot-carrying-from: func(shooter: string, projectile: identifier, carried: carried, speed: option<f32>, spread: option<f32>) -> result<entity, string>`

`shoot-from` with a stack (API 0.4.179): a player throws its tool, as a trident is thrown. It costs them nothing: the mod takes the stack out of their hand.

### `carried-by: func(projectile: string) -> option<item-stack>`

The stack a flying projectile carries (API 0.4.179): what `shoot-carrying` gave it, else the item a projectile of `[[projectiles]]` was thrown or shot as, the stack of an arrow or a trident. API 0.4.204: during projectile-hit this includes the impacting shot, even when marked for removal. None for others, for one that is gone, and on the client.

### `set-carried: func(projectile: string, carried: carried) -> bool`

Gives a flying projectile another stack to carry, and whether it may be picked up, bounces off and comes back (API 0.4.190): a thrown tool that wore on what it hit, an arrow of a mod shot from a bow of the game. One like an arrow is picked up as the stack. False for what is no projectile, is gone, a stack of air, and on the client.

### record `bobber-cast`

API 0.4.191: how code casts the bobber of a fishing rod of its mod (`cast-bobber`), as the `CombatFishingHook` of Tinkers' Construct does it. It is the game's bobber: it flies, bobs on water until a fish bites and hooks what it strikes as the bobber of the game's rod does.

- `speed: f32` — Blocks a tick it leaves with along where the player looks: 0.6 of the game's rod.
- `spread: f32` — How far each part of its velocity may stray, the width of `triangle(0.5, spread)` the speed is multiplied by: 0.0103365 of the game's rod.
- `luck: u32` — Luck of the Sea: what is added to the luck of the catch.
- `lure: u32` — Ticks a fish comes sooner: Lure of the game gives 100 a level.
- `clings: bool` — It clings to the side of a block it strikes, as on the ground, and lets go when that block is gone and no other is within 0.06 of it: a grappling hook.
- `hooks: option<identifier>` — A tag of entity types (`forge:collectables`) it hooks too, besides items: arrows, orbs.

### `cast-bobber: func(player: string, hand: hand, cast: bobber-cast) -> result<entity, string>`

API 0.4.191: casts a bobber from before the eyes of an online player, as a click with the game's rod does: no sound, no statistic, nothing worn, the mod does that. Its line holds as long as the player holds an item of the one in `hand` (the rod of the mod), stays within 32 blocks and lives; a player has one bobber at a time, and another it had is gone. The enchantments of the rod act on it as on any shot. Hits come to `shot-handler` as those of the game's bobber. An error says why not: no such player, nothing in that hand.

### `bobber-of: func(player: string) -> option<entity>`

API 0.4.191: the bobber a player has out, of any rod.

### record `bobber-state`

API 0.4.191: what a bobber does now.

- `angler: option<string>` — The UUID of who cast it.
- `hooked: option<string>` — The UUID of what it holds: somebody, an item, an arrow; of a part of a mob the mob.
- `biting: bool` — A fish bites: reeling in now catches.
- `grounded: bool` — It lies on the ground or clings to a block: reeling in wears the game's rod by 2.
- `clinging: bool` — It clings to a block (`clings`).

### `bobber: func(uuid: string) -> option<bobber-state>`

API 0.4.191: the state of a bobber; none for what is no bobber or is gone, and on the client.

### record `reel`

API 0.4.191: how code reels a bobber in.

- `pull: f32` — The part of the way to its angler that what it holds is pulled: 0.1 of the game's rod. A player it holds is pulled by its own client, by the game's 0.1, as with the game's rod.
- `collect: bool` — What it holds that the angler can pick up (an item, an arrow, a trident, an orb) is first picked up by the angler, as when it walks into it; what is picked up is not pulled.
- `keep-catch: bool` — A catch goes to the mod in `reeled.caught` instead of flying to the angler; the mod lands what it wants of it with `land-catch`.

### record `reeled`

API 0.4.191: what reeling in did.

- `caught: list<item-stack>` — The catch kept for the mod (`keep-catch`); empty otherwise.
- `wear: u32` — What the game's rod wears by: 5 for somebody hooked, 3 for an item, 1 for a catch, 2 on the ground, else 0. The mod wears its rod itself.

### `reel-in: func(bobber: string, reel: reel) -> option<reeled>`

API 0.4.191: reels a bobber in as the game's rod does (`FishingHook.retrieve`): what it holds is pulled to its angler, a fish that bites is caught from `minecraft:gameplay/fishing` with the rod the angler holds and the luck of the bobber and of the angler, the advancement `fishing_rod_hooked` triggers, and the bobber is gone. Nothing is worn and no sound plays. None when it is no bobber, is gone, its angler is no player online, and on the client.

### `cast-bobber-alone: func(dimension: identifier, origin: vec3, yaw: f32, pitch: f32, rod: item-stack) -> result<entity, string>`

API 0.4.244: casts a bobber for a machine that no player stands behind, as a click of the game's rod does: from `origin`, where its eyes are, the way they look, with the Lure and Luck of the Sea of `rod`. No sound, nothing worn. The line holds within 32 blocks of `origin` until `reel-in-alone` or `entities.remove`: the mod removes it when its machine goes or puts the rod away. It is not saved. The game's client draws no bobber without its angler. An error says why not: no such dimension, numbers that are none.

### `reel-in-alone: func(bobber: string, rod: item-stack) -> option<reeled>`

API 0.4.244: reels in a bobber of `cast-bobber-alone` (`FishingHook.retrieve`): what it holds is pulled 0.1 of the way to `origin`, a fish that bites is caught from `minecraft:gameplay/fishing` with `rod` and the luck of the bobber, and the bobber is gone. The catch comes in `caught`, the mod lands it and gives the experience, 1 to 6 for a stack. None when it is no such bobber or is gone, and on the client.

### `land-catch: func(player: string, origin: vec3, stacks: list<item-stack>) -> bool`

API 0.4.191: stacks fly from `origin` to a player as a catch of the game does, each with an orb of 1 to 6 experience; fishes count as caught. False for no such player and on the client.

### `reel-in-first: func(bobber: string, reel: reel) -> option<reeled>`

API 0.4.194: `reel-in` whose advancement waits for the mod: with `keep-catch` and a catch `fishing_rod_hooked` triggers at the next `land-catch` of that player, with what it lands, so that it sees the catch as the mod changed it. Without a catch it is `reel-in`.

### `shooter-of: func(projectile: string) -> option<string>`

API 0.4.194: the UUID of who shot or threw a projectile, or cast a bobber, when they are in its dimension or online; `entities.owner-of` names the owners of tamed mobs. None for no projectile, for one of nobody, and on the client.

### `set-shooter: func(projectile: string, shooter: option<string>) -> bool`

API 0.4.194: gives a flying projectile to somebody else, as a shield that sends it back does (`Projectile.setOwner`): they are to blame for what it does from now on. Who may pick an arrow up stays. It may hit anybody at once, its new owner too; `none` leaves it without one. False when one of the two is not there, for no projectile, and on the client.

### `strikes-again: func(projectile: string, again: bool) -> bool`

API 0.4.194: with `again`, whom `shot-handler` lets this projectile fly through (`through`) it may strike again when it comes into them on a later tick, and the tick of such a hit carries it its whole way: a spit of fluid that goes on through a body as long as it has some left. Without it, as before, it never strikes the one it went through last. Not saved. False for no projectile and on the client.

### `as-player: func(projectile: string, on: bool) -> bool`

API 0.4.229: with `on`, a projectile without a shooter hits as a player's, as the arrow of a `FakePlayer` of Forge that a machine fires: whom it kills leaves experience and what only a player's kill leaves, and it hurts the ender dragon. Nobody is that player: no mob is angry at anybody, nobody gets an advancement, the messages and events name no attacker. An arrow or a trident flies through players (`canHarmPlayer` of such a player is always false). A shooter who is there comes first: then it changes nothing. Its explosion stays nobody's. Not saved. False for no projectile and on the client.

### record `pull`

API 0.4.194: how a projectile pulls dropped items to itself (`rest.pull`).

- `range: f32` — Half the side of the box around it that it reaches in, up to 32 blocks.
- `speed: f32` — Blocks a tick it adds to the speed of each.
- `most: u32` — How many of them a tick, at most 256.

### record `rest`

API 0.4.194: what becomes of a projectile like an arrow that sticks in a block.

- `lasts: option<u32>` — The ticks it lies there until it is gone, 1200 of the game's arrows; none: it stays.
- `slot: option<u32>` — The slot of the inventory, 0 to 40 (40 is the off hand), that it goes into when a player picks it up, if that slot is empty or holds the same; else anywhere, as ever.
- `pull: option<pull>` — It pulls dropped items every tick, in flight and where it lies; the engine does it.

### `set-rest: func(projectile: string, rest: rest) -> bool`

API 0.4.194: says what becomes of a projectile like an arrow where it sticks (a thrown tool that waits for its owner and goes back to the slot it left). Saved with it. False for what is not like an arrow or is gone, for numbers out of range, and on the client.

### record `shot-look`

API 0.4.194: how one projectile is drawn.

- `fluid: option<identifier>` — One of `[[projectiles]]`: six small cubes of this fluid, as the splash of a spit, in place of an item or a picture.
- `picture: option<identifier>` — A bobber: its picture, `tconstruct:entity/hook` for `assets/tconstruct/textures/entity/hook.png`, in place of the game's. API 0.4.195: or a picture the client finds by a look its resource packs describe, `tachyon:look;<folder>;<string>;<picture>`, as the textures of `tachyon:layer`; 255 letters at most.
- `color: option<u32>` — A bobber: the colour of its picture, `0xRRGGBB`.
- `light: u8` — The least light it is drawn with, 0 to 15.

### `set-look: func(projectile: string, look: shot-look) -> bool`

API 0.4.194: gives a projectile in flight a look of its own; clients with this engine see it, the game's see the usual one. Saved with it. False for no projectile, an id that is none, a light over 15, and on the client.

### enum `shot-way`

API 0.4.244: how the item of one projectile turns.

- `camera` — Toward whoever looks.
- `tumble` — Toward whoever looks, and head over heels: about the way to them and about its side by up to `spin` degrees a tick, each projectile at speeds of its own.
- `flight` — Its upper edge where it flies, turning about that way.
- `still` — Upright and still, turned about the up by `tilt`, 0 facing south: for one that sticks in somebody.

### record `shot-turn`

API 0.4.244.

- `way: shot-way`
- `spin: f32` — Degrees a tick, 36000 at most, of `tumble` and `flight`.
- `tilt: f32` — Degrees its picture is turned clockwise in its own plane before anything else turns it: 140 for a carrot, whose tip is so ahead.

### `set-turn: func(projectile: string, turn: option<shot-turn>) -> bool`

API 0.4.244: how the item, lying as on the ground, of one of `[[projectiles]]` like a snowball turns in place of `shows` and `spin` of its entry; none: as the entry says again. One entry so flies with many items, each in its own way. Clients with this engine see it. Saved with it. False for what is no such projectile or is gone, for numbers out of range, and on the client.

## Интерфейс `riding`

Who rides what, and seats, on the server. Riding works as in the game: the vehicle carries its riders, the controlling one steers what can be steered, and a player gets off by sneaking. Blocks with `[blocks.seat]` in `mod.toml` seat players without code. Since 0.4.22.

### `ride: func(rider: string, vehicle: string) -> bool`

Puts `rider` on `vehicle` as `/ride <rider> mount <vehicle>` does: off what it rode, even when the vehicle would not take it by a click. A player carries it too (API 0.4.190; `/ride` refuses that), on the top of its head, as Tinkers' piggybackpack carries mobs; the player sees it there at once. False when it cannot: the rider itself, what already rides the rider, one of them gone.

### `board: func(rider: string, vehicle: string, reset-cooldown: bool) -> bool`

Attempts normal boarding with the rider and vehicle eligibility checks (API 0.4.270). With `reset-cooldown`, forgives a recent dismount for this attempt only, restoring the cooldown if boarding fails. Server only.

### `dismount: func(rider: string) -> bool`

Takes the rider off its vehicle, to the side, as the game does; false when it rode nothing.

### `vehicle: func(uuid: string) -> option<string>`

What it rides.

### `passengers: func(uuid: string) -> list<string>`

Who rides it, the one who steers first.

### `sit: func(player: string, position: vec3, yaw: option<f32>, on-block: bool) -> result<string, string>`

Seats a player at `position`, in its dimension, on an invisible seat: an `item-display` with the tag `tachyon_seat`, which any client knows. The point is where the player's seat is, as the top of a chair. `yaw` turns the player that way. With `on-block` the seat goes away with the block it is in, or the block under it when it is on top of one. A seat goes away when its player gets off. An error says why not: no such player online, a player who sneaks or sleeps, a place that is not loaded, a seat taken there. A player who rides something gets off it first. A mob sits down too, by its UUID (API 0.4.244); it stays until it is taken off, whatever it wants.

### `sit-held: func(rider: string, position: vec3) -> result<string, string>`

The same for a ride along a way the mod works out, through a tube or down a rope (API 0.4.244): a player or a mob that does not get off by sneaking, and sits down though it sneaks or just got off something. `position` is where its feet are. It stays until `dismount`, or gets off by sneaking once the mod runs no more; a rider that is gone takes the seat with it. An error says why not: nobody there, a player who is dead, sleeps or only watches, a place that is not loaded.

### `move-seat: func(seat: string, position: vec3) -> bool`

Moves a seat of `sit-held` with whoever sits in it, at most once a tick (API 0.4.244): the feet of the rider come to `position`, and clients see it go there evenly. False when there is no such seat or the place is not loaded; it stays where it was then.

### `let-off: func(seat: string, height: f64) -> bool`

Whoever sits on a seat of `sit` comes off it so far over its `position`, from 0 to 4 blocks (API 0.4.244). It is for a chair whose edge is over its seat, so that nobody gets up inside of it. False when there is no such seat.

### `settle: func(rider: string) -> bool`

An animal that players tame (a wolf, a cat, a parrot, a nautilus or one of mods with the goal `follow_owner`) and that rides something takes its sitting pose, tame or not, until it gets off (API 0.4.244). What its owner told it stays as it was. Not saved: call it again for one that sat there when the world was loaded. False for others and for one that rides nothing.

### `shake: func(cart: string) -> bool`

A minecart shakes as on an activator rail, without harm to it (API 0.4.244). False for what is no minecart and for one that shakes already.

### `rock: func(vehicle: string, damage: f32) -> bool`

A boat or a minecart rocks as after a blow that left so much damage on it, 0 to 40 (API 0.4.259): a blow of 1 leaves 10, more than 40 break one, and it loses 1 in a tick. It breaks of nothing here, and what it had before is forgotten: a target that is hit again and again. False for what is neither and for other numbers.

### `lean: func(cart: string) -> f32`

How far a minecart that shakes leans to its side now, in degrees, as clients draw it (API 0.4.244): for what a mod draws on it. 0 for one that stands straight and for what is no minecart.

### record `seat`

Where one rider sits (API 0.4.269).

- `at: vec3` — From the feet of what it rides, in blocks whatever its `scale`: to its left, up and forward. It turns with the body. The rider comes there as to the `seat` of `[[entities]]`: a player's feet are 0.6 lower.
- `steers: bool` — This player steers it, when it is a mob with `steered = "code"`: its client moves the mob, as the mod's `steer-handler` says there. Of several the first one does; without any nobody steers it, and the mob goes by itself.
- `stays: bool` — Who gets off is where they sat, up on the mob, and falls from there: off the back of a dragon, out of its jaws. With their eyes in a block there they are a block over its feet. False: beside it, as with a cow.

### `set-seat: func(vehicle: string, rider: string, seat: option<seat>) -> bool`

Seats who rides `vehicle`, a mob or a player, somewhere else than its own seats are (API 0.4.269), and says who steers it. It lasts until the rider gets off or the next call; none takes it back. Clients see a seat go to its new place in 3 ticks, so it may move every tick. Not saved. False when the rider does not ride it, or a number is farther than 64.

## Интерфейс `launch-handler`

Optional, on the server (API 0.4.190): an arrow that a bow or a crossbow of the game shot, or a dispenser, just after it flew off, for a mod whose arrows or bows have stats of their own (the arrows of Tinkers' Construct). The world `launch-mod`. Mods hear it in load order and change the arrow with `projectiles.tune` and `set-carried`.

### record `launched-shot`

- `projectile: entity`
- `shooter: option<entity>` — Who shot it; none from a dispenser.
- `ammo: item-stack` — The arrow item it was shot as.
- `weapon: option<item-stack>` — The bow or crossbow; none from a dispenser.
- `power: f32` — How far the bow was drawn, 0 to 1; 1 from a crossbow or a dispenser.

### `launched: func(shot: launched-shot)`

## Интерфейс `shot-tick-handler`

Optional, on the server (API 0.4.229): the projectiles of this mod's `[[projectiles]]` with `tick = true`, every tick after each had its own (flew, struck, stuck or lay), as the `tick` of a projectile of a Forge mod runs its code after `super.tick()`: the water and lava orbs of ProjectE. The world `shot-tick-mod`. Only the mod that declared a projectile hears of it, and only while its chunk has entities that tick; one that ended in its tick (a hit, its `lifetime`) or before the call does not come. Those of one tick in one call for each dimension, at most 1024 at once; no call without any, and nothing is looked at while no mod has the handler. A mod that is over its time for the tick misses them. The mod changes them with `entities` and `projectiles`: `entities.remove` ends one where it is, without a hit; `entities.set-velocity` turns it.

### record `ticked-shot`

- `projectile: entity` — As it is after its tick: its dimension, place and velocity (blocks a tick).
- `age: u32` — Ticks since it appeared or was loaded, as `scheduler.at-age` counts them: one loaded again begins at 0, as `tickCount` of the game does.
- `in-water: bool` — Water touches it.
- `in-lava: bool` — Lava touches it.
- `resting: bool` — One like an arrow sticks in a block; one like a snowball lies on one, waiting for its `fuse`.
- `target: option<string>` — The UUID of whom one with `homing` chases now; none while it has found nobody.

### `ticked: func(shots: list<ticked-shot>)`

## Интерфейс `living`

What the code of a mod of Forge asks of living things besides `entities` (API 0.4.194), on the server: effects with their icon and who gave them, who hurt them last, whose friends they are, an attribute as it would be with another thing in hand, when they step onto another block, what a player keeps when it dies. On the client these find nothing and change nothing.

### record `gift`

An effect to give, with all that `MobEffectInstance` has.

- `effect: identifier`
- `ticks: s32` — -1 has no end.
- `amplifier: u8` — 0 is level I.
- `ambient: bool` — As from a beacon: its particles are faint.
- `particles: bool`
- `icon: bool` — The player sees its icon over the game; beside the inventory it is listed all the same.

### `give-effect: func(uuid: string, gift: gift, source: option<string>) -> bool`

Gives an effect as `entities.add-effect`, with its looks and the UUID of who gives it (advancements hear of them). Whether it took.

### `takes-effect: func(uuid: string, effect: identifier) -> bool`

Whether an effect would take on an entity or a player at all (`canBeAffected`): not on what is immune by its kind, warded (`effects.ward`), dead or does not live. Whether it already has a stronger one does not count.

### `inverted-healing: func(uuid: string) -> option<bool>`

Whether instant health harms this living entity and instant damage heals it (API 0.4.270). Uses the dimension's entity type tag. None when the entity is absent, is not living or on the client.

### `enderman-gaze: func(enderman: string, player: string) -> option<bool>`

Whether this player's eyes meet an enderman's gaze with a clear line of sight (API 0.4.270). Ignores disguises and masking effects. None unless both are in the same loaded dimension and have the expected types.

### `freeze-threshold: func(uuid: string) -> option<u32>`

The number of freezing ticks needed to freeze this living entity through (API 0.4.270). Pass this value to `entities.set-frozen`, optionally adding extra ticks. None for missing or non-living entities, or on the client.

### `set-mob-gliding: func(uuid: string, flying: bool) -> bool`

Starts or stops Elytra movement for an airborne non-player living entity (API 0.4.270). Does not require equipped items. Ends on landing, mounting, while climbing or touching a liquid, or with Levitation. Returns false if the target or initial conditions are invalid. Server only.

### `last-hurt-by: func(uuid: string) -> option<string>`

The UUID of the living thing that hurt an entity or a player last (`getLastHurtByMob`); the game forgets it after 100 ticks or with its death.

### `set-last-hurt-by: func(uuid: string, by: option<string>) -> bool`

Sets it (`setLastHurtByMob`), as after a blow of `by`: wolves, golems and mobs that strike back go after it. With a player as `by` a death within 100 ticks counts as its kill too. With none it is forgotten. False when one of them is not there or does not live.

### `release-villager-pois: func(uuid: string) -> bool`

Releases and forgets a villager's home, job and meeting points (API 0.4.270). Call before serializing a captured villager. True if it held any such memories. Server only.

### `leave-raid: func(uuid: string) -> bool`

Removes a living raider from its raid before capture (API 0.4.270). Updates the wave, captain and boss bar without crediting a kill. Server only.

### `cure-zombie-villager: func(uuid: string, starter: option<string>, ticks: u32) -> bool`

Starts curing a living zombie villager without a golden apple (API 0.4.270). Zero ticks completes on its next entity tick. Starter is a player UUID for cure credit. False for an invalid UUID, missing target, or a cure already in progress. Server only.

### record `asleep`

Somebody asleep in a bed (API 0.4.266).

- `bed: block-pos` — The head of the bed.
- `ticks: u32` — How long already: a player sleeps soundly from 100 on, where it stays. A villager has 100 at once.

### `sleep-of: func(uuid: string) -> option<asleep>`

Whether a player or a villager sleeps in a bed now (API 0.4.266): `isPlayerSleeping`, and with 100 ticks `isPlayerFullyAsleep`. Villagers of the game sleep at night.

### `reputation-of: func(villager: string, player: string) -> option<s32>`

What a villager thinks of a player (`getPlayerReputation`, API 0.4.266): 0 for a stranger, -100 and less for one whom iron golems attack; trade, cures and gifts raise it, blows and deaths lower it, and villagers tell each other. Prices go by it. None when the first is no villager that is loaded.

### enum `gossip-kind`

What villagers say of a player (`GossipType`, API 0.4.266). Each has its weight in the reputation, a most and a part that is forgotten every day.

- `major-negative` — Times -5, at most 100, 10 a day: a villager was killed.
- `minor-negative` — Times -1, at most 200, 20 a day: a villager was hit (25).
- `minor-positive` — Times 1, at most 25, 1 a day.
- `major-positive` — Times 5, at most 20, never forgotten: a zombie villager was cured (20).
- `trading` — Times 1, at most 25, 2 a day: a trade (2).

### `gossip: func(villager: string, player: string, kind: gossip-kind, amount: s32) -> bool`

Has a villager say so much more of a player, or less with an `amount` below 0 (API 0.4.266); the others hear it when they meet. The player need not be online. False when the first is no villager that is loaded.

### `set-fireproof: func(uuid: string, on: bool) -> bool`

Whether fire does nothing to a mob, whatever its kind (API 0.4.244): with `on` it is not hurt by fire and lava and does not burn, as if its kind were `fireImmune`, for a suit of a mod it wears. It lasts until a mod changes it or the mob is unloaded; it is not saved, so give it again when `equipment-changed` comes for a loaded mob (`watch-first-outfits`). False when there is no such mob, and for a player: `[damage]` handlers spare that.

### `hear-bell: func(uuid: string) -> bool`

Lets a mob hear a bell ring now, wherever it is (API 0.4.260): villagers run home and hide, as for the bell of a village (`HEARD_BELL_TIME`). One that does not think of bells is not moved by it. False when there is no such mob, and for a player. `entities.add-effect` gives the glow raiders have then.

### `last-hurt: func(uuid: string) -> option<string>`

UUID of the living target the entity or player last hurt (API 0.4.270). None when the combat memory is empty or the target is gone. Server only.

### `set-last-hurt: func(uuid: string, target: option<string>) -> bool`

Sets whom an entity or a player hurt last (`setLastHurtMob`, API 0.4.244), as after a blow of its own: tamed wolves go after what their owner hurt. With none it is forgotten. False when one of them is not there or does not live.

### `after-blow: func(uuid: string, blow: blow) -> result<bool, string>`

What enchantments do once a blow has landed (`doPostAttackEffects`, API 0.4.244), for one that a mod dealt with `entities.strike`, which leaves it out: what the struck one wears acts, thorns above all, and what the attacker has in the main hand, as after a hit of a shot of the game. Its amount does not count. False when the struck one does not live; refused as `entities.strike`.

### `would-take: func(uuid: string, blow: blow) -> result<f32, string>`

What the health of an entity or a player would lose by `blow` now: after the time it is spared, a raised shield, armor, enchantments, resistance and absorption, as `hurt-handler` is told; 0 when it would not land. Nothing happens. A mod hears nothing of the hits its own code deals, so one that changes what is lost (`LivingDamageEvent`) asks this first and then `strike-for`.

### `strike-for: func(uuid: string, blow: blow, taken: f32) -> result<bool, string>`

As `entities.strike`, but the health loses `taken` instead of what the blow would take now (`would-take`); 0 leaves it whole, and the blow still lands and pushes. Other mods have their say about it as about any hit.

### `allied: func(uuid: string, other: string) -> bool`

Whether one of the two counts the other as a friend (`isAlliedTo`): a team of the scoreboard, a pet and its owner, illagers among themselves. Sweeps of the game pass friends by.

### `swing: func(uuid: string, hand: hand, to-self: bool, keep-strength: bool) -> bool`

Swings an arm for everyone who sees it, and with `to-self` on the player's own screen as well. With `keep-strength` the strength of the player's next blow stays, as TC's `swingHand` has it.

### `use-hand: func(uuid: string, hand: option<hand>) -> bool`

A mob holds what is in `hand` in use from now on (`startUsingItem`), or no more (none): all see a shield raised, a bow drawn (`minecraft:using_item`), and nothing else happens: whoever hits it is for the mod to say (`hurt-handler`). It ends by itself only when the mob is loaded again. False when it is no living mob or the hand is empty. API 0.4.260.

### `attack-strength: func(player: string, partial: f32) -> option<f32>`

The strength of an online player's next blow, 0 to 1 (API 0.4.229), as the game reckons it (`getAttackStrengthScale`): the ticks since its last blow, swing or change of what the main hand holds, and `partial` of a tick more, over the ticks its attack speed needs (20 over the speed). The game's own blows take it at 0.5. None when the player is not online or `partial` is no number.

### `reset-attack-strength: func(player: string) -> result<_, string>`

Starts the strength of an online player's next blow over from 0, as a blow of the game does (`resetAttackStrengthTicker`) (API 0.4.229). Tachyon's client starts its indicator and the rise of the hand over too; the game's client knows nothing of it and shows its own strength until its next blow, though the server reckons the blow with this one.

### `attribute-with: func(player: string, attribute: identifier, item: item-stack) -> option<attribute-value>`

The value an attribute of an online player would have with `item` in the main hand in place of what is there: its `attribute_modifiers` and enchantments for the main hand count, those of the thing there do not. So code knows how hard a thing in the other hand would hit; with air, how hard the bare hand.

### `hits-blocks: func(dimension: identifier, min: vec3, max: vec3) -> bool`

Whether the collision shape of a block reaches into a box.

### `sky-darken: func(dimension: identifier) -> option<u8>`

How much the time of day and the weather take off the light of the sky, 0 to 11 (`getSkyDarken`). None for a dimension that is not loaded.

### `watch-steps: func(uuid: string, on: bool) -> bool`

`step-handler` hears from now on when this entity or player comes to another block, or with `on` false no more. Who is gone from the world is forgotten; a player that comes back is not watched. False when there is no such entity.

### `watch-first-outfits: func()`

`happenings` `equipment-changed`, where the mod watches it, also comes for what a mob holds and wears when the game sees it first: spawned with it, loaded with its chunk, come from another dimension. `before` is air then. Valid only during `init`.

### `show-off-hand-cooldown: func(player: string, ticks: u32) -> result<_, string>`

The indicator of the off hand's next blow of a player: it fills in so many ticks, beside the main hand's, at the crosshair or the hotbar as the player's option says. Only Tachyon's client shows it. 0 takes it away.

### `keep-speed: func(player: string, keep: f32) -> result<_, string>`

Keeps the speed sideways a player has now while it is in the air, `keep` of it each tick (0.5 to 1) where the air itself would leave it 0.91, until it has stood on the ground for 7 ticks: the flight after a sling of Tinkers' Construct. Give the speed first. Only Tachyon's client flies so.

### `keep-slots-on-death: func(player: string, slots: list<s32>) -> result<_, string>`

What these slots of a player hold stays with it when it dies, in its place, until the mod gives another list; numbered as in `inventory`: 0 to 35, 99 the off hand, 100 to 103 the armor. A stack with `tachyon_keep_on_death` in `minecraft:custom_data` stays from any slot without this; so does every stack of an item whose own components have it there (API 0.4.229). Not saved: give it again when the player joins.

## Интерфейс `step-handler`

Optional, on the server (API 0.4.194): hears when the living things of `living.watch-steps` came to another block, as Forge mods compare `lastPos` in `LivingTickEvent` for boots that change the ground. The world `step-mod`.

### record `step`

- `entity: entity`
- `before: block-pos` — The block it was in, and the one it is in now.
- `after: block-pos`

### `stepped: func(steps: list<step>)`

Those of the last tick, all in one call, at most 1024; no call without any.

## Интерфейс `forms`

Another shape for players and mobs (API 0.4.266): a wolf, a bat, somebody else. Everybody with Tachyon's client sees it, whoever has it too, in the third person and in the inventory. Clients of the game see them as ever; the box and the attributes of a form hold for them all the same. All of it stays until it is changed: through death, other dimensions and restarts. On the client `of` and `skin-of` answer for whom this client sees, and nothing changes there.

### `set: func(uuid: string, form: option<string>) -> result<bool, string>`

Turns a player or a mob into a form of a mod, `<mod>:<id>` or `<id>` of this mod (`[[forms]]` in `mod.toml`), or with none back into itself: its model with its own gait, its box and eyes, its attributes and the hand in the first person are those of the form. Whether there is such a player or mob; an error for a form nobody has.

### `of: func(uuid: string) -> option<string>`

The id of the form somebody is in.

### record `worn-skin`

The skin of a player that somebody else wears.

- `name: string` — Whose it is. Without `skin` it is that of the player online with this name, as it is now, else the default skin that the name has on an offline server.
- `skin: option<skin>` — As `logins.fetch-skin` gives it.
- `name-tag: bool` — The name over a player's head is this one too.
- `own-model: bool` — A mob keeps its own model and has the skin on it in place of its picture: a statue or a body whose model is laid out as a skin is, 64 by 64.

### `wear-skin: func(uuid: string, skin: option<worn-skin>) -> bool`

Has a player or a mob wear the skin of a player, or with none its own. Without `own-model` a mob is then drawn with the model of a player, with what it holds and wears, in the box of its kind; one in a form with a `mob` keeps the looks of that, but for `minecraft:player`. False when nobody has this UUID and for an empty name.

### `skin-of: func(uuid: string) -> option<string>`

The name whose skin somebody wears.

### `tint: func(uuid: string, color: option<u32>) -> bool`

Multiplies the colours of somebody's body by `0xAARRGGBB`, or with none leaves them: with an alpha below 255 one sees through it, as through a ghost. What it wears and holds keeps its colours. False when nobody has this UUID.

## Интерфейс `carrying`

Loads in the arms of players, as the mod Carry On has them (API 0.4.225). A player with empty hands who holds a key down and clicks lifts a block with all it holds, an entity or another player, walks about with it in sight of everybody and puts it down with the next click. The engine does it, so a load costs nothing while nobody clicks: it lifts and places, draws the load and the arms, keeps the chosen slot, closes chests, saves the load with the player and puts it down when its bearer dies. The mod says what may be lifted (`carry-handler`) and by which rules.  Only players of our client lift something: the key is theirs. Clients of the game see nothing of a load, but nothing is wrong for them either.

### record `rules`

How loads behave, for the whole server.

- `reach: f64` — How far the middle of a block or the feet of an entity may be to lift it, in blocks.
- `reach-grows: bool` — The reach grows and shrinks with the player's interaction range.
- `strikes: bool` — Players with a load hit blocks and entities all the same.
- `falls-when-hurt: bool` — Any hit makes a player put the load down; suffocating always does.
- `burden: identifier` — The effect that weighs a player down (`carry-handler.lifted` says how much), without particles and icon; it goes with the load.
- `turned: list<string>` — Blocks keep their state when they are put down, except for which way they look. Of these properties the state is new as well: `minecraft:chest[type]`, and it counts for every block with a property of this name and these values.
- `stack-limit: u32` — How many entities may stand on each other, the lowest one included; 0 does not let a load onto an entity.
- `stack-by-size: bool` — Only a load that is no bigger than what it is put on.

### `set-rules: func(rules: rules) -> result<_, string>`

Sets the rules, on the server, at any time; from then on `carry-handler` of this mod is asked, and the clients hear that there is something to lift. Of several mods the first one in load order counts. An error for numbers that make no sense, and on the client.

### variant `arm`

Which way an arm of the bearer goes.

- `around` — Around the load.
- `free` — As without a load, and it is drawn in first person too.
- `turned(tuple<option<f32>, option<f32>, option<f32>>)` — Turned about x, y and z, in radians; as around the load where there is none.

### record `look`

Another look for a load than the usual one.

- `block: option<identifier>` — Shown in place of the block lifted: the id of a block.
- `entity: option<identifier>` — Shown in place of the entity lifted: an entity type.
- `nbt: option<string>` — Data merged into the entity shown, as SNBT.
- `turn: vec3` — Degrees about x, y and z.
- `shift: vec3`
- `size: vec3`
- `right-arm: arm`
- `left-arm: arm`

### record `lift`

What goes with a load.

- `tag: option<string>` — Kept and saved with the load, an SNBT compound; `carry-handler.recall` gets it back when the load comes from the save.
- `look: option<look>`
- `on-lift: option<string>` — Commands the server runs as the bearer, without output: when the load is lifted, every tick, and when it is put down by a click.
- `each-tick: option<string>`
- `on-place: option<string>`

### `carried: func(player: string) -> option<string>`

What a player carries, as SNBT, on the server: `type` is `BLOCK`, `ENTITY` or `PLAYER`, with the `block` and its `tile`, the `entity`, or the UUID of the `player`. None without a load.

### `clear: func(player: string) -> bool`

Takes the load away for good; whether there was one. What a player carries of another player is let go.

### `put-down: func(player: string) -> bool`

Puts the load down beside the player, wherever there is room; whether there was one.

### `others-allow: func() -> bool`

Whether the mods that hear `block-break` let the block go that `carry-handler.lift-block` is asked about just now; true anywhere else (API 0.4.242). They are asked once for a lift: here, or after the answer when the mod does not ask. What they refuse stays where it is, whatever the answer is.

### variant `shown-as`

What is shown instead of a block: an item, or a block, with properties if need be, as the size goes by them.

- `item(identifier)`
- `block(identifier)`

### record `shown-block`

- `block: string` — The block, with properties if need be: `minecraft:lantern[hanging=true]`. They are those of its default state, for that is how a load looks.
- `nbt: option<string>` — SNBT the state lifted (`id` and `properties`) must contain.
- `shown: shown-as`

### record `view`

How this client shows loads.

- `key: option<string>` — The key of the mod (`keys.register`) that has to be held to lift; without one, or while nothing is bound to it, sneaking counts.
- `front-inwards: bool` — Blocks show their front to the bearer instead of their back.
- `sideways: bool` — Entities lie across the arms.
- `arms: bool` — The arms go around the load.
- `shown: list<shown-block>`

### `set-view: func(view: view) -> result<_, string>`

Sets how loads look and which key lifts, on the client. Without a call everything is as in `view` with nothing set, but with arms.

## Интерфейс `carry-handler`

What may be lifted, on the server (API 0.4.225). A mod that exports it is built for the world `carry-mod` and calls `carrying.set-rules`. It is asked only when a player could lift: with the key held, empty hands, no load, within reach, not in adventure or spectator mode; not for halves of doors and plants, containers with a lock (`lock` in their data), entities that nothing hurts for a moment after a hit, pets of others and, in survival, players in creative mode. The click comes to `block-interact` or `entity-interact` first: a mod that cancels it there keeps the load from being lifted or put down.

### record `block-lift`

- `player: string` — The player's UUID.
- `creative: bool`
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state: `minecraft:chest[facing=north,type=single,waterlogged=false]`.
- `hardness: f32` — How hard it is to dig, -1 for what cannot be.
- `resistance: f32`
- `has-data: bool` — It has a block entity (`world.block-data`).

### record `entity-lift`

- `player: string`
- `creative: bool`
- `player-scale: f64` — The size of the player: its attribute `scale`.
- `uuid: string`
- `kind: identifier`
- `hostile: bool` — Of the category of monsters.
- `baby: bool`
- `health: f32` — 0 for what does not live.
- `width: f32`
- `height: f32`

### variant `load`

What was lifted.

- `block`
- `entity(tuple<f32, f32>)` — Its width and height.
- `player`

### record `lifted-load`

- `player: string`
- `creative: bool`
- `player-scale: f64`
- `load: load`
- `length: u32` — How long all that is kept of it is as SNBT text.

### `lift-block: func(ask: block-lift) -> option<lift>`

Whether a player may lift a block; none lets the click go on. Mods that hear `block-break` are asked afterwards, or when the mod asks them with `carrying.others-allow`.

### `lift-entity: func(ask: entity-lift) -> option<lift>`

The same for an entity or, with the kind `minecraft:player`, a player.

### `lifted: func(load: lifted-load) -> option<u8>`

Something was lifted: the level of `rules.burden` for the bearer, 0 is level I; none is no burden.

### `stands-under: func(kind: identifier) -> bool`

Whether loads may be put on an entity of this kind.

### `recall: func(tag: string) -> option<lift>`

A load with a tag came from the save: what goes with it.

## Интерфейс `moving`

Moving bodies (API 0.4.244): a set of blocks taken out of the grid that stands anywhere and turned any way: a lift, a turntable, a windmill, a carriage. The engine keeps the blocks, saves them with the chunk the body is in, shows them to the clients as the terrain looks, lets mobs, items and players stand on them and be carried along, and finds which block of a body a player clicks. The mod says where each of its bodies is, once a tick for all of them (`set-places`), and hears of clicks and contacts (`body-handler`).  Blocks of a body do not tick: machines among them stand still, and their data waits for `put-back`. What a machine does on the way the mod does itself, with `machines` and `set-machine`.  Every block of a body has a place in it, a `block-pos` counted from the block the body was made around (its anchor, `0 0 0`). Block `b` of a body fills the cube from `b` to `b + 1`. The body turns about a point of its own, the pivot, and its position is where that point is in the world: a point `p` of the body is at `position + rotation · (scale · (p - pivot))`. So a body made around the block `10 64 -3` with the pivot `0.5 0.5 0.5`, the middle of the anchor, begins at the position `10.5 64.5 -2.5` without a turn.  On the server everything is there. On the client `bodies`, `facts`, `blocks`, `block-at`, `machines`, `shared` and `cast` tell of what this client was shown, `model-parts` tells of its own player, and `set-look-turns` and `set-seat-view` are for it; the rest is refused there, but for `create`, `remove`, `set-places`, `change-blocks` and `set-machine` for bodies on the stage of a window (`stages`) and for those the mod makes in the world for this client alone.  A client makes such a body in the dimension its player is in, to show blocks that are not there: a ghost of what is to be built. Nobody else hears of it. It has no collision, no look and no `cast` meets it, neither `bodies` nor `bodies-in` name it, and nothing of it is saved. `stages.numbers`, `stages.slots`, `stages.light` and `look-parts.set` are for it too. The mod says once a tick where it is; one whose place is in the plot of a living body goes along with that. It is gone with the dimension, as soon as the player leaves that: from then on `set-places` does not count it. All mods of a client have 1024 of them at most. Clients of the game see nothing of a body, and walk through it.

### `type body-id = u64`

The number of a body. It stays the same as long as the world exists.

### record `turn`

A turn as a unit quaternion: about the axis `a` by the angle `t` it is `x = a.x·sin(t/2)`, `y` and `z` the same, `w = cos(t/2)`. The engine makes it of length 1.

- `x: f64`
- `y: f64`
- `z: f64`
- `w: f64`

### record `place`

- `position: vec3` — Where the pivot is in the world.
- `rotation: turn`
- `pivot: vec3` — The point of the body it turns about.
- `scale: vec3` — How large the blocks of the body are along its own axes, `1 1 1` as a rule; above 0.

### record `velocity`

How a body moves.

- `linear: vec3` — Of the pivot, in blocks a tick.
- `angular: vec3` — The axis it turns about in the world, as long as the angle of a tick in radians.

### record `body-options`

- `kind: string` — What the body is to the mod: `piston`, `carriage`. At most 64 bytes.
- `solid: bool` — Entities stand on it, are stopped by it and carried along.
- `range: u32` — How far clients see it, in chunks, 1 to 32.
- `contacts: bool` — The mod hears of entities that touch it (`body-handler.contacts`).
- `data: list<u8>` — Bytes of the mod, kept and saved with the body. At most 1 MiB.

### record `carried-machine`

A block of a body with data of its own.

- `pos: block-pos`
- `block: string`
- `data: string` — Its data as SNBT, without a place.

### record `body-blocks`

Blocks of a body.

- `palette: list<string>`
- `blocks: list<tuple<block-pos, u32>>` — Where each one is and its number in the palette.

### record `assembled`

- `body: body-id`
- `machines: list<carried-machine>` — The blocks with data among them, for the mod to read.
- `missing: list<block-pos>` — Places of the list where nothing was to be taken: air, a block on its way with a piston, or not loaded.

### `assemble: func(dimension: identifier, anchor: block-pos, pivot: vec3, blocks: list<block-pos>, options: body-options) -> result<assembled, string>`

Takes blocks out of the world and makes a body of them, all in one step: nothing drops, the blocks around hear of it once everything is gone, and what stood in water leaves water. `anchor` becomes the block `0 0 0`; it need not be one of `blocks`. Those that need others to hold them (torches, rails, buttons) are taken first. At most 65536 blocks, and every one within 512 of the anchor. The body stands where the blocks stood until `set-places` moves it.

### `create: func(dimension: identifier, place: place, blocks: body-blocks, machines: list<carried-machine>, options: body-options) -> result<body-id, string>`

Makes a body of blocks that are not in the world. Data of machines may be given with them.

### enum `mirror`

- `none`
- `front-back` — Turned round along x.
- `left-right` — Turned round along z.

### record `stood-machine`

- `pos: block-pos` — Where it stands in the world now.
- `from: block-pos` — Where it was in the body.
- `block: string`
- `data: string`

### record `put-down`

- `placed: u32`
- `machines: list<stood-machine>` — The machines that stand again, with their data loaded.
- `dropped: list<block-pos>` — Blocks there was no room for: they dropped as items.

### `put-back: func(body: body-id, place: option<place>, mirror: mirror) -> result<put-down, string>`

Puts the blocks of a body back into the grid, and the body is gone. `place` is where it is put (none: where it is), with the turn rounded to quarter turns and the position to whole blocks; the states of the blocks turn with it. Blocks that hold others come first. A block replaces what has no collision and what gives way to it, and that drops; one that cannot be placed drops itself. Entities that stood on the body are put on top of the blocks, and who sat in it gets off. Refused where a chunk is not loaded.

### `remove: func(body: body-id) -> bool`

The body is gone with all that is in it; whether there was one. API 0.4.244: a living body goes whichever mod made it, as its blocks are blocks of the level.

### record `body-place`

- `body: body-id`
- `place: place`
- `velocity: option<velocity>` — How it moves on: clients go by it until they hear of the next place. None: as it came here from its last place.
- `jump: bool` — It is there at once: nothing is seen or carried on the way.

### `set-places: func(places: list<body-place>) -> u32`

Where bodies are at the end of this tick, for as many as there are in one call; how many of them there were. A body without a word stays where it is. What stands on a body is carried from its last place to this one, and clients see it glide there.

### record `block-edit`

- `pos: block-pos`
- `block: option<string>` — The block there from now on; none takes it away.
- `data: option<string>` — Its data as SNBT.

### `change-blocks: func(body: body-id, edits: list<block-edit>) -> result<u32, string>`

Changes blocks of a body; how many are different now. A body without blocks stays.

### `set-machine: func(body: body-id, pos: block-pos, data: string) -> result<_, string>`

Changes the data of a machine of a body, and nothing that can be seen.

### record `body-facts`

- `body: body-id`
- `kind: string`
- `dimension: identifier`
- `place: place`
- `before: place` — Where it was a tick ago.
- `velocity: velocity`
- `options: body-options`
- `blocks: u32`
- `bounds: tuple<block-pos, block-pos>` — The lowest and the highest block of it.

### `bodies: func() -> list<body-id>`

The bodies of this mod whose chunks are loaded.

### `bodies-in: func(dimension: identifier, from: vec3, to: vec3) -> list<tuple<body-id, string>>`

The bodies of all mods that reach into a box, with the mod each belongs to.

### `facts: func(body: body-id) -> option<body-facts>`

None for a body that is not loaded.

### `blocks: func(body: body-id) -> option<body-blocks>`

### `block-at: func(body: body-id, pos: block-pos) -> option<string>`

### `machines: func(body: body-id) -> list<carried-machine>`

### `set-data: func(body: body-id, data: list<u8>) -> bool`

The mod's bytes that are saved with the body.

### `let-through: func(body: body-id, entities: list<string>) -> bool`

Entities that go through a body, by their UUIDs: the cart that carries it. API 0.4.244: or all of a kind, by its id (`minecraft:minecart`). They take the place of those named before, and are forgotten when the body unloads.

### `share: func(body: body-id, data: list<u8>) -> result<_, string>`

Bytes for the half of the mod on the clients that see the body: at most 32 KiB. They are saved too.

### `shared: func(body: body-id) -> option<list<u8>>`

What `share` said last; empty without a word.

### record `sitter`

Who sits in a body and where.

- `entity: string`
- `seat: vec3`

### `seat: func(body: body-id, entity: string, seat: vec3, turns: bool) -> result<_, string>`

Seats a player or a mob in a body, at the point `seat` of it: where the bottom of whoever sits is, as the top of a chair. It rides along, turns with the body when `turns`, and gets off by sneaking as from a boat: one that sneaks already gets off in the next tick. An error says why not.

### `unseat: func(entity: string) -> bool`

It gets off; whether it sat in a body.

### `sitters: func(body: body-id) -> list<sitter>`

### `seated-in: func(entity: string) -> option<body-id>`

The body somebody sits in.

### `hold: func(entity: string, held: bool) -> bool`

A mod decides when a player it seated in a body of its own gets off, as the bar of a roller coaster does: while `held`, neither sneaking nor a teleport within the dimension takes them off, nor can they be seated elsewhere (API 0.4.244). Only `unseat`, death, another dimension, leaving the game, the end of the body and a mod that crashes or stops let go: say it again after a restart. Nothing changes for a mob, which stays by itself. Whether it sits in a body of this mod.

### record `limb`

A part of the model of an entity that is where a body is.

- `entity: string` — The UUID of a player or a mob of the body's dimension.
- `part: string` — The part by its name in the model: `head`, `left_arm` (`model-parts` has them all). What hangs on it goes along.
- `base: bool` — Parts that no body has go with this one, as they would on a body that stands. One limb of an entity is its base; without one the first is.
- `at: vec3` — Where the pivot of the part, the point it turns about, is in the body.
- `rotation: turn` — How the part is turned in the body, as `model-part.rotation` is from the entity. Without a turn the head, the arms and the legs of a player are as on one who stands and looks along +z.

### record `model-part`

A part of the model of an entity that stands still, upright, and looks along +z with its feet at `0 0 0`.

- `part: string` — Its name for `limb.part`; the whole way from the root where parts share a name.
- `parent: option<u32>` — The part it hangs on, by its number in the list.
- `at: vec3` — Where its pivot is, in blocks.
- `rotation: turn` — How the part is turned from the entity.
- `boxes: list<tuple<vec3, vec3>>` — The lower and the upper corner of its boxes from the pivot, along the part's own axes.

### `model-parts: func(entity: string) -> list<model-part>`

The parts of the model a player or a mob is drawn with, parents first, with the head turned as it is now. The server knows the models of the game, not those of mods and resource packs: an empty list for the others. A client tells only of its own player, in the pose it is drawn in now.

### `set-limbs: func(body: body-id, limbs: list<limb>) -> result<_, string>`

The limbs a body has from now on, in place of those it had: clients draw these parts of the entities, with the skin, the armour and what is held, where the body is. At most 64. They are not saved: say them again when the body comes back, or the entity.  An entity with a limb on any body is limp: it does not think, walk or fall, crosshairs, shots and pushes go through it, walls do not choke it, its box is a hundredth of a block, and it may be seated though it sneaks. It is itself again when no body has a limb of it.

### enum `gathering`

How far a player reaches for what lies about: items, experience and arrows.

- `seated` — A block to each side of its own box and of its seat, as who rides something in the game.
- `standing` — A block to each side of its own box and half a block up and down, as who stands there.
- `body` — A block to each side of its own box and of that of the whole body.

### `set-gathering: func(how: gathering)`

How players who sit in bodies of this mod gather from now on; without a word as `seated`. Only on the server.

### `set-look-turns: func(turns: bool)`

Whether this client's player looks another way when the body of this mod it sits in turns, where its seat `turns`. So it does without a word. Only on the client, for the world it is in: say it again in the next one.

### record `shining`

How the lamps of bodies light the world.

- `times: f32` — So many times brighter than its block a lamp is, 0 to 2. A level is whole and at most 15.
- `living: option<living-lamps>` — Whether those of living bodies light it too, and which.

### record `living-lamps`

- `least: u8` — Only blocks at least so bright, 1 to 15.
- `most: u32` — So many of each body, at most 16384; the rest are dark. The first count: by chunk, then from the lowest section up, in it by x, y and z.

### `shine-around: func(how: option<shining>)`

Whether the lamps of bodies, of all mods, light the world around them, where dynamic lights of Minecraft would: a lamp is as bright as its block tells and nothing 7.75 blocks away. None ends it, and so it is without a word; of several mods the most counts. Forgotten when the player leaves the world. Only on the client.

### record `sea-glow`

A sea of light living bodies dip into, one to a dimension.

- `dimension: identifier`
- `y: f64` — The height it begins at.
- `picture: identifier` — What shines, `minecraft:entity/end_portal/end_portal`: it lies over 25 blocks, again and again, and goes on slowly.
- `colors: list<tuple<f32, f32, f32>>` — The colours of its layers from above, red, green and blue, 1 to 64 of them: there are 48 layers, half a block apart, which take them by turns. Red and green also move the picture of a layer.
- `sunk: option<tuple<f32, f32, f32>>` — What of a living body is below turns into this colour, all of it 30 blocks down. None: nothing does.

### `glow-below: func(seas: list<sea-glow>)`

Where living bodies dip into a sea, layers of a picture shine right below them, as in the sea of the End of Create Simulated (API 0.4.253). Said again it takes the place of what this mod said before; an empty list ends it. Forgotten when the player leaves the world. With a shader pack, in views through portals and on a stage nothing of it shows. Only on the client.

### record `ghosts`

Blocks of living bodies that leave two ghosts while they move: one goes ahead and one stays behind.

- `blocks: list<string>` — The ids of the blocks.
- `shift: f32` — How far a ghost gets from its block, up to 1, and at how many blocks a second it is two thirds of the way.
- `speed: f32`
- `hues: tuple<f32, f32>` — By how much of a turn round the circle of colours the one ahead and the one behind are others.
- `strength: f32` — How much of a ghost is seen at most, up to 1. Where nothing weighs there are none.
- `noise: option<identifier>` — `mod:some/texture`, a picture of smoke the ghosts tremble by, over and over: red for a fast body, green for a slow one, blue for one that is getting fast. None: they are still.

### `leave-ghosts: func(all: list<ghosts>)`

Blocks whose colours come apart when a body of theirs moves (they get darker themselves), as levitite of Create Aeronautics does (API 0.4.256). Said again it takes the place of what this mod said before; an empty list ends it, up to 8 of them. Forgotten when the player leaves the world. With a shader pack and in views through portals nothing of it shows. Only on the client.

### record `seat-view`

What a player sees who sits in a body.

- `eye: option<vec3>` — In first person: where in the body the eyes are, and the look tilts with it. None: over the seat.
- `afar: option<f64>` — Whoever sits down sees the body from so far away, and has the view from before back after getting off. None: the view stays.
- `quiet: bool` — No words above the hotbar while the player sits, such as those on how to get off.

### `set-seat-view: func(view: option<seat-view>)`

How this client's player sees from the seats of bodies of this mod from now on; none: as from any seat. Only on the client, for the world it is in: say it again in the next one.

### record `body-hit`

- `body: body-id`
- `pos: block-pos`
- `face: direction` — The side of the block in the body, not turned with it.
- `point: vec3` — The point in the body.
- `at: vec3` — And in the world.
- `block: string`

### `cast: func(dimension: identifier, from: vec3, to: vec3) -> option<body-hit>`

The first block of a body on the way between two points of the world. Blocks of the grid do not stop it.

## Интерфейс `body-handler`

What happens to the bodies of a mod, on the server (API 0.4.244). A mod that exports it is built for the world `moving-mod`.

### record `body-click`

- `player: player`
- `hand: hand`
- `hit: body-hit`
- `item: item-stack` — What the player holds in that hand.
- `sneaking: bool`

### record `contact`

- `body: body-id`
- `entity: string` — The UUID of what touches it.
- `is-player: bool`
- `pos: option<block-pos>` — The block of the body it touches; none when that is not one of them any more.
- `normal: vec3` — Away from the body, in the world.
- `motion: vec3` — How the body moves there, blocks a tick.
- `clash: f64` — How much faster it is than the entity along `normal`.
- `standing: bool` — It stands on the body.
- `fresh: bool` — It did not touch the body in the last three ticks.
- `fallen: f32` — How far it fell before it landed on the body; 0 when it did not land now.

### `used: func(click: body-click) -> bool`

A player uses a block of a body; whether the mod did something with it. The hand swings then, and nothing else comes of the click.

### `hit: func(click: body-click) -> bool`

A player hits a block of a body; whether the mod did something with it. What is behind the body is hit all the same, and is dug through it.

### `contacts: func(contacts: list<contact>)`

What touches bodies with `contacts`, once a tick for all of them; no call without any.

### `loaded: func(bodies: list<body-id>)`

Bodies came with their chunks. Their data is in `facts`.

### `saving: func(bodies: list<body-id>)`

The engine is about to save these bodies, with the world or because their chunks go: what the mod keeps of them it writes down now, with `set-data`. So it need not do that whenever something changes.

### `unloaded: func(bodies: list<body-id>)`

Bodies went with their chunks; they are saved.

### `got-off: func(body: body-id, entity: string, seat: vec3)`

Somebody got off a body by its own will, or because the body is gone.

## Интерфейс `physics`

Living bodies (API 0.4.244): ships, cars and debris. The blocks of one are blocks of the level like all others, in a plot far away from everything, so machines among them run, wires carry current, menus open and players build on it, and whatever a mod does with blocks works there with the places of the plot. Players see the body where physics takes it: it has a mass by the blocks it is made of, falls, floats, turns over and comes to rest.  `origin` of `body-facts` is the block of the level that the body counts from. A place `b` of the plot is the point `p = b - origin` of the body, and that is seen at `position + rotation · (p - pivot)`. The pivot is the centre of mass. The interface `moving` answers for living bodies too (`facts`, `blocks`, `cast`, `seat`, `share`, `put-back`, `remove`), counted from the origin. `set-places`, `change-blocks` and `set-machine` are refused: its blocks are changed in the plot, with `world.set-block`.  Speeds here are in blocks a second and radians a second, masses in the units of the data files (a full block of stone is 1), impulses in mass times speed. What a block weighs, how it slides, bounces and floats is said by data packs in `physics_block_properties` (`docs/MODDING.md` of the SDK), and so are gravity and air of a dimension in `dimension_physics`.  Each function takes all bodies of a mod at once: call it once a tick. On a client `all`, `facts`, `body-at`, `picture` and `in-world` tell of the bodies it was shown, as they are at the end of its tick, a tick behind the server; it knows no names, masses and inertia (they are 0). Everything else is refused there.

### `assemble: func(dimension: identifier, anchor: block-pos, blocks: list<block-pos>, options: body-options) -> result<body-id, string>`

Takes blocks out of the world, or out of another living body, and lets them live as one. `anchor` is the block it is built around. A body cut out of another goes on as those blocks went. At most 1024 blocks from side to side. Entities that hang on the blocks go with them.

### `create: func(dimension: identifier, position: vec3, rotation: turn, blocks: body-blocks, machines: list<carried-machine>, options: body-options) -> result<body-id, string>`

A living body of blocks that were not in the world; `position` is where its centre of mass is. The blocks are put into the middle of a plot, so block `0 0 0` of the list is not `0 0 0` of the body: `facts` tells where its `pivot` came to be, `moving.blocks` where the blocks did.

### `shatter: func(body: body-id) -> bool`

The body goes and its blocks break as if somebody had dug them; whether there was one.

### record `journey`

Living bodies that go to another dimension together.

- `bodies: list<body-id>` — All of them: what a rope or a joint ties to one of these comes only when it is named too, see `connected`.
- `dimension: identifier`
- `from: vec3` — A point where they are, and where it is in the other dimension.
- `to: vec3`
- `rotation: option<turn>` — How they are turned about that point on the way, their speeds as well; none leaves them as they are.

### `send: func(journey: journey) -> result<list<tuple<body-id, block-pos>>, string>`

Sends bodies to another dimension at once, all of them or none. They keep their numbers, names, speeds, blocks and what these hold, dry places and what hangs in their plots. For each, the shift of its plot: what was at `b` is at `b + shift` there. Joints and ropes are gone, bodies of blocks that move on them (`moving`) stay behind, and so does everyone who stands on them or sits: `entities.teleport` takes those along. All mods hear `physics-handler.crossed` at the end of the tick. An error is a body that is gone, bodies of several dimensions, the dimension they are in, one that cannot be loaded or is too low for them, and a call within `physics-handler.step`.

### `expect: func(dimension: identifier, at: option<vec3>) -> bool`

Asks for a dimension where a body will arrive, so that `send` does not wait for it: it is made ready while the game goes on. With `at` the land there is made too and stays for 15 seconds; ask for it every second or so until the body goes, a dimension that is not ready yet has none. False when there is no such dimension. API 0.4.244.

### `connected: func(body: body-id) -> list<body-id>`

The bodies that joints and ropes of any mod hold to one another, this one first; empty when it is gone.

### record `living-facts`

- `body: body-id`
- `owner: string` — The mod that made it.
- `name: option<string>` — What players call it (`/sable name`).
- `origin: block-pos`
- `position: vec3`
- `rotation: turn`
- `pivot: vec3` — The centre of mass, a point of the body.
- `linear: vec3`
- `angular: vec3`
- `mass: f64`
- `inertia: tuple<vec3, vec3, vec3>` — The rows of its inertia about the centre of mass, along its own axes.
- `asleep: bool`
- `around: tuple<vec3, vec3>` — The box of the world it is seen in, from its lowest corner to its highest.
- `around-before: tuple<vec3, vec3>` — The same box where physics had the body a tick ago: some mods of Minecraft look for bodies by it.

### `all: func(dimension: identifier) -> list<body-id>`

The living bodies of a dimension that are loaded, those of all mods.

### `facts: func(bodies: list<body-id>) -> list<living-facts>`

What there is of each, in the order asked for; those not loaded are left out.

### `body-at: func(dimension: identifier, pos: block-pos) -> option<body-id>`

The body a block of the level belongs to, by its place in a plot.

### `in-world: func(dimension: identifier, points: list<vec3>) -> list<vec3>`

Where points of plots are seen, in one call for all; a point of the world stays as it is.

### `rename: func(body: body-id, name: option<string>) -> bool`

### `select: func(words: string, dimension: identifier, position: vec3, entity: option<string>) -> result<tuple<list<body-id>, string>, string>`

The bodies of a dimension that the beginning of a text names as `/sable` takes them, `@e[limit=2]` or the number of one, and the text behind that. They are looked for from a position; `entity`, a UUID, is who asks: `@v` is what that player looks at, `@t` what the entity goes along with. An error is what is wrong with the text, plain or as a text component in JSON, as commands take it. API 0.4.251.

### record `body-view`

How `picture` looks at a body. Nothing gets smaller with its distance.

- `body: body-id`
- `eye: vec3` — Where it is seen from, a place of the plot.
- `turned: turn` — How the eye is turned from looking north, along the axes of the plot.
- `reach: f32` — How many blocks there are from the middle of the picture to its upper side.
- `near: f32` — Blocks from the eye: what is nearer than the one or farther than the other is not seen.
- `far: f32`
- `width: u32` — In pixels, 1 to 512 each.
- `height: u32`
- `lamps: list<u32>` — Without 16 colors here all is as bright as in daylight. With them it is as a night with only its own lamps: `0xRRGGBB` for what the light of blocks of each level, 0 to 15, makes of what it falls on. No side of a block is then darker than another by itself, and corners between blocks are as in the world. Parts of machines and `sheets` are lit from above and from below, as in the Nether (API 0.4.250), and gears that nobody turns stand as their places in the plot have them.
- `blocks-lit: f32` — How much of the colors of `lamps` blocks have, 0 to 1; parts of machines and `sheets` have all.
- `sheets: list<body-sheet>` — Up to 256 pictures that hang on it.

### record `body-sheet`

A flat picture on a body, seen from its front only.

- `corners: list<vec3>` — Four places of the plot, from the upper left one against the clock.
- `part: tuple<f32, f32, f32, f32>` — What part of the texture it shows: left, top, right and bottom, from 0 to 1.
- `texture: identifier` — As in items: `mod:entity/name`.

### record `body-picture`

- `version: u32` — Goes up with every picture this client makes.
- `pixels: list<u8>` — Red, green, blue and alpha of each pixel, row after row from the upper left one.
- `depths: list<f32>` — How far away each pixel is, from 0 at `near` to 1 at `far`; 1 where nothing is.

### `picture: func(view: body-view, known: u32) -> option<body-picture>`

On a client: the blocks of a body as they look in daylight, with the still parts of machines, in the last picture made for just this view. None while there is none and when its version is `known`. The client paints beside the game, once more when the blocks have changed, and forgets a view nobody asked for in ten seconds. At most 8 views at a time. API 0.4.251: the bodies that touch it are in the picture too, and those that touch these; what changes or moves is seen up to 12 times a second. API 0.4.256: the moving parts of machines, items on them and entities on the bodies are in it as they are at that moment.

### record `force`

- `body: body-id`
- `force: vec3` — Pushes along this for the whole of the next tick, in mass times blocks a second squared.
- `torque: vec3` — Turns about this axis, as `force`.
- `at: option<vec3>` — Where `force` acts, a point of the body; none is the centre of mass.
- `local: bool` — Both are along the axes of the body and turn with it, else along those of the world.
- `group: option<identifier>` — What the force is of, for `felt`: `sable:propulsion` and the like, or a name of the mod.

### `push: func(forces: list<force>) -> u32`

Forces for the next tick, in every sub-step of it; how many bodies there were. A body that sleeps wakes.

### `strike: func(impulses: list<force>) -> u32`

The same at once: `force` and `torque` are impulses.

### `queue: func(impulses: list<force>) -> u32`

Impulses for the sub-step to come, only within `physics-handler.step`; how many bodies there were. Those of a body and a group are put together, and a body that sleeps wakes only when that sum is another than it was in the sub-step before: one that hangs still on its engines may sleep.

### `watch-steps: func(on: bool)`

Whether `physics-handler.step` is called for this mod before each sub-step, in every dimension where bodies, ropes or boxes move. It is off until then, and goes off again with the mod.

### `watch-forces: func(body: body-id, on: bool) -> bool`

Keeps the forces on a body for `felt`, as long as somebody looks at them.

### record `felt-force`

A force that acts on a body, along its axes, at a point of it.

- `group: identifier` — `sable:lift` and `sable:drag` of sails, `sable:drag` and `sable:levitation` of blocks that float, or the group of a force of a mod.
- `at: vec3`
- `force: vec3`

### `felt: func(body: body-id) -> list<felt-force>`

The forces on a watched body in the last tick, those of mods with a group and a point included. Of what `queue` gave the last sub-step counts, as the force that gives as much in it. Weight, water and what the body leans on are not among them.

### record `motion`

- `body: body-id`
- `position: option<vec3>` — None leaves it as it is.
- `rotation: option<turn>`
- `linear: option<vec3>`
- `angular: option<vec3>`

### `set-motions: func(motions: list<motion>) -> u32`

Puts bodies somewhere and gives them a speed; how many there were.

### enum `way`

Ways two joined bodies can go against each other: along the axes of the joint and about them.

- `linear-x`
- `linear-y`
- `linear-z`
- `angular-x`
- `angular-y`
- `angular-z`

### record `joint-end`

- `body: option<body-id>` — None is the world itself.
- `at: vec3` — A point of the body, counted from its `origin`, or of the world.
- `rotation: turn` — How the axes of the joint are turned there.

### record `motor`

- `way: way`
- `position: f64` — Where it wants the second end to be, in blocks or radians.
- `stiffness: f64` — How hard it pulls there and how much it slows down, for each unit of the mass on it.
- `damping: f64`
- `most: option<f64>` — It pushes no harder than so; none is as hard as it takes.

### record `joint`

- `first: joint-end`
- `second: joint-end`
- `locked: list<way>` — Ways that are shut. All six make two bodies one, all but `angular-x` a hinge.
- `limits: list<tuple<way, f64, f64>>` — The way, and how far it goes both ways.
- `motors: list<motor>`
- `contacts: bool` — The two bump into each other still.

### `type joint-id = u64`

### `join: func(dimension: identifier, joint: joint) -> result<joint-id, string>`

Joins two bodies, or a body and the world. Joints are not saved: a mod joins its bodies again when they come (`physics-handler.came`), and a joint is gone with either body.

### `change-joints: func(joints: list<tuple<joint-id, joint>>) -> u32`

Joints as they are to be from now on, for as many as there are in one call; how many there were. The two bodies stay.

### `part: func(joint: joint-id) -> bool`

### `strain: func(joints: list<joint-id>) -> list<tuple<vec3, vec3>>`

How hard each joint had to pull in the last tick, along its axes and about them.

### record `sail`

- `pos: block-pos` — A block of the body.
- `normal: vec3` — Away from its surface.
- `drag: f64` — How much air holds it back along the normal, along everything, and how much it lifts.
- `friction: f64`
- `lift: f64`

### `set-sails: func(body: body-id, sails: list<sail>) -> bool`

The surfaces of a body that air pushes on, in place of those named before; besides its blocks that are sails by a data pack (`tachyon:sail` in `physics_block_properties`). Those of a body that a mod moves in the plot of a living one push at that one, by the cells of its own blocks.

### `set-passed: func(body: body-id, passed: bool) -> bool`

Whether living bodies and what they fly into pass through a body that a mod moves, as those of Create do not. It still weighs with the living one it is on, and entities stand on it as before. Nobody keeps that: say it again once the body is there after a load.

### `turn-wheels: func(dimension: identifier, wheels: list<tuple<block-pos, option<vec3>>>) -> u32`

Blocks of bodies that are flywheels, by their places in the plots: how fast each turns, in radians a second about the axes of the plot, or none for one that no longer counts. A body gets the change of what its wheels turn by their own mass and inertia as a twist, so give the way opposite to the one the wheel is seen to turn. A wheel that comes with a speed gives none. It is forgotten when its block is another, and when the body goes. How many stand on a body.

### `type rope-id = u64`

### record `rope-tie`

What an end of a rope is tied to.

- `body: option<body-id>` — None is the world itself.
- `at: vec3` — A point of the body, or of the world.

### record `rope`

- `points: list<vec3>` — Points of the world it goes through, from its start to its end, 2 to 1024. The first link is as long as the first two are apart, all others are a block long, wherever their points are.
- `radius: f64` — How far around each point it bumps into blocks.
- `start: option<rope-tie>`
- `end: option<rope-tie>`

### variant `rope-change`

- `first-link(f64)` — The first link gets this long evenly during the next tick, as a winch winds; at once when it is new since the last one, or when this is said before a sub-step (`living-bodies.step`).
- `add-first(vec3)` — One more point before the first one. What the start is tied to holds that from now on.
- `drop-first` — Without its first point, while there are more than two.
- `tie-start(option<rope-tie>)` — Ties an end somewhere else, or lets go of it. Of the two the one tied last holds firmer.
- `tie-end(option<rope-tie>)`
- `wake` — It hangs still no longer.

### `hang: func(dimension: identifier, rope: rope) -> result<rope-id, string>`

Hangs a rope. Players see nothing of it: draw it through its points. It is not saved, and it is gone when a chunk it is in goes; an end that was tied to a body that is gone is loose.

### `change-ropes: func(changes: list<tuple<rope-id, rope-change>>) -> u32`

In the order they are given; how many could be done.

### `rope-points: func(ropes: list<rope-id>) -> list<list<vec3>>`

Where the points of ropes are; none for one that is gone.

### `take-down: func(rope: rope-id) -> bool`

### `type box-id = u64`

### record `box-motion`

- `position: option<vec3>` — None leaves it as it is.
- `rotation: option<turn>`
- `linear: option<vec3>`
- `angular: option<vec3>`

### record `box-place`

- `position: vec3`
- `rotation: turn`
- `linear: vec3`
- `angular: vec3`

### `add-box: func(dimension: identifier, half: vec3, mass: f64, position: vec3, rotation: turn) -> result<box-id, string>`

A single box without blocks, unseen by players, that bodies, ropes and the world bump into; `half` is how far it goes from its middle each way. It falls like a body does. Not saved, and gone with the chunk it is in.

### `set-boxes: func(motions: list<tuple<box-id, box-motion>>) -> u32`

Puts boxes somewhere and gives them a speed; how many there were.

### `box-places: func(boxes: list<box-id>) -> list<option<box-place>>`

Where boxes are, in the order asked for; none for one that is gone.

### `take-box: func(id: box-id) -> bool`

### `type dry-id = u64`

### `keep-dry: func(dimension: identifier, places: list<block-pos>) -> result<dry-id, string>`

Keeps blocks dry, those of a living body by their places in its plot or those of the world: who has the middle or the feet in one of them feels no water or lava of the world, whose eyes are there see none, and players see no water that a hull goes through. The fluids themselves stay where they are, and blocks do not notice. All places are of one body or of the world, at most 512 blocks from side to side. Not saved: a dry place is gone with its body, and a mod makes it again.

### `let-water-in: func(place: dry-id) -> bool`

### record `dry-air`

The air in a dry place, whatever that of the dimension is (`world.set-air`).

- `gravity: option<f64>` — The gravity of everything in there, in blocks a tick squared: a player has 0.08 in the game, a dropped item 0.04. None leaves everything its own.
- `breathable: option<bool>` — Whether one breathes there; none is as outside.

### `set-dry-air: func(place: dry-id, air: dry-air) -> result<bool, string>`

Whether there is such a place of the mod. An error is a gravity past -1 or 1.

### `changed-dry: func(places: list<dry-id>) -> list<dry-id>`

Those of some dry places that are to be looked at again: a block of the body in one or beside it is solid now or no longer, or the place is gone.

### `are-dry: func(dimension: identifier, points: list<vec3>) -> list<bool>`

Whether points of a dimension are in dry places, for each.

### record `surroundings`

- `gravity: vec3`
- `pressure: f64` — Of the air, 1 at the sea.

### `around: func(dimension: identifier, y: f64) -> surroundings`

What bodies feel at a height of a dimension.

### record `material`

- `mass: f64` — A full block of stone is 1.
- `friction: f64`
- `restitution: f64`

### `materials: func(dimension: identifier, places: list<block-pos>) -> list<option<material>>`

What data packs say of blocks (`physics_block_properties`, API 0.4.244), for those that are at such places now; none for one that is not loaded. At most 4096 places.

### record `block-weight`

What data packs say of a block as it is put down (API 0.4.244).

- `mass: f64` — A full block of stone is 1.
- `friction: f64`
- `restitution: f64`
- `hollow: bool` — Things run through it: in a body it weighs nothing.
- `fragile: bool`
- `lift: f64` — What it lifts by itself: the strength of its `floating_materials` times its scale, or 0.

### `weights: func(blocks: list<identifier>) -> list<option<block-weight>>`

The same by the ids of blocks, wherever they are (API 0.4.244); none for one that there is not. At most 4096 at a time.

## Интерфейс `physics-handler`

What happens to living bodies, on the server (API 0.4.244). A mod that exports it is built for the world `physics-mod`, and hears of the bodies of all mods.

### `came: func(dimension: identifier, bodies: list<body-id>, saved: bool)`

Bodies are there: made, or loaded with their chunks when `saved`.

### `went: func(dimension: identifier, bodies: list<body-id>, saved: bool)`

Bodies are gone, or went with their chunks when `saved`.

### `split: func(dimension: identifier, from: body-id, into: body-id, shift: block-pos)`

A body was cut in two: the second one is new and has some of the blocks of the first. What was at `b` in the plot of the first is at `b + shift` in that of the second.

### `crossed: func(from: identifier, to: identifier, bodies: list<tuple<body-id, block-pos>>, way: passage)`

Bodies went from one dimension to another together (`physics.send`): what was at `b` in the plot of one is at `b + shift` there. They did not go and come, neither `went` nor `came` tells of them.

### record `passage`

The way of bodies into another dimension (`physics.journey`): what was at `p` in the world is at `to + rotation · (p - from)` there.

- `from: vec3`
- `to: vec3`
- `rotation: turn`

### record `impact`

- `body: body-id`
- `other: option<body-id>` — What it met; none is the world.
- `pos: block-pos` — The blocks that met, by their places in the level.
- `other-pos: block-pos`
- `at: vec3` — Where, in the world.
- `normal: vec3` — From `body` to the other.
- `force: f64` — How hard, as `force`.

### `step: func(dimension: identifier, seconds: f64)`

Before each sub-step of a tick, for a mod that asked for it (`physics.watch-steps`). Physics goes on for that many seconds after it. `physics.facts` tells where bodies are and how fast they go at that moment, and what `physics.queue` and `physics.strike` give counts in this sub-step: a law that holds a body, as a spring or a brake does, belongs here and gives its force times `seconds`. It is called twice a tick by default, so do all bodies in one go.

### `impacts: func(dimension: identifier, impacts: list<impact>)`

Hits of the last tick, once for all of them; no call without any.

### record `knock`

A block that something ran into at 4 blocks a second or more: one of a body, or of the world by a body.

- `pos: block-pos`
- `at: vec3` — Where, along the axes of the level or of its plot.
- `speed: f64` — Along the way out of the block, in blocks a second.

### `knocks: func(dimension: identifier, knocks: list<knock>)`

Knocks of the last tick at blocks of which a data pack says `tachyon:knocks` (`physics_block_properties`), one for each two blocks that met and each of the two steps of a tick: a bell rings, a shell goes off. No call without any. One that is `sable:fragile` as well gives way as glass does, is told of once, and the mod breaks it.

### record `surface`

How the surface of a block goes that stands still, in blocks a second along the axes of the level or of its plot.

- `over: vec3` — On its upper half.
- `under: vec3` — Below that.

### `surfaces: func(dimension: identifier, places: list<block-pos>) -> list<option<surface>>`

Asked once a tick, before the bodies move, for the blocks that a living body leans on or may come to in this tick and for those of its own that touch something or are about to, when a data pack says `tachyon:surface` of them (`physics_block_properties`): a belt takes along what lies on it. In the order asked for; none is for blocks of others. The answer holds in this tick, and a new one wakes a body that sleeps there.

## Интерфейс `look-parts`

Parts from code (API 0.4.244): block models that clients draw at a block and move by themselves, as the parts of a machine's look (`[[machines.look.parts]]` in `mod.toml`) are drawn. What is said of a part goes to clients once and again only when it changes; a steady turn, a picture that runs and the way from one pose to the next cost neither the server nor a frame anything.  A part is known by its block, its name and its number. With the name of a part of the look of the machine that stands there, a pose moves that part, the first of that name with the number 0; only parts for the block and its state (`blocks`, `state`) are counted. A part that is given a model here is one more, and takes the place of one of the look with its name and number. A block need not be a machine.  A part may be a stack in place of a model (`thing`), and any part may ride a path of its block (`path`, `ride`): a belt, a chute, a chain. The server says where it is, how fast it goes and where it stops, and says something again only when that is no longer so.  Models code gives to parts are listed in `mod.toml`: `part_models = ["block/arm/upper"]`.  Parts are not saved. Those of a machine go with it, all of a chunk go when it is unloaded: set them again when a machine is loaded. Clients of the game see nothing of them. Server only.

### variant `parent`

Whose blocks parts are at, and along whose axes they are placed and turned.

- `world(identifier)` — A dimension.
- `body(body-id)` — A body off the grid: its blocks are counted from its anchor, and parts go with it.

### enum `part-light`

Which light falls on a part.

- `around` — The brightest of the block and of those beside it.
- `block` — That of the block.
- `full` — As bright as can be, wherever it is.
- `there` — That of the block its pose moves its middle to (API 0.4.244): of what is drawn at one block and stands at another. While it goes there it has the light of where it comes to.
- `flickers` — As `full`, only the light of blocks on it trembles from frame to frame between 12 and 15 and sinks for a moment now and then (API 0.4.244): a screen in the dark. By day nothing is seen of that.
- `dark` — As where no light comes, of blocks or of the sky, wherever it is (API 0.4.244): as dark as the player's own brightness and the dimension leave that.

### record `part-spin`

A steady turn, the same everywhere at the same time: `speed` × 0.3 degrees in a tick, as `[machines.rotation]` turns blocks at so many revolutions a minute.

- `axis: vec3` — Toward its end the turn is counted.
- `speed: f32`
- `offset: f32` — Degrees it is turned to begin with.
- `sways: f32` — Not 0: it does not turn. Where it would have turned by a, it is off its place by `sways` × sin a blocks along `axis`, whichever way its pose turns it, 16 at most: it bobs.

### record `part-scroll`

A picture that runs along a part: what `speed` × ticks + `offset` is past a whole number, times `across` and `down`, is added to where its faces look on their picture. 1 is the whole picture.

- `speed: f32`
- `offset: f32`
- `across: f32`
- `down: f32`
- `into: option<string>` — The picture in place of the model's own, as listed in `part_models` with it.

### record `part-sight`

From how far a part is seen (API 0.4.244): one that looks another way from afar is two parts, the one `beyond` a place and the other not.

- `from: vec3` — What the eye is so far from: blocks from the middle of the part's block along the axes of its parent, at most 256 each way.
- `away: f32` — Blocks.
- `beyond: bool` — It is seen from there on, not nearer than that.

### record `model-part`

- `model: string` — `factory:block/arm/upper`; without a namespace one of the mod.
- `spin: option<part-spin>`
- `scroll: option<part-scroll>`
- `color: u32` — `0xrrggbbaa` over the colours of the model, `0xffffffff` for them as they are. One that lets something through needs `clear = true` in `part_models`.
- `light: part-light`
- `shade: bool` — Its faces are lit by where they look, as those of blocks.
- `distance: u32` — Blocks from the eye it is drawn to; 0 for as far as its chunk shows.
- `sight: option<part-sight>` — None for one that is seen from near and far (API 0.4.244).

### record `pose`

Where a part is beside its own place: a part of a look is where the look puts it, one with a model of its own fills the block.

- `at: vec3` — Blocks along the axes of the parent, at most 256 each way (API 0.4.244, 64 before).
- `rotation: turn` — About the middle of the model's block, after the steady turn.
- `scale: vec3` — Along the model's own axes, 0 to 64.

### record `pose-change`

- `pose: pose`
- `ticks: u32` — It gets there in so many ticks from wherever it shows now; 0 is at once. A machine that sets a pose every tick says 1.

### record `joint`

A joint of an arm (API 0.4.244): all that follows it in the chain turns about it.

- `at: vec3` — Where it is beside the joint before it, along the axes that one has turned; the first one is counted from the middle of the block.
- `axis: vec3` — Of what is before it, need not be of length 1.
- `begins: f32` — Degrees, against the clock when the axis points at who looks: it goes evenly from the one to the other.
- `ends: f32`

### record `joints`

The joints between a block and a part, at most 16 (API 0.4.244). The middle of the part is at the last of them: one more that does not turn puts it elsewhere. Parts of one arm have the same joints as far as they are on it.

- `chain: list<joint>`
- `ticks: u32` — They get there in so many ticks; 0 is at once.

### record `motion-step`

Where a part is at one tick of a motion that is told of before it begins (API 0.4.244).

- `at: vec3` — As in a `pose`.
- `rotation: turn`

### record `part-flash`

A colour that a part takes at once and that goes little by little (API 0.4.244).

- `color: u32` — `0xrrggbb00`: it is mixed with what is seen without it, which stays as clear as it is.
- `fades: f32` — How much of what is left of it goes in a tick, above 0 and at most 1: after `t` ticks (1 - fades)^t is left.
- `soft: bool` — 1 - (1 - left)^2 of it is seen in place of what is left: it stays longer and goes faster.

### enum `stance`

How a stack is held out.

- `lies` — A flat item lies on its back, one that looks like a block stands.
- `stands` — It stands, whatever it is.
- `upright` — It stands and turns about y to whoever looks at it.
- `framed` — It stands before a wall, its front to the north of the part, as the item of a filter of Create: one that looks like a block 65/64 times `scale` as large, a flat one 33/64 times and 0.15 of that nearer to whoever looks at the wall.
- `grounded` — As its model says it lies on the ground (`display.ground`); it stands.
- `in-hand` — As its model says it is held in the right hand of somebody else (`display.thirdperson_righthand`).

### record `thing-part`

A stack in place of a model, as item frames show it but at half its size: what is on belts and depots and in hands of arms. It is shown about the middle of the block or of where it rides.

- `stack: item-stack` — Its count says how many copies are seen, one behind or on top of the other.
- `stance: stance`
- `angle: f32` — Degrees about y; each copy is turned so where it is.
- `offset: vec3` — Blocks it is held from the place it turns about: for an upright one along the way it looks.
- `scale: f32` — 0.5 for a thing on a belt.
- `seed: s32` — Copies of what looks like a block lie a little askew, by the numbers of `java.util.Random` with this seed.
- `copies: option<u32>` — So many are seen, up to 16; none for as many as belts show: half the binary logarithm of the count, and one.
- `near: u32` — Farther from the eye than so many blocks only one is seen; 0 for all of them everywhere.
- `shadow: bool` — A soft blob under it, 0.12 blocks lower.
- `light: part-light` — `block` where it rides a path is the light of the piece of the path it is at.
- `distance: u32` — Blocks from the eye it is drawn to; 0 for as far as its chunk shows.
- `spin: option<part-spin>` — It turns by itself, before its pose turns it.
- `glows: option<u32>` — `0xrrggbb` (API 0.4.244): it is made of light. Its pictures in this colour, and in none of its own as grass has, are added to what is behind it, and the light of its place does not change it: a hologram. Its faces are lit by where they look.
- `shade: bool` — Its faces are lit by where they look, as those of all things (API 0.4.244). Without it they are as bright as the light where it is, as blocks some mods draw with `RenderType.solid()`.

### record `text-part`

A line of text in place of a model or a stack (API 0.4.244). It faces the south of the part, and its upper edge is at the middle of the block; a pose puts it elsewhere. It is seen only from its front.

- `text: string` — A text component of the game in JSON: `"42"` in its quotes, `{"translate": ...}`. Who looks reads it in their language. An empty string takes it away. API 0.4.251: with `"tachyon:trembles": {"to": "#rrggbb", "by": 0.25}` beside its other keys the colour of the letters is another one in every frame, by chance up to `by` of the way to that one.
- `scale: f32` — Blocks a pixel of the font is: 0.025 for the names of players.
- `align: f32` — The part of its width that is left of the middle: 0 begins it there, 0.5 has it in the middle.
- `color: u32` — `0xrrggbbaa` for letters without a colour of their own.
- `shadow: bool`
- `cell: option<f32>` — Every letter is in the middle of so many pixels, as on boards with flaps.
- `width: option<f32>` — No wider than so many pixels: a longer text is cut after the last word that fits, as on signs.
- `outline: option<u32>` — `0xrrggbb` of a line a pixel wide around every letter, as those of glowing signs have it.
- `light: part-light`
- `distance: u32` — Blocks from the eye it is drawn to; 0 for as far as its chunk shows.

### record `path-point`

- `at: vec3` — From the corner of the block, along the axes of the parent; at most 256 each way.
- `along: f32` — How far along the path this is, more than the point before it. A thing between two points is as far between them as its own number is.

### enum `path-turn`

How what rides leans.

- `none` — It stays as it is.
- `tilt` — It lies on the slope where the path goes up or down.
- `follow` — So, and its south looks along the path. Where one piece ends and the next one begins it turns evenly, from the middle of the shorter one to as far on the other side: a path of many points is a bend. Its pose goes round with it.

### record `path`

A line through 2 to 255 points that parts of the same block ride. It is a part by itself that nobody sees.

- `points: list<path-point>`
- `turn: path-turn`
- `lift: f32` — Blocks it holds what rides it higher where it goes up or down. An upright thing is never tilted, only lifted.

### record `ride`

- `path: string` — The name of the path, whose number is 0. While there is none the part is not drawn.
- `along: f32`
- `speed: f32` — How far it goes in a tick; below 0 it goes back.
- `stop: option<f32>` — It goes no farther than this.
- `ticks: u32` — A part that is seen elsewhere on the path gets to where it is in so many ticks; 0 is at once. 2 hides what a late message does.

### record `piece-end`

Where a model ends that is bent between two places (API 0.4.244).

- `at: vec3` — From the corner of the block of the part, at most 64 blocks each way.
- `rotation: turn`
- `cut: bool` — The model is not drawn out to the end but cut there, its picture as large as ever. How far each edge gets is told along the south of the north end: on the outside of a bend more is seen of it than on the inside. A model shorter than that is drawn out the rest of the way.
- `round: bool` — Its sides are lit as those of an entity that is round are: every corner looks away from the middle line of the model, or toward it on a side that looks in. Without it each side is as bright as one of a block.

### record `built-piece`

A model that stands still, as one of many (API 0.4.244).

- `model: string` — As that of a `model-part`, listed in `part_models`.
- `at: vec3` — Where the corner of the model's block is, from the corner of the block of the part: at most 64 blocks each way.
- `rotation: turn` — About that corner.
- `scale: vec3` — From that corner, along the model's own axes, 0 to 64.
- `light: block-pos` — The block whose light falls on it, counted from the block of the part, at most 64 blocks each way.
- `south: option<piece-end>` — With it the model is bent (API 0.4.244): its north end stands at `at`, turned by `rotation`, its south end here, and every line from the one to the other stays straight. `scale` draws it out only across that. Where one piece ends as the next begins there is no gap between them: a pipe, a hose, a tunnel.

### record `built`

Models that are built into the world as blocks are (API 0.4.244): clients mesh them once with the blocks around, so that thousands of them cost a frame no more than so many blocks. A rail that bends, a rope, a frame that leans. Every change of them meshes the sections they are in again: what moves is a `model`.

- `pieces: list<built-piece>` — At most 1024, with at most 255 different models.
- `alone: bool` — The block's own model is not drawn: they take its place.

### variant `change`

- `gone` — The part is no more; one of the look is again as the look has it.
- `hidden(bool)` — It is not drawn, or is again.
- `model(model-part)`
- `pose(pose-change)`
- `steps(list<motion-step>)` — The part goes through these in place of a pose, one in a tick (API 0.4.244): at the first one at once, evenly from each to the next, and it stays at the last. 1 to 128 of them, and it is as large as its last pose had it. Every time it is said it begins anew; a pose ends it. What swings and comes to rest: what goes on the same way for long is told of once.
- `flash(option<part-flash>)` — A colour shows on it from now on and goes by itself (API 0.4.244); none is over at once. Only of a part with a model.
- `joints(joints)` — The part is at the end of a chain of joints (API 0.4.244), and its pose is counted from there. Say it when they begin to move, not every tick; every time it begins anew. An empty chain takes it off.
- `thing(thing-part)` — An empty stack takes the thing away.
- `text(text-part)` — The same for a text (API 0.4.244); a part is one of both.
- `path(path)`
- `built(built)` — Of a part at a block of a dimension or of a moving body (API 0.4.244), whose mesh they go into. A part has these beside whatever else it is, and neither its pose nor its ride moves them; `hidden` hides them too. None of them and not `alone` takes them away.
- `speed(f32)` — How fast the steady turn of the part goes, in place of what its look or its model says: the axis, the pivot and where it begins stay theirs, and one without a `spin` does not turn. It goes on from how far it is turned when it comes to this, so that a wheel changes its speed and does not jump.
- `follows(option<string>)` — The part goes with another one of its block, the one with this name and the number 0 (API 0.4.244): where that one's pose moves, turns and draws out the block about its middle, this part goes along with all it does by itself, it is hidden with it, and its steady turn goes at the speed code gave to that one as long as it has none of its own. The other one need not have a model, and does not follow anybody itself: a bogie is one part nobody sees that says where it is, and all of its wheels follow. None lets it go.
- `ride(option<ride>)` — The same as before moved on by its speed is nothing new, so it may be said every tick. None takes it off its path. The pose of what rides is counted from where it is, before it leans.

### record `edit`

- `block: block-pos`
- `name: string` — 1 to 32 of a-z, 0-9 and _.
- `number: u32` — Tells parts of one name apart, 0 to 65535.
- `change: change`

### `set: func(parent: parent, edits: list<edit>) -> u32`

Changes parts, all in one call: at most 65536 edits, heard in their order. Clients are told at the end of the tick, of each part once. Returns how many were taken: those at a block that is not loaded, with a name or numbers that cannot be, or past 1024 parts at one block are not.

### record `slot-thing`

A stack in a part, seen as in a slot (API 0.4.265).

- `block: block-pos`
- `name: string` — The part, as in `edit`.
- `number: u32`
- `thing: thing-part` — Its `stance` does not count.

### `set-slot-things: func(parent: parent, things: list<slot-thing>) -> u32`

The same as `set` with `change.thing`, but each stack is seen as its model says it is in a slot (`display.gui`), its front to the south of the part (API 0.4.265).

### `clear: func(parent: parent, block: block-pos) -> bool`

Takes away everything set at a block; whether there was something.

### `keep: func(parent: parent, block: block-pos) -> bool`

What is set at a block of the world outlives the next change of that block in this tick, though the machine there becomes another: a sign that is dyed keeps its letters. Say it before the change; whether there is something to keep.

## Интерфейс `sheets`

Flat sheets of writing and coloured rectangles at blocks (API 0.4.244): boards of stations, price tags, maps.  The client half of a mod lays a sheet out itself, by the widths of letters its player sees and in their language, and only that player sees it: what a board says comes to it over the mod's own channel. Setting a sheet costs its letters once; after that only a line that runs through a window costs a frame anything.  Sheets are not saved. They go with their chunk or their body: set them again when `set` or `is-hung` says so. Client only; on a server nothing is set.

### record `area`

In pixels of the sheet, y down.

- `x: f32`
- `y: f32`
- `width: f32`
- `height: f32`

### record `writing-run`

A line that runs to the left through its window and begins again at the right when it is through.

- `speed: f32` — Pixels of the sheet in a second.
- `passed: f32` — Seconds it has run already.

### record `writing`

A line of text.

- `text: string` — A text component of the game in JSON: `"42"` in its quotes, `{"translate": ...}`.
- `x: f32` — Its upper left corner; the x of one that runs is not used.
- `y: f32`
- `z: f32` — Pixels it is nearer to who looks: what lies in one plane flickers.
- `wide: f32` — So many pixels of the sheet a pixel of the font is wide, and high.
- `high: f32`
- `color: u32` — `0xrrggbbaa` for letters without a colour of their own.
- `bright: bool` — As bright as can be, whatever light falls on the sheet.
- `window: option<area>` — Nothing of it is seen outside, letters are cut through.
- `runs: option<writing-run>` — Only with a window.

### record `cut`

A part of a picture, 0 to 1 across and down it.

- `picture: string` — `factory:block/dial`, a file of `textures` without its ending.
- `left: f32`
- `top: f32`
- `right: f32`
- `bottom: f32`

### record `filling`

- `area: area`
- `z: f32`
- `color: u32` — `0xrrggbbaa`, over the colours of the picture.
- `bright: bool`
- `cut: option<cut>` — All of one colour without one.

### variant `mark`

- `writing(writing)`
- `filling(filling)`

### record `sheet`

It faces the south of its block, its point (0, 0) at the middle of the block; the pose puts it elsewhere. It is seen only from its front.

- `marks: list<mark>` — At most 4096.
- `scale: f32` — Blocks a pixel is.
- `pose: pose`
- `light: part-light`
- `distance: u32` — Blocks from the eye it is drawn to; 0 for as far as its chunk shows.

### `set: func(parent: parent, block: block-pos, name: string, sheet: option<sheet>) -> bool`

Hangs a sheet at a block, in place of the one of this name (1 to 32 of a-z, 0-9 and _); none takes that one away. False when the block or the body is not there or a number cannot be.

### `is-hung: func(parent: parent, block: block-pos, name: string) -> bool`

Whether this mod has a sheet of that name there.

## Интерфейс `commands`

Commands built from Brigadier-style nodes: literals and typed arguments.

### enum `argument-kind`

- `boolean` — `true` or `false`.
- `integer` — A whole number.
- `number` — Any number.
- `word` — One word: letters, digits and `_ - . +`.
- `text` — One word or a "quoted string".
- `greedy-text` — Everything to the end of the line.
- `player` — One online player: a name, a UUID or a selector such as `@p`.
- `players` — Any number of online players, at least one.
- `block-position` — Block coordinates, absolute or relative (`~ ~1 ~`).
- `position` — Exact coordinates.
- `item` — An item with components, `minecraft:diamond_sword[damage=5]`.
- `block` — A block state, `minecraft:oak_stairs[facing=east]`.
- `entity` — One entity of any kind: a name, a UUID or a selector such as `@n`. Since 0.4.
- `entities` — Any number of entities, at least one. Since 0.4.

### record `command-node`

- `parent: option<u32>` — Index of the parent node in `command-spec.nodes`; only the first node, the command's name, has none. Parents come before their children.
- `name: string` — The literal word, up to 64 of `a-z 0-9 _ - .` and, after the command's name, `A-Z` (API 0.4.244), or the argument's name, up to 32 of `A-Z a-z 0-9 _` (capitals since API 0.4.174).
- `argument: option<argument-kind>` — `none` makes the node a literal.
- `executes: bool` — Whether the command may end at this node.
- `permission: u8` — Permission level needed to see and use this node, 0..=4.
- `suggestions: list<string>` — Words to suggest for an argument; they replace the suggestions of its kind.

### record `command-spec`

- `nodes: list<command-node>`
- `description: string`

### variant `argument-value`

- `boolean(bool)`
- `integer(s32)`
- `number(f64)`
- `text(string)`
- `players(list<player>)`
- `block-position(block-pos)`
- `position(vec3)`
- `item(item-stack)` — The count is 1.
- `block(string)`
- `entities(list<entity>)`

### record `argument`

- `name: string`
- `value: argument-value`

### record `invocation`

- `command: string` — The command's name, the first node.
- `path: list<string>` — Names of the nodes the input went through, the command's name first.
- `arguments: list<argument>`
- `player: option<player>` — The player who ran it; `none` for the console and functions.
- `entity: option<string>` — UUID of the entity the command runs as, a player or another one.
- `dimension: identifier` — Where the command runs.
- `position: vec3`
- `permission: u8` — Permission level of whoever runs it.
- `input: string` — The whole input without the slash.

### `register: func(spec: command-spec) -> result<_, string>`

Registers a command. Valid only during `init`.

### enum `more-kind`

More kinds of arguments (API 0.4.179). Their values are a `text`.

- `identifier` — An id, `minecraft:stone` or `stone`, or a tag of ids, `#minecraft:logs`: letters, digits and `_ - . /` with at most one `:`. The value has the namespace written out (`minecraft:stone`, `#minecraft:logs`).
- `snbt` — Any SNBT value: `{Count:3b}`, `[1,2]`, `5.0f`, `"text"`. The value is the SNBT as the game writes it.

### record `more-kind-of`

An argument of a `command-spec` and the kind it has in place of its own.

- `node: u32` — The place of the node in `command-spec.nodes`; it is an argument there.
- `kind: more-kind`

### `register-typed: func(spec: command-spec, kinds: list<more-kind-of>) -> result<_, string>`

Registers a command with arguments of more kinds, as `register` does. Valid only during `init`. (API 0.4.179)

### `set-suggestions: func(path: list<string>, words: list<string>) -> result<_, string>`

Replaces the words an argument of one of this mod's commands suggests, at any time: the materials a pack has after `/reload`, say. `path` names the nodes from the command's name to the argument, as `invocation.path` does. An empty list leaves the words `register` gave. Refused for an argument of a kind that suggests by itself (players, entities, positions, items, blocks) and was registered without words of its own, and for at most 4096 words or words longer than 256. (API 0.4.179)

### `require-permission: func(path: list<string>, name: string) -> result<_, string>`

Puts a node of one of this mod's commands, with everything under it, behind a permission of this mod (API 0.4.229), in place of the level `register` gave the node. `path` names the nodes from the command's name to the node, as `invocation.path` does (only the name for the whole command); `name` is a permission of `permissions.declare`, without the mod's id.  Whoever typed the command sees the node and may use it when `permissions.check` says yes: a grant of a permissions mod decides first, whatever level the player has, then the level of the permission, which the owner of the server may have changed. It stays the player who typed also under `execute as`. For the console, a command block and a function of the server, which no player stands behind, the level they run with counts. What the nodes above ask for counts as before. The command list of a player who is online follows their grants at once.  Valid only during `init`, after `register` and `declare`; again for the same node it replaces what was said before. Refused for a path that leads nowhere and for a permission the mod did not declare.

### `accept-long: func(path: list<string>, least: option<s64>, most: option<s64>) -> result<_, string>`

Makes an argument of one of this mod's commands a whole number of 64 bits (API 0.4.229), from `least` to `most`, without a bound where there is none: `brigadier:long`, with the words of the game for what is no such number. Its value is a `text`, the number in decimal digits (`-5`). The kind `register` gave the argument no longer counts. Valid only during `init`, after `register`; `path` as for `set-suggestions`. Refused for a node that is no argument, for one with a kind of `register-typed` and for `least` above `most`.

### `accept-number: func(path: list<string>, least: option<f64>, most: option<f64>) -> result<_, string>`

Makes an argument of one of this mod's commands a number with a point (API 0.4.258), from `least` to `most`, without a bound where there is none: `brigadier:double`, with the words of the game for a number outside. Its value is a `number`. The kind `register` gave the argument no longer counts. Valid as `accept-long` is; refused for a bound that is not finite, too.

### `accept-item-or-tag: func(path: list<string>) -> result<_, string>`

Makes an argument of one of this mod's commands an item or a tag of items (API 0.4.229): `minecraft:stone`, `stone`, an item with components (`potion[potion_contents="water"]`) or `#minecraft:planks`. Its value is an `item` with the count 1, or for a tag a `text`, `#` and the whole id. An item and a tag nobody knows are errors with their place in the line, as in the game's commands, and it suggests both. Every client knows it as `minecraft:item_predicate`; what else that takes (`*`, tests of components) is an error here. Valid as `accept-long` is.

### `block-argument-data: func(argument: string) -> option<string>`

The SNBT compound supplied with a block argument in the current command (API 0.4.270). Read the state from the invocation's `block` value. None outside the command or when no compound was supplied.

### `blame: func(argument: string, offset: u32) -> result<_, string>`

Says where the command that runs now is wrong (API 0.4.229): when `command` then answers with an error, the player sees under it what they typed, the ten characters before that place in grey, what follows in red and underlined, and `<--[HERE]`, as for a command the game cannot read. `argument` is one of `invocation.arguments`, `offset` counts characters from where it starts in the line, its quote included, 0 for the start. For an argument the mod reads itself: a word that has to be a colour, a price like `5k`. The last call counts. Refused outside a command and for an argument the command came without.

### `reply: func(text: text)`

Feedback for whoever runs the current command, a player or the console.

### `fail: func(message: text)`

Says in red that something went wrong (API 0.4.229), the way the game's commands do (`sendFailure`), and lets the command go on: for one that fails for some of what it was given, or that has more than one line to say. `Err` of `command` is said the same way and ends the command, but after a fork (`execute as @a run ...`) nobody hears it, as in the game. Said only to whoever runs the command; in a function nobody hears it. Outside a command it goes to the log.

### `ask-suggestions: func(path: list<string>, asks: bool) -> result<_, string>`

Lets the code of the mod work out what an argument of one of its commands suggests from what is typed, as a `SuggestionProvider` of Brigadier does (API 0.4.180): with `asks` the server asks the mod's `suggestion-handler` every time a player or the console wants suggestions for it, in place of the words `register` and `set-suggestions` gave; without it those words come back. `path` names the nodes as for `set-suggestions`, at any time. Refused for an argument `set-suggestions` refuses and for a mod without `suggestion-handler`.

### `report: func(text: text, broadcast: bool)`

Says what the current command did, the way the commands of the game do (`sendSuccess`; API 0.4.225). Whoever runs it sees the text as with `reply`: a player, and a command block as its last output, while the game rule `send_command_feedback` is on, the console and RCON always; in a function, whose commands say nothing, nobody does. With `broadcast` the other operators who are online see it too, grey and in brackets with the name of who ran it (`[Steve: …]`), while `send_command_feedback` is on, and the server's log has it by the rule `log_admin_commands`; for a command block both also need the rule `command_block_output`, for the console and RCON `server.properties` says. Broadcast what a command changes, not an answer to a question. Outside a command the text goes to the log, as `reply` does.

### `children: func(path: list<string>) -> list<string>`

The words that may stand after a path of words (API 0.4.244): `[]` gives the names of all commands, `["time"]` gives `add`, `query`, `set`. Arguments are not among them. Empty for a path that is none. On the server only, outside `init`.

## Интерфейс `suggestion-handler`

An optional export, on the server (API 0.4.180): suggestions an argument of the mod's commands works out from what is typed, as a `SuggestionProvider` of Brigadier: the modifiers a tool has, the materials of a part. Only arguments named in `commands.ask-suggestions` ask. A mod that exports it is built for the world `suggestion-mod`.

### record `suggestion-ask`

What is typed so far, up to the cursor.

- `path: list<string>` — The nodes from the command's name to the argument, as `invocation.path` has them.
- `input: string` — The whole line without the slash.
- `typed: string` — What is typed of the argument: the line from where it starts, empty at its start.
- `player: option<player>` — Who types; none for the console.

### record `suggestion`

A text that may stand where the argument starts.

- `text: string` — At most 256 bytes.
- `tooltip: string` — Shown beside it while it is chosen; empty without. At most 1024 bytes.

### `suggest: func(ask: suggestion-ask) -> list<suggestion>`

The suggestions, at most 256; the server sorts them as Brigadier does and sends them as they are, so give those that fit `typed`. A mod that is over its fuel for the tick or fails suggests nothing this time.

## Интерфейс `events`

### record `leave-event`

- `player: player`
- `reason: string`

### record `chat-event`

- `player: player`
- `message: string`

### record `block-event`

- `player: player`
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The block state: broken, or about to be placed. Blocks mods declared show their own id (`ruby:ruby_block`).

### record `interact-event`

- `player: player`
- `dimension: identifier`
- `pos: block-pos`
- `block: string`
- `hand: hand`
- `item: item-stack`
- `face: direction` — The side the player clicked.
- `point: vec3` — Where exactly they clicked, in world coordinates.

### record `entity-interact-event`

- `player: player`
- `target: entity`
- `hand: hand`
- `item: item-stack`

### record `dimension-event`

- `player: player` — The player where they arrived.
- `from: identifier` — The dimension they left.

### record `damage-event`

- `victim: entity`
- `amount: f32`
- `cause: string` — Damage type, `minecraft:fall`, `minecraft:player_attack`, ...
- `attacker: option<entity>`

### record `death-event`

- `victim: entity`
- `cause: string`
- `attacker: option<entity>`

### record `item-use-event`

- `player: player`
- `hand: hand`
- `item: item-stack`

### record `command-event`

- `player: player`
- `command: string` — The command without the slash, as the player typed it.

### record `spawn-event`

- `entity: entity`
- `reason: string` — `natural`, `chunk-generation`, `spawn-egg`, `command`, `mod`, `spawner`, `breeding` or `other`.

### record `click-event`

- `player: player`
- `container: s32` — The open container's id; 0 is the player's own inventory.
- `slot: s32` — The clicked slot, -999 outside the window.
- `button: s32` — The mouse button or hotbar key, as the game's click packet carries it.
- `mode: string` — `pickup`, `quick-move`, `swap`, `clone`, `throw`, `quick-craft` or `pickup-all`. Since 0.4.6 also `arrange`, for each slot a recipe viewer is about to change.
- `item: item-stack` — What was in the slot before the click.

### record `mod-message`

A message from another mod (or this one), sent with `mods.send` or `mods.call`.

- `sender: string` — The id of the mod that sent it.
- `kind: string` — What the message is about; the mods agree on the names.
- `payload: list<u8>`

### record `channel-message`

Bytes from this mod's other half over the network (`channel`).

- `player: option<player>` — On the server, the player whose client sent it; on the client, none.
- `payload: list<u8>`

### record `landing-event`

A living entity landed (API 0.4.270).

- `entity: entity`
- `support: block-pos`
- `distance: f64`
- `impact-velocity: vec3` — Velocity just before the landing response.

### record `healing-event`

A living entity received a healing effect (API 0.4.270).

- `entity: entity`
- `amount: f32` — Requested healing in health points, before the cap.
- `max-health: f32`

### record `mob-grief-event`

A mod asks whether an entity may change blocks (API 0.4.270).

- `entity: entity`
- `allowed: bool` — Starts with the mob griefing game rule.

### record `siege-event`

A valid position considered when setting up a zombie siege (API 0.4.270).

- `dimension: identifier`
- `position: vec3` — Bottom centre of the candidate spawn block.

### record `orb-pickup-event`

One experience orb a player is able to pick up (API 0.4.270).

- `player: player`
- `orb: entity`
- `points: s32` — The points about to be passed to the experience gain hooks.

### record `natural-spawn-event`

A valid natural spawning candidate, before group initialisation (API 0.4.270).

- `dimension: identifier`
- `position: vec3`
- `kind: identifier`
- `enemy: bool`
- `tags: list<identifier>` — The entity type's registry tags, without `#`.

### record `masked-gaze-event`

A direct stare actually concealed by a status during Enderman AI (API 0.4.270).

- `enderman: entity`
- `player: player`

### record `structure-search-reply`

The outcome of a mod's background structure search (API 0.4.270).

- `request: string`
- `dimension: identifier`
- `found: option<tuple<identifier, block-pos>>` — Structure ID and map location, or none if the search found no start.

### record `snow-walk-check`

A powder snow shape query with status-granted footwear (API 0.4.270).

- `entity: entity`
- `pos: block-pos`

### record `falling-block-hit-event`

A target crossed by the swept path before the falling block moved (API 0.4.270).

- `uuid: string`
- `target: entity`
- `at: vec3`
- `velocity: vec3`

### record `falling-block-landing`

Where a falling block became a block again (API 0.4.270).

- `uuid: string`
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The resulting block state, including its properties.

### record `resolved-profile`

The account and optional texture property returned by a name lookup (API 0.4.270).

- `uuid: string`
- `name: string`
- `textures: option<string>`
- `textures-signature: option<string>`

### record `profile-reply`

- `request: string`
- `query: string`
- `profile: option<resolved-profile>` — None if the lookup failed or no player has that name.

### record `item-pickup-result`

The stack and actual remainder after a mod transferred a drop (API 0.4.270).

- `player: player`
- `uuid: string`
- `dimension: identifier`
- `position: vec3`
- `before: item-stack`
- `remaining: u32`

### variant `event`

- `server-started` — The world is loaded, before the first tick.
- `server-stopping` — The server is stopping; players are still online.
- `tick(u64)` — The start of every server tick (on the client, every client tick).
- `player-join(player)` — A player joined, after the join message.
- `player-leave(leave-event)` — A player is leaving; they are still in the player list.
- `chat(chat-event)` — Cancellable; `replace-message` changes what everyone sees.
- `block-break(block-event)` — Cancellable: the block stays.
- `block-place(block-event)` — Cancellable: the block is not placed and the item is not used up. `replace-block` places another state instead.
- `block-interact(interact-event)` — A right click on a block, before the block reacts or anything is placed. Cancellable.
- `entity-damage(damage-event)` — Somebody is about to be hurt; the amount is the one before armour, shields and the difficulty (of players too since API 0.4.176). Cancellable: a player is spared all of the hit, its push, fire and effects too; `set-damage` changes the amount.
- `entity-death(death-event)` — For a player it comes before the death, when no totem helped: cancellable since API 0.4.172. The player lives on with the last half heart, or with what the mod gives with `entities.set-health` while it hears of it. `/kill` and `entities.kill`, whose cause is `minecraft:generic_kill`, can be stopped since API 0.4.241: the player keeps the health they had. A mob is dead already.
- `item-use(item-use-event)` — A right click with an item in the air. Cancellable.
- `scheduled(string)` — A task from `scheduler.schedule` or `scheduler.repeat` is due; carries its tag. Always delivered.
- `player-command(command-event)` — A player runs a command, before the game parses it. Cancellable; `replace-command` runs another command instead. Since 0.3.
- `entity-spawn(spawn-event)` — A mob is about to appear in the world, or anything summoned by a command or a mod. Entities loaded with their chunk do not count. Cancellable. Since 0.3.
- `inventory-click(click-event)` — A click in an inventory window. Cancellable: the inventory stays as it was. Since 0.3.
- `mod-message(mod-message)` — Always delivered. Since 0.3.
- `channel-message(channel-message)` — Always delivered. Since 0.3.
- `key-pressed(string)` — Client: a key this mod registered with `keys.register` was pressed, with the modifier key that `keys.register-with` asks for (API 0.4.229). Always delivered. Since 0.3.
- `screen-action(string)` — Client: a button on this mod's screen was clicked; carries the button's id. Always delivered. Since 0.3.
- `chat-received(string)` — Client: a chat line arrived from the server. Cancellable: the line is not shown. Since 0.3.
- `connected` — Client: the player joined a world or a server. Since 0.3.
- `disconnected` — Client: the player left the world. Since 0.3.
- `entity-interact(entity-interact-event)` — A right click on an entity, before anything reacts. Cancellable. Since 0.4.
- `player-respawn(player)` — A player came back after a death. Since 0.4.
- `player-change-dimension(dimension-event)` — A player arrived in another dimension. Players who left the game outside the overworld join there and then move, so they cause it too. Since 0.4.
- `mod-call(mod-message)` — Another mod waits for an answer (`mods.call`): return `answer` or `refuse`. Always delivered. Since 0.4.

### enum `event-kind`

- `server-started`
- `server-stopping`
- `tick`
- `player-join`
- `player-leave`
- `chat`
- `block-break`
- `block-place`
- `block-interact`
- `entity-damage`
- `entity-death`
- `item-use`
- `player-command`
- `entity-spawn`
- `inventory-click`
- `chat-received`
- `connected`
- `disconnected`
- `entity-interact`
- `player-respawn`
- `player-change-dimension`

### record `filter`

Which events of a kind a mod wants. Every list that is not empty must match; a list holds ids and `#tags`. Blocks and items that mods declared with `like` match by their tags too, those with `base` by their id only.

- `blocks: list<string>` — `block-break`, `block-place`, `block-interact`: the block, whatever its properties. For `falling-block-landed`, the newly placed block.
- `items: list<string>` — `block-interact`, `entity-interact`, `item-use`, `inventory-click`: the item. For `block-break` what the player has in the main hand (API 0.4.194). For `entity-damage` what the victim wears on its head, chest, legs and feet, any of them (API 0.4.214). For `item-tooltip-left`, the stack it used to show. For `item-pickup-completed`, the original item type.
- `entities: list<string>` — `entity-damage`, `entity-death`, `entity-spawn`, `entity-interact`: the kind of the victim, the new entity or the target. For `mob-grief`, the entity making the change. For `experience-orb-pickup`, the orb. For `natural-spawn`, the candidate type. For `falling-block-hit`, the target type. For `enderman-gaze-masked`, the enderman type. For `snow-walk-checked`, the wearer type.

### variant `outcome`

- `pass` — Let the game continue as usual.
- `cancel` — Stop the action. Only cancellable events honour it; later mods do not see the event.
- `replace-message(string)` — `chat`: send this text instead. Later mods see the new text.
- `set-damage(f32)` — `entity-damage`: deal this much instead. Later mods see the new amount. With 0 a hit on a player still lands (API 0.4.226): it is seen, heard and pushes, without damage or wear.
- `replace-command(string)` — `player-command`: run this command (without the slash) instead. Since 0.3.
- `replace-block(string)` — `block-place`: place this block state instead. Since 0.3.
- `answer(list<u8>)` — `mod-call`: the answer. Since 0.4.
- `refuse(string)` — `mod-call`: an error for the caller. Since 0.4.

### `subscribe: func(kinds: list<event-kind>)`

Adds event kinds this mod receives. Valid only during `init`. Commands the mod registered, its scheduled tasks, its messages, keys and screens arrive without subscribing.

### `subscribe-filtered: func(kind: event-kind, filter: filter)`

Adds a kind this mod receives only when the filter matches; the mod is not even called for the others. Several filters of one kind add up, and `subscribe` beats them. A filter on something the kind does not have never matches. Valid only during `init`. Since 0.4.

### `refilter: func(kind: event-kind, filters: list<filter>) -> bool`

API 0.4.194: puts these filters in place of those this mod has for a kind, at any time: one it asked for with `subscribe-filtered` during `init`, whose filter depends on what data packs say (the kinds of mobs a file names). It counts from the next event on. False for a kind it asked for no filter of, or has all of by `subscribe`, and for more filters than a mod may have.

## Интерфейс `happenings`

More that happens in the world, for a handler of its own (`happening-handler`). The kinds are watched as events are subscribed to. Since 0.4.8.

### record `crafted`

- `player: player`
- `item: item-stack` — What was made; `count` is how many items the click made in all, not how many times the recipe was used.

### record `picked-up`

- `player: player`
- `item: item-stack`
- `entity: entity` — The item entity on the ground.

### record `dropped`

- `player: player`
- `item: item-stack`

### record `consumed`

- `player: player`
- `item: item-stack` — The stack before it was used up.

### record `equipment-change`

- `wearer: entity` — A player or a mob.
- `slot: string` — As `/item` names it: `armor.head`, `weapon.offhand`, or `worn.<mod>:<slot>.<number>`.
- `before: item-stack`
- `after: item-stack`

### record `explosion`

- `dimension: identifier`
- `center: vec3`
- `power: f32`
- `fire: bool`
- `breaks: bool` — Whether it breaks blocks.
- `source: option<entity>` — What exploded: a creeper, TNT; none for beds, commands and mods.

### record `blast`

- `explosion: explosion`
- `blocks: list<block-pos>` — The blocks it is about to break.

### record `projectile-hit`

- `projectile: entity`
- `owner: option<entity>` — Who shot or threw it.
- `point: vec3`
- `block: option<block-pos>` — The block it hit, or none when it hit `target`. One of `[[projectiles]]` that jumps off blocks hits one each time; when its fuse is over there is neither block nor target.
- `target: option<entity>`

### record `experience`

- `player: player`
- `amount: s32` — Points, not levels.

### record `advancement`

- `player: player`
- `advancement: identifier`

### variant `happening`

- `item-crafted(crafted)` — A player took the result of a crafting grid, a furnace, a stonecutter, a smithing table or a trade.
- `item-picked-up(picked-up)` — A player is about to pick up an item. Cancellable: it stays on the ground.
- `item-dropped(dropped)` — A player throws an item out of the hand or the inventory. Cancellable: it goes back. What falls out at death does not count.
- `item-consumed(consumed)` — A player finished eating or drinking.
- `equipment-changed(equipment-change)` — What a player or a mob holds or wears is another item now. A change of the count, the damage or the charge does not count, unless the mod asked for it with `watch-equipment-stacks` (API 0.4.191).
- `explosion(explosion)` — Something is about to explode. Cancellable; `amount` sets the power.
- `blast(blast)` — An explosion found the blocks it breaks, before it does. `spare` keeps some of them, `cancel` keeps all; entities are hurt all the same.
- `projectile-hit(projectile-hit)` — An arrow, a snowball or anything else shot or thrown hit something.
- `experience-gained(experience)` — A player is about to gain experience from orbs. Cancellable; `amount` changes it.
- `advancement-done(advancement)` — A player completed an advancement.

### enum `happening-kind`

- `item-crafted`
- `item-picked-up`
- `item-dropped`
- `item-consumed`
- `equipment-changed`
- `explosion`
- `blast`
- `projectile-hit`
- `experience-gained`
- `advancement-done`

### variant `verdict`

- `pass`
- `cancel` — Stop it, where the kind can be cancelled; later mods do not hear of it.
- `amount(f32)` — `explosion`: the power. `experience-gained`: the points. Later mods see it.
- `spare(list<block-pos>)` — `blast`: these blocks stay. Later mods do not see them in the list.

### `watch: func(kinds: list<happening-kind>)`

Adds kinds the mod hears of. Valid only during `init`.

### `watch-filtered: func(kind: happening-kind, filter: filter)`

Adds a kind the mod hears of only when the filter matches: `items` is the item (for `equipment-changed` the one before or after), `entities` is the wearer, the source of the explosion or the projectile, `blocks` never matches. Valid only during `init`.

### `watch-equipment-stacks: func(wear: bool)`

After it (API 0.4.191) `equipment-changed`, as the mod watches it, also comes when a slot holds another stack of the same item: other components or another count, as the game compares the stacks of the equipment (`equipmentHasChanged`). With `wear` false a change of the damage alone does not count. A change the mod itself makes in the call that hears of it does not come back to it. Valid only during `init`.

## Интерфейс `happening-handler`

An optional export: hears what the mod watches with `happenings`. Since 0.4.8.

### `happened: func(happening: happening) -> verdict`

## Интерфейс `motion-handler`

An optional export, on the server: hears how players jump and land (API 0.4.179), where a mod for Forge or NeoForge hears `LivingJumpEvent` and `LivingFallEvent`. A mod that exports it is built for the world `motion-mod`. Every mod that exports it hears it, in load order.

### record `jump`

A press of the jump key.

- `player: player`
- `on-ground: bool` — It stands on the ground, as its client last said.
- `air-jump: option<u32>` — A jump in the air of `game.set-air-jumps` came of the press: which one since the player last stood, from 1. None for any other press.

### record `landing`

A fall that ends.

- `player: player`
- `distance: f32` — Blocks it fell, as the block it lands on counts them: a bed or hay counts less.
- `sneaking: bool` — It sneaks.

### `jumped: func(jump: jump)`

The jump key of a player went down: the bit of the game's own `player_input`, so the game's clients tell it too. On the ground the client jumps by itself; in the air nothing more comes of it unless a mod gives jumps there (`game.set-air-jumps`) or pushes the player itself (`entities.set-velocity`, which the client feels a moment later).

### `landed: func(landing: landing) -> f32`

A player lands after a fall, before the fall hurts it, small falls too; not in water and not on what catches a fall. The answer multiplies the damage of the fall: 1 leaves it, 0 spares the player, 0.5 halves it. The answers of all mods multiply; one that is no number counts as 1.

## Интерфейс `data-reload-handler`

An optional export: hears that the data packs were loaded again (`/reload`), so that recipes, tags, loot tables and functions may be others now. A mod that exports it is built for the world `data-reload-mod`. Since API 0.4.110 on the server; since API 0.4.179 also on the client, when the server's files of `pack-files` and the recipes of the mod's kinds (`recipes`) came: after joining and after every `/reload`.

### `data-reloaded: func()`

The data packs are loaded again: what the mod read of recipes and tags may be old. A mod that has spent its time for the tick, or that asked for `/reload` itself, hears it as the next tick begins (API 0.4.229).

## Интерфейс `resource-reload-handler`

An optional export, on the client: hears that the resource packs were loaded again (the player chose others, or pressed F3+T), or that the server's mods sent theirs, so that what the mod read with `resource-files` may be old (API 0.4.179). A mod that exports it is built for the world `resource-reload-mod`.

### `resources-reloaded: func()`

As `data-reloaded`, for the resource packs.

## Интерфейс `loot-handler`

Optional, on the server (API 0.4.179): loot by code, as the global loot modifiers, loot functions, conditions and entries of a Forge or NeoForge mod and its `LivingDropsEvent` do. The world `loot-mod`. A table of any pack names code by `<mod>:<name>`: the mod with that id answers, the one of its namespace: an object `{"type": "tachyon:code", "code": "<mod>:<name>", ...}` where a table has a function (`modifier`), a condition (`condition`), an entry (with `weight`, `quality`, `condition` and `modifier` as any entry), and as a modifier of `loot_modifiers/` (with its `conditions`). A type of a function, condition, entry or modifier that the game does not know, in the namespace of a mod that runs on the server (`tconstruct:add_tool_data` with a mod `tconstruct`), is the same as `tachyon:code` with that type as `code`: the tables of a ported mod run as they are written. Any other unknown type is an error, and the table is not loaded, as in the game. Where the mod has no loot code, a function leaves the stack, a condition fails, an entry and a modifier give nothing more. `function`, `condition`, `entry` and `modify` run in the middle of the roll: calls of the API find nothing and change nothing there, all they need comes with the call; only `registries` answer (API 0.4.191), so that the code can look up tags. `mob-drops` hears the mods one after another in load order, each with what the one before left, and may call the API.

### record `loot-entity`

An entity a roll knows.

- `uuid: option<string>` — None for what was never in the world, as the mob of `/loot ... kill` is not.
- `kind: identifier`
- `position: vec3`

### record `loot-context`

What a roll of a loot table knows (its loot context).

- `table: option<identifier>` — The table rolled at the top, `minecraft:entities/zombie`; none for a table written inline.
- `dimension: identifier`
- `origin: option<vec3>` — Where: the middle of the broken block, the place of the death, the chest.
- `this-entity: option<loot-entity>` — What the loot is of (`this_entity`): the mob that died, the player who broke the block or opened the chest.
- `attacker: option<loot-entity>` — Who is to blame for the death (`attacking_entity`), and what struck (`direct_attacking_entity`): the arrow, the thrown tool.
- `direct: option<loot-entity>`
- `killer-player: option<loot-entity>` — The player who killed (`last_damage_player`).
- `damage-type: option<identifier>` — The damage type of the death.
- `tool: option<item-stack>` — The tool: what broke the block (`tool`), or what killed: the stack a projectile carried (`projectiles.carried-by`), else the main hand of the attacker.
- `block: option<string>` — The state of the broken block, `minecraft:oak_log[axis=y]`.
- `luck: f32`
- `seed: u64` — A number from the random of the roll, other for each call, for what the code draws.

### record `loot-call`

One piece of code in a table or a modifier.

- `code: string` — `<name>` of `<mod>:<name>`.
- `settings: string` — The whole object of the function, condition, entry or modifier as JSON, for its fields.
- `context: loot-context`

### `function: func(call: loot-call, stack: item-stack) -> item-stack`

What a function makes of a stack. The count may change; air takes the stack away.

### `condition: func(call: loot-call) -> bool`

Whether a condition holds.

### `entry: func(call: loot-call) -> list<item-stack>`

The stacks an entry gives, at most 64, before its `modifier`.

### `modify: func(call: loot-call, stacks: list<item-stack>) -> option<list<item-stack>>`

What a modifier of `loot_modifiers/` makes of the stacks of a table, after those before it in the list, its conditions met: at most 256; none leaves them.

### record `mob-loot`

A mob died and is about to drop `drops` (`LivingDropsEvent`).

- `victim: entity`
- `cause: string` — The damage type of the death.
- `attacker: option<entity>`
- `direct: option<entity>` — What struck last: the arrow, the thrown tool.
- `weapon: option<item-stack>` — What killed: the stack the projectile carried, else the main hand of the attacker.
- `by-player: bool` — A player killed it, or hurt it in the last 5 seconds.
- `drops: list<item-stack>` — Its loot, what it held and wore and what it ate up, as the game would drop them.

### `mob-drops: func(death: mob-loot) -> option<list<item-stack>>`

What a mob that died drops instead of `death.drops`, at most 256 stacks; none leaves it.

## Интерфейс `damage-handler`

Optional, on the server (API 0.4.179): every hit before it is dealt, with more than `entity-damage` says of it and a say about more of it, as `LivingHurtEvent`, `LivingKnockBackEvent` and `CriticalHitEvent` of Forge do. The world `damage-mod`. Asked where `entity-damage` is (of players too), after the mods that subscribed to that event, one mod after another in load order; each sees what the one before left. While a mod has it, mobs wait for the answer as they do for `entity-damage`. Hits that would do nothing are not asked about.

### record `damage-blow`

A hit about to be dealt.

- `victim: entity`
- `amount: f32` — Half hearts, before armour, shields and the difficulty.
- `cause: string` — Damage type, `minecraft:player_attack`, `minecraft:arrow`...
- `attacker: option<entity>` — Who is to blame.
- `direct: option<entity>` — What struck: the projectile, the thrown tool, the falling block; the attacker itself for a blow by hand; none without one.
- `critical: bool` — A critical blow of a player: one in a fall, which the game made stronger by half.
- `knockback: f32` — How hard the hit pushes, times what the game gives it: 1 unless a mod before changed it.

### record `blow-change`

What a hit becomes.

- `amount: f32` — The damage instead. 0 for a hit with damage on a player still lands (API 0.4.201), as one whose `LivingHurtEvent` a Forge mod set to 0: red, with its sound, its push and the time it is spared after it, without damage or wear; `cancel` takes it away.
- `knockback: f32` — The push of the hit times the game's, 0 to 16: 0 none, 2 twice as far. Both the push every hit gives and that of a blow by hand (its knockback and sprinting); of a hit that waited for the mods (of a mob, a projectile) the push of the hit itself.
- `critical: bool` — A player's blow by hand shows as critical, with its particles and sound, and does not sweep; the damage is `amount` all the same. Other hits keep what they were.

### variant `blow-answer`

- `pass` — As it is.
- `cancel` — No hit: as `cancel` of `entity-damage`. Later mods do not hear of it.
- `change(blow-change)`

### `damage: func(blow: damage-blow) -> blow-answer`

## Интерфейс `hurt-handler`

Optional, on the server (API 0.4.190): what a hit does to the health of something living, after armour, as `LivingDamageEvent` of Forge and the hit hooks of Tinkers' Construct that come after the blow. The world `hurt-mod`. Asked one mod after another in load order, in the same tick as the hit. While a mod has it, hits on the living wait for the mods as for `damage-handler`.

### record `hurt-hit`

What a hit is about to take off the health.

- `victim: entity`
- `amount: f32` — Half hearts the health is to lose, after a raised shield (API 0.4.191), armour, enchantments, resistance and what the absorption took; what the game counted for this hit before the mods.
- `absorbed: f32` — Half hearts of it absorption took already.
- `cause: string` — Damage type, `minecraft:player_attack`, `minecraft:arrow`...
- `attacker: option<entity>`
- `direct: option<entity>`

### `hurt: func(hit: hurt-hit) -> f32`

What the health loses instead, 0 nothing; later mods see it. Asked before the health changes: a blow that would kill does not when a mod takes it down.

### record `dealt-hit`

A hit that was dealt, in the tick of the hit, after its push and its sounds.

- `victim: entity`
- `amount: f32` — The damage of the hit, before armour, as `damage-handler` left it.
- `taken: f32` — What the health lost.
- `absorbed: f32` — What absorption took.
- `cause: string`
- `attacker: option<entity>`
- `direct: option<entity>`
- `landed: bool` — The hit counted (it was not shrugged off, a shield did not stop all of it).
- `killed: bool` — It died of it.

### `dealt: func(hit: dealt-hit)`

## Интерфейс `entity-hit-handler`

Optional, on the server (API 0.4.244): a player hits an entity by hand, as `AttackEntityEvent` of NeoForge and `AttackEntityCallback` of Fabric. The world `entity-hit-mod`. Asked at the very start of the blow, whether it will do any damage or not: also of whom nothing hurts, in creative mode, and of what is not alive. Whom a sweep strikes besides is not asked about, nor what machines and `entities.strike` hit.

### record `entity-hit`

- `attacker: player`
- `target: entity` — Whom the click was for; of a part of a dragon the whole.
- `weapon: item-stack` — What the attacker holds in the main hand.
- `strength: f32` — How far the arm has recovered from its last blow, 0 to 1 (`getAttackStrengthScale(0.5)`): the game counts a blow beyond 0.9 as one of full strength.

### `hit: func(hit: entity-hit) -> bool`

True takes the blow: nothing more comes of it, and the mods after this one are not asked. False lets the game go on. Mods are asked in load order.

## Интерфейс `sleep-handler`

Optional, on the server (API 0.4.266): players lie down and get up, as `PlayerSleepInBedEvent` and `PlayerWakeUpEvent` of Forge. The world `sleep-mod`.

### record `bedtime`

A click on a bed: one of the game, or a block of a mod with `[blocks.bed]`.

- `player: player`
- `dimension: identifier`
- `pos: block-pos` — The head of the bed.
- `block: identifier`
- `dark: bool` — It is dark enough to sleep: night or a thunderstorm.

### record `bed-ways`

How a player sleeps whom a mod lets sleep.

- `until: option<u32>` — The time of day the clock goes on to once enough players sleep, 0 to 23999: 13000 after a day in a coffin. None: the morning, as after any night. Asked of the sleepers only when all of them have one; the nearest counts.
- `monsters: bool` — Monsters near the bed do not matter.

### variant `bed-answer`

- `pass` — The mods after this one are asked, then the game's own rules.
- `refuse(option<text>)` — They stay up; the text, if any, shows over the hotbar. The bed does not set their spawn.
- `sleep(bed-ways)` — They sleep at any time of day and in every dimension, and nothing blows up. A bed that is taken, too far away or with a block over it still refuses. Its rule for the spawn stays as it is.

### record `waking`

- `player: player`
- `dimension: identifier`
- `pos: block-pos` — The head of the bed, which may be gone.
- `block: identifier` — What is there now.
- `rested: bool` — They had slept the whole 100 ticks.
- `slept-through: bool` — The clock went on for them: enough players slept. The time is the new one already.

### `lies-down: func(bed: bedtime) -> bed-answer`

Asked before anything else, also before a bed blows up in the Nether; not of who is dead or asleep. The first answer that is not `pass` holds, in load order.

### `woke: func(waking: waking)`

They are up again, beside the bed: by themselves, by a blow, in the morning, on leaving the game.

## Интерфейс `spared-handler`

Optional, on the server (API 0.4.239): hits that do nothing to a player only because they are in creative mode. The game drops them before anybody hears of them, `event.entity-damage` and the handlers above too; armour of a mod whose own shield is spent in creative mode as well needs them, as `LivingAttackEvent` of Forge 1.7.10 told of them. The world `spared-mod`. Told, not asked: the hit does nothing whatever the mods do.

### record `spared-hit`

A hit that would have been dealt to the player in survival mode.

- `victim: entity` — The player.
- `amount: f32` — Half hearts, before armour, shields and the difficulty.
- `cause: string` — Damage type, `minecraft:player_attack`, `minecraft:arrow`...
- `attacker: option<entity>` — Who is to blame.
- `direct: option<entity>` — What struck: the projectile, the thrown tool, the falling block; the attacker itself for a blow by hand; none without one.

### `spared: func(hit: spared-hit)`

Mods hear of it one after another in load order, in the tick of the hit. Nothing spares the player after a hit that did nothing: what hurts all the time (a cactus, lava) is told every tick, and a mod that counts hits as the game does keeps the time itself. Not told of what the player would not have felt in survival mode either (fire with Fire Resistance, a hit the difficulty or a game rule takes away) and of what the game never deals in creative mode (falls, drowning, falling anvils). A raised shield of the game is not weighed: a hit it would have stopped is told as well.

## Интерфейс `impact-handler`

Optional, on the server (API 0.4.179): an arrow, a trident or a projectile of `[[projectiles]]` is about to hit somebody, before any damage, as `ProjectileImpactEvent` of Forge and the hit hooks of the modifiers of Tinkers' Construct. The world `impact-mod`. While a mod has it, such a projectile stops at whom it struck, the mods are asked one after another in load order, and the hit, if any, comes in the same tick, before the next entity moves, with the speed it came with; `happenings` `projectile-hit` follows it as ever. Other shots (snowballs, potions, fireballs) and hits on blocks are not asked about here: `shot-handler` (API 0.4.180) hears them all, and a mod with both is asked through that one only.

### record `shot-impact`

- `projectile: entity`
- `owner: option<entity>` — Who shot or threw it.
- `point: vec3`
- `target: entity` — Whom it is about to hit.
- `carried: option<item-stack>` — The stack it carries, as `projectiles.carried-by` says.
- `damage: option<f32>` — The damage a mod before gave the hit; none: its own.

### variant `impact-answer`

- `hit` — It hits.
- `through` — It flies on through them as if nobody were there and does not hit them again. Later mods do not hear of it.
- `damage(f32)` — It hits with this damage instead of its own (of an arrow its speed and enchantments are counted in). Later mods see it in `damage`.
- `reflect(option<vec3>)` — It does not hit and flies off with this velocity in blocks a tick, or back the way it came with none; whom it struck is its shooter from now on, as a shield of Tinkers' Construct with Reflecting does. Later mods do not hear of it.

### `impact: func(impact: shot-impact) -> impact-answer`

## Интерфейс `dig-progress-handler`

Optional, on the server (API 0.4.179): players start and stop digging blocks, for the cracks of a tool that digs an area around the block (`entities.digging` says how far it is, `world.set-cracks` shows cracks). The world `dig-progress-mod`. Mods hear of it in load order.

### record `dig-change`

- `player: player`
- `dimension: identifier`
- `pos: block-pos`
- `face: direction` — The side the player hits.
- `started: bool` — It starts; false: it stops, because the block broke, the player let go or turned to another block (which starts anew).

### `dig-changed: func(change: dig-change)`

## Интерфейс `shot-handler`

Optional, on the server (API 0.4.180): any projectile about to hit somebody or a block, before it does anything there, as `ProjectileImpactEvent` of Forge, which every projectile raises: arrows, tridents and projectiles of `[[projectiles]]`, snowballs, eggs, ender pearls, bottles o' enchanting, thrown potions, fireballs large and small, wither skulls, dragon fireballs, wind charges, shulker bullets, llama spit, fishing bobbers and firework rockets. The world `shot-mod`. While a mod has it, a projectile stops at what it struck, the mods are asked one after another in load order, and what they say is done in the same tick, before the next entity moves, with the speed it came with; shulker bullets, llama spit, bobbers and rockets, which fly their whole tick on, stay where it left them. `happenings` `projectile-hit` follows a hit as ever. A mod that has `impact-handler` too is asked through this one only. The world border is no block: a projectile it stops is not asked about.

### record `struck-block`

The block a projectile is about to hit.

- `pos: block-pos`
- `face: direction` — The side it hits.
- `block: string` — Its state, `minecraft:oak_log[axis=y]`.

### variant `shot-target`

What it is about to hit.

- `entity(entity)`
- `block(struck-block)`

### record `shot-hit`

- `projectile: entity`
- `owner: option<entity>` — Who shot or threw it.
- `point: vec3` — Where it meets what it struck.
- `velocity: vec3` — Blocks a tick it comes with.
- `target: shot-target`
- `carried: option<item-stack>` — The stack it carries, as `projectiles.carried-by` says.
- `damage: option<f32>` — The damage a mod before gave a hit on somebody; none: its own.

### variant `shot-answer`

- `hit` — It hits.
- `through` — It flies on as if what it struck were not there and does not hit it again: through somebody, through a block. Later mods do not hear of it.
- `damage(f32)` — Of a hit on somebody: it hits with this damage instead of its own (of an arrow its speed and enchantments are counted in). Thrown potions, dragon fireballs, fishing bobbers and rockets hurt nobody by their hit itself: for them, and for a block, it is `hit`. Later mods see it in `damage`.
- `reflect(option<vec3>)` — It does not hit and flies off with this velocity in blocks a tick. With none it flies back the way it came off somebody, and off a block as a ball bounces, the side it struck turned back. Whom it struck is its shooter from now on, as a shield of Tinkers' Construct with Reflecting does; off a block its shooter stays. Later mods do not hear of it.
- `stop` — It is gone where it is without hitting, and nothing of its hit happens, as Forge's `STOP_AT_CURRENT_NO_DAMAGE`. A stack of `projectiles.shoot-carrying` with `pickup` falls there as an item. Later mods do not hear of it.

### `hit: func(hit: shot-hit) -> shot-answer`

## Интерфейс `teleport-handler`

Optional, on the server (API 0.4.180): an entity is about to be moved elsewhere at once, as `EntityTeleportEvent` of Forge and its kinds (`EnderEntity`, `EnderPearl`, `ChorusFruit`, `TeleportCommand`, `SpreadPlayersCommand`) and the Enderference of Tinkers' Construct need it. The world `teleport-mod`. Mods are asked one after another in load order; each sees the place the one before left. An enderman, a shulker and a mob that ate chorus fruit find their place in their own tick and go there when the mods have answered, before the next entity moves. A place one does not go to is a failed try, as in the game with Forge (API 0.4.182): an enderman a projectile or a thrown potion struck has 64 tries, a shulker 5, chorus fruit 16, and the mods hear of the place each next try finds, in the order and with the random numbers of the game, until one goes or the tries are over; chorus fruit a mod cancelled tries no other place. An effect with `stops_teleports` keeps the entity where it is before any mod is asked. Portals and end gateways are asked about by `portal-handler` (API 0.4.182), not here.

### enum `teleport-cause`

- `enderman` — An enderman goes away: by itself, out of water, from a projectile.
- `shulker` — A shulker moves to another block.
- `chorus-fruit` — It ate chorus fruit, or another item with `teleport_randomly`.
- `ender-pearl` — Its ender pearl landed.
- `command` — `/teleport`, `/tp`.
- `spread-players` — `/spreadplayers`.
- `by-mod` — `entities.teleport` of a mod; the mod that moves it is not asked.

### record `teleporting`

- `entity: entity` — As it is now: its dimension and position are where it leaves.
- `cause: teleport-cause`
- `dimension: identifier` — Where it is to go.
- `to: vec3`

### variant `teleport-answer`

- `pass` — It goes.
- `cancel` — It stays where it is. A command counts it as moved, `entities.teleport` returns false, a player whose pearl landed is neither hurt nor followed by an endermite, and chorus fruit tries no other place. Later mods do not hear of it.
- `target(vec3)` — It goes to this place in `dimension` instead. An enderman, a shulker and the eater of chorus fruit take it as they take their own: they need ground under them and room for the body, or the try fails and the next one is asked about. Later mods see it in `to`.

### `teleport: func(teleporting: teleporting) -> teleport-answer`

## Интерфейс `portal-handler`

Optional, on the server (API 0.4.182): an entity is about to go through a portal, as `EntityTravelToDimensionEvent` of Forge and NeoForge needs it, and more: a mod may send it elsewhere. A nether portal, an end portal into the End and out of it, an end gateway (to the outer islands and back, or where its exit is) and a portal of a mod (`[[portals]]` of `mod.toml`). The world `portal-mod`. Mods are asked one after another in load order; each sees the place the one before left. They hear of a trip when its end is known: the portal on the other side is found or built, the platform of the End is made, the gateway knows its exit and has built it. A player in a nether portal is asked about at the end of the tick its wait is over, a player in a gateway or an end portal and every other entity when it goes. What rides goes along with what it rides, and only that is asked about. The first time a player leaves the End, `to` is where they would come back now (their respawn point, or the world spawn), and the credits come before the trip.

### enum `portal-kind`

- `nether-portal` — A nether portal.
- `end-portal` — An end portal: into the End, or out of it home.
- `end-gateway` — An end gateway.
- `mod-portal` — A portal of a mod (`[[portals]]`).

### record `portal-trip`

- `entity: entity` — As it is now: its dimension and position are where it leaves.
- `kind: portal-kind`
- `portal: block-pos` — The portal block it went in by.
- `block: identifier` — That block: `minecraft:nether_portal`, `minecraft:end_portal`, `minecraft:end_gateway` or the block of the mod's portal.
- `dimension: identifier` — Where it is to go.
- `to: vec3`

### record `portal-exit`

A place in a dimension.

- `dimension: identifier`
- `to: vec3`

### variant `portal-answer`

- `pass` — It goes.
- `cancel` — It stays where it is, as when a portal leads nowhere in the game: the portal's cooldown runs as after a trip, and what the way built stays. A player who leaves the End the first time sees no credits. Later mods do not hear of it.
- `target(portal-exit)` — It goes to this place instead, as it is: nothing is looked for or built there. In its own dimension it is moved there, into another it travels as through a portal. A dimension the server does not have, or a place out of the reach of `/teleport`, leaves the one before. Later mods see it in `dimension` and `to`.

### `portal: func(trip: portal-trip) -> portal-answer`

## Интерфейс `events-next`

Additional event hooks (API 0.4.270). Export `event-next-handler` to receive them.

### variant `event`

- `entity-landed(landing-event)` — Before fall damage. Cancel to suppress the landing's damage (API 0.4.270).
- `entity-healed(healing-event)` — Reports a positive healing attempt, including at full health. Server only (API 0.4.270).
- `player-tick-pre(player)` — Server player tick before effects tick and hunger updates (API 0.4.270).
- `mob-grief(mob-grief-event)` — Sent by `world.may-mob-grief`. Cancel to deny (API 0.4.270).
- `village-siege(siege-event)` — Before a zombie siege starts. Cancel to deny this setup attempt (API 0.4.270).
- `experience-orb-pickup(orb-pickup-event)` — Before the pickup cooldown, Mending and experience gain. Cancel to leave the orb (API 0.4.270).
- `item-tooltip-left(item-tooltip)` — The last item tooltip disappeared or now describes a different stack. Client only (API 0.4.270).
- `natural-spawn(natural-spawn-event)` — Natural spawning only, excluding spawners, patrols, raids and sieges. Cancel to leave the candidate out of the world (API 0.4.270). Use the event data and mod state. Live world calls are unavailable during this decision. Deferred actions run after the pass.
- `profile-resolved(profile-reply)` — The background `logins.resolve-profile` request finished (API 0.4.270). Always delivered to its requesting server mod only.
- `item-pickup-completed(item-pickup-result)` — A mod finished moving a drop using `lying.report-item-pickup`. Server only (API 0.4.270).
- `falling-block-landed(falling-block-landing)` — A falling block was placed and its block-entity data was applied. Server only (API 0.4.270).
- `falling-block-hit(falling-block-hit-event)` — An opted-in falling block crossed a new target. For spell or impact logic (API 0.4.270).
- `enderman-gaze-masked(masked-gaze-event)` — An active `enderman_mask` effect hid a direct stare tested by the enderman's AI. Server only (API 0.4.270).
- `snow-walk-checked(snow-walk-check)` — Server collision testing asked for an active `snow_walk` effect at a powder snow block (API 0.4.270).
- `structure-search-finished(structure-search-reply)` — A background `world.request-structure-search` finished. Always delivered to its requesting server mod only (API 0.4.270).

### enum `event-kind`

- `entity-landed`
- `entity-healed`
- `player-tick-pre`
- `mob-grief`
- `village-siege`
- `experience-orb-pickup`
- `item-tooltip-left`
- `natural-spawn`
- `item-pickup-completed`
- `falling-block-landed`
- `falling-block-hit`
- `enderman-gaze-masked`
- `snow-walk-checked`

### variant `outcome`

- `pass` — Let the game continue as usual.
- `cancel` — Stop the action for an event documented as cancellable.
- `set-griefing(bool)` — `mob-grief`: override the current answer. Later mods see the new answer (API 0.4.270).

### `subscribe: func(kinds: list<event-kind>)`

Subscribes during init. Replies to requests arrive without a subscription.

### `subscribe-filtered: func(kind: event-kind, filter: filter)`

Subscribes to events matching these filters. Valid only during init.

### `refilter: func(kind: event-kind, filters: list<filter>) -> bool`

Replaces the filters for an event with an existing filtered subscription.

## Интерфейс `event-next-handler`

Receives the events of `events-next` (API 0.4.270).

### `handle: func(event: event) -> outcome`

## Интерфейс `block-handler`

Random ticks of the blocks a mod declared with `random_ticks = true` in `[[blocks]]`, and of its fluids with `flows` that have it in `[[fluids]]` (API 0.4.193); and the ticks the mod asked for with `world.schedule-tick` (API 0.4.232). Optional: a mod that exports it is built for the world `block-mod`. The game picks blocks for random ticks as it always does (`random_tick_speed` in each section of the chunks near players); the block it is `like` does what it does with them, and the mod hears of them besides: those of one game tick in one call during the next. At most 4096 a tick for all mods together; a mod that does not answer in time misses them, as a block misses a random tick. Since 0.4.78.

### record `random-tick`

A block of the mod that got a random tick, or the one asked for.

- `dimension: identifier`
- `pos: block-pos`
- `state: string` — Its state now, after what the block it is like did; of a block with `hears_gone` (API 0.4.244) that another replaced, the state it had: `world.get-block` then answers another block. That of a fluid has its `level`: 0 for a source and for a full block of a `finite` one, of which 1 to 7 is one to seven parts of eight less.

### `random-ticks: func(ticks: list<random-tick>)`

The mod's blocks that got such a tick in this game tick, at most 1024 at a time; one may be there twice. The mod changes the world with `world`.

## Интерфейс `tree-handler`

Makes the trees of the mod's saplings: of those with `tachyon:code` among the `trees` or `big` of `[blocks.grows]` (API 0.4.178), where a feature in a file cannot say the shape. Optional: a mod that exports it is built for the world `tree-mod`. On the server: a sapling that is to become a tree, by a random tick or by bone meal, is told to its mod at the start of the next tick if it still stands. A mod that is over its time for the tick misses it. The sapling then stays, as it does when the tree does not fit, and asks again when the next random tick or bone meal would make a tree of it.

### record `tree-growth`

A sapling that is to become a tree.

- `dimension: identifier`
- `pos: block-pos` — Where it stands; of four in a square the one with the least `x` and `z`.
- `block: string` — Its state: `garden:topiary_sapling[stage=1]`.
- `big: bool` — Four in a square grow together (`big`), and all four go when the tree comes.
- `seed: s64` — Another number each time, for the random of the tree.

### `grow: func(growth: tree-growth) -> option<list<block-change>>`

The blocks of the tree at their places in the world, each written as for `world.set-block`, data of a block entity too, at most 32768; none when the tree does not fit. They stand as they are written, whatever their order (API 0.4.181): what holds on to another block of the tree may come before it, but for fire and rails, which look at the block below them as they come. What is at these places goes, whatever it is, so look first (`world.get-blocks`) that only air, leaves and what gives way is. The saplings still stand while the mod looks, all four with `big`, and do not give way: leave their places out, they go by themselves when the tree comes. Leaves learn how far the nearest log is: those within six steps of one, from leaf to leaf, stay, and those farther away decay as any leaves do, unless they are `persistent=true`. A tree with a block outside the world or the loaded chunks, or one nobody knows, does not come.

## Интерфейс `dig-handler`

Hears how players dig: what a block they broke leaves and how much what they hold or wear wears. On the server; mods hear it one after the other in load order, and each sees what the one before left. A mod that is in the middle of another call, or over its time for the tick, misses it. Since 0.4.79.

### record `broken-block`

A block a player broke by digging it out (or by `world.break-as`), before what it leaves falls. Explosions, machines and `world.break-block` do not count.

- `player: string` — The player's UUID.
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state as it was, `minecraft:oak_log[axis=y]`, or a mod's block id.
- `tool: item-stack` — What the player held in the main hand.
- `drops: list<item-stack>` — What is to fall, as the loot table rolled it; empty when the tool was wrong.

### record `wearing`

Something a player holds or wears is about to lose durability.

- `player: string` — The player's UUID.
- `item: item-stack`
- `amount: u32` — The points it is to lose, with Unbreaking already counted; at least 1.

### `drops: func(block: broken-block) -> option<list<item-stack>>`

What falls instead, at most 64 stacks; `none` leaves what was there.

### `wear: func(wearing: wearing) -> u32`

The points it loses instead: the same `amount` changes nothing, 0 spares it.

## Интерфейс `harvest-handler`

Optional, on the server (API 0.4.190): enchantments a player's things lend the tool for the loot of a block they break, and the experience that drops for players, as `HarvestEnchantmentsModifierHook` of Tinkers' Construct and `BreakEvent.setExpToDrop` and `LivingExperienceDropEvent` of Forge. The world `harvest-mod`. Mods hear it one after another in load order; each sees what the one before left.

### record `harvest`

A block a player is about to break, before its loot is rolled.

- `player: string` — The player's UUID.
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state, `minecraft:diamond_ore`, or a mod's block id.
- `tool: item-stack` — What the player holds in the main hand.

### `enchantments: func(harvest: harvest) -> list<tuple<identifier, u32>>`

Enchantments that count as on the tool for this block's loot and experience, on top of what it has: a level higher than its own takes its place. At most 16.

### record `experience-drop`

Experience about to drop for a player.

- `player: string` — The player's UUID: who broke the block or killed the mob.
- `dimension: identifier`
- `position: vec3`
- `block: option<string>` — The block that was broken, as in `harvest`.
- `victim: option<entity>` — The mob that died.
- `amount: u32` — The points, after enchantments.

### `experience: func(drop: experience-drop) -> u32`

The points that drop instead: the same `amount` changes nothing, 0 none.

## Интерфейс `looting-handler`

Optional, on the server (API 0.4.194): how much the enchantment Looting counts for what a mob leaves, as `LootingLevelEvent` of Forge: for the counts and chances of its loot table and for what it wore. The world `looting-mod`. Asked once a death that a living thing caused, before anything is rolled; mods hear it one after another in load order.

### record `kill`

- `killer: entity` — Who caused the death, a player or a mob.
- `victim: entity`
- `cause: identifier` — The damage type, `minecraft:player_attack`.
- `direct: option<entity>` — What dealt it, when it is not the killer: an arrow.
- `weapon: item-stack` — What the killer has in the main hand.
- `level: u32` — The level of Looting it has by its enchantments, or what the mod before said.

### `looting: func(kill: kill) -> u32`

The level that counts; the same `level` changes nothing.

## Интерфейс `pickup-handler`

Hears what players pick up, before it goes into the inventory: the mod takes what it wants of a stack and keeps it itself, as a backpack does. On the server; mods are asked one after the other in load order, each about what the one before left, and also when the inventory has no room. Only stacks on the ground, not arrows or tridents. A mod that is in the middle of another call, or over its time for the tick, is not asked. Since 0.4.83.

### record `pickup`

A stack on the ground that a player touches.

- `player: string` — The player's UUID.
- `item: item-stack` — What lies there; `count` is how many are left to take.
- `entity: string` — The UUID of the item on the ground.

### `take: func(pickup: pickup) -> u32`

How many of them the mod takes, 0 to `item.count`: they leave the ground, and the mod keeps them where it likes (in the contents of a bag). What is left goes into the inventory as usual, or stays on the ground.

## Интерфейс `hands-handler`

What the hands of players just did (API 0.4.230), as the wireless terminals of AE2 keep the hand full from their network: a mod may say how many of the stack are there from now on. On the server, for players in survival and adventure; only stacks with something in them. A mod that is in the middle of another call, or over its time for the tick, is not asked. The world `hands-mod`.

### enum `hand-moment`

When it is.

- `before-block` — A click on a block, after the mods let it through and before the block and the item have their turn (`RightClickBlock` of NeoForge).
- `after-block` — The same click, when all is done.
- `before-entity` — A click on an entity, before it has its turn (`EntityInteract`).
- `finished` — Food or a drink is used up (`LivingEntityUseItemEvent.Finish`): `item` is the stack as it was before, `left` what is in the hand now.
- `dropped` — Some of the stack was dropped with the drop key.
- `nocks` — A bow is drawn: the stack its arrow will come from (`ArrowNockEvent`).
- `looses` — The string is let go, before the arrow leaves its stack (`ArrowLooseEvent`).

### record `hand-use`

- `player: string` — The player's UUID.
- `moment: hand-moment`
- `slot: u32` — The slot of the player's inventory, as in `inventory`: 0 to 8 is the hotbar, 40 the second hand. Arrows may lie anywhere.
- `item: item-stack`
- `left: item-stack` — What is there now: the same stack, except after `finished`.

### `spent: func(used: hand-use) -> option<u32>`

How many of `item` are in the slot from now on, 0 to a stack; `none` changes nothing. The mod takes what is added from somewhere, and keeps what is taken off. Not when something else is in the slot by now. The first mod that says a number is the only one.

### `not-carried: func(player: string, item: item-stack)`

The player picked a block or an entity with the middle button and does not carry its item: the game does nothing then. The mod may put the item into the inventory and select its slot.

## Интерфейс `dig-speed-handler`

How fast players dig blocks, as `PlayerEvent.BreakSpeed` of Forge: when a player starts to dig a block, the mods say a factor of the speed. On the server; mods are asked in load order and their factors multiply. The engine gives the player a modifier of the attribute `minecraft:block_break_speed` (`tachyon:dig_speed`, multiplied total) while the digging lasts, so that every client, a vanilla one too, digs at that speed; it is never saved. Players in creative and blocks that never break are not asked about. A mod that is in the middle of another call, or over its time for the tick, is not asked. Since 0.4.96.

### record `dig-start`

A block a player starts to dig.

- `player: string` — The player's UUID.
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state, `minecraft:oak_log[axis=y]`, or a mod's block id.
- `tool: item-stack` — What the player holds in the main hand.

### `factor: func(dig: dig-start) -> f32`

The factor of the speed: 1 leaves it, 2 digs twice as fast, 0.5 half as fast, 0 never breaks it; from 0 to 1024.

## Интерфейс `pick-handler`

Optional, on the server (API 0.4.124): which item the pick-block key gives for the blocks of this mod, as a mod for NeoForge or Fabric overrides `getCloneItemStack`. The world `pick-mod`. The cables and parts of the engine pick as before; of a bus of the mod it is asked first, too, and `none` gives the part or the middle the player looks at (API 0.4.161).

### record `block-pick`

A player picks a block of the mod with the middle mouse button.

- `player: string` — The player's UUID.
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state, `<mod>:<id>[...]`.
- `include-data: bool` — Ctrl is held: in creative mode the game copies what the block holds into the item.

### `picked: func(pick: block-pick) -> option<item-stack>`

The item the player gets, one of it whatever the count says; `none` gives what the game would, the item of the block.

## Интерфейс `block-hit-handler`

Optional, on the server (API 0.4.125): a player hits a block of this mod, the left click that starts digging it, as `Block.attack` of a block of a NeoForge or Fabric mod; in creative mode too. The world `block-hit-mod`. The cables and parts of the engine are not asked.

### record `block-hit`

- `player: string` — The player's UUID.
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state, `<mod>:<id>[...]`.
- `face: direction` — The face the player hits.
- `point: option<vec3>` — Where the crosshair meets the block, from its lower north-western corner, 0 to 1 on each axis; `none` when the server does not see the player look at it.
- `tool: item-stack` — What the player holds in the main hand.

### `hit: func(hit: block-hit) -> bool`

True takes the hit: nothing is dug, and the player's client gets the block again. False lets the game go on, as for any block. Hits on blocks of the game and of other mods come here too for a mod that asked for them in `init` (`world.hear-all-block-hits`, API 0.4.266).

## Интерфейс `bone-meal-handler`

Optional, on the server (API 0.4.244): what bone meal does to blocks of this mod with `bone_meal = true` in `[[blocks]]`, as the `BonemealableBlock` of a NeoForge or Fabric mod. Asked for everything that puts bone meal on a block: players, dispensers, farmers and `world.bone-meal` of other mods. The world `bone-meal-mod`.

### record `feeding`

- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state, `<mod>:<id>[...]`.
- `simulate: bool` — Only the answer is wanted: nothing may change (`isValidBonemealTarget`).
- `chance: bool` — It may be for nothing, as `isBonemealSuccess` says; `false` when code asks: it always grows.

### `feed: func(feeding: feeding) -> bool`

Whether bone meal does something to it here: then one is used up, with its particles, also when chance was against it. Unless `simulate`, the mod changes the blocks itself before it answers.

## Интерфейс `tnt-handler`

What TNT of the mod does when it goes off, in place of an explosion of the game: for its blocks with `code = true` in `[blocks.tnt]` (API 0.4.159). Optional: a mod that exports it is built for the world `tnt-mod`. On the server. Everything that lights TNT of the game lights such a block: redstone, fire, other explosions, flint and steel, dispensers.

### record `lit-tnt`

Lit TNT whose fuse is burnt down. It is gone after the call.

- `uuid: string` — Its UUID, as `world.explode` takes it for the source of a blast.
- `dimension: identifier`
- `position: vec3` — The middle of its bottom.
- `block: identifier` — The block it was: `boom:small_tnt`.
- `owner: option<string>` — The UUID of who lit it, if somebody did.
- `fluid: option<identifier>` — The fluid it is in, by the id of its source, if any. Explosions of the game break no blocks from within water.

### `goes-off: func(tnt: lit-tnt)`

## Интерфейс `touch-handler`

Hears of living things, players among them, that are in the mod's blocks and fluids or stand on them (API 0.4.168): those with `touch = true` in `[[blocks]]` and `[[fluids]]`. Optional: a mod that exports it is built for the world `touch-mod`. On the server: those of one tick in one call for each dimension, at most 1024 at once. Each comes when it touches the first block of a kind, and again every 10 ticks while it stays with that kind; `entered` tells one from the other. A mod that is over its time for the tick misses them. Spectators touch nothing. For things that lie there see `lying` and `machines.watch-items`.

### record `touch`

- `entity: entity`
- `pos: block-pos` — The block: of those of one kind the one nearest to the feet, rather one it is in.
- `block: string` — Its state, `swamp:taint[level=3]`.
- `standing: bool` — It stands on the block and is not in one of that kind.
- `entered: bool` — It did not touch this kind of block in the tick before.

### `touched: func(touches: list<touch>)`

## Интерфейс `note-handler`

Hears the note blocks that play, however they were made to: a click, a hit, redstone (API 0.4.150). Optional: a mod that exports it is built for the world `note-mod`. On the server: those of one game tick in one call at the start of the next, from all dimensions, at most 1024 in each. A mod that is over its time for the tick misses them. For blocks that listen to a tune.

### record `played-note`

- `dimension: identifier`
- `pos: block-pos` — The note block.
- `instrument: string` — Its `instrument`: `harp`, `basedrum`, `bell`, `zombie`, `custom_head`...
- `note: u8` — 0 to 24. Mob heads sound the same at each.

### `played: func(notes: list<played-note>)`

## Интерфейс `rail-handler`

Hears of minecarts on the mod's rails (API 0.4.179): blocks of the mod `like` one of the game's rails. Optional: a mod that exports it is built for the world `rail-mod`. On the server: every minecart that is on such a rail in a game tick, as `onMinecartPass` of Forge has it, those of one tick in one call for each dimension, at most 1024 at once. A mod that is over its time for the tick misses them. For rails that do something to the carts going over them.

### record `rail-pass`

- `cart: entity` — The minecart.
- `pos: block-pos` — The rail it is on.
- `block: string` — Its state, `gadgets:dropper_rail[shape=north_south]`.

### `passed: func(passes: list<rail-pass>)`

## Интерфейс `items`

Items that mods declared and what is in them: the charge, the inventory inside an item, the extra equipment slots, and using an item over time. `index` is a slot as in `inventory`; a stack that is not in a slot has its charge in `item-handler`'s records only. Since 0.4.8.  On the client (API 0.4.244) what only reads answers as on the server: `info`, `canonical`, `tabs-of` and `compostables` for every item, and `charge`, `charge-wide`, `fluid`, `fluid-number`, `contents`, `picture-at`, `value`, `cooldown` and `using` for the client's own player and the slots 0 to 35 and 98 to 103; for anybody else, and outside a world, there is nothing. What changes something is refused or does nothing.

### record `holding`

- `hand: hand`
- `item: item-stack`
- `ticks: u32` — How long the player holds it already.

### `charge: func(owner: owner, index: s32) -> option<u32>`

The charge of the item in a slot; none when the slot holds no item with a charge (`[items.charge]` in `mod.toml`). API 0.4.229: a charge above 4294967295 reads as 4294967295; `charge-wide` gives it in full.

### `set-charge: func(owner: owner, index: s32, charge: u32) -> result<u32, string>`

Sets the charge, at most to the item's `max`; the charge it has now.

### `add-charge: func(owner: owner, index: s32, amount: s32) -> s32`

Adds to the charge, or takes from it when `amount` is negative, as far as it goes: how much it changed, 0 when the slot holds no item with a charge. Works for items of every mod.

### `charge-wide: func(owner: owner, index: s32) -> option<u64>`

The charge of the item in a slot in full (API 0.4.229), for an item whose `max` is above what `charge` gives: up to 2^53 (9007199254740992), the last whole number a double holds exactly. None as for `charge`.

### `set-charge-wide: func(owner: owner, index: s32, charge: u64) -> result<u64, string>`

Sets the charge, at most to the item's `max` (API 0.4.229); the charge it has now.

### `add-charge-wide: func(owner: owner, index: s32, amount: s64) -> s64`

Adds to the charge, or takes from it when `amount` is negative, as far as it goes (API 0.4.229): how much it changed, 0 when the slot holds no item with a charge.

### `distribute-charge: func(player: string, source: s32, targets: list<s32>, limit: u32) -> u32`

API 0.4.204: move up to limit in total from one carried item to others, in order, in one server call. Inventory slots 0..35, 98 (selected), 99 (off hand), 100..103 (armour). API 0.4.263: the source and targets may also be extra equipment slots named by `inventory.slot-index`. At most 64 targets. Counts each physical slot once. Skips the source, stacked items and receivers with portable=false. Each pair obeys extract and receive. Returns the amount actually moved (zero for a bad source, an oversized request or no player).

### `distribute-charge-wide: func(player: string, source: s32, targets: list<s32>, limit: u64) -> u64`

`distribute-charge` with a limit and an answer up to 2^53 (API 0.4.229).

### `wear: func(owner: owner, index: s32, amount: u32) -> option<bool>`

Wears the item in a slot as its use does (API 0.4.158): Unbreaking may spare it, nothing of a player in creative mode wears, and one that bears no more goes with the sound of a breaking item. Whether it broke; none when nothing that wears is there. On the server only. An item with `breaks = false` (API 0.4.179) stays where it is, broken, at its `max_damage`: true when it broke just now, and it wears no further.

### `mend: func(owner: owner, index: s32, amount: u32) -> option<u32>`

Mends the item in a slot by so many points of its wear (API 0.4.232), as Mending does and armour that heals by itself: in place, so what is worn does not sound as if it were put on anew, as it does after `inventory.set`. How much it mended: 0 when it is whole. None when nothing that wears is there. On the server only.

### record `item-fluid`

The fluid inside an item (`[items.fluid]` in `mod.toml`). Since 0.4.50.

- `fluid: identifier` — Empty when there is none.
- `amount: u32` — Millibuckets; a bucket is 1000.
- `capacity: u32` — The most it holds.

### `fluid: func(owner: owner, index: s32) -> option<item-fluid>`

The fluid in the item in a slot; none when the slot holds no item with `[items.fluid]`. Since 0.4.50.

### `set-fluid: func(owner: owner, index: s32, fluid: identifier, amount: u32) -> result<u32, string>`

Puts `amount` of a fluid in it, at most its `capacity`; 0 or an empty id empties it. How much it holds now. Refused for a fluid the item does not take, for one nobody declared and for a stack of more than one. Since 0.4.50.

### `fluid-number: func(owner: owner, index: s32) -> option<s32>`

The fluid in the item in a slot by its number, with its data (API 0.4.180): see `networks.number-of`; 0 when it is empty, none as for `fluid`. `fluid` names it without its data. On the client none for a fluid with data: only the server has its number.

### `set-fluid-number: func(owner: owner, index: s32, fluid: s32, amount: u32) -> result<u32, string>`

As `set-fluid`, with the fluid by its number, its data with it (API 0.4.180). 0 empties it.

### `vessel-fluid: func(stack: item-stack) -> option<s32>`

The fluid a full bucket or bottle holds by its number, with the data its components give it as a tank takes it (API 0.4.182): a bucket of `tconstruct:potion` with `minecraft:potion_contents` is that potion. None for any other stack, and on the client.

### `filled-vessel: func(empty: identifier, fluid: s32) -> option<item-stack>`

The full bucket (`empty` is `minecraft:bucket`) or bottle (`minecraft:glass_bottle`) of a fluid by its number, with the components of its data, as a tank fills it (API 0.4.182). None for a fluid without one, and on the client.

### `vessel-amount: func(stack: item-stack) -> option<u32>`

How much of its fluid a full bucket or bottle holds, in thousandths of a bucket (API 0.4.191): a bucket 1000, a bottle a third of a bucket (333), or what `bottle_amount` of its fluid says. None for any other stack, and on the client.

### record `stack-fluid`

What one item of a stack holds (API 0.4.195).

- `fluid: s32` — The number of the fluid, with its data (`networks.number-of`); 0 for none.
- `amount: u32`
- `capacity: u32` — The most it holds.
- `whole: bool` — It is full or empty and nothing between, as a bucket.

### `fluid-of: func(stack: item-stack, fluid: s32) -> option<stack-fluid>`

The fluid in one item of a stack that lies in no slot, as the one under the mouse (API 0.4.195): in a full bucket or bottle, in an item of any mod with `[items.fluid]`, in the item of a machine with `keep`, in a vessel of `set-fluid-transfers`. An empty bucket, bottle or such vessel holds what it takes of `fluid`, a number; with 0 it is none. None for what holds no fluid, and on the client.

### `with-fluid: func(stack: item-stack, fluid: s32, amount: u32) -> option<item-stack>`

One item of a stack with so much of a fluid in it, by its number, 0 to empty it (API 0.4.195): a bucket becomes the bucket of the fluid or the empty one, a tank keeps its other components. None when it does not take the fluid or holds no such amount, and on the client.

### record `stack-charge`

What one item of a stack has of a charge (API 0.4.244).

- `charge: u64`
- `max: u64`
- `receive: u64` — The most that goes into it at once, and out of it.
- `extract: u64`

### `charge-of: func(stack: item-stack) -> option<stack-charge>`

The charge of one item of a stack that lies in no slot, as one on a belt (API 0.4.244): of an item of any mod with `[items.charge]` or of one with a capacity of its own (`tachyon_charge_max`). None for others, and on the client.

### `with-charge: func(stack: item-stack, charge: u64) -> option<item-stack>`

The stack with another charge in each of its items, at most their `max` (API 0.4.244); full, it is what `filled` says. None for items without a charge, and on the client.

### record `named-fluid`

What one item of a stack holds, with the fluid by its name (API 0.4.244).

- `fluid: string` — Its id, and right after it the data of a fluid with data, as in `terminals.thing`; empty for none.
- `amount: u32`
- `capacity: u32` — The most it holds.
- `whole: bool` — It is full or empty and nothing between, as a bucket.

### `fluid-named: func(stack: item-stack, fluid: string) -> option<named-fluid>`

`fluid-of` with names in place of numbers, so that the client answers too (API 0.4.244): there only the server numbers fluids with data. An empty bucket, bottle or tank holds what it takes of `fluid`, a name; with an empty one it is none. On the client the items of machines with `keep` and the vessels of `set-fluid-transfers` hold nothing.

### `with-fluid-named: func(stack: item-stack, fluid: string, amount: u32) -> option<item-stack>`

`with-fluid` with a name in place of a number, on the client too, with the same exceptions (API 0.4.244).

### record `fluid-transfer`

An item that turns into another when it takes a fluid or gives it away (API 0.4.195).

- `item: identifier`
- `fluid: identifier`
- `amount: u32` — Thousandths of a bucket; all of it goes or nothing.
- `becomes: identifier` — What the item becomes; empty for nothing. An item that gives its fluid away and becomes itself is an endless source (API 0.4.229), as an item whose `IFluidHandlerItem.drain` of Forge always gives: it pours what fits, up to `amount` at a time, and stays where it is with its components, also in a slot with `bucket` that has `out`. `fluid-of` tells `amount`, not `whole`, and `with-fluid` with less in it is the same item.
- `fills: bool` — The item takes the fluid; else it gives it away.

### `set-fluid-transfers: func(transfers: list<fluid-transfer>) -> u32`

The vessels this mod knows beside those of `[[fluids]]` and `[items.fluid]` (API 0.4.195), in place of those it gave before: a bowl that a soup fills, as `mantle/fluid_transfer` of data packs names them. Everything that takes buckets takes them: hands, slots with `bucket`, dispensers. Entries with an item or a fluid nobody knows are left out; how many stay. On the server only; say it again after `/reload` when the data says it.

### record `stack-inside`

A stack that lies in an item (API 0.4.229).

- `slot: option<u32>` — The number of its slot, as `minecraft:container` or the machine counts it; none in a bundle.
- `item: item-stack`

### `inside: func(item: item-stack) -> list<stack-inside>`

What lies in one item of a stack, wherever the stack is (API 0.4.229): in the item of a container and in one with `[items.inventory]` (both `minecraft:container`), in the item of a machine that took its slots along (`keep`), in a bundle. What a slot only shows (`config`, `shown`) is saved with the rest, but is no thing, and is left out: whoever destroys an item gives this back and makes nothing of nothing. A crossbow's arrows, the shares of `[machines.drawer]` and what mods keep in `minecraft:custom_data` are not told. Things in those things: ask again.

### `contents: func(owner: owner, index: s32) -> option<list<slot>>`

What lies in the inventory inside an item (`[items.inventory]`), the slots that hold something; none when the slot holds no such item.

### `set-content: func(owner: owner, index: s32, slot: s32, item: item-stack) -> result<bool, string>`

Replaces what a slot inside an item holds; whether it took it. A `shown` slot shows it to the player who has the menu of the item open, as long as that stays open (API 0.4.157): it is never in the item.

### `insert: func(owner: owner, index: s32, item: item-stack) -> result<u32, string>`

Adds a stack to the inventory inside an item; how many did not fit.

### `open: func(player: string, index: s32) -> result<_, string>`

Opens the inventory inside the item in a slot of a player.

### `open-menu: func(player: string, index: s32, menu: identifier) -> result<_, string>`

Opens a further menu over the item in a slot of a player (`[[item_menus]]`, API 0.4.230): the same slots and numbers in another window, in place of the menu the player has open. Its clicks, its `shown` slots and its list go to the mod as those of the item's own menu; `machines.menu-of` names the menu. Slots have the same numbers in all menus of an item, those of its inventory (`place`): also in `set-content`, in `menu-slots-handler` and in `put-away`; those only further menus show count too. Refused when the menu is not one of that item.

### `picture-at: func(owner: owner, index: s32, slot: u32) -> option<picture>`

What a `config` slot inside an item asks for (API 0.4.230), as `machines.picture-at` says it of a machine; slots are counted as the inventory of the item has them.

### `set-pictures: func(owner: owner, index: s32, pictures: list<tuple<u32, option<picture>>>) -> result<_, string>`

Sets what `config` slots inside an item ask for, or empties them with none (API 0.4.230), as `machines.set-pictures` does in a machine: all of them or, when one does not fit, none.

### `worn: func(player: string) -> list<slot>`

What a player wears in the extra equipment slots that mods declared (`[[equipment_slots]]`); empty on the client. `inventory` reaches these slots by the same indexes, and `inventory.slot-index` knows them as `worn.<mod>:<slot>.<number>`, counted from 0.

### `cooldown: func(player: string, item: identifier) -> u32`

How many ticks an item (and the ones that share its cooldown group) still cannot be used.

### `set-cooldown: func(player: string, item: identifier, ticks: u32) -> result<_, string>`

Makes an item wait before its next use, as ender pearls do; 0 ends the wait.

### `using: func(player: string) -> option<holding>`

The item a player is using right now: a drawn bow, food, a mod's item with `hold`.

### `stop-using: func(player: string)`

Ends that without an effect.

### `use-as: func(player: string, hand: hand) -> bool`

The player uses what is in a hand, as with a right click in the air (API 0.4.194): eats, throws, draws. The event `item-use` goes to other mods; the mod that asks and its own items hear nothing. What becomes of the stack is in the hand afterwards. Whether something came of it. On the server only.

### `pass-on: func(player: string) -> bool`

API 0.4.191: called while the mod answers `item-handler.used` of its item in a player's main hand, the click goes on to the off hand when the answer is `refuse`, as when the main hand holds nothing that reacts: `InteractionResultHolder.pass` of Forge, without the item doing what the one it is `like` does (the Sinistral of the crossbow of Tinkers' Construct gives the click to what is in the off hand). The off hand has its turn right after the answer, in the same click, once, also when the player's client thinks the main hand used the click (a charged crossbow). Without it `refuse` uses the click up. False, and nothing happens, at any other time and on the client.

### `fail-dispense: func() -> bool`

Called while the mod answers `dispense-handler.dispense` (API 0.4.229): the dispenser clicks as it fails, whatever the answer is, as after `setSuccess(false)` of an `OptionalDispenseItemBehavior` that lets one of the item fly out all the same. The smoke stays. False, and nothing happens, at any other time and on the client.

### `hush-dispense: func(smoke: bool) -> bool`

Called while the mod answers `dispense-handler.dispense` (API 0.4.269): the dispenser makes no sound of its own, as a `DefaultDispenseItemBehavior` that overrides `playSound` and plays its own; without `smoke` it puffs none either (`playAnimation`). False, and nothing happens, at any other time and on the client.

### `value: func(owner: owner, index: s32, name: string) -> option<s32>`

A number of its own of the item in a slot (`values` of `[items.inventory]`), which buttons and number fields of its menu set: 0 until set. None when the slot holds no item with such a number. Since 0.4.95.

### `set-value: func(owner: owner, index: s32, name: string, to: s32) -> bool`

Sets such a number; whether the item has it. Since 0.4.95.

### record `item-info`

What every stack of an item has in common, as a stack of it without components of its own has it. Since API 0.4.109.

- `max-stack-size: u32` — How many make a full stack, 1 to 99.
- `max-damage: u32` — Uses before it breaks; 0 for an item that does not wear.
- `burn-ticks: u32` — Ticks it burns in a furnace; 0 for one that is no fuel. Blast furnaces and smokers burn it for half as long.
- `remainder: option<identifier>` — What stays in the crafting grid when a recipe takes the item, `minecraft:bucket` for a bucket of water or milk, or what `crafting_remainder` of a mod's item says (API 0.4.229): the item itself for one that stays as it is. None for most items.

### `info: func(item: identifier) -> option<item-info>`

What every stack of an item has in common: of the game's items and those of mods. None for an id nobody knows. On the client too (API 0.4.244), and without reading a file there or on the server: a mod may ask for thousands of items at once. Since API 0.4.109.

### `block-of: func(item: identifier) -> option<identifier>`

The block an item places (API 0.4.229), the game's `BlockItem.getBlock`: `minecraft:redstone_wire` for redstone, `minecraft:wheat` for wheat seeds and none for wheat, the block that stands for a torch, a sign and a banner. None for an item that places none and for one nobody knows; a mod's block with `base` counts as none. On the client too.

### `item-of: func(block: identifier) -> option<identifier>`

The item of a block (API 0.4.229), the game's `Block.asItem`: `minecraft:redstone` for the wire, `minecraft:torch` for one on a wall, `minecraft:cauldron` for one with water in it. None for a block without an item, as water, fire and the stem of a melon that bears one, and for one nobody knows. On the client too, where `view.picked-item` tells what the middle button gives instead.

### `compostables: func() -> list<tuple<identifier, f32>>`

All items a composter takes and how many layers one of them gives, on average, one that is neither empty nor full (API 0.4.244): the chance of a layer, 0.3 for seeds and 1 for cake. Of the game's items and those of mods, sorted by id. On both sides.

### `canonical: func(item: item-stack) -> option<item-stack>`

A stack as the engine itself writes it (API 0.4.149): its components in the text in which every call gives them, so that the same components are the same text, and without those that only repeat what the item has anyway. For components a mod put together itself or read in the file of a recipe, before it compares them with those in a slot. None for an empty stack and for an item or a component nobody knows. On the client too (API 0.4.244), but for an item of a mod's block with `base`, which is only on the server.

### `use-remainder: func(item: item-stack) -> option<item-stack>`

What one of a stack turns into when somebody eats or drinks it (API 0.4.244), the component `use_remainder`, before 1.21.2 `usingConvertsTo` of its food: a bowl for a stew, a glass bottle for a drink. `remainder` of `info` tells what stays in a crafting grid, and an item may have either without the other. None for what leaves nothing, for an empty stack and for one nobody knows. On both sides.

### `enchant-by-provider: func(item: item-stack, provider: identifier, difficulty: f32) -> option<item-stack>`

The stack with the enchantments an enchantment provider of the data packs gives it (API 0.4.191), as the game enchants what new mobs wear (`minecraft:mob_spawn_equipment`): `difficulty` is the `special` of `world.local-difficulty`, 0 to 1. A stack the provider gives nothing comes back as it was. None for an empty stack, an item nobody knows, a provider that is not there, and on the client.

### record `enchanting`

What may be enchanted onto an item (API 0.4.244), for an enchanting machine of a mod's own.

- `value: u32` — How easily it is enchanted, its component `minecraft:enchantable` (`Item.getEnchantmentValue` of old versions): 10 for diamond, 22 for gold, 1 for a book. 0 for what no enchanting table takes.
- `supported: list<identifier>` — The enchantments it can bear at all, as an anvil allows (`Enchantment.canEnchant`, `supported_items`), in the order of the registry. What a mod says of its own items counts.
- `primary: list<identifier>` — Those of them an enchanting table offers for it (`isPrimaryItem`, `primary_items`), before it looks which the table may give at all (`#minecraft:in_enchanting_table`).

### `enchanting-of: func(item: item-stack) -> option<enchanting>`

The enchantments a stack may get (API 0.4.244); those it has do not matter. A book bears none this way: the game puts any into it as stored ones. It looks through every enchantment, so ask once for each kind of item and again after `/reload`; what an enchantment costs and what it cannot be with says its file in the folder `enchantment` of `pack-files`. None for an empty stack, an item nobody knows, and on the client.

### `name-of: func(item: item-stack) -> option<text>`

What a stack is called, as its tooltip begins (API 0.4.160): the name somebody gave it, or that of the item. On the server it is a text component, which every player reads in their own language; on the client (API 0.4.161) plain text in the language of its player. None for an empty stack and for an item nobody knows.

### `tooltip-of: func(item: item-stack, advanced: bool, for-nobody: bool) -> list<text>`

The lines the tooltip of a stack has in the inventory of this client's player (API 0.4.237), the name first: what the item says of itself, enchantments, effects of potions, `minecraft:lore`, «When in Main Hand», and what other mods add (`tooltip-handler`), without the lines of the mod that asks. `advanced` adds those of F3+H: durability, the id, the number of components; `view.advanced-tooltips` says whether the player has them on. With `for-nobody` the lines are those the game makes without a player (`getTooltipLines` with none, as mods show an item that lies in the world): a sword says `+7 Attack Damage`, which it adds, not the ` 8 Attack Damage` the player strikes with. Every line is a text component in JSON whose texts are in the player's language already: an empty line has an empty `text`, one of several looks has its parts in `extra`, and the looks of the whole line (`color`, `bold`, `italic`, ...) stand on it, not on the parts. Pictures of a tooltip (a map, what a bundle holds) are not in it. Empty for an empty stack, for an item nobody knows, for a stack that hides its tooltip and on the server. The client makes them anew at every call: keep them while the stack stays the same.

### enum `rarity`

How rare an item is, as the game's `Rarity` (API 0.4.229). The game writes the name in white, yellow, aqua and light purple.

- `common`
- `uncommon`
- `rare`
- `epic`

### `rarity-of: func(item: item-stack) -> option<rarity>`

How rare a stack is (API 0.4.229), as the game's `ItemStack.getRarity`: its component `minecraft:rarity`, else that of the item, and higher with enchantments on it: common and uncommon become rare, rare becomes epic. None for an empty stack and for an item nobody knows.

### `resists: func(item: item-stack, damage: identifier) -> bool`

Whether damage of this type (`minecraft:in_fire`) does nothing to a stack that lies there or is worn (API 0.4.244), the opposite of the game's `ItemStack.canBeHurtBy`: its component `minecraft:damage_resistant`, else that of the item, names the type or a tag of it, as that of netherite names fire. On the server only; false elsewhere and for an item nobody knows.

### `mining-wear: func(item: item-stack) -> u32`

How many uses a stack loses for a block that is broken with it (API 0.4.244), the `damage_per_block` of its component `minecraft:tool`, else of that of the item: 2 for a sword, 1 for a pickaxe, 0 for what is no tool. The game takes nothing for a block of hardness 0. For a machine or a tool of a mod that breaks more than the one block. On the server only; 0 elsewhere and for an item nobody knows.

### `component-of: func(item: item-stack, component: identifier) -> option<string>`

A component a stack has, whether of its own or from its item (API 0.4.254), as text of SNBT without its name: `{nutrition:4,saturation:2.4}` for `minecraft:food` of an apple. The `components` of a stack tell only what differs from the item, this what the game goes by: is it a tool, what does it do to who eats it. None for a component it has not, for an empty stack and an item nobody knows. On the server only.

### record `song`

The song a record plays in a jukebox (API 0.4.254).

- `id: identifier` — Its id in the registry `minecraft:jukebox_song`; `jukebox_song.minecraft.cat` is the key of its name.
- `sound: identifier` — The sound event it plays.
- `ticks: u32` — How long it lasts.
- `signal: u32` — The signal a comparator reads at the jukebox, 0 to 15.

### `song-of: func(item: item-stack) -> option<song>`

The song of a stack that is a record, the game's or a mod's, by its component `minecraft:jukebox_playable`, else that of the item (API 0.4.254): for a player of a mod's own, with `world.set-moving-sound`. None for what is no record. On the server only.

### record `creative-tab`

A tab of the creative inventory (API 0.4.244).

- `id: string` — `minecraft:redstone_blocks`, or the id of one of a mod's `[[tabs]]`.
- `title: string` — The key of its title: `itemGroup.redstone`.
- `name: string` — The title without a translation, of a tab of a mod; empty for the game's.

### `tabs-of: func(item: identifier) -> list<creative-tab>`

The tabs of the creative inventory that list an item (API 0.4.244), the game's first and in its order: for filters that go by them. An item of a mod stands where the client shows it, in the tabs of mods, in what `[[game_tabs]]` adds, or beside the item it is `like`. Not the tabs of search, saved hotbars and the inventory. By the item alone: every potion counts as one that is listed. Empty for an item no tab lists. On both sides; on the client by the lists its player has, those of `set-tab` there too.

### `display-name-of: func(item: item-stack) -> option<text>`

A stack as chat names it (API 0.4.229), the game's `ItemStack.getDisplayName`: its name in square brackets in the colour of its rarity, slanted when somebody gave it, with the tooltip of the stack under the mouse. A text component to put into a message (`with` of a `translate`), as `/give` tells what it gave. None for an empty stack, for an item nobody knows, and on the client, which has `name-of` and `rarity-of`.

### `set-tab: func(tab: string, items: list<item-stack>) -> result<_, string>`

What a tab of the mod in the creative inventory (`[[tabs]]`) lists from now on, in place of its `items` (API 0.4.179): stacks with their components, so that one item stands there in every material it is made of, at most 8192. The search of the inventory finds them as well. An empty list goes back to `items`. `tab` is the id of the tab, of this mod; the list lasts while the server runs, and players of Tachyon's client see it at once, players of the game's client the tabs of the game. Refused for a tab the mod does not have and for stacks of items nobody knows. On the client (API 0.4.194) it is the tab of this player alone, and stands before what the server says: a mod that has its data on the client as well lists thousands of stacks there without sending them.

### `set-filled-outside: func(items: list<identifier>) -> result<_, string>`

Items of this mod whose stacks with data of a block (`block_entity_data`) or of their own (`custom_data`) go into no container item (API 0.4.217): not into shulker boxes, by hand, hopper or pipe, and not into bundles, as Storage Drawers keeps drawers that hold something out of them. The list replaces the mod's last one and lasts while the server runs; an empty list lets all in again. Refused for items of other mods. Only the server keeps them out: the client of a player may show such a stack go in for a moment.

### `set-kept-outside: func(items: list<identifier>) -> result<_, string>`

Items that go into no container item whatever they hold (API 0.4.244), as the game's shulker boxes (`Item.canFitInsideContainerItems`): the packages of Create. They may be of other mods as well, as packages an addon brings. The list replaces the mod's last one and lasts while the server runs, an empty list lets all in again. Only the server keeps them out, as with `set-filled-outside`.

### record `named-by`

A name for the stacks of an item that have a value in their data (API 0.4.259).

- `key: string` — A key at the top of `minecraft:custom_data`.
- `value: string` — What is under it: a text, or a number without the letter of its type, `1` for `1b` too.
- `name: text` — Best a `translate`, which every player reads in their own language.

### `set-names: func(item: identifier, names: list<named-by>) -> result<_, string>`

What the stacks of an item of this mod are called by what is in their data (API 0.4.259), as an item of the game whose `Item.getName` looks at the stack: one item that is every gun of a pack. The keys are looked at in the order they first stand in the list, and the first with a value that has a name here says it. A name somebody gave the stack and its `minecraft:item_name` go before. It holds wherever the item's own name would stand: in tooltips, over the hotbar, in searches, in chat. Each side says it for itself: the client for what its player sees, the server for the texts it sends, both until they stop or leave the world. The list replaces the last one of that item, an empty one takes the names away; at most 4096. Refused for items of other mods.

## Интерфейс `item-handler`

What the items a mod declared tell it. Optional: a mod that exports it is built for the world `item-mod`. Only the mod that declared the item is called, and not while it runs. The engine itself holds the item, draws and keeps the charge and opens the inventory; the mod decides what a use does. Since 0.4.8.

### record `item-use`

An item in use.

- `player: player`
- `hand: hand`
- `index: s32` — The slot it is in, for `items` and `inventory`.
- `item: item-stack`
- `charge: u32` — Its charge, 0 for items without one. API 0.4.229: at most 4294967295, here and in the other records; `items.charge-wide` at `index` gives a wider one in full.
- `ticks: u32` — How long it is held; 0 for the click.

### enum `reaction`

- `pass` — The engine goes on: it starts to hold the item (`[items.use]`), opens its inventory, or the item does what the one it is `like` does.
- `done` — The click is used up: the player swings the arm and nothing else happens.
- `refuse` — Nothing happens at all.

### enum `ending`

- `released` — The player let go of the button.
- `finished` — It was held for the whole `hold`.
- `interrupted` — The player changed the item, died or left, or a mod stopped it.

### record `strike`

- `attacker: player`
- `index: s32` — The slot of the item, always the main hand.
- `item: item-stack`
- `charge: u32`
- `target: entity`
- `amount: f32`
- `critical: bool` — The attack was fully ready and the player fell.

### enum `place`

- `main-hand`
- `off-hand`
- `worn` — Armor and the extra equipment slots.
- `inventory`

### record `carried`

- `player: string` — UUID of the player.
- `index: s32`
- `item: item-stack`
- `charge: u32`
- `place: place`

### record `press`

- `player: player`
- `index: s32`
- `item: item-stack`
- `charge: u32`
- `button: string` — The button's id in `mod.toml`.

### `used: func(item: item-use) -> reaction`

A player clicks with the item, in the air or at a block that did not react, after `event.item-use`.

### `held: func(item: item-use) -> bool`

Every `tick` ticks of `[items.use]` while the item is held; `false` lets go of it, which ends as `interrupted`.

### `ended: func(item: item-use, ending: ending)`

The player no longer holds the item in use.

### `hit: func(strike: strike) -> f32`

A player hits something living with the item, before `event.entity-damage`: returns the damage before armor; 0 or less refuses the hit. Since API 0.4.229 also a hit that takes nothing (`amount` 0), as `onLeftClickEntity` of Forge: under weakness, where a positive answer hurts all the same, and at an armor stand where the player may change nothing, where the answer changes nothing.

### `tick: func(items: list<carried>)`

Every `tick` ticks of `[items.carried]`: all such items of all players in one call, at most 1024 at a time.

### `pressed: func(press: press)`

A player pressed a button of the item's menu.

## Интерфейс `use-on-handler`

Optional, on the server (API 0.4.145): a player uses an item of this mod on a block, as `Item.useOn` of an item of a NeoForge or Fabric mod. The block comes first: a chest opens and a door swings instead, unless the player sneaks; `event.block-interact` comes before both. The world `use-on-mod`.

### record `item-on-block`

- `player: player`
- `hand: hand`
- `index: s32` — The slot it is in, for `inventory` and `items`.
- `item: item-stack`
- `charge: u32` — Its charge, 0 for items without one; at most 4294967295 (API 0.4.229), as in `item-use`.
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state of the block, `minecraft:oak_log[axis=y]`, or a mod's block id.
- `face: direction` — The face the player clicks.
- `point: vec3` — Where exactly, in world coordinates.

### enum `use-result`

- `pass` — The game goes on: on a block the item does what the one it is `like` does, and then `item-handler.used` hears the click.
- `done` — It worked: the player's arm swings, and nothing else comes of the click. What it costs the mod takes itself, with `inventory.set` at `index`.
- `refuse` — Nothing comes of the click at all.

### `use-on: func(click: item-on-block) -> use-result`

## Интерфейс `click-handler`

Optional, on the server (API 0.4.194): clicks on blocks that no other handler hears: the left button with an item of this mod, and the right one with nothing in the hand, as `PlayerInteractEvent.LeftClickBlock` and `RightClickBlock` of Forge. The world `click-mod`.

### record `block-click`

- `player: player`
- `hand: hand`
- `item: item-stack` — What is in that hand.
- `dimension: identifier`
- `pos: block-pos`
- `block: string` — The state of the block, `minecraft:oak_log[axis=y]`, or a mod's block id.
- `face: direction` — The face the player clicks.
- `point: vec3` — Where exactly, in world coordinates.

### `hit-on: func(click: block-click) -> bool`

A player starts to dig a block with an item of this mod in the main hand, in creative mode too. True takes the click: nothing is dug.

### `bare-use-on: func(click: block-click) -> bool`

A player clicks a block with an empty hand, and neither the block nor anything else did something: what they wear may (a chestplate that takes fluid). Every mod with this handler is asked, in load order, until one says true: the click is used up and the arm swings.

## Интерфейс `stacking-handler`

Optional, on the server (API 0.4.157): a player clicks in a menu with an item of this mod on a stack, or with a stack on an item of this mod, as `Item.overrideStackedOnOther` and `overrideOtherStackedOnMe` of an item of a NeoForge or Fabric mod: so the bundles of the game are filled. The world `stacking-mod`. The mod of the item on the mouse is asked first, then that of the one in the slot, in the player's inventory and in every open menu, before the menu does anything with the click. In the creative inventory our clients ask as well (API 0.4.244), those of the game do not.

### record `stack-click`

- `player: string` — UUID of the player.
- `held: item-stack` — What the mouse carries; a stack of nothing when it carries nothing.
- `there: item-stack` — What lies in the slot, or a stack of nothing.
- `by-held: bool` — Whether the item of the mod is the one on the mouse, not the one in the slot.
- `secondary: bool` — The right button of the mouse, not the left one.
- `index: option<s32>` — The slot of the player it is, as `inventory` numbers them; none for a slot of a chest, of a machine or of an item.

### record `stacked`

What the mouse carries and what lies in the slot now.

- `held: item-stack`
- `there: item-stack`

### `clicked: func(click: stack-click) -> option<stacked>`

`none` lets the menu do what it does with any items; the same two stacks use the click up. What the slot does not take, and what the player may not take out of it, changes nothing at all. Sounds the mod plays itself.

## Интерфейс `dispense-handler`

Optional, on the server (API 0.4.130): what a dispenser does with the items of this mod, as a mod for NeoForge or Fabric registers a `DispenseItemBehavior` for its item. The world `dispense-mod`. The dispenser asks the mod of the item it fires; without the handler, or when it says `thrown`, the item flies out as any other. Droppers always throw items out.

### record `dispensing`

A dispenser fires an item of the mod, or (API 0.4.244) any item at a block of the mod with `dispensed = true`, or (API 0.4.269) an item that `dispenses` of `mod.toml` names.

- `dimension: identifier`
- `pos: block-pos` — The dispenser.
- `facing: direction` — The way it faces: the block it works on is the next one that way.
- `slot: u32` — The slot it fires from, from 0, and all that is in it.
- `item: item-stack`

### variant `dispensed`

What came of it.

- `done(item-stack)` — It worked: the slot holds this now, and the dispenser clicks and puffs smoke as for an item of the game.
- `shot(item-stack)` — It shot something: as `done`, with the sound of a shot.
- `failed` — It did not work: the dispenser clicks as it fails, and nothing changes.
- `thrown` — What a dispenser does with any item: one of it flies out. After `items.fail-dispense` (API 0.4.229) with the click of a failure.

### `dispense: func(at: dispensing) -> dispensed`

## Интерфейс `old-item-handler`

An optional export, on the server (API 0.4.232): what single things of a mod of Minecraft 1.7.10 become, for the mod that says in `[forge.items]` or `[forge.blocks]` of `mod.toml` what stands for them now. The engine has made the item of the table of such a thing, brought over what the game knows of it (its count, name, wear and enchantments) and put the rest of what it had under `minecraft:custom_data`. Here the mod makes of that what it keeps itself now. A mod that exports it is built for the world `old-item-mod`.  Every thing comes here once, when it is read out of a world of Forge: in a chest, on a player, in a frame, in another thing, or in what an old machine or an old entity is given with. That happens on the threads of the world too, so the code runs as that of `feature-handler` does: in an instance of its own without `init`, where only `write` of `log`, `get` and `all` of `settings`, `block-info` and `block-properties` of `world` and all of `registries` have an answer. Every other call traps, and the thing stays as the table has it.

### record `old-item`

A thing 1.7.10 saved.

- `name: string` — Its name there: `Thaumcraft:ItemEssence`.
- `damage: s32` — Its damage there: the wear of a tool, or which of several things it is.
- `item: item-stack` — What stands for it by the table. The things in its data are those of now.

### `renew: func(old: old-item) -> option<item-stack>`

The thing it is now: another item, another count, other components. None leaves it as the table has it, and so does what is no item here.

## Интерфейс `machines`

Machines: blocks of mods with a block entity (`[[machines]]` in `mod.toml`). The engine keeps their slots and values, saves them with the chunk, moves items in and out with hoppers and shows their menu; what a machine does is up to the mod, see `machine-handler`. The slots are those of a container: `inventory` reads and changes them. Since 0.4.2.

### record `machine`

A machine in a loaded chunk.

- `block: block-ref`
- `kind: identifier` — The machine's id in `mod.toml` with the mod's: `factory:crusher`.
- `state: string` — The block with its properties: `factory:crusher[facing=north,lit=false]`; of a part on a bus, that of the bus (API 0.4.143).
- `values: list<s32>` — The numbers of the machine in the order of `values` in `mod.toml`.
- `slots: list<slot>` — The slots that hold something. API 0.4.204: in machine-handler.tick only, tick_slots in mod.toml can restrict this list without changing slot indices. get, in-box, machine events and machine life still see all occupied slots.
- `power: u8` — The strongest redstone signal the block gets, 0 to 15; a part on a bus gets that of the bus (API 0.4.143).

### record `ticking`

A machine whose turn it is.

- `machine: machine`
- `elapsed: u32` — Ticks since its last turn, 1 at least.

### record `update`

What a machine's turn changes.

- `index: u32` — The place of the machine in the list that `tick` got.
- `values: list<s32>` — All the values, or an empty list to leave them. What somebody else did to a value with `set-value` since the turn began is not lost: both changes count.
- `slots: list<slot>` — The slots that change, with what they hold now; `minecraft:air` empties one. They replace whatever is there, also what was put in since the turn began. What was taken out since then stays out (API 0.4.255). With one that cannot be, an item nobody knows or more than its slot holds, no slot and no value changes (API 0.4.255).
- `state: string` — Properties of the block to change, `lit=true,facing=north`, or nothing.
- `next: option<u32>` — Ticks until the next turn. 0 lets the machine sleep until its slots change, somebody calls `set-value` or `wake`, or its chunk is loaded again. Since 0.4.13 another redstone signal wakes it too, and so does what comes in through a port, or room that comes free in a full one (`wakes` in `mod.toml`). None keeps to `tick` of `mod.toml`.

### `get: func(block: block-ref) -> option<machine>`

None when the chunk is not loaded or the block is no machine. Machines of other mods answer too.

### `declared: func() -> list<identifier>`

The machines of this mod that its code runs, `factory:crusher` and the others of its `mod.toml` (API 0.4.145). It is known before there is a world, in `init`.

### `heard-neighbors: func() -> list<u32>`

While `machine-handler.tick` runs, the places in its list of the machines with `neighbors = true` that a block beside them changed for since their last turn (API 0.4.244). A machine that also gets turns for its slots and ports looks at its neighbours again for these only. Empty at any other time and on the client.

### `signal-steps: func() -> list<tuple<u32, list<u8>>>`

Beside that, for machines with `signal_steps = true`: the redstone signal the block had at each of the block updates since its last turn, in their order (API 0.4.244). Within one tick a signal falls along a wire step by step, and blocks of the game see every step; the last one is what `machine.power` says. At most 256 a turn: of more the first ones are left out.

### `keep-running: func(dimension: identifier, on: bool) -> bool`

With `on`, `machine-world-handler.run` of this mod comes for a dimension without any machine too, until the mod says otherwise or the dimension goes (API 0.4.244): while it has bodies there (`moving`), or somebody holds a tool of it that shows what is around. False where nothing is loaded and on the client.

### `in-box: func(dimension: identifier, min: block-pos, max: block-pos) -> list<machine>`

The machines in a box of at most 4096 chunks, both corners included, loaded chunks only.

### `set-value: func(block: block-ref, name: string, value: s32) -> bool`

Changes the value called `name` and wakes the machine when that is a change; false when there is no such machine or value.

### `data: func(block: block-ref) -> list<u8>`

Bytes the mod keeps in the machine beside its values; empty without any.

### `set-data: func(block: block-ref, data: list<u8>) -> result<_, string>`

Keeps bytes in the machine, 1048576 at most (API 0.4.154), 65536 before. They go when the block goes.

### `wake: func(block: block-ref, ticks: u32) -> bool`

Gives a machine its next turn after this many ticks (at least 1), however long it would have slept.

### record `value-change`

A value of a machine to write without waking it (API 0.4.113).

- `block: block-ref`
- `index: u32` — The value's place in `values` of `mod.toml`, counting from 0.
- `value: s32`

### `put-values: func(changes: list<value-change>) -> u32`

Writes values of machines, many at once, without giving them a turn (API 0.4.113): what a network tells the machines on it. A machine sees them in its next turn; `set-value` wakes it instead. Changes of machines that are not there, in chunks that are not loaded, or past their `values`, are left out. How many it wrote.

### `put-slots: func(block: block-ref, slots: list<slot>) -> result<_, string>`

Replaces what slots of a machine hold outside its turn, as `slots` of an update do: the machine does not wake for it, though hoppers and comparators see it (API 0.4.113). `minecraft:air` empties a slot. All or nothing: a slot that is not there or an item nobody knows refuses the whole call.

### `set-states: func(changes: list<tuple<block-ref, string>>) -> result<u32, string>`

Changes properties of the blocks of machines outside their turns, as `state` of an update does (API 0.4.113): `lit=true,facing=north`, only properties the block has. A block that is no machine or is not loaded is left out; a property or value the block does not have refuses the whole call. How many blocks it changed.

### enum `state-news`

What the blocks beside one hear of its other state (API 0.4.244).

- `shape` — Its shape is another: fences reach for it, an observer sees it. No block update (the flags 2).
- `update` — A block update, but none looks at its shape and an observer sees nothing (the flags 19).
- `nothing` — Neither (the flags 18).

### `set-states-with: func(changes: list<tuple<block-ref, string>>, news: state-news) -> result<u32, string>`

Changes properties of the blocks of machines as `set-states` does, with other flags of `setBlock`: those beside them hear only what `news` says (API 0.4.244).

### `move-to: func(block: block-ref, to: block-pos, state: string) -> result<bool, string>`

Moves a machine of this mod to another place in its dimension with all it has, in this call (API 0.4.244): its slots, values and bytes, its name, owner and signals, and the menus players have open. `block` is what stands there, a block of the same machine as `mod:id[facing=north]`, so it turns as well. What was at `to` is gone and leaves nothing: the mod looks first whether it may go there. Air stays behind, or the water the block was in. The blocks around both places hear of it; the mod itself gets neither `removed` nor `placed` and no turn. False, and nothing moved, when the mod has yet to hear of a machine that came or went at one of the two places: try again in the next tick. An error where no machine of the mod stands, for another machine at `to`, a bus or part, a block of no such machine and a chunk not loaded. On the server only.

### record `picture`

What a `config` slot asks for (API 0.4.116): a thing and how much of it.

- `item: option<item-stack>` — The item with its components; none for a fluid.
- `fluid: option<identifier>` — The fluid; none for an item. A fluid with data is its id and its data right after it (API 0.4.182), as in `terminals.thing`: so `picture-at` gives it, and so `set-pictures` takes it.
- `amount: s64` — How much: items, or thousandths of a bucket of the fluid; 1 without `amounts`.

### `picture-at: func(block: block-ref, slot: u32) -> option<picture>`

What a `config` slot of a machine asks for (API 0.4.116); none for an empty slot, a slot that is no `config` slot, or a block that is no machine.

### `set-pictures: func(block: block-ref, pictures: list<tuple<u32, option<picture>>>) -> result<_, string>`

Sets what `config` slots of a machine ask for, or empties them with none (API 0.4.116), as clicks of a player would: what the slot accepts, at most what it asks for (`amounts`, `max_items`, `max_fluid`). A `shown` slot takes pictures too, of anything (API 0.4.154): what a screen on the block shows, a fluid as well. The machine does not wake for it. All or nothing: a slot of another kind, an item nobody knows, a fluid the slot does not take or a picture with both an item and a fluid refuses the whole call.

### record `drawer-part`

A compartment of a drawer (`[machines.drawer]`, API 0.4.216).

- `item: option<item-stack>` — One of its item, with its components; none while it has none.
- `count: s32` — How many it holds.
- `capacity: s32` — How many of its item it holds at most, or of an item of 64 while it has none.
- `missing: bool` — Taken out of the drawer: it holds and takes nothing.

### `drawer-parts: func(block: block-ref) -> list<drawer-part>`

What the compartments of a drawer hold, in their order (API 0.4.216); empty for a block that is no drawer. Compartments of a compacting drawer each count the whole heap in their unit.

### `drawer-network: func(block: block-ref) -> list<block-ref>`

The drawers that a controller of drawers or its port reaches now, in the order they were found (`[machines.drawer_control]`, API 0.4.216); empty for anything else.

### `link-drawer: func(drawer: block-ref, controller: option<block-pos>, group: bool) -> bool`

Joins a drawer to the network of the controller at `controller` however far from it, within its `range`, as Storage Drawers' remote upgrades do (API 0.4.216): alone, or with `group` all the drawers joined to it. None takes it out again. Not saved: the mod says it again in the drawer's turns.

### `drawer-part-at: func(block: block-ref, face: direction, point: vec3) -> option<u32>`

The compartment of a drawer that a click through `face` at `point` (world coordinates, as `block-interact` has it) hits; none off the compartments and for anything else (API 0.4.216).

### `pull-drawer-part: func(block: block-ref, part: u32) -> option<drawer-part>`

Takes a compartment out of a drawer, as Storage Drawers' puller does (API 0.4.216): it is missing from then on, holds and takes nothing and shows nothing, and what it held comes back to be put into an item. None when it is missing already, for a compacting drawer and for anything else.

### `return-drawer-part: func(block: block-ref, part: u32, item: option<item-stack>, count: s32) -> bool`

Puts a missing compartment back with what it holds (API 0.4.216): `item` and `count`, of which it must hold all. False when it is not missing or they do not fit.

### variant `drawer-drop`

What happens to what a drawer holds when it is broken (API 0.4.217).

- `keep` — It goes into the drawer's item, as `keep` has it.
- `spill(u32)` — It drops: a stack of each compartment in turn, at most so many stacks of all together; the rest is lost. What lies in its slots drops too.
- `void` — It is lost, with what lies in its slots.

### record `drawer-settings`

What a mod sets of one kind of its drawers or controllers while the world runs, in place of their declaration (API 0.4.217), as Storage Drawers' settings do. None keeps what `[machines.drawer]` and `[machines.drawer_control]` say.

- `compacts: option<bool>` — Whether a compacting drawer counts in units; without, its first compartment holds one item alone and the others nothing.
- `rules: option<list<tuple<identifier, identifier, u32>>>` — Its rules of compacting in place of `rules`: larger, smaller, how many smaller make one.
- `refuses: option<list<string>>` — What no compartment takes, in place of `refuses`: ids, `#tags` and `namespace:`.
- `refuses-filled: list<string>` — The same for stacks with data of a block or `custom_data` only: drawers with what they hold.
- `convert-tags: option<list<string>>` — Tags whose items count as one while it converts, in place of `convert_tags`.
- `equivalents: list<list<identifier>>` — Groups of items that count as one while it converts.
- `drop: drawer-drop`
- `signal-out: bool` — Its level goes out as a redstone signal of all sides as well, not only to comparators.
- `menu: option<bool>` — Whether its menu opens to a click with Shift and an empty hand; none is yes.
- `range: option<u32>` — How far a controller reaches, in place of `range`.
- `remote-range: option<u32>` — How far from a controller a drawer joined alone with `link-drawer` may be, and one joined with its group; 0 or none is as far as the controller reaches, and never farther.
- `remote-group-range: option<u32>`

### `set-drawer-settings: func(machine: identifier, settings: drawer-settings) -> result<_, string>`

Sets what a kind of drawers or controllers of this mod does (API 0.4.217), until the next call or until the server stops; for all its drawers at once, in every dimension. The loaded drawers of the kind get a turn of the mod's code at the next tick, so that it sets their numbers anew. An error for a machine that is not one of this mod's with `[machines.drawer]` or `[machines.drawer_control]`, and for lists of more than 4096 entries.

### `set-drawer-hands: func(player: string, invert-shift: bool, invert-click: bool)`

How a player's clicks on drawers go (API 0.4.217), as Storage Drawers' client settings: with `invert-shift` a hit takes a stack and with Shift one; with `invert-click` a hit puts in, a right click takes out, and a hit with Shift and an empty hand opens the menu. Until the next call or until the server stops.

### `open: func(player: string, block: block-ref) -> bool`

Opens the machine's menu for a player, however far away in the same dimension; false when it has none.

### `open-with: func(player: string, block: block-ref, numbers: list<tuple<string, s32>>) -> result<bool, string>`

Opens the machine's menu as a click on it does, until the player walks away, with numbers of its own for this player (API 0.4.226): those `own` of `[machines.menu]` names, by their names. A machine shows its owner one window and everybody else another that way, by the `when` of the parts. When the player has the menu of this machine open already, only these numbers change in it. False when it has no menu; an error for a number `own` does not name.

### record `open-menu`

A menu a player has open (API 0.4.114).

- `menu: identifier` — Whose menu it is: the id of the machine (`factory:crusher`) or of the item the player carries, the id of a `[[player_menus]]`; for the game's menus their type (`minecraft:generic_9x3`, `minecraft:furnace`, `minecraft:merchant`), and for the inventory of a mount the mount's type (`minecraft:horse`).
- `block: option<block-ref>` — The machine or block it shows; none for the menus of items, of players, of merchants and of vehicles.
- `slot: option<s32>` — For the menu of an item: the player's slot that holds it, as `inventory` numbers the slots of a player.

### record `viewing`

A player and the menu the player has open (API 0.4.114).

- `player: string` — UUID of the player.
- `menu: open-menu`

### `menu-of: func(player: string) -> option<open-menu>`

The menu a player has open (API 0.4.114); none when only the player's own inventory is open, or there is no such player. On the server only.

### `viewers: func(block: block-ref) -> list<string>`

UUIDs of the players who have the menu of the machine or block open, spectators too (API 0.4.114). On the server only.

### `close-menu: func(player: string) -> bool`

Closes the menu a player has open, as if the player closed it (API 0.4.114): what the mouse carries goes back to the player. False when no menu is open. On the server only.

### `hold-slots: func(player: string, slots: list<s32>) -> bool`

Keeps things of a player where they are while the menu they have open stays open, by the numbers of their slots as `inventory` has them: 0 to 35, and 99 for the other hand (API 0.4.171). No click, no key and no Shift moves them, as it is with the item whose own menu is open: a tool with a panel beside other menus cannot leave meanwhile. Each call takes the place of the one before, and an empty list lets all go. The player's game knows of them since API 0.4.229 and shows no click on them; before, it moved the thing and put it back when the server answered. False when no menu of a mod is open. On the server only.

### `carried-stack: func(player: string) -> option<item-stack>`

What the mouse of a player with an open menu carries (API 0.4.194); none when no menu is open or there is no such player, air when it carries nothing. On the server only.

### `set-carried-stack: func(player: string, item: item-stack) -> result<bool, string>`

Puts something else on the mouse of a player with an open menu, or nothing with air (API 0.4.194): what it carried is gone. For windows that do with it what no slot does, as a tank a bucket is emptied into. False without an open menu, and for a spectator, whose clicks the game does not carry out (API 0.4.229). Refused for an item nobody knows. On the server only.

### `commit-menu-stacks: func(player: string, menu: identifier, player-slots: list<slot>, carried: option<item-stack>, machine-slot: option<tuple<block-ref, slot>>) -> result<bool, string>`

Writes the player's slots, cursor and one machine slot together (API 0.4.262). The menu id must still match the open menu. The machine must be in the player's dimension. Player slot numbers are 0 to 35 and 99 (offhand). An absent cursor or machine leaves it alone. False for a missing player, another menu or a spectator. Invalid stacks, slots or repeated indices return an error. On false or error no stack changes. On the server only.

### `refuse-click: func(player: string) -> bool`

Takes back the click that `changed` of `menu-slot-handler` is told of (API 0.4.174): the slots of the machine, the item or the player's menu of `[[player_menus]]` (API 0.4.229), the player's inventory, the block beside (`[machines.menu.side]`, API 0.4.255) and what the mouse carries are as they were before it, and the answer of `changed` counts for nothing. For slots whose rules only the code knows, what `accepts`, `most` and `when` cannot say. False outside of `changed`, and for a click that threw something out of the menu: that stays done. On the server only.

### `pass-click: func(player: string) -> bool`

Lets go of the click on a block that `used` of `machine-handler` is told of (API 0.4.226): the machine does nothing more with it whatever `used` answers, no menu opens and no bucket is filled, and the game goes on with what the hand holds, as on any block without a menu: a block is placed against it. A block that is `like` a button or a lever is not pressed either (API 0.4.244). For a machine that refuses a player. False outside of `used` and for a player who did not click. On the server only.

### enum `menu-click-kind`

How a player clicked in a menu (API 0.4.229), as the game names it.

- `pickup` — Button 0 takes or puts everything, button 1 half or one.
- `quick-move` — With Shift.
- `swap` — A key that swaps with a slot of the player: button 0 to 8 for the hotbar, 40 for the other hand.
- `clone` — The middle button of a player in creative mode.
- `throw` — The drop key: button 0 throws one, button 1 (with Ctrl) all.
- `quick-craft` — A drag over several slots: what it puts comes with its end, which names no slot.
- `pickup-all` — A double click: collects things like the carried ones.

### record `menu-click`

A click of a player in the open menu (API 0.4.229).

- `slot: option<u32>` — The slot of the machine, the item or the menu of `[[player_menus]]`, counting from 0 as `update.slots` does; none when another place was clicked.
- `player-slot: option<s32>` — The slot of the player's inventory, as `inventory` numbers them; none when another place was clicked.
- `kind: menu-click-kind`
- `button: u32`
- `before: item-stack` — What the slot showed before the click, air for nothing: `changed` comes after it, when a picture (`config`) is another one already.

### `clicked: func(player: string) -> option<menu-click>`

The click a player made that the server is at now (API 0.4.229): `changed` and `take-shown` of `menu-slot-handler` ask which slot it was, and how. So the picture of a machine goes away with any click on it, even one with the same thing, as the target of the condenser of ProjectE does. None at any other time: a menu that opens and `arrange` are no clicks, nor is one that a busy mod hears of a tick later. On the server only.

### record `slot-limit`

What one slot of a menu takes from one player (API 0.4.194).

- `slot: u32`
- `items: list<identifier>` — The items it takes of those its rules in `mod.toml` let in; with none nothing goes in.

### `limit-slots: func(player: string, limits: list<slot-limit>) -> bool`

Slots of the machine whose menu a player has open take only these items from that player, as long as the menu stays open (API 0.4.194): for a menu in which each player chooses what they make, as a layout of the tinker station of Tinkers' Construct has a slot for each part (`TinkerStationSlot.mayPlace`). Clicks, drags and Shift keep to it; what lies there already stays. Each call takes the place of the one before, an empty list lets all go. False when no menu of a machine is open. On the server only.

### record `slot-rule`

What one slot of a menu refuses one player, and how much it holds (API 0.4.195).

- `slot: u32`
- `refuses: list<identifier>` — The items that do not go in though its rules in `mod.toml` let them; what is not named here goes in.
- `most: u32` — The most of a stack it holds, if that is less than `mod.toml` says.

### `rule-slots: func(player: string, rules: list<slot-rule>) -> bool`

As `limit-slots`, but by what slots refuse (API 0.4.195): for a menu inside an item, of a machine or of `[[player_menus]]` (API 0.4.229) whose slots have rules only the code knows, as those of the modifiers in a tool of Tinkers' Construct. Name the items among those the player has that a slot does not take: Shift then goes past it to one that does, and leaves in the hand what is over `most`. A thing that came since goes in: `changed` hears of it, says its new rules and refuses the click (`refuse-click`), and the click is done once more by them. Holds together with `limit-slots`. Each call takes the place of the one before. False when no such menu is open. On the server only.

### record `slot-refusal`

Stacks one slot of a menu refuses one player (API 0.4.229).

- `slot: u32`
- `stacks: list<item-stack>` — Stacks of the same item with the same data do not go in, whatever their count.

### `refuse-stacks: func(player: string, refusals: list<slot-refusal>) -> result<bool, string>`

As `rule-slots`, but by the data of a thing as well (API 0.4.229): for a slot that takes one potion and not another, as the input of the condenser of ProjectE takes all but its target. Name the stacks among those the player has that a slot does not take; it holds together with `rule-slots` and `limit-slots`, and what is said there of a thing that came since goes for this, too. Each call takes the place of the one before, an empty list lets all go. False when no menu of a machine, an item or `[[player_menus]]` is open; an error for a stack nobody knows. On the server only.

### record `slot-size`

How much some `sized` slots of a menu hold (API 0.4.254).

- `slot: u32` — The first of them, as the menu numbers its slots, and how many they are with it.
- `count: u32`
- `most: u32` — How many things each holds of those that stack to 64, at most 2 147 483 647. Of others it holds the same share of their stack, one at least: with 256 four swords, with 96 a stack and a half of pearls.

### `size-slots: func(player: string, sizes: list<slot-size>, whole: list<identifier>) -> bool`

The `sized` slots of the menu of `[[player_menus]]` a player has open hold that much of a thing from now on, as long as the menu stays open (API 0.4.254): for a bag whose upgrades make its stacks bigger. Of the items in `whole` they hold one stack whatever `most` says. Clicks, drags and Shift keep to it, and so does what our client shows before the server answers; what lies there already stays, however much it is. A slot nothing is said of holds what `limit` does. Each call takes the place of the one before. False when no menu with such slots is open. On the server only.

### `own-slots: func(player: string) -> list<slot>`

What lies in the slots with `own = true` of the machine's menu a player has open (API 0.4.240), by their numbers in the menu, without the empty ones: each who looks has their own there, and `inventory` knows nothing of them. `changed` of `menu-slot-handler` hears of clicks on them as on the machine's, and what its answer names of them goes to that player: so a wireless access point of AE2 links the terminal of each player apart. Nothing without such a menu. On the server only.

### record `status-group`

Machines of one kind in a network, for its status window (API 0.4.117).

- `item: item-stack` — What they are; its count does not matter.
- `no-channel: bool` — They need a channel and have none.
- `count: u32`
- `draw: f64` — Energy a tick all of them draw.
- `makes: f64` — Energy a tick all of them could make.

### record `network-status`

How a network is doing, for the window `[machines.menu.status]` (API 0.4.117). Energy is in AE, rates are for a tick.

- `income: f64`
- `usage: f64`
- `stored: f64`
- `most: f64`
- `channel-draw: f64` — What the channels cost.
- `channels: u32`
- `machines: list<status-group>` — At most 4096 kinds of machines.

### `show-status: func(player: string, status: network-status) -> bool`

Shows how a network is doing in the status window a player has open: the menu of a machine of the calling mod with `[machines.menu.status]` (API 0.4.117). The window keeps it until the next call, so the mod sends it again while the player looks (`menu-handler`). False when the player has no such window open. On the server only.

### `open-status: func(player: string, machine: identifier, block: block-ref) -> bool`

Opens the status window of a machine of the calling mod, `[machines.menu.status]`, for a player at another block (API 0.4.158): a tool that shows the network of whatever it is clicked on. `menu-handler` hears of it as of the machine's own, with the block it was opened at, and `show-status` fills it. It closes when the player walks away from the block; when that has nothing to show any more, the mod closes it (`close-menu`). False for a machine without such a window or with slots, and a player in another dimension. On the server only.

### enum `cell-light`

How the light of a cell in a bay shines (API 0.4.118).

- `off` — The block has no power.
- `empty` — The cell is empty: green.
- `open` — There is room: blue.
- `kinds-full` — No room for more kinds: orange.
- `full` — Full: red.

### record `bay-cell`

A cell in a bay of a block with `bays` (API 0.4.118).

- `model: u8` — Its model, by its place among the cells of AE2 from 0: `cell` (any other), `1k_item_cell`, `4k_item_cell`, `16k_item_cell`, `64k_item_cell`, `256k_item_cell`, `1k_fluid_cell` and so on to `256k_fluid_cell`, then `creative_cell`; drawn as `block/drive_<name>` of the block's mod. After those come the models of items with `bay_model` (API 0.4.230), see `bay-model`.
- `light: cell-light`

### `set-bays: func(block: block-ref, cells: list<option<bay-cell>>) -> result<_, string>`

Sets what the bays of a machine of a mod show, all of them at once, the first bay first, none for an empty one (API 0.4.118). Players near see it at once, and it is saved with the machine. Refused: a block without `bays`, more cells than it has bays, a model there is not. On the server only.

### `bay-model: func(item: string) -> option<u8>`

The number of the model an item has in bays (`bay_model` of `[[items]]` of any mod, API 0.4.230), for `bay-cell`; none for an item without one. It stays the same until the server stops: ask once and keep it, but not in a save. On the server only.

### record `sticker`

A small picture flat on the inside of a side of a machine's block (API 0.4.158): paint on the walls around an empty block, a label, a scratch.

- `side: direction` — The side of the block it lies on, seen from inside the block.
- `u: f32` — Where its middle is on that side, two numbers from 0 to 1: along x and z at the bottom and the top, x and y in the north and the south, y and z in the west and the east. It never reaches over the edge.
- `v: f32`
- `picture: u8` — Its place in `textures` of `[machines.stickers]`, from 0.
- `color: u32` — The colour of the picture as `0xrrggbb`; white leaves it as it is.
- `glows: bool` — As bright in the dark.

### `set-stickers: func(block: block-ref, stickers: list<sticker>) -> result<_, string>`

Sets the stickers of a machine of a mod with `[machines.stickers]`, all of them at once, the later ones over the others; none takes them away (API 0.4.158). Players near see it at once, and it is saved with the machine. Refused: a machine without `[machines.stickers]`, a picture past its `textures`, more than 32 of them, no machine in a loaded chunk. On the server only.

### `set-tints: func(block: block-ref, colors: list<option<u32>>) -> result<_, string>`

Gives the faces of a machine's block other colours, `0xrrggbb`, as paint does (API 0.4.174): the first those with `tintindex` 0, the second those with 1, and so on, up to 16. Only faces that have a colour `#rrggbb` in `tachyon:tints` of their model take another one, and those this list has none for keep it; an empty list takes all colours back. Players near see it at once, and it is saved with the machine, but not in the item of the block. Refused: more than 16, a part on a bus, no machine in a loaded chunk. On the server only.

### record `slot-bar`

A bar beside a slot of a machine's menu (API 0.4.190): how far the thing in the slot has come, as the heat of what melts in Tinkers' smeltery.

- `fill: u8` — 0 empty to 255 full; the bar fills from the bottom.
- `mark: u8` — 0 shows the bar; 1, 2 and on show the pictures of `marks` of `[machines.menu.slot_bars]` in its place: too cold, no room, does not melt.

### `set-slot-bars: func(block: block-ref, bars: list<slot-bar>) -> result<_, string>`

Sets the bars beside the slots of a machine's menu with `[machines.menu.slot_bars]`, one for each of its slots in order, the first for its first slot; slots past the list have empty ones (API 0.4.190). Players with the menu open see them with its numbers, on our clients; it is not saved. Refused: a machine without `slot_bars`, more bars than it has, a mark it has not, no machine in a loaded chunk. On the server only.

### record `gate`

What hoppers, pipes and other mods may do with a slot of a machine now (API 0.4.147).

- `sides: list<direction>` — The sides of the block they reach it through; none for a closed one.
- `takes: bool` — Whether they put things in there. Into a slot of the kind `output` too (API 0.4.156): players put nothing there, and what others do the mod says.
- `gives: bool` — Whether they take things out there; never out of an `input`.
- `only: list<item-stack>` — With something in the list only these go in, of what the slot accepts at all.
- `loose: bool` — Whether the components of those do not matter: a worn pickaxe goes for a new one.

### `set-gates: func(block: block-ref, gates: list<gate>) -> result<_, string>`

Says what hoppers, pipes and other mods may do with the slots of a machine with `gates = true` in `mod.toml`, one gate for each slot in their order, all of them at once (API 0.4.147): for rules that depend on how the block is turned and on what the machine is doing. Slots after the last gate are closed, and so are all of them until the mod says something: it is not saved, so a mod says it in `placed` and `loaded` and again when it changes. Players in the menu go by the slots alone, and `sides` in `mod.toml` does not count. Refused for a machine without `gates`, for more gates than slots and for items nobody knows; nothing changes then. On the server only.

### `set-limits: func(block: block-ref, most: list<option<u32>>) -> result<_, string>`

How many things hoppers, pipes and other mods bring into each slot of a machine with `gates = true` at most, by the slots in their order, all of them at once (API 0.4.149): 1 or more, none for as many as the slot holds, which goes for those after the last too. For a machine whose players choose how much waits in it. What is there already stays, players in the menu go by `limit` in `mod.toml` alone, and a comparator takes a slot with so many for full. Like the gates it is not saved. Refused for a machine without `gates`, for more numbers than slots and for 0; nothing changes then. On the server only.

### record `slot-filter`

What automation puts into a slot, of what the slot accepts at all (API 0.4.244).

- `only: option<list<identifier>>` — Only these items, whatever their components, and those of `only-exact`; nothing at all of an empty list, and all without a list.
- `only-exact: list<item-stack>` — Items whose components have to be the same.
- `except: list<identifier>` — None of these.
- `except-exact: list<item-stack>`
- `most: option<u32>` — The most of a stack automation fills it to, if that is less than the slot holds.

### `set-filters: func(block: block-ref, filters: list<slot-filter>) -> result<_, string>`

Says what hoppers, pipes and other mods put into the slots of a machine, one filter for each slot in their order, all of them at once (API 0.4.244): for filters players set, and for what depends on the other slots. Slots after the last take all they accept. It goes with `faces` and `gates`, and players in the menu do not go by it. Not saved: a mod says it in `placed` and `loaded` and again when it changes. Refused for more filters than slots, items nobody knows and a `most` of 0; nothing changes then. On the server only.

### `set-shut: func(block: block-ref, slots: list<u32>, ports: list<u32>) -> result<_, string>`

Shuts slots and ports of a machine for a while (API 0.4.244), for one that gives and takes nothing while it does not work: hoppers, pipes and other mods neither fill nor empty the slots, and through the ports nothing goes, from a bucket in the hand neither. Slots by their places, ports by theirs among `[[machines.ports]]`; what is in neither list is open again. It goes with `faces`, `gates` and the filters, and players in the menu do not go by it. Not saved: a mod says it in `placed` and `loaded` and again when it changes. Refused for slots and ports the machine does not have; nothing changes then. On the server only.

### `set-kind-filters: func(machine: identifier, filters: list<slot-filter>) -> result<_, string>`

The same for all machines of a kind of this mod (API 0.4.244), beside what `set-filters` says of one: what goes in has to pass both. Until the next call or until the server stops: a mod says it as it starts to run in a world. On the server only.

### record `machine-keeps`

What becomes of the slots and numbers of a machine when its block goes (API 0.4.244).

- `slots: list<u32>` — Slots whose things stay with the block's item. They never drop by themselves, not even when the block leaves no item.
- `lost: list<u32>` — Slots that show what another keeps already, or that the code of the mod puts into the item itself: they go with the block.
- `values: list<string>` — Numbers that stay with the item, by their names.

### `set-keeps: func(machine: identifier, keeps: machine-keeps) -> result<_, string>`

What of a machine with `keep_data = true` stays with the block's item beside the mod's data (API 0.4.244), for a mod whose settings say it. For all machines of the kind, until the next call or until the server stops: a mod says it as it starts to run in a world. Refused for another mod's machine, one without `keep_data` unless there are only `lost` ones, and for slots and numbers it does not have. On the server only.

### `placed-from: func(block: block-ref) -> option<item-stack>`

The item this machine was put down from, by a player or by a machine for one, one of it with its components, while `placed` tells of it (API 0.4.244); none at any other time. On the server only.

### `set-drop-components: func(block: block-ref, components: string) -> result<_, string>`

Components the item of this block gets when it drops, in the text of `item-stack`, as the enchantments of the item it was placed from (API 0.4.244); empty for none. Not saved, as the filters. Refused for a machine without `keep_data` and for components nobody knows. On the server only.

### `ask-slots: func(block: block-ref, slots: list<u32>) -> result<_, string>`

Slots of a machine with `gates = true` that ask the mod about each thing before hoppers, pipes and other mods bring it in, besides what their gates say (API 0.4.240), all of them at once: for rules no list can say, as a cell that takes no other cell with something in it. A thing nobody has asked about stays outside, the machine gets a turn, and there the mod answers what `asked-items` tells with `answer-items`. The answer goes for the same item with the same components until the mod gives another one, so a mod whose rules change answers all of them anew. Not saved: a mod says it with the gates. Each call forgets what was asked. Refused for a machine without `gates` and for a slot it has not. On the server only.

### record `slot-question`

What one of these slots asked (API 0.4.240).

- `slot: u32`
- `item: item-stack` — One of the things somebody wanted to bring.
- `takes: option<bool>` — What the mod answered; none until it does.

### `asked-items: func(block: block-ref) -> list<slot-question>`

What the slots of `ask-slots` asked so far (API 0.4.240), the oldest first: the last 16 things for each of these slots and 32 at least (API 0.4.260; before, the last 32 of all). On the server only.

### `answer-items: func(block: block-ref, takes: list<bool>) -> bool`

Answers them: whether each goes in, in the order of `asked-items` (API 0.4.240). Those after the last keep the answer they have. False when there is no such machine. On the server only.

### `set-hatches: func(block: block-ref, hatches: list<tuple<block-pos, u32>>) -> result<_, string>`

The blocks that stand for a machine with `[machines.structure]` and `code = true` (API 0.4.226), all of them at once, each with the number of its kind in `hatches` there, the first 0: through them hoppers, pipes and players reach the machine as far as the kind opens it. For machines whose shape no `pattern` or `walls` can say, as a reactor with chambers. A block that is not one of its kind at that moment is left out. They are not saved, so a mod says them in `placed` and `loaded` and again when one of the blocks comes or goes. Refused for another machine, more than 4096 blocks, one farther than 64 blocks away and a kind that is not there; nothing changes then. On the server only.

### `set-signals: func(changes: list<tuple<block-ref, list<option<u8>>>>) -> u32`

Has machines of mods give redstone signals of their own side by side, many at once (API 0.4.119): six levels in the order of `direction` (down, up, north, south, west, east), none for a side that has nothing to do with redstone, 0 to 15 for the others. An empty list gives a machine back to its `[machines.signal]`, or to none. The signals stay, and are saved with the machine, until the next change. Machines that are not there, blocks that give no redstone (without `[machines.signal]` or `signals` in `mod.toml`) and lists of another length are left out. How many it changed. At the place of a part of a mod (`part-place`) the part gives them (API 0.4.132): its bus gives the level of the part's side out of that side, and the other five are of no use.

### record `side-signal`

A signal out of one side of a machine (API 0.4.244).

- `level: u8` — 0 to 15.
- `strong: bool` — It goes through the block there as well, as a repeater's does (`getDirectSignal`).

### enum `signal-news`

Who is told of the signals of a machine (API 0.4.244).

- `changes` — The blocks beside it and behind the sides that are others now, as with `set-signals`.
- `nobody` — Nobody: who looks for another reason gets the new ones all the same.
- `everybody` — All beside it and behind its strong sides, though nothing may have changed (`updateNeighborsAt`).

### record `given-signals`

The signals of a machine (API 0.4.244).

- `block: block-ref`
- `sides: list<option<side-signal>>` — Six in the order of `direction`; none for a side that has nothing to do with redstone.
- `news: signal-news`

### `give-signals: func(changes: list<given-signals>) -> u32`

The same as `set-signals`, with a strength of its own for each side and a say in who is told (API 0.4.244). A side is strong only on a machine with `signals = "strong"`. A part of a mod on a bus gives its level alone: the bus tells its neighbours itself. How many it changed.

### `signal-in: func(block: block-ref, side: direction) -> u8`

The redstone signal the block at `block` gets from its neighbour on `side`, 0 to 15, as a redstone lamp there would read it (API 0.4.119); 0 where the neighbour is not loaded. At the place of a part of a mod, what its bus gets (API 0.4.132).

### record `power`

What a neighbour gives a block (API 0.4.244).

- `straight: u8` — What it gives by itself, as in `signal-in`.
- `through: list<u8>` — Of a neighbour that lets signals through, the strong ones it gets from its own six neighbours, in the order of `direction`; empty for one that does not. The best of all seven is what the block gets (`Level.getSignal`).

### `power-in: func(block: block-ref, side: direction) -> power`

The signal the block at `block` gets from its neighbour on `side` with what goes through that (API 0.4.244); nothing where the neighbour is not loaded.

### `comparator-in: func(block: block-ref, side: direction) -> option<u8>`

What a comparator at `block` that looks to `side` would read of what is there (API 0.4.260), 0 to 15: how full the neighbour is, or through a solid one the block or the item frame behind it. None where neither says anything to comparators; redstone signals do not count. For blocks that measure as a comparator does.

### `part-place: func(bus: block-ref, side: direction) -> block-ref`

Where the machine of the part of a mod on a side of a bus is (API 0.4.129): there it hears `placed`, `used`, `removed` and its turns, keeps its slots, values and data and answers `get` and the other calls about machines. It is no place in the world but far above it in the same column; `part-of` says which bus and side a place stands for.

### `part-of: func(place: block-ref) -> option<tuple<block-ref, direction>>`

The bus and the side the place of a part stands for (API 0.4.129); none for other places.

### `part-item: func(place: block-ref) -> option<item-stack>`

The item a part of a mod stands on its bus as, by the place of the part (API 0.4.149): with its name, its enchantments and whatever else it had when it was put there, as it comes off again. None for other places. On the server only.

### `lifted: func(block: block-ref) -> bool`

Whether the machine the mod hears of with `removed` right now was not broken: a player lifted its block (`carrying`) and holds it with its slots, values and data (API 0.4.246). What a broken one would drop or give away stays in it then, and comes back with `placed` where the block is put down. False at any other time. On the server only.

### `owner-of: func(block: block-ref) -> option<string>`

The player who put down a machine with `keeps_owner = true` in `mod.toml` (API 0.4.174), as a UUID, the part of a mod on a bus too, by the place of the part. The engine saves it with the machine. None for a machine that a command, another machine or a structure put there, for one that is older than `keeps_owner` in its mod, and without `keeps_owner`. On the server only.

### `set-owner: func(block: block-ref, owner: option<string>) -> bool`

Makes a player the owner of a machine, or nobody with none (API 0.4.216), as Storage Drawers' personal key does; saved with the machine. False when there is no machine there. On the server only.

### record `structure-view`

How the structure of a machine with `[machines.structure]` stood when the engine last looked at it (API 0.4.179).

- `whole: bool` — Whether it is whole.
- `min: block-pos` — The lowest and the highest corner of the blocks it is made of, the machine's own too; the machine's block while it is not whole.
- `max: block-pos`
- `inside: option<tuple<block-pos, block-pos>>` — The lowest and the highest corner of the inside of a whole box, which goes up to the top of its walls without a roof. None for a pattern and while it is not whole.
- `hatches: list<tuple<block-pos, u32>>` — Its hatches, each with the place of its kind among `[[machines.structure.hatches]]`, counting from 0; 0 for hatches without kinds.
- `found: list<tuple<string, list<block-pos>>>` — The places of the blocks of `track`, by its names, in the order of the names: the fuel tanks in the walls of a smeltery. Empty lists while it is not whole.

### `structure-of: func(block: block-ref) -> option<structure-view>`

The structure of the machine at a block (API 0.4.179): where it stands, its inside, its hatches and the blocks `track` names, as the engine found them when it last looked: every `every` ticks and at once when a block of a whole one changes. None where no machine with a structure stands or its chunk is not loaded. On the server only.

### enum `fault-part`

The part of a structure where it went wrong (API 0.4.190).

- `inside` — Inside a box, or where a pattern wants air.
- `wall` — In a wall of a box or a block of a pattern.
- `floor`
- `roof`
- `edge` — On an edge or a corner of a box, the machine's block too when it stands there.
- `size` — A box too small or too large: no block is to blame.

### record `fault`

What is wrong with a structure that is not whole (API 0.4.190).

- `at: option<block-pos>` — The first block that is not what should stand there; none for `size`.
- `part: fault-part`

### `structure-fault: func(block: block-ref) -> option<fault>`

Where the structure of the machine at a block went wrong when the engine last looked at it (API 0.4.190), as Tinkers' smeltery tells what is missing: of a box, the one that has an inside behind the machine. None while it is whole, where it is not known (no box behind the machine at all, a part not loaded) and where no machine with a structure stands. On the server only.

### `structure-fault-size: func(block: block-ref) -> option<tuple<u32, u32, u32>>`

The size of the box `structure-fault` finds too small or too large (its part is `size`), walls and all, along x, y and z (API 0.4.194), for a message that says how large it is; none for other faults. On the server only.

### record `rotation-view`

How a block of a network of rotation turns (API 0.4.185), as the engine last worked it out.

- `speed: f32` — Revolutions a minute toward the positive end of its axis: x, y or z of its `axis`, or of the way it faces. 0 while it stands: no source, overstressed or jammed.
- `stress: f32` — What the blocks of its network take, and what its sources give: `impact` and `capacity` of `[machines.rotation]`, each times the speed of its block.
- `limit: f32`
- `blocks: u32` — How many blocks its network has.
- `overstressed: bool` — Its blocks take more than its sources give, so it stands.
- `jammed: bool` — Its sources turn against each other, the ratios of its blocks disagree, or a block would turn faster than 256 revolutions a minute, so it stands.

### `rotation-of: func(block: block-ref) -> option<rotation-view>`

How the machine with `[machines.rotation]` at a block turns (API 0.4.185): the same numbers the engine writes into its `speed`, `stress` and `limit`, the speed with its fraction. None where no such machine stands or its chunk is not loaded. On the server only.

### `texture-of: func(block: block-ref) -> option<identifier>`

The block whose picture the models of a machine with `retextured = true` take, `minecraft:oak_planks` (API 0.4.179): the models of its `look` and of its item whose JSON has `"loader": "mantle:retextured"` take it for the textures their `retextured` names, and since API 0.4.180 the model of its block in the world too. It comes from `custom_data.texture` of the item that placed the machine and goes back into the items it drops. None for a machine without one, without `retextured`, or where none stands. On the server only. API 0.4.197: in the middle of a roll of loot too (`loot-handler`), and for a block that shows a look of the resource packs the text that names it, `tachyon:look;<folder>;<string>`.

### `set-texture: func(block: block-ref, texture: option<identifier>) -> bool`

Lets a machine with `retextured` look like a block, or with none like its own model (API 0.4.179). False where no such machine stands. On the server only. API 0.4.244: for a block with `tachyon:cut` in its `blockstates` file words follow each block and `-` stands for none, `minecraft:stone+apart|-|minecraft:glass`: `apart` joins the pictures of that place to nothing, any other word shows the pieces with such a `tag`. The words of one place are 1024 letters at most.

### `name-of: func(block: block-ref) -> option<string>`

The name a machine got with a named item or an anvil, as plain text (API 0.4.152), at its place (`part-place`) that of a part on a bus; menus show it in place of their title. None without a name, where no machine stands and where the chunk is not loaded. On the server only.

### `set-name: func(block: block-ref, name: option<string>) -> bool`

Gives a machine, or a part at its place, another name, or takes it away with none (API 0.4.152), as a tool that carries the settings of one machine to another does. It is saved, and the item has it again when the machine is taken down. False where no machine stands. On the server only.

### `parts-at: func(bus: block-ref) -> list<tuple<direction, identifier>>`

The parts of mods on a bus side by side, each with the machine it is, `factory:sensor` (API 0.4.129). Empty where no bus stands or its chunk is not loaded.

### `put-part: func(bus: block-ref, side: direction, item: item-stack) -> bool`

Puts the part an item is onto a side of a bus, as a player does but without taking the item from anybody (API 0.4.129). Where no bus stands, it makes there the bus the part's `block` names. The part's mod hears `placed` with no player. False when the item is no part of a mod, the side is taken, no bus may stand there, somebody is in the way or the chunk is not loaded.

### `take-part: func(bus: block-ref, side: direction) -> option<list<item-stack>>`

Takes the part of a mod off a side of a bus with everything its machine holds, as a wrench does, but gives the items to the caller (API 0.4.129): the part's item first. The bus stays, also without parts. None without a part there.

### `set-part-boxes: func(place: block-ref, boxes: list<tuple<vec3, vec3>>) -> result<_, string>`

Gives the part of a mod at its place boxes of its own, or, at the place of a bus of a mod, its middle (API 0.4.132): from 1 to 16 boxes, each the corners of the least and the most pixels, from 0 to 16 in quarters of a pixel, z out of the part's side as in `[machines.on_bus]`. The part is selected, bumped into and drawn by them, and they are saved with it. An empty list gives back the boxes of `[machines.on_bus]`. Refused: no part of a mod there, more than 16 boxes, a box past 0 to 16, off the quarters or empty.

### `set-part-collision: func(place: block-ref, boxes: list<tuple<vec3, vec3>>) -> result<_, string>`

Gives the part of a mod at its place, or at the place of a bus of a mod its middle, boxes that entities bump into in place of those of `set-part-boxes`, which the crosshair finds (API 0.4.143), as AE2's dense cables are bumped into thinner than they are selected: from 1 to 16 boxes, each the corners of the least and the most pixels, from 0 to 16 in hundredths of a pixel, z out of the part's side. They are saved with the part. An empty list makes them those of `set-part-boxes` again. Refused: no part of a mod there, more than 16 boxes, a box past 0 to 16, finer than hundredths or empty.

### `set-part-light: func(place: block-ref, light: u8) -> bool`

The light, 0 to 15, that the part of a mod at its place gives, or at the place of a bus of a mod its middle (API 0.4.132): the bus gives the light of the brightest of its parts. Saved with the part. False without such a part there.

### `set-part-looks: func(place: block-ref, looks: list<u8>) -> bool`

The numbers of the look of the part of a mod at its place, or at the place of a bus of a mod of its middle, at most 16, 8 before API 0.4.136 (API 0.4.133): they pick the models of the layers of its `[machines.on_bus]`, and since API 0.4.136 their colours and textures. Clients near see them, and they are saved with the part. False without such a part there or with more numbers.

### record `part-screen`

What the front of a part on a bus shows (API 0.4.155): a thing and a line of text under it.

- `item: option<item-stack>` — The item with its components, whatever its count; none for a fluid.
- `fluid: option<identifier>` — The fluid; none for an item. Without both there is only the line.
- `text: string` — The line, at most 32 characters, or nothing.
- `color: u32` — Its colour, `0xrrggbb`.

### `set-part-screen: func(place: block-ref, screen: option<part-screen>) -> result<_, string>`

Shows a thing and a line on the front of the part of a mod at its place, or nothing with none (API 0.4.155), as AE2's storage monitor shows how much of something a network has. The front is the face of the block on the part's side; what is on it turns with the part, glows and is seen from up to 64 blocks. Clients near get it without the look of the bus, so it may change often, and it is saved with the part. In place of a part it may be a machine whose `[machines.look]` has a `screen` (API 0.4.240): the front of its block shows it. Refused: no part of a mod and no such machine there, both an item and a fluid, an item or a fluid nobody knows, a longer line.

### record `screen-piece`

Words of a line on the front of a part (API 0.4.230).

- `text: string` — The key of a translation, which each client looks up in its own language, or a text that is shown as it is; at most 64 characters.
- `args: list<string>` — What the translation has in the places of its `%s`: at most 4, of at most 32 characters.
- `color: u32` — Its colour, `0xrrggbb`.

### `set-part-lines: func(place: block-ref, lines: list<list<screen-piece>>) -> result<_, string>`

Shows lines of coloured text in the middle of the front of the part of a mod at its place, in place of what `set-part-screen` showed there, or nothing with none (API 0.4.230): at most 4 lines of at most 8 pieces. Letters are as large as fits, a pixel of them 0.016 of a block at most. For the rest it is the same as `set-part-screen`: it glows, turns with the part, may change often and is saved, and works for a machine with a `screen` (API 0.4.240). Refused: neither of them there, or more or longer lines, pieces or texts.

### `set-facade: func(bus: block-ref, side: direction, block: option<string>) -> result<_, string>`

Puts a facade on a side of the bus of a mod at `bus` (API 0.4.141): a thin plate with the look of `block` (`minecraft:stone`, or a state with properties), as AE2 puts them on its cables; `none` takes it off. The bus draws it, is bumped into and selected by it, and it stays with the bus in the save. Taking facades off and what they drop is the mod's to do: the engine takes none off and drops none, also when the bus breaks. Refused: no bus of a mod there, or no such block.

### `facade-at: func(bus: block-ref, side: direction) -> option<string>`

The block of the facade on a side of the bus of a mod at `bus`, if there is one (API 0.4.141).

### `set-bus-drops: func(bus: block-ref, drops: option<list<item-stack>>) -> result<_, string>`

What the middle of the bus of a mod at `bus` leaves when the bus breaks, in place of the item of its block (API 0.4.145): a cable and the facades on it, say. The parts on its sides fall as before, after these. The first of them is also what the middle mouse button picks from the middle. An empty list leaves nothing, `none` gives the item of the block back. Saved with the bus. Refused: no bus of a mod there, more than 64 stacks, an item nobody knows.

### `bus-drops: func(bus: block-ref) -> option<list<item-stack>>`

What `set-bus-drops` said the middle of the bus of a mod at `bus` leaves (API 0.4.145); none when it leaves the item of its block.

### `set-bus-sides: func(bus: block-ref, open: list<direction>) -> bool`

Which sides of the bus of a mod at `bus` take parts from the hands of players (API 0.4.146): all of them at first. A part that a player puts on another side goes to the block before it, as where a part stands already; code puts parts on any side (`put-part`), and those that stand there stay. So a dense cable of AE2 takes no parts. Saved with the bus. False without a bus of a mod there.

### `set-parts-opposite: func(player: string, opposite: bool) -> bool`

Whether the parts a player uses on blocks go to the other side of the block than the one that was clicked (API 0.4.174), as in AE2 while Ctrl is held. It counts until the next call or until the player leaves. A key is for the client half of a mod to hear (`input-handler`), and both halves say it: the server puts the part there, the client shows it (`preview-parts`) and has only its own player. False without such a player.

### `preview-parts: func(shown: bool)`

Whether the client shows where the part of this mod that its player holds in the main hand would go: its boxes in white lines, fainter behind something (API 0.4.174). So it does with a facade, an item with `facade_of` in `[items.of_block]`, on a bus with a middle. Off at first. Nobody hears it while the mod starts: say it at the first tick. Ignored on the server.

### record `hand`

The item a machine works with as a player would (API 0.4.32): that in one of its slots, on a block near it in its dimension.

- `machine: block-ref`
- `slot: u32` — The slot, counting from 0.
- `at: block-pos` — The block it works on, at most 16 blocks from the machine along each axis (its `reach` in `mod.toml` since 0.4.84).
- `face: direction` — The face of `at` it works from, as the face a player clicks: a block placed there turns as for a player who stands on that side and looks at `at` from above.

### `place: func(hand: hand) -> bool`

Places the block of the item in the slot at `at`, where a player could place it, with its block entity and the data the item carries; takes one item from the slot. False when the slot holds no block, `at` is taken, something stands in the way or the chunk is not loaded.

### `use-on: func(hand: hand) -> bool`

Uses the item in the slot on the block at `at`: a hoe, an axe or a shovel changes it and wears, a bucket pours or fills, flint and steel lights, bone meal grows, shears and a brush work as in a dispenser, honeycomb waxes copper. A spawn egg lets out its mob, an armor stand stands up and a firework rocket goes up (API 0.4.174). What the item becomes stays in the slot. Whether something happened.

### `dig: func(hand: hand) -> option<list<item-stack>>`

Breaks the block at `at` with the item in the slot as a tool, or with an empty hand: the tool wears and its enchantments count, and a block that needs the right tool leaves nothing without it. What the block leaves comes back here and is not dropped; what a container in it held falls. None when the block does not break: air, fluids, bedrock and the like, or a slot that is not there.

### `dig-part: func(hand: hand) -> option<f32>`

How much of the block at `at` the item in the slot digs in a tick, 1 being all of it (API 0.4.232): the speed of the tool, its Efficiency, the hardness of the block and whether the tool is the right one, as for a player who stands on the ground with it in the main hand. For a machine that takes its time over a block: it adds the parts up, shows them with `world.set-cracks` and calls `dig` at 1. None where `dig` breaks nothing.

### record `blow`

A machine's hit (API 0.4.33): the item in one of its slots, on an entity whose position is at most 16 blocks from the machine along each axis (its `reach` since 0.4.84), in its dimension.

- `machine: block-ref`
- `slot: u32` — The slot, counting from 0.
- `target: string` — The UUID of a living entity; players and armor stands are refused.

### `strike: func(blow: blow) -> bool`

Hits as a player hits at full strength with the item in the slot in the main hand: the damage and knockback of the item, its enchantments (sharpness, smite, fire aspect, knockback and those of mods), the damage type of the item. The weapon wears. The hit counts as a player's: a death leaves what only a player's kill leaves and experience, looting counts, and it all falls where the entity died. No critical hits, no sweeps, no smash of a mace. Whether it hurt.

### `strike-charged: func(blow: blow, charge: f32) -> bool`

As `strike`, by a player who hits before the weapon is ready again (API 0.4.184): `charge` is the attack strength from 0 to 1, as the bar under the crosshair shows it, cut to that (NaN is 0); `strike` hits with 1. As in the game, the damage of the item counts 0.2 + 0.8 × charge² of itself and what enchantments add counts `charge` of itself; above 0.9 the hit is strong, else weak (its sound). Knockback, fire aspect and other effects of enchantments after the hit do not depend on it. An item whose `minimum_attack_charge` is above `charge` hits nothing. Whether it hurt.

### `strike-in: func(machine: block-ref, min: vec3, max: vec3, weapon: item-stack, damage: f32) -> option<bool>`

API 0.4.204. Hit one random living mob intersecting the box, within the machine's reach. No players or armour stands. The machine's built-in weapon gives enchantments and loot, without wearing. Damage is the base attack before enchantments. None for no eligible target or invalid input, otherwise whether the attack hurt. No list of entities crosses the API.

### `use-on-entity: func(blow: blow) -> bool`

Uses the item in the slot on the entity as a player's right click with it does (API 0.4.84): feeds animals, which then breed, heal or grow up, milks a cow or a goat into a bucket and a mooshroom into a bowl, shears, puts on saddles and armour. The item is used up or wears as a player's; a bucket or a bowl fills only alone in its slot, and the filled one takes its place. Refused: an empty slot, players, armor stands, merchants, and wolves, cats, ocelots, parrots and nautiluses that are not tame, for a machine owns nothing. Whether something happened.

### `pick-up: func(machine: block-ref, slots: list<u32>, min: vec3, max: vec3) -> u32`

Takes the items that lie in the box from `min` to `max`, clipped to 16 blocks (its `reach`) from the machine along each axis, into the given slots, as much as fits by the size of the stacks and the limits of the slots; what is left stays on the ground. Kinds and filters of the slots do not count: the machine fills them itself. How many items it took.

### `pick-up-experience: func(machine: block-ref, min: vec3, max: vec3) -> u32`

Takes the experience orbs in that box out of the world: their points.

### `pick-up-experience-up-to: func(machine: block-ref, min: vec3, max: vec3, most: u32) -> u32`

The same for a machine with room for `most` points only (API 0.4.244): the last orb keeps what is over and stays.

### `watch-items: func(block: block-ref, box: option<tuple<vec3, vec3>>) -> bool`

Gives a machine a turn whenever a thing that lies in the world touches a box (API 0.4.149): for machines that gather what falls on them, in place of a look every few ticks. The lower and the upper corner in pixels of its block, -16 to 32, so up to a block around it; none ends it. A thing that lies still counts every fourth tick. It is not saved: a mod says it in `placed` and in `loaded`. At the place of a part of a mod (`part-place`) the pixels are those of its bus, and the part gets the turn. False where no machine with code stands. On the server only.

### `watch-touches: func(block: block-ref, box: option<tuple<vec3, vec3>>, items: bool, others: bool) -> bool`

As `watch-items`, for more than what lies there (API 0.4.244): with `others` a turn comes in every tick in which a creature, a player or anything else that is no item touches the box, as `entityInside` of a block of the game is called; with `items` what lies there counts as it does for `watch-items`. Spectators touch nothing. For blades and drills that hurt who comes near, in place of a look every tick. One machine has one box: this call and `watch-items` replace each other's. On the server only.

### `watch-early: func(block: block-ref) -> bool`

The turn `watch-items` and `watch-touches` give this machine comes in the very tick in which something touches the box, not in the next one (API 0.4.244), as a block entity of the game sees in its own tick what moved before it. It holds until the box is set anew: say it right after that. False where no machine watches a box. On the server only.

### `watch-far: func(block: block-ref, boxes: list<tuple<vec3, vec3>>) -> bool`

Gives a machine a turn when a block in one of the boxes changes, and in every tick in which anything touches one (API 0.4.244): items, creatures, players that are no spectators; an item that lies still counts every fourth tick. For what works along a line, as a beam of light or a stream of air, in place of a look at each of its blocks every tick. The lower and the upper corner of each box in pixels from the corner of its block, up to 256 blocks away along each axis; a block counts when a box reaches into it. The boxes take the place of those before, an empty list ends it; the box of `watch-items` is apart. It is not saved: a mod says it in `placed` and in `loaded`. Chunks that load or go wake nobody. False where no machine with code stands, and when the boxes reach into more than 4096 blocks: then none are watched. On the server only.

### `open-player-menu: func(player: string, menu: identifier) -> bool`

Opens a menu of `[[player_menus]]`, of any mod, for a player: the player's own slots of it, wherever the player is. False when there is no such menu or player, or the player cannot open a menu now (dead, a spectator), and for the window of an order (`window = "order"`, API 0.4.174) with the client of the game, which has none. Since 0.4.92.

### `player-menu-contents: func(player: string, menu: identifier) -> option<list<slot>>`

The slots of a player's menu of `[[player_menus]]` that hold something; none for no such player or menu. Since 0.4.92. Of a player who is not online too (API 0.4.229), as the player's file keeps them; none when the world has no file of the player. What its `shown` slots show while the menu is open is not among them.

### `set-player-menu-slot: func(player: string, menu: identifier, index: u32, item: item-stack) -> result<bool, string>`

Replaces what a slot of a player's menu of `[[player_menus]]` holds, by its number in the menu; whether it took it. Kinds and filters of the slot do not count. Since 0.4.92. In a `shown` slot of the menu the player has open, it shows the item while the menu is open, as `menu-slot-handler.changed` does, and nothing of it is kept (API 0.4.229).

### `open-game-menu: func(player: string, menu: identifier, title: option<text>) -> bool`

Opens a menu of the game for a player, with no block behind it, wherever the player is (API 0.4.229): `minecraft:crafting`, the grid of a crafting table, as the Philosopher's Stone of ProjectE opens it from the hand, and (API 0.4.244) `minecraft:stonecutter`, `minecraft:grindstone`, `minecraft:smithing`, `minecraft:loom` and `minecraft:cartography_table`, as for such blocks aboard something that moves, and (API 0.4.260) `minecraft:anvil`, which sounds and does not wear, as inside the Robit of Mekanism. The title, or the game's. The menu before it closes, as when the player opens a block; this one stays open however far the player goes, and what lies in the grid goes back to the player when it closes. It is a menu of the game: `menu-handler` of no mod hears of it, and `menu-of` shows it without a block. False for another menu, no such player, or a player who cannot open a menu now (dead, a spectator). On the server only.

### `open-menu-of: func(viewer: string, owner: string, menu: identifier, title: option<text>) -> result<_, string>`

Opens a menu of `[[player_menus]]` of this mod with the slots of another player (API 0.4.229), as `/projecte showbag` shows an operator somebody's bag: `viewer` sees what `owner` has there. Of an owner who is online, in any dimension, they are the slots themselves: the owner and everybody who looks change the same, and the menu closes when the owner dies or leaves. Of one who is not online they come from the player's file, as `player-menu-contents` reads it, and only show what was there: no click does anything. The title, or the menu's own. A spectator may look too, and moves nothing. With one player as both it is the player's own menu under that title.  The mod hears of it as of its other menus (`menu-handler`, `menu-slot-handler`, `menu-text-handler`), and `viewing.player` is whoever looks and clicks: `menu-owner-of` says whose the slots are, and `player-menu-contents` of the owner what is in them. What `changed` and `take-shown` answer goes into the slots of the owner; what a `shown` slot shows is for the viewer alone, and after a click of one `changed` comes in the next tick for the others who look at the same slots. Of the slots of an owner who is not online the mod hears `changed` when the menu opens, no clicks and no text, and only `shown` slots of the answer count.  An error for a menu that neither this mod declares nor one with its code (`code_of`, API 0.4.244), for a viewer who is dead or not online, for an owner who is dead or who is not online and has no file in the world, and for the window of an order (`window = "order"`) with the client of the game. On the server only.

### record `menu-owner`

Whose slots an open menu of `[[player_menus]]` shows (API 0.4.229).

- `player: string` — UUID of the player who has the things.
- `read-only: bool` — The player was not online when the menu opened: it shows a copy, in which nothing can be moved.

### `menu-owner-of: func(player: string) -> option<menu-owner>`

Whose slots the menu of `[[player_menus]]`, of any mod, that a player has open shows (API 0.4.229): the player's own, unless `open-menu-of` opened it. None when no such menu is open or there is no such player. On the server only.

## Интерфейс `machine-handler`

The machines of a mod (`interface machines`), a second handler for mods that have some. Build the mod for the world `machine-mod` to export it. Since 0.4.2.

### record `placed`

- `machine: machine`
- `player: option<string>` — UUID of the player who placed it; none for commands, mods and structures.

### record `used`

- `machine: machine`
- `player: string` — UUID of the player.
- `hand: hand`
- `item: item-stack`
- `face: direction` — The face of the block the player clicked (API 0.4.190).
- `cursor: vec3` — Where on the block, from its corner: each from 0 to 1, as `BlockHitResult` of the game less the block's place (API 0.4.190). The casting tank of Tinkers' Construct tells its tank below 0.6875 from its slots above.

### record `pressed`

- `machine: machine`
- `player: string` — UUID of the player.
- `button: string` — The button's id in `mod.toml`.

### variant `machine-event`

- `placed(placed)`
- `removed(machine)` — The block is gone; the machine is as it was. Its items are on the ground, unless a command such as `/setblock` put another block in its place or a player holds the block in their arms (`lifted`).
- `used(used)` — A player clicked the block. `true` keeps the menu closed.
- `pressed(pressed)` — A player pressed a button of the menu.

### `tick: func(machines: list<ticking>) -> list<update>`

The machines whose turn it is in this tick, at most 1024 at a time, all in one dimension. Since API 0.4.229 fewer of those with many full slots, or when the turns before were dear, so that a mod with many machines does not run into the limit of a call; the others come in the calls after it. Machines left out of the answer do not change.

### `on-machine: func(event: machine-event) -> bool`

Only `used` looks at the answer.

## Интерфейс `machine-life-handler`

An optional export: hears when machines of the mod come and go with their chunks, so that a mod that keeps its machines in memory of its own (a network, a multiblock) knows which of them are in the world. A mod that exports it is built for the world `machine-life-mod`. The calls come in the tick before the machines' turns, at most 1024 machines at a time, all of one dimension. A machine that got other data while it stood, by a command or a template, goes with the old ones and comes with the new (API 0.4.154). On the server only. Since API 0.4.110.

### `loaded: func(machines: list<machine>)`

Machines whose chunk came in: the server starts, a player comes near, a chunk loader starts. They get their turn as well.

### `unloaded: func(machines: list<machine>)`

Machines whose chunk went, as they were. They stay in the save with their slots, values and data and come back with `loaded`; a machine whose block is broken is `removed` instead.

## Интерфейс `machine-settle-handler`

An optional export, on the server (API 0.4.147): the mod keeps in memory some of what its machines hold, as a network knows what is in the storage cells of its drives and the items in the slots do not, and writes it down when the engine asks. The engine asks in the middle of what it does, right before something reads or changes a machine with `settles = true` in `mod.toml`: a click in its menu, a hopper, a pipe or another mod at its slots, a command, the save of its chunk, its block breaking. After the answer the mod counts on nothing it kept of these machines before it has looked at their slots again (`inventory.revision` tells whether they are others now): what it gave away is there, and may be gone from there the next moment. A mod that is running just then is not asked: before it has the engine work on such a machine of its own, it writes it down itself. A mod that exports it is built for the world `machine-settle-mod`.

### record `settled`

What a machine holds by the memory of the mod.

- `index: u32` — The place of the machine in the list that was asked about.
- `values: list<s32>` — All its values, or an empty list to leave them. Only the first of them will do (API 0.4.149): the others stay. What others changed of them since the mod last had a turn of the machine, a bucket or a pipe that filled its tank, it need not know of: the engine puts that on top (API 0.4.226).
- `slots: list<slot>` — The slots that hold something else than they say, with what they hold.

### `settle: func(machines: list<block-ref>) -> list<settled>`

The machines somebody is about to look at, at most 64 of one dimension. Those left out of the answer are as the engine has them. Nobody is told of the change: hoppers, comparators and the machine itself see nothing new in it. An empty list says that the world is about to be saved (API 0.4.230): what the mod keeps in memory and saves in its `storage` it writes there now, not after every change. The answer is an empty list then.

## Интерфейс `machine-world-handler`

An optional export, on the server (API 0.4.226): one call a tick for all machines of the mod in a dimension, for a mod that runs them in memory of its own (`machine-settle-handler`) and has them all work every tick, as an energy network and what hangs on it do. It comes after everything else the mod hears of its machines in this tick: those that came, went, were placed or broken, and the turns of those whose slots, values or signal changed; pipes and ports move after it. So what the mod knows of its machines is what they are, and a machine itself needs no `tick` in `mod.toml`. A mod that exports it is built for the world `machine-world-mod`.

### `run: func(dimension: identifier, time: u64)`

The machines of one dimension shall work a tick. `time` is the age of the world in ticks, as `Level.getGameTime` has it. Dimensions without any machine of a mod are left out, but for the two ticks after the last one went and those of `machines.keep-running`; those with machines of other mods only are not. A mod that is out of its time for the tick misses it.

## Интерфейс `old-data-handler`

An optional export, on the server (API 0.4.162): what an older version of the mod saved of its machines, for the mod to bring up to date. Numbers in `values` are saved by name, so more of them, fewer, or another order need none of this; a number with another name or meaning, `data` written another way, and things that moved from one place to another do. The mod counts how it saves its machines with `save_version` in `[mod]` of `mod.toml`, and every machine is saved with that number. Those with a lower one come here once, with their chunk, an item, a command or a structure, before there is a machine: before `loaded`, its menu, hoppers and neighbors. A mod that exports it is built for the world `old-data-mod`.  A machine that stands for a block of a mod of Forge in a world of Minecraft 1.7.10 (`[forge]` of `mod.toml`, API 0.4.178) has all that Forge saved of the block under the key `Forge` of its data, with the old `id`, and the things in it are those of now. What was in `Items` there is in `Items` of the machine too, by the same slots. With `reads_machines` in `[forge]` (API 0.4.181) such a machine comes here whatever the mod counts, and the engine forgets `Forge` once the mod answers with data. While it answers with none, `Forge` stays in the save: the machine begins with its things, and comes here again when its chunk is loaded after the next start of the server, with its `Values` of now and without `Items` under `Forge`, which are in its slots. Go by the key then, not by `version`. Without `reads_machines` the mod never sees `Forge`, which waits in the machine for a version that reads it.

### record `old-machine`

A machine as it was saved.

- `block: block-ref` — Where it will stand, as `machines` has it. Nothing is there yet to ask about.
- `kind: identifier` — The id the machine has now; for a part on a bus, that of the part.
- `version: u32` — The `save_version` it was saved with: 0 from before the mod counted them, and also for data that somebody wrote by hand in a command or a structure, and for what Forge saved, as long as the mod has not saved the machine itself.
- `data: string` — All that is saved of it, as the text of NBT: among the rest `Values`, the numbers by name, `Data`, the bytes of `machines.set-data`, and `Items`, the slots that hold something. A bus has its parts in it by side, `north` and so on; after the bus they come here by themselves.

### `renew: func(machines: list<old-machine>) -> list<option<string>>`

What is saved of these machines shall be this, in their order: all of it, as the text of NBT, or none to leave it as it is. What the text leaves out is gone. Things in `Items` that the machine has no place for, as no slot is of their number, drop beside it (API 0.4.181; they were gone before). At most 256 machines at a time, all of one dimension.

## Интерфейс `menu-handler`

An optional export: hears when players open and close the menus of the mod (API 0.4.114): those of its machines and items and its `[[player_menus]]`. A mod that keeps something up to date for those who look, as a terminal shows what a network holds, starts and stops with them. A mod that exports it is built for the world `menu-mod`. The calls come at the start of the next tick, before the turns of the machines, in the order things happened, at most 1024 menus at a time. A mod that starts again (`/mods reload`) hears `opened` of every menu of it that is open. On the server only.

### `opened: func(menus: list<viewing>)`

Players opened these menus.

### `closed: func(menus: list<viewing>)`

These menus closed: the player closed them, went away, died or changed dimension, another menu took the place, the machine or the item went, or a mod called `close-menu`.

## Интерфейс `menu-slot-handler`

An optional export: a turn of the mod in the middle of a click on the menu of one of its machines (API 0.4.115), so that what the menu shows is right when the player sees the click: the result of a crafting grid, a preview. A mod that exports it is built for the world `menu-slot-mod`. The calls come at once, one or two for a click; a mod that is busy or out of its time for the tick misses them, and its machine still gets a turn for the changed slots next tick. Of the menus inside items of the mod too (API 0.4.157): there `viewing` has the slot of the player with the item and no block, `changed` comes after every click and when the menu opens, and what the mod says goes into the slots of the item. Of its `[[player_menus]]` too (API 0.4.229): `viewing` has neither block nor slot, `changed` comes after every click and in the tick after the menu opens, after `menu-handler.opened`, and what the mod says goes into the player's own slots of the menu. There a mod that missed a click hears `changed` in the next tick, when no click can be taken back any more. What `shown` slots of an item or a player's menu show is not kept with them: it stays while the menu is open. On the server only.

### enum `shown-take-kind`

How a click takes from a `shown` slot.

- `one` — A left click: onto the mouse. A key over the slot too (API 0.4.229): what the drop key takes falls at the player's feet, what a number key or that of the other hand takes goes into that slot of the player.
- `stack` — A right click: onto the mouse as well, as many as fit.
- `move` — A click with Shift: into the player's inventory.

### record `shown-take`

A click on a `shown` slot of the menu of a machine of the mod, or a key over it (API 0.4.229). The drop key does nothing while the mouse carries something, a number key and that of the other hand do nothing while that slot of the player holds something.

- `viewing: viewing`
- `slot: u32` — The slot, counting from 0 as `update.slots` does.
- `kind: shown-take-kind`
- `shown: item-stack` — What the slot shows now.
- `room: u32` — How many of it fit where they go: with what the mouse carries, or into the player's inventory. For the drop key (API 0.4.229) how many it takes: 1, with Ctrl a full stack. A mod that gives none of 1 is asked once more with all that the slot shows (API 0.4.232), as the game throws the whole result of a craft.

### record `shown-taken`

What a click on a `shown` slot gives.

- `item: item-stack` — The items for the mouse or the inventory, at most `room` of them; with 0 or air none.
- `slots: list<slot>` — Slots of the machine to change at once, as `update.slots` does: what was used up, what it shows next.

### `changed: func(viewing: viewing) -> list<slot>`

A click, a drag or a recipe viewer's `arrange` changed slots of the menu of a machine of the mod: slots of the machine to change at once, as `update.slots` does, `shown` ones too. The player sees them with the result of the click. `machines.refuse-click` takes the click back instead (API 0.4.174). A click on a `config` slot of a machine comes here even when it changed nothing (API 0.4.229); `machines.clicked` tells which slot it was.

### `take-shown: func(take: shown-take) -> option<shown-taken>`

A click on a `shown` slot: what it gives, or none for nothing.

## Интерфейс `menu-text-handler`

An optional export: what players type into the field of a menu of the mod (`name` in `[machines.menu]` and `[items.inventory.menu]`, API 0.4.158): the name a press is to write, what to look for. A mod that exports it is built for the world `menu-text-mod`. On the server only.

### `typed: func(viewing: viewing, text: string) -> list<slot>`

The text in the field now, at most 32 characters; the field is empty when a menu opens, and nothing comes then. The answer is slots of the machine or the item to change at once, as `menu-slot-handler.changed` gives them.

## Интерфейс `networks`

Energy, fluids and things on their way between machines (`[[machines.ports]]`, `[[fluids]]` and `[[pipes]]` in `mod.toml`). The engine moves them without a call into a mod; here a mod looks at them. The amounts are values of the machines: a turn or `machines.set-value` changes them. On the client (API 0.4.244) only what mods declared about fluids: `fluids`, `traits`, `sounds-of`, and `number-of` and `data-of` for fluids without data, with the numbers the server has. Since 0.4.13.

### record `fluid`

- `number: s32` — What the value `kind` of a port holds when this fluid is in it; 0 is none. It can be another one after the next start: keep the id where you keep it yourself.
- `id: identifier`
- `name: string` — Its name in English.
- `bucket: option<identifier>` — The item that is a bucket of it.

### record `network`

Pipes that are joined, or a machine and those it feeds without a pipe.

- `carries: string` — `energy`, `fluid`, `items` or a name of a mod.
- `pipes: u32` — 0 between machines that touch.
- `ends: u32` — Ports of machines on it, or sides of containers for `items`.
- `moved: s64` — What went through in the last tick.

### `fluids: func() -> list<fluid>`

Every fluid for tanks and pipes: water, lava and those of the mods.

### record `fluid-traits`

What a fluid is like beside its name, as `FluidType` of Forge has it (API 0.4.179): the keys of `[[fluids]]` in `mod.toml`, or those of the fluid it flows as.

- `id: identifier`
- `light: u8` — The light of its block in the world, and of machines that show it (`light_of`), 0 to 15.
- `temperature: s32` — In kelvin: water 300, lava 1300.
- `viscosity: s32` — Water 1000, lava 6000: the more, the slower it spreads in the world.
- `density: s32` — Water 1000, lava 3000; below 0 for what is lighter than air.

### `traits: func() -> list<fluid-traits>`

What every fluid is like, in the order of `fluids` (API 0.4.179).

### `at: func(block: block-ref) -> list<network>`

The network of a pipe, or all that a machine or a container is at; loaded chunks only.

### record `tank`

A tank for fluids that a side of a block reaches (API 0.4.112): a port of a machine that carries a fluid, or a cauldron.

- `port: u32` — The port's place among the machine's `[[machines.ports]]`, counting from 0; 0 for a cauldron.
- `fluid: option<identifier>` — The fluid in it; none when it is empty.
- `amount: u32` — How much, in thousandths of a bucket.
- `capacity: u32` — The most it holds. The ports of one `pool` share it: what the others hold leaves less room.
- `takes: bool` — Whether fluid goes in through this side.
- `gives: bool` — Whether fluid comes out through this side.

### `tanks-at: func(at: block-face) -> option<list<tank>>`

The tanks a side of a block reaches, as a pipe for fluids at that side reaches them (`face` is the block's side, `up` its top; API 0.4.112): the ports of a machine open there by their `sides`, `[machines.faces]` and the modes players set, every port through a hatch of its structure, a cauldron of water or lava, or an empty one. None when there is none of them, the structure is not whole or the chunk is not loaded. On the server only.

### `pour-at: func(at: block-face, fluid: identifier, amount: u32, simulate: bool) -> result<u32, string>`

Pours up to `amount` of a fluid in through a side, as a pipe does: into the tanks that take it there, those of machines that use it first, as much as their room and their `rate` in this tick let in; a machine waiting for it gets its turn. A cauldron takes water a layer, a third of a bucket, at a time and lava only by the bucket. How much went in; with `simulate` nothing changes and the answer is how much would. Refused for a fluid nobody declared or a side that reaches no tank. On the server only. Since API 0.4.112.

### `fill-at: func(at: block-face, fluid: identifier, amount: u32, simulate: bool) -> result<u32, string>`

As `pour-at`, all at once (API 0.4.229), as from a bucket and not through a pipe: the `rate` of the ports holds nothing back, and what goes in does not count toward it. For an item that fills a tank with a click: `IFluidHandler.fill` of Forge. On the server only.

### `draw-at: func(at: block-face, fluid: identifier, amount: u32, simulate: bool) -> result<u32, string>`

Draws up to `amount` of a fluid out through a side, from the tanks that give it there, those of machines that make it first, as much as they hold and their `rate` lets out in this tick; a cauldron gives whole layers. How much came out; with `simulate` nothing changes. Refused as `pour-at` is. On the server only. Since API 0.4.112.

### record `store`

A store of energy, or of another amount that is no fluid, that a side of a block reaches (API 0.4.176): a port of a machine.

- `port: u32` — The port's place among the machine's `[[machines.ports]]`, counting from 0.
- `amount: u32`
- `capacity: u32` — The most it holds.
- `takes: bool` — Whether it goes in through this side.
- `gives: bool` — Whether it comes out through this side.

### `stores-at: func(at: block-face, carries: string) -> option<list<store>>`

The stores of `carries` (`energy`, or an amount of a mod, as ports name it) that a side of a block reaches, as a cable at that side reaches them (API 0.4.176): the ports of a machine open there as for `tanks-at`, machines of other mods too. None when there are none of them, the structure is not whole or the chunk is not loaded. Fluids are in `tanks-at`. On the server only.

### `feed-at: func(at: block-face, carries: string, amount: u32, simulate: bool) -> result<u32, string>`

Puts up to `amount` of `carries` in through a side, as a cable does, however far away the machine is: into the stores that take it there, those of machines that use it first, as much as their room and their `rate` in this tick let in; a machine waiting for it gets its turn. How much went in; with `simulate` nothing changes and the answer is how much would. Refused for a side that reaches no such store, for `fluid` and for `items`. On the server only. Since API 0.4.176.

### `drain-at: func(at: block-face, carries: string, amount: u32, simulate: bool) -> result<u32, string>`

Takes up to `amount` of `carries` out through a side, from the stores that give it there, those of machines that make it first, as much as they hold and their `rate` lets out in this tick. How much came out; with `simulate` nothing changes. Refused as `feed-at` is. On the server only. Since API 0.4.176.

### record `fluid-data`

A fluid with data of its own (API 0.4.180), as a `FluidStack` of Forge with a tag: a potion in the fluid `tconstruct:potion`. The data goes with the fluid through ports, pools, pipes, buckets, bottles, items with `[items.fluid]` and recipes, and is saved with the machine. Calls that take a fluid by its id (`pour-at`, `draw-at`, `items.set-fluid`) mean it without data; those that tell an id (`tanks-at`, `items.fluid`, `fluid-offer-handler`) tell that of the fluid, without its data.

- `fluid: identifier`
- `data: string` — Components as an SNBT compound, as `item-stack.components` has them: `{"minecraft:potion_contents":{potion:"minecraft:healing"}}`; empty for none.

### `number-of: func(fluid: identifier, data: string) -> result<s32, string>`

The number of a fluid with data (API 0.4.180): what the value `kind` of a port holds when it is in it, what `recipes.fluid-amount` and the calls below take. Two fluids with the same data have one number, and do not mix with the same fluid with other data. An empty `data` is the number of `fluids`. The numbers hold while the server runs; keep the id and the data where you keep them yourself. Refused for a fluid nobody declared, data that is no compound or longer than 8 KiB, and when 32767 fluids with data are there already; on the client for any data.

### `data-of: func(number: s32) -> option<fluid-data>`

What a number of a fluid stands for: the fluid and its data, an empty one for those of `fluids` (API 0.4.180). None for 0 and for a number nobody gave, on the client for all with data.

### record `fluid-sounds`

The sounds of a vessel with a fluid (API 0.4.197).

- `fill: identifier`
- `empty: identifier`

### `sounds-of: func(number: s32) -> option<fluid-sounds>`

What is heard when a bucket takes the fluid of this number and when it gives it away (API 0.4.197): what `sounds` of `[[fluids]]` says, else the game's own. None as for `data-of`.

### `tank-numbers-at: func(at: block-face) -> option<list<s32>>`

The numbers of the fluids in the tanks of `tanks-at`, in their order, 0 for an empty one: so the data of what they hold is known (API 0.4.180). None as for `tanks-at`.

### `pour-number-at: func(at: block-face, fluid: s32, amount: u32, simulate: bool) -> result<u32, string>`

As `pour-at`, with the fluid by its number, its data with it (API 0.4.180). Refused for 0 and a number nobody gave.

### `draw-number-at: func(at: block-face, fluid: s32, amount: u32, simulate: bool) -> result<u32, string>`

As `draw-at`, with the fluid by its number (API 0.4.180): only that fluid with that data comes out.

### `offered-numbers: func() -> list<s32>`

While `fluid-offer-handler.offered` runs (API 0.4.183): the numbers of the fluids of its offers, in their order, with their data, as `number-of` gives them, so the mod knows which potion comes; `fluid` of an offer names the fluid without its data. Empty outside that call. On the server only.

## Интерфейс `fluid-offer-handler`

An optional export, on the server (API 0.4.179): fluid offered to ports with `asks = true` in `mod.toml`. Before pipes, buckets, dispensers, slots with `bucket` and `networks::pour-at` put a fluid into such a port, the engine asks the mod how much of it the port takes, as the casting table of Tinkers' Construct takes only a fluid that has a recipe with the cast on it, and only as much as the recipe needs. A pipe asks once a tick while fluid waits for the port. A mod with such ports but without this export takes nothing in through them. A mod that exports it is built for the world `fluid-offer-mod`.

### record `fluid-offer`

Fluid that would go into a port.

- `machine: block-ref`
- `port: u32` — The port's place among the machine's `[[machines.ports]]`, counting from 0.
- `fluid: identifier` — Without its data; `networks.offered-numbers` tells the number with the data (API 0.4.183).
- `amount: u32` — The most that would go in now, by the port's room and `rate`, in thousandths of a bucket.

### `offered: func(offers: list<fluid-offer>) -> list<u32>`

How much of each offer goes in, in the same order, each no more than its `amount`; what is missing takes nothing. The answer is for now: nothing is held back for later. What the mod asks the game for meanwhile is read, and what it changes is done.

## Интерфейс `fluid-store-handler`

An optional export, on the server (API 0.4.244): ports of fluid with `code = true` in `mod.toml`, whose tanks only the code of the mod knows, as an `IFluidHandler` of NeoForge: one that takes everything, that draws out of the world, that lets a fluid into one of its tanks only, or that is another tank by the side it is asked from. The engine keeps nothing of them. It asks about them once a tick for a network of pipes that reaches one, and when the code of a mod looks, pours or draws there (`networks.tanks-at`, `pour-at`, `fill-at`, `draw-at`); a port nothing reaches costs nothing. While the mod itself runs its ports are not asked: they hold and take nothing then. A mod with such ports but without this export has empty ones. The world is `fluid-store-mod`.

### record `fluid-store`

A port as it is reached.

- `machine: block-ref`
- `port: u32` — The port's place among the machine's `[[machines.ports]]`, counting from 0.
- `face: option<direction>` — The side of the machine, or of the hatch of its structure, that is asked.

### record `store-tank`

- `fluid: s32` — The number of its fluid with its data (`networks.fluids`), 0 for an empty tank.
- `amount: u32` — What it holds and what it has room for in all, in thousandths of a bucket.
- `capacity: u32`
- `gives: u32` — How much of its fluid would come out through this side now, from all the tanks of the port together.

### record `store-tanks`

- `tanks: list<store-tank>`
- `holder: option<block-pos>` — The block whose tanks these are, when it is another: the blocks of one big tank are one store, and a network that reaches two of them counts what is in it once.

### record `store-move`

- `store: fluid-store`
- `fluid: s32`
- `amount: u32`
- `out: bool` — Out of the port, else into it.
- `simulate: bool` — Nothing changes yet: only how much would go.

### `tanks: func(stores: list<fluid-store>) -> list<store-tanks>`

The tanks of each port, in the same order.

### `moved: func(moves: list<store-move>) -> list<u32>`

Moves fluid, one after another: how much went of each, no more than its `amount`. What would go in or come out by `gives` and by `simulate` has to go when it is asked for in the same tick, for on the other end of the pipe it is counted on. What the mod asks the game for meanwhile is read, and what it changes is done.

## Интерфейс `recipes`

Recipes of every type: the game's and those of mods (`recipe_types` in `mod.toml`). They come from `data/<namespace>/recipe`, and `/reload` reads them again. Since 0.4.2. On the client every function answers by the recipes the client has from our server, the same data as the server's, so a screen of the client half shows what the server will make: `get`, `of-kind` and `find` since API 0.4.179, the others since API 0.4.184. There the client knows no data of a fluid with data: in `find-with-fluids` such a fluid is its fluid without data, so an ingredient that wants data never takes it, and a fluid with data a recipe makes has the number the server told of one that looks the same, else that of its fluid. Recipes of code (`crafting-handler`) come only from the mods that run on that client: a mod the client does not have, or a handler that answers nothing there, makes nothing on the client. So it is with the results that a mod assembles (`assembly-handler`, API 0.4.229). On a server that is not ours the client has no recipes of packs.

### record `recipe`

- `id: identifier`
- `kind: identifier` — Its `type`: `minecraft:smelting`, `factory:crushing`.
- `json: string` — The whole file, for fields of the mod's own (times, energy, chances).

### record `taken`

Items a recipe takes out of one of the inputs.

- `input: u32` — The place in the list given to `find`.
- `count: u32`

### record `found`

A recipe that fits.

- `recipe: recipe`
- `taken: list<taken>`
- `results: list<item-stack>` — What `result` or `results` say; empty when the recipe has another form.

### record `crafted`

A crafting grid after crafting once.

- `recipe: identifier`
- `result: item-stack`
- `remainders: list<item-stack>` — What stays in each slot of the grid (buckets), `minecraft:air` for nothing.

### `get: func(id: identifier) -> option<recipe>`

### `of-kind: func(kind: identifier) -> list<recipe>`

Every recipe of a type, by id.

### `of-kind-from: func(kind: identifier, start: u32, count: u32) -> list<recipe>`

So many of the same list from a place on (API 0.4.253), for a mod that reads thousands a few in a tick: `of-kind` copies the files of all at once. The list is another one after `data-reloaded`.

### `kinds: func() -> list<identifier>`

Every type `of-kind` has recipes of, sorted (API 0.4.229): the game's, those of mods and the engine's own, so a mod can walk all recipes. A type no file has a recipe of, or whose recipes `remove` took away, is not here. Recipes that `crafting-handler` code answers are not files, and their types are not here unless files have them too.

### `find: func(kind: identifier, inputs: list<item-stack>) -> option<found>`

The recipe of a type these inputs are enough for. Its `ingredient` or `ingredients` each take from one input: an item id, a `#tag`, a list of ids, or an object with `item`, `tag` or `ingredient` and a `count`. Of several recipes that fit, the one with more ingredients wins, then the one whose id comes first. Inputs may be left over. Recipes with a pattern or fields of their own in place of these never fit. Recipes that take fluids never fit here, and the fluids a recipe makes are not in `results`: see `find-with-fluids`.

### `craft: func(width: u32, height: u32, grid: list<item-stack>) -> option<crafted>`

Crafts in a grid of `width` times `height` slots (81 at most), row by row, as a crafting table does. An empty slot is `minecraft:air`. On the client too since API 0.4.184. Where a mod assembles the result (`assembly-handler`, API 0.4.229) that mod is asked, here and in `craft-by`; none when it makes nothing and when it cannot answer now, as in a call of its own: a mod does not get its own assembled results here while its code runs.

### record `made`

What a workstation makes, and by which recipe (API 0.4.135).

- `recipe: identifier`
- `result: item-stack`

### `smith: func(template: item-stack, base: item-stack, addition: item-stack) -> option<made>`

What a smithing table makes of a template, a base and an addition, as its three slots take them (API 0.4.135); none when no recipe fits. Nothing is used up. On the client too since API 0.4.184.

### `cuts: func(input: item-stack) -> list<made>`

What a stonecutter offers for an input, in the order its screen shows them (API 0.4.135): the choices players save, AE2's patterns among them, are places in this list. Nothing is used up. On the client too since API 0.4.184.

### `all-crafts: func(width: u32, height: u32, grid: list<item-stack>) -> list<identifier>`

Every recipe of a crafting table that takes a grid, by its id and in the order `craft` looks at them (API 0.4.254): for a table that lets the player choose where several fit. `craft-by` says what each makes. Only recipes of files; those of code (`crafting-handler`) are left to `craft`. On a client this gives nothing.

### record `anvil-work`

What an anvil offers for two items (API 0.4.254).

- `result: item-stack` — `minecraft:air` when nothing comes of it.
- `cost: u32` — The levels it costs; a player outside creative needs as many, and a result of cost 0 cannot be taken.
- `used: u32` — How many of the second item go: all of them in a union or for a book, some when they are repair material, none when the item is only renamed.

### `anvil: func(input: item-stack, addition: item-stack, name: option<string>, creative: bool) -> option<anvil-work>`

What an anvil makes of an item, of what is put beside it (`minecraft:air` for nothing) and of the name written in its field, as the game's own screen does it (API 0.4.254). An empty `name` takes the item's own name off, and none leaves it as it is. A name is cleaned as the field cleans it; one of more than 50 letters is not taken. `creative` lifts the limits that creative lifts: too expensive, and enchantments that do not suit the item. Nothing is used up and nobody pays. On a client this gives nothing.

### `craft-by: func(recipe: identifier, slots: list<item-stack>) -> option<crafted>`

What one recipe makes of the slots of its workstation (API 0.4.151): the nine of a crafting table row by row, the three of a smithing table (template, base, addition) or the one of a stonecutter, empty ones as `minecraft:air`. `craft`, `smith` and `cuts` look for a recipe; this keeps to the one it is given, as an encoded pattern of AE2 does. Nothing is used up. None when the recipe does not fit the slots, is of another kind or is gone, and for recipes of code (`crafting-handler`), which have no file. On the client too since API 0.4.184.

### record `needs`

What a recipe takes (API 0.4.151).

- `ingredients: list<list<identifier>>` — For each ingredient, every item that will do, those of its tags too, in the order of the recipe.
- `items-only: bool` — Whether only the items count, whatever their components: so for shaped and shapeless recipes and for stonecutters, not where the result takes something over from an item nor where a mod assembles it (`assembly-handler`, API 0.4.229).

### `needs-of: func(recipe: identifier) -> option<needs>`

The ingredients of a recipe of a crafting table, a smithing table or a stonecutter (API 0.4.151); none for one of another kind and for an id nobody knows. On the client too since API 0.4.184.

### record `ingredient-needs`

What one ingredient takes (API 0.4.229).

- `items: list<identifier>` — Every item that will do, those of its tags too.
- `items-only: bool` — Whether only the item counts, whatever its components.

### `needs-of-ingredient: func(json: string) -> result<ingredient-needs, string>`

The items an ingredient takes, written as JSON as recipe files have it (API 0.4.229). `needs-of` knows the workstations of the game; this is for a mod that reads recipes of other kinds in `json` itself: cooking recipes and those of other mods' types. An ingredient is an item id, a `#tag`, a list of ingredients, an object with an `ingredient`, a `tag` or an `item`, whatever stands beside it (a `count`, say), or one with a `type`: those of NeoForge and Forge (`compound`, `difference`, `intersection`, `components`, `nbt`, `partial_nbt`), and those a mod answers in `ingredient-handler`, whom the engine asks. A tag nobody filled takes nothing. An error says why the text is no ingredient of items, names an item nobody has, or says that the mod of such a type cannot answer now: none can about its own types inside this call. On the client the same, by the recipes and tags the client has from our server.

### record `fluid-amount`

A fluid and how much of it, in thousandths of a bucket. Since 0.4.30.

- `fluid: s32` — Its number, as in `networks.fluids` and in the value `kind` of a port.
- `amount: u32`

### record `found-with-fluids`

A recipe that fits items and fluids. Since 0.4.30.

- `recipe: recipe`
- `taken: list<taken>` — Items out of `inputs`.
- `drained: list<taken>` — Fluids out of `fluids`: `input` is the place there, `count` thousandths of a bucket.
- `results: list<item-stack>`
- `fluid-results: list<fluid-amount>` — The fluids it makes, in the order of the file.

### `find-with-fluids: func(kind: identifier, inputs: list<item-stack>, fluids: list<fluid-amount>) -> option<found-with-fluids>`

As `find`, with the fluids at hand, a tank each. An ingredient or a result that is an object with `fluid` (an id, a `#tag` of fluids or a list of them) or with `amount` is a fluid: `amount` thousandths of a bucket, a bucket without it. Every fluid ingredient takes from one tank. Recipes with a fluid nobody has, as a result, never fit. Since 0.4.30; on the client too since API 0.4.184.

### `remove: func(ids: list<identifier>) -> u32`

Takes recipes away until the data is read again (API 0.4.190), as `mantle/remove_recipes` of Mantle and the recipe removals of other loaders do: none of them is made by a crafting table, a furnace, a stonecutter or a smithing table, `get`, `of-kind`, `find` and `craft` do not find them, and the recipe books and catalogues of players do not show them (clients of the game get their books anew, as after `/reload`). Recipes of any type, of mods too, by id. `/reload` brings them all back: take them away again in `data-reloaded`. How many of them there were. On the server only; on a client nothing happens and the answer is 0.

### `restore: func(ids: list<identifier>) -> u32`

Brings back recipes `remove` took away (API 0.4.190); how many of them came back.

### `removed: func() -> list<identifier>`

The ids of the recipes `remove` took away (API 0.4.190), since the data was read.

## Интерфейс `crafting-handler`

Recipes of crafting grids that the code of a mod makes (API 0.4.137): what a recipe file cannot say, as the game's `CustomRecipe`: a recipe that copies what is in an item, a knife that stays in the grid and wears, a plate with the look of any block. The engine asks when no recipe of the data fits a grid: the crafting table, the grid of the inventory, the crafter and `recipes.craft` of other mods; mods in the order they load, and the first answer wins. On the client `recipes.craft` asks the mods that run there (API 0.4.184).

### record `crafting-grid`

A crafting grid without its empty rows and columns at the edges, as recipes see it.

- `width: u32`
- `height: u32`
- `items: list<item-stack>` — Row by row, `width` times `height` of them; an empty cell is air with count 0.

### record `grid-craft`

What a grid makes.

- `recipe: identifier` — The id of the recipe, for statistics and advancements.
- `result: item-stack`
- `remaining: list<item-stack>` — What stays in each cell after one craft, in the order of `items` of the grid: an empty bucket, a knife that wears. Cells past the end of the list keep nothing.

### `craft: func(grid: crafting-grid) -> option<grid-craft>`

What the grid makes, if a recipe of the mod fits it. It runs without the world: what the code asks of the game gets nothing back and is not done, so read what it needs beforehand. A recipe of code is special, as `CustomRecipe` is: it needs no unlocking where crafting is limited to the recipes a player knows, and the recipe book does not show it.

## Интерфейс `assembly-handler`

What crafting recipes make where the code of a mod assembles the result (API 0.4.229), as a recipe class with an `assemble` of its own and a handler of Forge's `ItemCraftedEvent` do: a battery made of batteries takes over what they hold. The recipes are files all the same: they are in the recipe book, they unlock, crafters make them. `mod.toml` says what the engine asks about, and without that nothing is asked:  - `[[recipe_types]]` with `like = "minecraft:crafting_shapeless"` (or `minecraft:crafting_shaped`) and `assembled = true`: the files of the type have the fields of that type, the engine treats them as its recipes in everything, and what a grid makes by them the mod of the type says; - `[[items]]` with `assembled = true`: when any other crafting recipe makes the item, one of the game's types, of a pack or of another mod, the mod of the item says what comes out. Of another mod's assembled type that mod is asked first, and this one about its answer.  The engine asks when it needs to know what the grid makes, before anybody takes it: for the result slot of a crafting table and of the inventory whenever what lies in the grid changes, between the crafts of one click with Shift too, for a crafter when it crafts and in every tick while a player has it open, for compacting drawers, and in `recipes.craft` and `craft-by`. The player takes the very stack that was shown. So answer from the question alone and change nothing of the mod's own: nobody may ever take it, and equal questions of one click are asked once. What players took, `item-crafted` tells (`happenings`).  Where the mod does not answer, the grid makes nothing, never what the file says: when it says none, is off or crashed, has no such handler, names an unknown item or component or more than the item stacks to. In a call of its own or over its budget for the tick it is asked again in the next tick for the menus players have open; the ingredients stay where they are. The recipe book, the recipe viewer and `recipes.needs-of` go by the file: they show its `result`.  It runs without the world, as `crafting-handler` does: what the code asks of the game gets nothing back, so read what it needs beforehand (fields of its own in the recipe files, say, with `recipes.of-kind` in `data-reloaded`). Recipes of `crafting-handler` are not asked about: their mod says the whole result itself. On the client the client half of the mod is asked for `recipes` there.

### record `assembling`

A grid whose recipe is found.

- `recipe: identifier` — The id of the recipe.
- `kind: identifier` — Its `type`: that of the mod, or any other when the mod is asked about its item.
- `width: u32` — The grid without its empty rows and columns at the edges, as recipes see it.
- `height: u32`
- `grid: list<item-stack>` — Row by row, `width` times `height` of them. Each cell has the one item a craft takes of it, with all its data, however many lie there; an empty cell is air with count 0.
- `result: item-stack` — What the recipe makes without the mod: the `result` of its file, with what the engine itself carries over (`[items.charge]`), or what the mod of the type said before.

### `assemble: func(what: assembling) -> option<item-stack>`

What the grid makes; none makes nothing. What stays in the cells (a bucket, an item with `crafting_remainder`) the engine sees to, whatever the answer.

## Интерфейс `station-handler`

What grindstones and anvils make where the code of a mod says it (API 0.4.269), as `GrindstoneEvent`, `AnvilUpdateEvent` and the item methods `getXpRepairRatio`, `isRepairable` of Forge and NeoForge do.  Both are asked whenever the slots change, before the game's own rules, with everything that lies there; mods in load order until one does not `pass`. Answer from the question alone and change nothing of the mod's own: nobody may ever take what is shown. The player takes the very stack that was shown. It runs without the world, as `crafting-handler` does: what the code asks of the game gets nothing back. A mod in a call of its own, over its budget for the tick or crashed passes, and so does an answer with an unknown item or component; the log says so.

### record `grinding`

What lies in a grindstone; an empty slot is air with count 0.

- `top: item-stack`
- `bottom: item-stack`

### record `ground`

What a grindstone makes. Taking it uses up both slots whole.

- `result: item-stack`
- `experience: option<u32>` — Points of the orbs that fall out; none as the game counts them, by the enchantments of both slots, curses aside.
- `gives: list<item-stack>` — What the player gets besides, when the result is taken: into the inventory, and at the feet what does not fit.

### variant `grinds`

The answer about a grindstone.

- `pass` — The game's own rules.
- `nothing` — It makes nothing.
- `made(ground)`

### record `forging`

What lies in an anvil; the left slot is never empty, the right one may be air with count 0.

- `left: item-stack`
- `right: item-stack`
- `name: option<string>` — The name typed, if any; empty takes the name off.
- `creative: bool` — The player pays nothing, as in creative.

### record `forged`

What an anvil makes.

- `result: item-stack`
- `cost: u32` — In levels, at least 1: the anvil gives nothing away for free. From 40 up the window calls it too expensive outside creative, as the game does, but it can be taken.
- `uses: u32` — How many of the right slot it uses up; 0 leaves them. The left slot is always used up.

### variant `forges`

The answer about an anvil.

- `pass` — The game's own rules.
- `nothing` — It makes nothing.
- `made(forged)`

### `grind: func(what: grinding) -> grinds`

### `forge: func(what: forging) -> forges`

## Интерфейс `ingredient-handler`

Ingredients of recipes of the game's types that the code of a mod tests (API 0.4.190), as the `Ingredient`s of Forge and NeoForge mods with their own serializers: an object with a `type` in the namespace of the mod (`{"type": "tconstruct:no_container", "match": [...]}`), or `{"type": "tachyon:code", "code": "<mod>:<name>", ...}`, anywhere an ingredient of a crafting table, a furnace, a stonecutter or a smithing table stands, inside the ingredients of NeoForge (`neoforge:compound`, `difference`, `intersection`) too. The engine asks the mod of the namespace; without one the ingredient takes nothing.  `items` is asked once per ingredient each time the data is read: the items the recipe book, the catalogue and `recipes.needs-of` show for it, and those the engine asks `matches` about; a stack of another item does not fit. Both run without the world, as `crafting-handler` does: what the code asks of the game gets nothing back. A mod busy in a call of its own is not asked, and its ingredients take nothing meanwhile. On the client the client half of the mod is asked for the recipes of `recipes` there; the catalogue shows the items the server's half told.

### record `ingredient-items`

What an ingredient may take.

- `items: list<identifier>` — The items, in the order they are shown.
- `exact: bool` — Every stack of these items fits, whatever its components: `matches` is not asked.

### `items: func(kind: identifier, json: string) -> ingredient-items`

The items an ingredient may take. `kind` is its `type`, `json` the whole object.

### `matches: func(kind: identifier, json: string, stack: item-stack) -> bool`

Whether a stack fits the ingredient; only stacks of its `items` are asked about.

## Интерфейс `terminals`

The list in a menu with `[machines.menu.terminal]` (API 0.4.155): all that a storage holds, for machines run by the code of a mod. The client draws the list, names its things in the player's language, searches, sorts and scrolls; the mod says what there is and hears of the clicks. So a storage with tens of thousands of kinds costs the mod only what changed. On the server only.

### variant `thing`

What a row is about: an item with its components, or a fluid.

- `item(item-stack)` — Its count does not matter.
- `fluid(identifier)` — A fluid with data is its id and its data right after it (API 0.4.182), as `networks.data-of` gives them: `tconstruct:potion{"minecraft:potion_contents":{potion:"minecraft:healing"}}`. Players see it with the colour and the name of its data, a row of its own.

### record `row`

A kind of thing in the list.

- `serial: u32` — Names the kind for as long as the menu is open: any number of the mod's own.
- `thing: option<thing>` — Needed in the first row about it, not in later ones.
- `stored: s64` — How much there is: items, or thousandths of a bucket of a fluid.
- `requested: s64` — How much of it is being made, written beside the amount.
- `craftable: bool` — The player can order it: it is in the list even when there is none.

### enum `link`

Whether the list has its storage, or why not. Without it the list is dark and says why.

- `online`
- `offline`
- `no-power` — The item in the hand has no charge.
- `not-linked`
- `not-found` — What the item is linked to is gone or not loaded.
- `out-of-range`

### `open: func(player: string, block: block-ref) -> bool`

Opens the second menu of a machine of this mod, `[machines.terminal]`: a list of what it holds beside the menu a click opens, as the top of AE2's ME chest does. Its buttons switch the numbers of the machine. The id of this menu, in `viewing` too, is that of the machine and `_terminal`. False when the machine has none, is none of this mod's or the player is not in its dimension, dead or a spectator. The menu closes when the player goes away.

### `set-rows: func(player: string, afresh: bool, rows: list<row>) -> result<_, string>`

Brings rows that are new or changed to a player, at most 4096 in a call; `afresh` drops all that came before. A row with nothing stored, requested or craftable leaves the list. Refused: the open menu of the player is none of this mod's with a list, an item or a fluid nobody knows, an amount below 0.

### `set-status: func(player: string, link: link, jobs: u32) -> bool`

Says whether the list has its storage, and how many orders are at work: the button `status` shows that number. False when the player has no such menu open. A menu begins `offline`. The window of the pattern providers, which begins `online`, hears of it, too (API 0.4.170).

### `set-reason: func(player: string, reason: option<string>) -> bool`

Says in the words of the mod why such a menu is dark, in place of those for its `link`: a text or a translation key of at most 256 characters (API 0.4.170). None brings those back. False when the player has no such menu open.

### enum `job-state`

How a job goes that a player ordered (API 0.4.170).

- `begun`
- `done`
- `dropped` — Nothing comes of it any more.

### record `job`

A job a player ordered (API 0.4.170).

- `id: u64` — Names the job: any number of the mod's own.
- `thing: thing`
- `amount: s64` — How much was ordered: items, or thousandths of a bucket of a fluid.
- `state: job-state`
- `tells: bool` — With `done`: while the player looks into no list, a toast may say so (`job_done` and `job_done_more` of `[terminals.texts]`).

### `tell-job: func(player: string, job: job) -> result<_, string>`

Tells a player how a job goes, whatever menu they have open (API 0.4.170). Its thing is in the first row of their lists from then on, before everything else and with the picture `pending` behind it until the job is over; it leaves the row when the list is closed after that. Players turn that off, and the toasts, in the settings of lists (a button with `does = "settings"`). Refused: no such player is online, an item or a fluid nobody knows, an amount below 0. A player with the client of the game is told nothing.

## Интерфейс `crafting-windows`

The windows of crafting orders (API 0.4.160), as those of AE2 and Refined Storage: how many of a thing, the plan of what that takes, why it was refused, the crafting CPUs and what they are doing, the pattern providers with their patterns, and the stonecutting recipes of a terminal that writes patterns. The client of the engine draws them over the list of a menu, or in place of the menu that says so (`window` in `[machines.menu]`); the mod counts, decides, says what is new and hears what the player asks for in its `crafting-window-handler`. An order without a list is a menu with `window = "order"` (API 0.4.174): one of `[[player_menus]]`, say, which the mod opens with `machines.open-player-menu`. On the server only; a mod with this is built for the world `crafting-window-mod`.

### record `amount-of`

So much of a thing: items, or thousandths of a bucket of a fluid.

- `thing: thing`
- `amount: s64`

### record `amount-window`

The window that asks how many of a thing are wanted.

- `serial: u32` — The row of the list it is about: the player's answer names it. In a menu without a list any number of the mod's own.
- `thing: thing`

### record `plan-line`

What a plan has to do with a kind of thing.

- `thing: thing`
- `missing: s64`
- `stored: s64` — Is taken out of the storage.
- `crafts: s64` — Will be made.

### record `plan`

- `thing: thing`
- `amount: s64`
- `bytes: s64` — The room it takes in a CPU.
- `simulation: bool` — Something is missing, so it cannot begin.
- `several-ways: bool` — There was more than one way to make something.
- `lines: list<plan-line>` — In the order they are shown in.

### record `none-fits`

How many CPUs cannot take a plan, and why.

- `offline: u32`
- `busy: u32`
- `small: u32`
- `reserved: u32`

### variant `refusal`

Why a job did not begin.

- `incomplete`
- `no-cpu`
- `none-fits(none-fits)`
- `busy`
- `offline`
- `too-small`
- `missing(amount-of)` — So much of something is gone since the plan was made.
- `no-network` — The storage of the menu is gone.

### enum `serves`

Whose jobs a CPU takes when it was not picked by hand.

- `anyone`
- `players`
- `machines`

### record `cpu-job`

- `thing: thing`
- `amount: s64`
- `progress: f32` — From 0 to 1.
- `elapsed-ms: s64`
- `suspended: bool`

### record `cpu`

- `serial: u32` — Names it for as long as the menu is open: any number of the mod's own. One without a name is shown with this number plus one.
- `name: option<string>`
- `bytes: s64`
- `helpers: u32` — Co-processors: things it has made at once, beside the first.
- `serves: serves`
- `job: option<cpu-job>`

### record `job-line`

A line about what a CPU is doing. With three zeros it goes.

- `serial: u32` — Names the kind of thing for as long as the same CPU is shown.
- `thing: option<thing>` — Needed in the first line about it, not in later ones.
- `stored: s64` — Lies in the CPU.
- `active: s64` — Is being made.
- `scheduled: s64` — Will be made.

### record `job`

What the CPU that is shown is doing.

- `cpu: option<u32>` — None when there is no CPU.
- `afresh: bool` — Drops all lines that came before.
- `progress: f32`
- `elapsed-ms: s64`
- `suspended: bool`
- `stuck: bool` — Holds things the storage has no room for.
- `serves: serves`
- `lines: list<job-line>`

### record `maker`

A machine a pattern provider pushes into.

- `icon: item-stack`
- `name: option<string>` — The name somebody gave it; others are called as their icon.
- `cards: u32` — Its speed cards.

### record `provider-group`

What pattern providers are listed under. Those with the same group stand together.

- `icon: item-stack`
- `name: option<string>` — The name somebody gave the provider.
- `makers: list<maker>` — The machines around it, no kind twice, at most 6. With one of them the group is called as that.

### record `held-pattern`

A pattern in a slot of a provider.

- `slot: u8`
- `item: item-stack`
- `makes: list<thing>` — What it makes, the main thing first, at most 32: the slot shows that one, and the search finds them all. A pattern without any is shown as one nobody can read.

### record `provider`

- `serial: u32` — Names it for as long as the menu is open.
- `order: s64` — Those of a group are listed by this.
- `group: provider-group`
- `slots: u8` — How many slots it has.
- `patterns: list<held-pattern>` — The slots that are not empty.

### record `provider-patterns`

Slots of a provider that hold something else now, and those that hold nothing any more.

- `provider: u32`
- `filled: list<held-pattern>`
- `emptied: list<u8>`

### record `stonecutting`

The stonecutting recipes for what lies in a terminal that writes patterns: their ids and results, and the one that is chosen.

- `recipes: list<tuple<identifier, item-stack>>`
- `chosen: option<u32>`

### variant `news`

- `ask-amount(amount-window)` — Opens the window that asks how many, over a list or in a menu with `window = "order"`. The answer is `plan` of the handler.
- `show-cpus` — Opens the window with all CPUs, which asks to `watch` them.
- `planning(amount-of)` — A plan is being worked out.
- `planned(plan)`
- `started` — The job began, or there was nothing to do: the player goes back to the list; a menu without one closes.
- `refused(refusal)`
- `cpus(list<cpu>)` — All CPUs, in the order of the list.
- `job(job)`
- `providers(list<provider>)` — All pattern providers, in place of those of before.
- `patterns(provider-patterns)`
- `stonecutting(stonecutting)`

### `tell: func(player: string, news: news) -> result<_, string>`

Tells a player what is new in the window over the open menu. Refused: the open menu is none of this mod's, an item or a fluid nobody knows, more than 65536 entries. A player with the client of the game is told nothing. That a job is over says `overlays.show-toast`.

## Интерфейс `crafting-window-handler`

An optional export: what players ask for in the windows of `crafting-windows` (API 0.4.160). The calls come at once. On the server only.

### record `plan-wish`

A plan for the kind of thing in a row of the list.

- `serial: u32`
- `amount: s64`
- `only-missing: bool` — Only what the storage has less of.
- `start: bool` — Begin as soon as the plan is there, if nothing is missing.

### enum `pattern-deed`

What a click on a pattern in the list of pattern providers does.

- `whole` — Takes it onto the cursor, puts down what is there, or swaps both.
- `one` — The same with one of a stack.
- `move` — Takes it into the inventory.
- `move-all` — Takes all of the provider into the inventory.
- `clone` — Another one out of nothing, in creative mode.

### record `pattern-click`

- `provider: u32`
- `slot: u8`
- `deed: pattern-deed`

### record `pattern-gift`

A pattern of the player goes into the first of some providers with room.

- `slot: u32` — The slot of the inventory: 0 to 8 is the hotbar, 9 to 35 the rest.
- `providers: list<u32>`

### variant `ask`

- `plan(plan-wish)`
- `replan` — The same plan again, of as many as there can be.
- `start(option<u32>)` — Begins with the last plan, in a CPU or in the best one.
- `forget` — The player left the window of the plan.
- `watch(bool)` — The player looks at the CPUs, or no more: tell them `cpus`, and `job` about one of them.
- `show-cpu(u32)` — Another CPU is to be shown.
- `cancel` — Ends the job of the CPU that is shown.
- `suspend(bool)` — Stops it for now, or lets it go on.
- `serve(serves)` — Whom the CPU that is shown serves. Only in the menu of its own block.
- `pattern(pattern-click)`
- `give-pattern(pattern-gift)`
- `encode` — In a terminal that writes patterns: writes it.
- `clear-encoding` — Empties the slots of what is to be written.
- `cycle-output` — Makes the next output of the pattern the first one.
- `stonecut(u32)` — Chooses a recipe of `stonecutting` by its place.

### `asked: func(viewing: viewing, ask: ask)`

## Интерфейс `terminal-handler`

An optional export: what players do in the lists of `terminals` (API 0.4.155). A mod that exports it is built for the world `terminal-mod`. The calls come at once; what is on the cursor and in the inventory the mod reads and sets with `inventory` (the cursor is slot 499 of a player), and the player sees all of it when the call is over. On the server only.

### enum `deed`

What a click in the list is for. The client only says what the player pressed: whether it takes or puts away follows from what is on the cursor.

- `whole` — Takes a stack onto the cursor, or puts away all that is on it.
- `half` — Takes half a stack, or puts away one.
- `move` — Takes a stack into the inventory.
- `move-all` — Takes stacks until the inventory is full.
- `take-one` — Takes one more onto the cursor.
- `put-one` — Puts one away from the cursor.
- `clone` — A full stack out of nothing, in creative mode.
- `fill` — Fills a container on the cursor with the fluid, or an empty one of the storage.
- `fill-all` — Fills all containers on the cursor, each to the brim.
- `fill-to-player` — The same with an empty cursor: what is full goes into the inventory.
- `empty` — Empties a container on the cursor into the storage.
- `empty-all`
- `craft-all` — Makes what the crafting grid shows until the inventory is full: a click on a `shown` slot while space is held.
- `clear-grid` — The two buttons `clear`: what is in the crafting grid goes into the storage, or to the player.
- `clear-grid-to-player`
- `craft` — Asks for an order of the thing.
- `status` — The button `status`.

### `clicked: func(viewing: viewing, serial: option<u32>, deed: deed)`

A player clicked the thing of a row, or something beside the things.

### `put-away: func(viewing: viewing, slot: option<u32>, stack: item-stack) -> item-stack`

A player clicked a slot with Shift in such a menu: what is left of the stack in it after the mod stored what it takes. `slot` is the slot of the machine it lies in, a crafting grid say; none for a slot of the player's inventory. What is left goes into a slot of the machine that takes such a thing, or out of the machine, as in any other menu; else it stays.

## Интерфейс `mobs`

Mobs under a mod's control: the kinds mods declare in `mod.toml` (`[[entities]]`) and the game's own. Everything else entities can do is in `entities`. What these calls set in motion (a path, a look, a jump) goes on in the mob's own ticks. Since 0.4.3.

### record `mob`

What a mod needs to know of a mob to decide, in one piece. A thing of a mod (since 0.4.68) has health 0, no target and never walks.

- `uuid: string`
- `kind: identifier` — The kind's own id, `foxes:arctic_fox`.
- `dimension: identifier`
- `position: vec3`
- `rotation: rotation` — Where its head looks.
- `health: f32`
- `max-health: f32`
- `age: u32` — Ticks since it appeared or was loaded.
- `baby: bool`
- `on-ground: bool`
- `in-water: bool`
- `walking: bool` — On its way along a path.
- `target: option<string>` — UUID of whom it attacks.

### `get: func(uuid: string) -> option<mob>`

On the client (API 0.4.269) a mob this player sees: `age` counts from then, and what only the server knows, `walking` and `target`, is not there.

### `loaded: func(kind: identifier) -> list<mob>`

Loaded mobs of one kind, in every dimension; on the client (API 0.4.269) those this player sees.

### `nearest-player: func(uuid: string, distance: f64, seen: bool) -> option<entity>`

The nearest player in survival or adventure mode within `distance` blocks; with `seen`, only one nothing solid hides.

### `can-see: func(uuid: string, other: string) -> bool`

Whether nothing solid is between the eyes of the two.

### `walk-to: func(uuid: string, position: vec3, speed: f64) -> bool`

Finds a path and follows it; `speed` multiplies the mob's own speed. False when there is no way.

### `walk-to-entity: func(uuid: string, target: string, speed: f64) -> bool`

### `head-for: func(uuid: string, position: vec3, speed: f64) -> bool`

Heads straight for a place without a path, for one tick: for mobs that fly or swim, or for the last step. A mod's dragon (`like = "minecraft:ender_dragon"`, API 0.4.172) flies there until it is sent elsewhere: it banks and turns as the game's dragon, so it does not stop at the place but goes through it and comes round again. `speed` is then 0 to 10 times the game's dragon's.

### `strafe: func(uuid: string, forwards: f32, left: f32) -> bool`

Steps along its body without turning it, for one tick: forwards (back below zero) and to its left (to the right below zero), each -1 to 1, at a quarter of its speed, as an archer of the game moves about whom it shoots at. Over an edge it steps forwards. For mobs that walk; `turn-along` turns the body. Only on the server. API 0.4.269.

### `stop: func(uuid: string) -> bool`

Forgets the path. A mod's dragon (API 0.4.172) slows down and hovers where it is.

### `look-at: func(uuid: string, position: vec3) -> bool`

Turns the head to a place, as fast as the mob turns.

### `look-at-entity: func(uuid: string, target: string) -> bool`

### `jump: func(uuid: string) -> bool`

### `circle: func(uuid: string, target: string, forwards: f32, right: f32) -> bool`

Turns to a target and steps to and fro and sideways, without a path, for one tick, as a skeleton with a bow keeps moving around whom it shoots (API 0.4.260). `forwards` and `right` are -1 to 1 (below 0 is back and left), a skeleton takes 0.5; it goes at a quarter of its speed, and only forwards where the step aside is no ground to walk on. False when there is no such mob or target.

### record `raid-place`

The place of a raider in the raid of a village (API 0.4.260).

- `raid: s32` — Which raid of the dimension.
- `center: block-pos` — Where its village is.
- `wave: s32` — The wave it came with, from 1.
- `captain: bool` — It carries the banner of the wave.
- `odds: f32` — How likely a raider of this raid gets something better (`Raid.getEnchantOdds`): 0 to 1.
- `celebrates: bool` — It cheers now, because the village is lost.

### `raid-of: func(uuid: string) -> option<raid-place>`

The raid that a raider is in, or none (API 0.4.260). Pillagers, vindicators, evokers, illusioners, ravagers and witches are raiders, and kinds of mods `like` them.

### `take-raid-place: func(uuid: string, other: string) -> bool`

Puts another raider in the place of one, with its wave and its banner; the first leaves the raid and stays where it is, so a mod removes it (API 0.4.260). So come the raiders of a mod: at `entity-spawn` of a raider, or a tick later, spawn the other. False when `uuid` is in no raid, or `other` is no raider or is in one already.

### `set-master: func(uuid: string, master: option<string>, defends: bool) -> bool`

Gives a mob of any kind a player it serves without being tamed (API 0.4.266): one enslaved, charmed or summoned. It never takes them for a target, whatever they did to it, and forgets at once what it had against them. With `defends` it turns on who hurts them, whoever that is, as long as they are in its dimension; a mob with a brain of the game (a piglin, a hoglin) only lets them be. `master` is the UUID of a player, online or not; none frees the mob. It is not tamed by that: `owner-of` does not name them. Saved with the mob. False when there is no such mob or `master` is no UUID. On the server only.

### `master-of: func(uuid: string) -> option<string>`

The UUID of the player a mob serves by `set-master` (API 0.4.266).

### record `facing`

Where a mob is turned to, in degrees (`turn-to`); what is not given stays. API 0.4.269.

- `yaw: option<f32>` — Where it walks (`setYRot`).
- `body: option<f32>` — Its body (`yBodyRot`).
- `head: option<f32>` — Its head (`yHeadRot`).
- `pitch: option<f32>` — Up below 0, down above it (`setXRot`), up to 90 either way.

### `turn-to: func(uuid: string, facing: facing) -> bool`

Turns a mob at once, as setting these fields does in a mod of Forge. What moves it goes on: in the same tick its look levels the pitch and brings the head back to the body, and a step turns the body to where it walks. False when there is no such mob or a number is none. API 0.4.269.

### record `turning`

How fast a mob turns by itself, in degrees (`set-turning`), from 0 to 180. API 0.4.269.

- `walk: f32` — In a tick towards the way it walks: 90 for the game's mobs (`MoveControl`). A big mob with less goes round in an arc.
- `head: f32` — How far its head turns from its body (`getMaxHeadYRot`): 75 for most mobs.
- `look: f32` — In a tick of looking at something, its head (`getHeadRotSpeed`): 10 for most mobs.

### `set-turning: func(uuid: string, turning: option<turning>) -> bool`

Gives a mob speeds of turning of its own, or its usual ones back with none. Not saved: set them again when it appears. API 0.4.269.

### record `stance`

How a mob stands after its last move (`stance-of`). API 0.4.269.

- `body-yaw: f32` — Where its body points (`yBodyRot`). The `rotation` of `mob` is that of its head, the one of `entities.get` where it walks.
- `hit-side: bool` — It ran into something beside it (`horizontalCollision`)...
- `hit-level: bool` — ...or above or below it (`verticalCollision`).
- `water: f32` — How deep it stands in water and in lava, in blocks (`getFluidHeight`).
- `lava: f32`

### `stance-of: func(uuid: string) -> option<stance>`

### record `swim`

What a mob does in one fluid (`swimming`), or in the air (`set-flight`). API 0.4.269.

- `push: option<f32>` — What its walk pushes it with in a tick (`moveRelative`); none: its speed, as a dolphin. 0.01 for fish.
- `keeps: f32` — What a tick leaves of its speed, from 0 to 1: 0.9 for fish and dolphins.
- `sinks: f32` — How much it sinks in a tick: 0.005 for a fish without a target; below 0 it rises.

### record `swimming`

What a mob does in water and lava (`set-swimming`). API 0.4.269.

- `wades: f32` — Water this deep, in blocks, does not count yet: the mob goes on as on dry land, as an `isInWater` of its own does in a mod of Forge.
- `water: option<swim>` — How it moves in deeper water and in lava; none: as its kind does.
- `lava: option<swim>`
- `steady: bool` — Currents do not carry it (`isPushedByFluid`).
- `bubbles-pass: bool` — Bubble columns neither lift it nor pull it down.

### `set-swimming: func(uuid: string, ways: option<swimming>) -> bool`

Gives a mob its own way in fluids, or its usual one back with none. Not saved: set it again when it appears. API 0.4.269.

### `set-flight: func(uuid: string, ways: option<swim>) -> bool`

Has a mob move without weight wherever `set-swimming` says nothing of a fluid it is in, on the ground too: its walk pushes it through the air, up and down as well, as the `travel` of a flying mob of a mod of Forge does. Its mover should be `flying` or `code` then (`set-mover`). None: it falls and walks again. Not saved: set it again when the mob appears. API 0.4.269.

### `set-path-size: func(uuid: string, size: option<tuple<f32, f32>>) -> bool`

How big its paths take a mob for, as width and height in blocks (none: as big as it is): one that breaks what is in its way, or squeezes through, finds ways its box has no room for. Not saved. API 0.4.269.

### `set-sprinting: func(uuid: string, on: bool) -> bool`

Has a mob sprint, as `setSprinting` of the game does: it is 30% faster, bits of the ground fly from under its feet, and `entities.states` says so. Not saved. API 0.4.269.

### `set-path-range: func(uuid: string, range: option<f32>) -> bool`

How far the ways of a mob may lead, in blocks from where it stands, 16 to 256 (none: as far as its `follow_range`, at least 16): for one that finds its way through a hive or a maze, as `getMaxPathLength` of Minecraft and the search nodes of the navigations of Citadel. A far way costs the server more. Not saved. API 0.4.269.

### `set-path-climb: func(uuid: string, blocks: option<f32>) -> bool`

How high its ways may lead up at once, 1 to 16 blocks (none: a jump, or its `step_height`): for one that goes up walls (`climbs` of its `[[entities]]`), so that its way leads over them and not only at them, as the `CLIMBING` navigations of Citadel. It then climbs only where its way goes up, not whatever it runs into. Down it goes as before: no deeper than it dares to drop. Not saved. API 0.4.269.

### enum `navigation`

How a mob looks for its ways (`set-navigation`): the navigations of the game. API 0.4.269.

- `ground` — Along the ground (`GroundPathNavigation`).
- `walls` — Along the ground, and on towards what it finds no way to, as a spider (`WallClimberNavigation`).
- `air` — Through the air (`FlyingPathNavigation`).
- `water` — Through water alone (`WaterBoundPathNavigation`).
- `amphibious` — Through water and along the ground (`AmphibiousPathNavigation`).
- `breaching` — Through water, and up out of it (`SwimNodeEvaluator(true)`): it follows its way in the air too, as a dolphin that leaps. Made for big and fast ones: the faster it is, the farther from a place on its way it passes, and it goes straight for the farthest of the next six it has a clear way to. What holds it in one place for five seconds makes it give its way up.
- `burrowing` — Through the air and through the blocks it passes (`passes` in `mod.toml`) alike, up and down as well, as a worm in the sand. Its own code has to move it there, for nothing holds it up (`mover::code`).

### `set-navigation: func(uuid: string, navigation: navigation) -> bool`

Has a mob look for its ways otherwise from now on, as one that takes off or dives; another way than before forgets its path. Not saved: set it again when the mob appears. API 0.4.269.

### record `flying-mover`

The mover `flying` (`FlyingMoveControl`). API 0.4.269.

- `turn: f32` — How far its look goes up or down in a tick, in degrees, from 0 to 180.
- `hovers: bool` — With nowhere to go it keeps its height (`hoversInPlace`) instead of falling.

### variant `mover`

What moves a mob along its way (`set-mover`). API 0.4.269.

- `usual` — What moves its kind.
- `flying(flying-mover)` — Wings: through the air, at its attribute `flying_speed`.
- `code` — The mod's code alone, a `MoveControl` of its own: each tick it asks `wanted-by` where to, and says by `drive` or `entities.set-velocity` how.

### `set-mover: func(uuid: string, mover: mover) -> bool`

Gives a mob another mover. One that has flown on wings gets its weight back (`NoGravity`) with the next one. Not saved: set it again when it appears. API 0.4.269.

### record `wanted`

Where a mob is to go now (`wanted-by`): the next place of its path, or one a goal sends it straight to. API 0.4.269.

- `place: vec3`
- `speed: f64` — 1 for its usual pace.

### `wanted-by: func(uuid: string) -> option<wanted>`

Where the way of a mob with the mover `code` led it in its last tick; none when it had nowhere to go. API 0.4.269.

### `drive: func(uuid: string, input: vec3, speed: f32) -> bool`

What a mob with the mover `code` does with its legs, fins or wings from now on, until it is told again: how it pushes itself to its left, up and forward (`xxa`, `yya`, `zza`: the first and the last fade by 2% a tick), and its speed (`setSpeed`). False when no such mob has that mover or a number is none. API 0.4.269.

### `reached: func(uuid: string) -> option<string>`

Whom the goal `melee` with `hits = false` of a mob would have hit since the last time this was asked: the mod's code strikes when its animation gets that far. API 0.4.269.

### record `growth`

How far a mob that breeds is with growing up and with love (`AgeableMob`, `Animal`). API 0.4.269.

- `age: s32` — Below 0 it is young, for so many more ticks; above 0 it has bred and rests for so many (`getAge`).
- `love: s32` — For how many more ticks it is in love (`getInLoveTime`); 0 when it is not.

### `growth-of: func(uuid: string) -> option<growth>`

None for a mob that does not breed. API 0.4.269.

### `fall-in-love: func(uuid: string, player: option<string>) -> bool`

It falls in love as when that player feeds it (`Animal.setInLove`): for 600 ticks, with hearts for everybody who sees it, and what it breeds counts for the player. Its age is not asked. False for a mob that does not breed. `entities.merge-data` with `{InLove:0}` ends it, and with `{Age:6000}` has it rest. API 0.4.269.

### `set-target: func(uuid: string, target: option<string>) -> bool`

Whom the mob's goals attack, or nobody.

### `attack: func(uuid: string, target: string) -> bool`

One hit with the mob's attack damage and what it holds, with the swing of the arm, however far the target is. Whether it hurt.

### `attack-soon: func(uuid: string, target: string) -> bool`

As `attack`, but the hit lands when the mods' part of the tick is over, as the blow of `entities.strike-soon` does: the `hurt-handler`, the armour and the subscribers of this very mod hear of it too. Of what `attack` does they hear nothing. Whether both are there now. API 0.4.269.

### `set-goals: func(uuid: string, on: bool) -> bool`

Switches what the mob does by itself (its goals) off or on again; paths, looks and jumps a mod asked for go on. Saved with the mob.

### `want-goal: func(uuid: string, goal: string, on: bool) -> bool`

Lets a goal of code of the mob run, or stops it (`do = "code"` in `goals` of `mod.toml`). It runs at its place in the list like any goal: the goals after it that want the same controls keep still, those before it may interrupt it, and it runs again once they are done. Meanwhile the mod moves the mob itself. A mob with a brain of the game (like a villager, a piglin, a frog) and without `goals` takes any name: while the mod wants any, its brain does only its core activity (swimming, looking, doors, panic) and forgets where it was walking. Saved with the mob. False when there is no such mob, or it has no such goal and no brain. Since 0.4.63.

### `running-goals: func(uuid: string) -> list<string>`

The goals of code that run now; of a mob with a brain, those the mod wants. Since 0.4.63.

### record `mob-goal`

One of a mob's goals, or a behaviour of its brain. Since 0.4.72.

- `name: string` — The game's name, which `remove` of `[[game_mobs]]` takes: `melee_attack`, `nearest_attackable_target`, `count_down_cooldown_ticks`; `tachyon:code` for a goal of code.
- `place: string` — `goals` or `targets` (the two lists of a mob with goals), or the activity of a brain's behaviour: `core`, `idle`, `work`, `fight`...
- `priority: s32`
- `running: bool`
- `removed: bool` — A mod took it away from the game's mob: it never starts.

### `goals: func(uuid: string) -> list<mob-goal>`

Every goal of a mob in the order it runs them, or every behaviour of its brain: what there is to take away or to put a goal of code between. Empty when there is no such mob. Since 0.4.72.

### `remove-goal: func(uuid: string, goal: string, removed: bool) -> bool`

Takes a goal or a brain behaviour away from this one mob by its name (as `goals` gives it), or gives it back with `removed` false: as `remove` of `[[game_mobs]]` does for a whole kind, it never starts, and one that runs stops at the mob's next step. Any mob, a mod's too; every goal with that name, in both lists. Saved with the mob. False when there is no such mob, it has no goals, or the name is not 1 to 32 of `a-z 0-9 _`. Since 0.4.73.

### `play: func(uuid: string, name: string) -> bool`

Starts an animation from its beginning for everyone who sees the mob: the input `name` of its model script holds the seconds since then. Loops and ends are the script's business. At most 128 names per mob (32 before API 0.4.269), of `a-z 0-9 _`. Since API 0.4.108 the UUID may be a player's too: the inputs are then those of the scripts of its layers and the models of what it wears in slots of mods (those without `part`), seen by everyone with Tachyon's client, the player too; a player's are not saved.

### `stop-playing: func(uuid: string, name: string) -> bool`

Ends an animation: the input is 0 again.

### `set-variable: func(uuid: string, name: string, value: f32) -> bool`

Sets an input of the mob's model script. Saved with the mob. Of a player (API 0.4.108): an input of its layers' and worn models' scripts, as with `play`; not saved. Of any minecart (API 0.4.260): what picks the pictures over it (`assets/minecraft/entity_layers/minecart.json`).  On the client too (API 0.4.269), for this player alone: it goes before what the server told of the same name, until the client loses sight of the mob. So a client half works out by itself what it can see, the swing of a tail or how far a mob has sat down, as the client of a Forge mod does, and the server tells only what the mob does. A variable in `smooth` of `[[entities]]` is drawn between game ticks. At most 256 of one mob.

### `set-variables: func(uuid: string, values: list<tuple<string, f32>>) -> bool`

The same for several at once. False when one of them has no room or a wrong name; the others are set. API 0.4.269.

### `variable: func(uuid: string, name: string) -> option<f32>`

What an input was set to. On the client too (API 0.4.269): what the server told of an entity it sees, for the client half of a mod, as a `steer-handler` that has to know whether its mob flies.

### `get-data: func(uuid: string, key: string) -> option<list<u8>>`

This mod's own data of an entity, saved with it: mobs of any kind and things without a mind, but not players, whose data belongs in `storage`. At most 64 KiB per entity.

### `set-data: func(uuid: string, key: string, value: list<u8>) -> result<_, string>`

### `remove-data: func(uuid: string, key: string) -> bool`

### record `boss-bar`

How the boss bar of a mob looks (API 0.4.86), as `/bossbar` and the wither's bar.

- `color: u8` — 0 pink, 1 blue, 2 red, 3 green, 4 yellow, 5 purple, 6 white.
- `notches: u8` — 0 one whole bar, 1 six notches, 2 ten, 3 twelve, 4 twenty.
- `darken-sky: bool` — The sky darkens, as under the wither.
- `boss-music: bool` — The music of the dragon fight plays.
- `fog: bool` — Fog draws close, as in the dragon fight.
- `progress: option<f32>` — How full, from 0 to 1; `none` — the mob's health against its maximum, kept up by the engine.

### `set-boss-bar: func(uuid: string, bar: option<boss-bar>) -> bool`

Gives a mob a boss bar with its name, which every player who sees the mob sees at the top of the screen, as the wither's; `none` takes it away. Any mob, a mod's too. Saved with the mob. False when there is no such mob, a colour or notches out of range or a progress outside 0 to 1. Only on the server. Since 0.4.86.

### `tint-boss-bar: func(uuid: string, tint: option<u32>) -> bool`

Draws the boss bar of a mob in a colour of its own, `0xRRGGBB`: the white bar of the game times it, the notches too. `none` — the `color` of the bar again. It stays when `set-boss-bar` changes the bar and is saved with it. Clients of the game see the bar in its `color`. False when the mob has no bar of a mod or the number is no colour. Only on the server. API 0.4.269.

### `name-boss-bar: func(uuid: string, name: option<text>) -> bool`

Writes something else over the boss bar of a mob than its name: several that fight as one, a boss that only passes for another. `none` — its name again. It stays when `set-boss-bar` changes the bar and is saved with it. False when the mob has no bar of a mod. Only on the server. API 0.4.269.

### `boss-bar-of: func(uuid: string) -> option<boss-bar>`

The boss bar a mod gave the mob. Since 0.4.86.

### record `mob-size`

How big a mob is. API 0.4.269.

- `width: f32` — Blocks, 0.05 to 32.
- `height: f32`
- `eye-height: option<f32>` — Where its eyes are, from 0 to its height; `none` — at 0.85 of it, as the game has it.

### `set-size: func(uuid: string, size: option<mob-size>) -> bool`

Gives a mob a box of another size, as `getDefaultDimensions` of a mob that grows, crouches or takes hold of somebody; `none` gives it back its own. The box stays where its feet are, and one that grew is pushed out of the walls as the game does it. The young are as big as told; the `scale` attribute still counts. Any mob, a mod's too, but no player. Clients with Tachyon see and hit the new box, those of the game the old one. Not saved. False when there is no such mob or a number is out of range. Only on the server. API 0.4.269.

### record `dragon-ways`

What the body of a mod's dragon does to what it touches. API 0.4.172.

- `bite: f32` — Damage of the head and the neck, 0 for none; the game's dragon has 10.
- `wings: f32` — Damage of the wings while it flies, 0 for none; the game's dragon has 5.
- `throws: bool` — The wings throw away whoever they touch.
- `smashes: bool` — Head, neck and body break the blocks they fly into, when the game rule `mob_griefing` allows, and blocks they cannot break slow it down. False: it flies through blocks.

### `set-dragon-ways: func(uuid: string, ways: dragon-ways) -> bool`

Changes what the body of a dragon of a mod (`like = "minecraft:ender_dragon"` in `[[entities]]`) does; until then it is as the game's dragon. Saved with the mob. False when there is no such mob, it is no dragon of a mod, or a damage is below 0. Only on the server. API 0.4.172.

### enum `part-turn`

How the place of a part of a mob turns with it. API 0.4.187.

- `body` — With the body sideways; the place is from the feet.
- `head` — With the look, sideways and up and down; the place is from the eyes.
- `none` — Not at all: `x` to the east, `z` to the south, from the feet.

### record `mob-part`

Where a part of a mob stands and how big it is (`[[entities.parts]]` of `mod.toml`). API 0.4.187.

- `at: vec3` — Blocks from the mob's feet (from its eyes with `turn` `head`) to the middle of the part's bottom: `x` to the mob's left, `y` up, `z` forward, as `Vec3.yRot(-yBodyRot)` turns it in a mod of Forge. Each from -32 to 32.
- `turn: part-turn`
- `width: f32` — Width and height in blocks, 0 to 32; 0 takes the box away while it stays so.
- `height: f32`

### record `part-box`

A part of a mob where it is now in the world. API 0.4.187.

- `name: string`
- `min: vec3` — The corners of its box.
- `max: vec3`

### `set-part: func(uuid: string, part: string, place: option<mob-part>) -> bool`

Moves a part of a mob of a mod and gives it another size, as the `setPos` of a `PartEntity` of Forge; `none` puts it back where `mod.toml` has it. The place is as given, not grown with the young or the `scale` attribute as those of `mod.toml` are. Not saved: after a restart the parts are where `mod.toml` has them. False when there is no such mob or part, or a number is not finite or out of range. Only on the server. API 0.4.187.

### `part-boxes: func(uuid: string) -> list<part-box>`

The parts of a mob where they are now, in the order of `mod.toml`; a part without a size has no box and is left out. Empty for a mob without parts. API 0.4.187. A mod's dragon has the eight of the game's (API 0.4.210): `head`, `neck`, `body`, `tail_1` to `tail_3`, `wing_left`, `wing_right`.

### `hit-part: func(uuid: string) -> option<string>`

The part of a mob that the last blow, shot, blast or click struck; `none` when it struck the mob's own box or came from nothing that strikes (fire, a fall, a potion). In `hurt` and `interact` of `mob-handler` and in the events `entity-damage` and `entity-interact` it is the hit or the click being decided. Not saved. Only on the server. API 0.4.187. Of a mod's dragon (API 0.4.210) too, which takes a quarter of a hit and up to 1 more on all but its head and neck, `none` included, after `hurt` answered.

## Интерфейс `mob-handler`

What the kinds of mobs a mod declared tell it. Optional: a mod that exports it is built for the world `mob-mod`. Only the mod that declared the kind is called. As everywhere, a mod is not called while it runs: what its own calls do to its mobs does not come back to it. Since 0.4.3.

### record `arrival`

- `mob: mob`
- `fresh: bool` — False when it came back with its chunk or after a restart. One that stands for an entity of a mod of Forge (`[forge.entities]` of `mod.toml`, API 0.4.193) is fresh when it comes first.

### record `hit`

- `mob: mob`
- `amount: f32`
- `cause: string` — Damage type, `minecraft:fall`, `minecraft:player_attack`, ...
- `attacker: option<entity>`

### record `click`

- `mob: mob`
- `player: player`
- `hand: hand`
- `item: item-stack`

### record `death`

- `mob: mob`
- `cause: string`
- `attacker: option<entity>`

### enum `reaction`

- `pass` — The mob does what the game's mob it is like does.
- `done` — The click is used up: the player swings the arm and nothing else happens.

### `appeared: func(mobs: list<arrival>)`

Mobs that appeared or were loaded since the last tick, before the first `tick` with them. API 0.4.269: that `tick` comes right after this, when it is due, and players see them from then on, with the variables both set.

### `tick: func(mobs: list<mob>)`

Every `tick` ticks of `mod.toml`: all loaded mobs of a kind in one call.

### `hurt: func(hit: hit) -> f32`

A mob is about to be hurt, after `event.entity-damage`: returns the damage it takes before armor; 0 or less refuses the hit. A thing of a mod (`like = "minecraft:interaction"`, since 0.4.68) hears of a player's left click as of a hit of 1 by `minecraft:player_attack`; the answer changes nothing, for it has no health. A hit on a part of a mob (API 0.4.187) comes with the part's share of the damage already, and `mobs.hit-part` says which part it was.

### `interact: func(click: click) -> reaction`

A player right-clicks a mob, after `event.entity-interact`; on a part of it (API 0.4.187), `mobs.hit-part` says which.

### `died: func(death: death)`

A mob died; it is still there.

## Интерфейс `entity-menus`

Menus with slots that entities carry (API 0.4.150): the pack of a golem, the chest of a walking trunk, what a trader holds. `[[entity_menus]]` in `mod.toml` declares the slots, the numbers and the window, as for an item with an inventory; every entity of any kind but players may carry any of them. The slots and the numbers are saved with the entity and go with it to other dimensions, and all who look into one menu see the same slots. When the entity dies, what its menus hold falls where it died, after `mob-handler` heard of it; an entity that is removed takes it along. Only on the server.

### `open: func(player: string, entity: string, menu: identifier) -> bool`

Opens a menu of an entity for a player. It closes by itself when the entity dies, is gone or is more than 7 blocks from the player's eyes. False when there is no such menu, player or entity in the player's dimension, when it is that far away, or the player cannot open a menu now (dead, a spectator).

### `opened: func(player: string) -> option<string>`

The entity whose menu of `[[entity_menus]]` the player has open.

### `viewers: func(entity: string) -> list<string>`

The players who have a menu of the entity open.

### `contents: func(entity: string, menu: identifier) -> option<list<slot>>`

The slots of a menu of the entity that hold something; none for no such entity or menu.

### `set-slot: func(entity: string, menu: identifier, index: u32, item: item-stack) -> result<bool, string>`

Replaces what a slot holds, by its number in the menu; whether there is such a slot. Kinds and filters of the slot do not count.

### `insert: func(entity: string, menu: identifier, item: item-stack) -> result<u32, string>`

Puts a stack into the menu as a hopper would, first to the same things, then into empty slots that take it; how many went in. `output`, `config` and `shown` slots take nothing.

### `value: func(entity: string, menu: identifier, name: string) -> option<s32>`

One of the `values` of a menu of the entity; 0 until something sets it. None for no such entity, menu or number.

### `set-value: func(entity: string, menu: identifier, name: string, to: s32) -> bool`

Sets one of the `values`; players who look see it at once. False for no such number.

### `picture-at: func(entity: string, menu: identifier, slot: u32) -> option<picture>`

What a `config` slot of a menu of the entity asks for, by its number in the menu (API 0.4.232), as `machines.picture-at` says it of a machine: a thing and how much of it. None for an empty slot, a slot of another kind, and no such entity or menu.

### `set-pictures: func(entity: string, menu: identifier, pictures: list<tuple<u32, option<picture>>>) -> result<_, string>`

Sets what `config` slots of a menu of the entity ask for, or empties them with none (API 0.4.232), by the rules of `machines.set-pictures`: what the slot accepts, at most what it asks for, a `shown` slot shows anything, and all or nothing. Players who look see it at once.

## Интерфейс `entity-menu-handler`

An optional export: hears of the buttons of the mod's `[[entity_menus]]` (API 0.4.150). A button with a `value` has switched the number before the call comes. A mod that exports it is built for the world `entity-menu-mod`. Opening and closing is told by `menu-handler`.

### record `menu-press`

- `player: string` — UUID of the player.
- `entity: string` — UUID of the entity.
- `menu: identifier`
- `button: string` — The button's id in `mod.toml`.

### `pressed: func(press: menu-press)`

## Интерфейс `merchants`

Trading windows of mobs (API 0.4.269): the window of villagers, with deals the mod says, opened by its code at any mob, as a click on one of its own does in `mob-handler.interact`. The payment slots, picking a deal, Shift clicks and the way the client guesses ahead are those of the game. The mod keeps the deals and how often each was struck; the game counts only while the window is open. What a trade brings besides the thing (experience, a better name with its people) is up to the mod, which hears of it in `merchant-handler`. Only on the server.

### record `deal`

One line of the window.

- `wants: item-stack` — The first price. A payment is the same item; components named here it has to carry with the same values. An item of a mod is that item and no other.
- `also: option<item-stack>` — The second price.
- `gives: item-stack` — What the player gets.
- `used: u32` — How often the deal was struck before.
- `most: u32` — After so many it is crossed out.

### `open: func(player: string, mob: string, deals: list<deal>) -> result<bool, string>`

Opens the window for a player, under the name of the mob. It closes by itself when the mob dies, is gone or is more than 7 blocks from the player's eyes, and when it opens for somebody else: a mob has one customer. False for no such player or mob in the player's dimension, when it is that far away, and when the player cannot open a menu now (dead, a spectator). An error for a stack that cannot be, for no deals and for more than 256.

### `customer: func(mob: string) -> option<string>`

The player who has the window of the mob open, by a mod.

### `close: func(mob: string) -> bool`

Closes the window of the mob; whether one was open.

## Интерфейс `merchant-handler`

An optional export: hears what players did in the trading windows the mod opened (API 0.4.269), once a tick, in order. A mod that exports it is built for the world `merchant-mod`.

### variant `deed`

- `struck(u32)` — The player took what a deal gives, by its number in the list the window opened with; with a Shift click once for every time.
- `weighed(bool)` — The player changed what lies in the payment slots or picked a deal: whether it pays for one. Villagers say yes or no to that, at most once a second.
- `closed` — The window closed. Not told of a mob that is gone.

### record `bargain`

- `player: string` — UUID of the player.
- `mob: string` — UUID of the mob.
- `deed: deed`

### `heard: func(bargains: list<bargain>)`

## Интерфейс `structure-handler`

Structures and template processors that the mod's code builds (`"type": "tachyon:code"` of `worldgen/structure` and `"processor_type": "tachyon:code"` of a processor list in its pack). The world is generated on threads that cannot call a mod: the generator notes what is to be built in each chunk, and the server calls these when the chunk comes in, for each chunk the structure reaches. A chunk built while the mod did not run stays without it. Since 0.4.67.

### record `structure-build`

One chunk of a structure of the mod.

- `structure: identifier` — Its id, as `/locate structure` takes it.
- `builder: string` — `builder` of its file: `<mod>:<name>`.
- `settings: string` — The structure's file as written (JSON), with fields of the mod's own.
- `dimension: identifier`
- `origin: block-pos` — The lowest north-west corner of its box in the world.
- `size: block-pos` — Width (x), height and depth (z) before turning.
- `turn: u8` — Quarter turns clockwise, from 0 to 3, about the box.
- `seed: s64` — The same in every chunk of one structure, different between structures: for a random that draws the same structure in every chunk.
- `world-seed: s64` — The world's seed (API 0.4.222): for a random that has to come out the same in every structure and chunk, as that of a 1.7.10 `IWorldGenerator`, which FML seeds per chunk.
- `chunk-x: s32` — The chunk being built: blocks outside it are left out.
- `chunk-z: s32`

### record `structure-block`

A block of a structure.

- `pos: block-pos` — From 0 to `size` - 1, before turning.
- `block: string` — As `world.set-block` takes it: `minecraft:chest[facing=north]{LootTable:"..."}` or a block of a mod. Its facing turns with the structure.

### record `processed-block`

A block of a template that the processor got.

- `pos: block-pos` — Where it stands in the world.
- `state: string` — The template's state after the game's processors of the list, before turning.
- `was: string` — What the world had there before.

### record `processor-run`

The blocks one template put into one chunk, for one processor of the mod.

- `processor: string` — `processor` of the entry: `<mod>:<name>`.
- `settings: string` — The entry as written (JSON).
- `dimension: identifier`
- `origin: block-pos` — Where the template's corner was placed.
- `turn: u8` — Quarter turns clockwise of the template.
- `mirror: u8` — 0 none, 1 left to right, 2 front to back.
- `blocks: list<processed-block>`

### `build: func(build: structure-build) -> list<structure-block>`

The blocks of one chunk of a structure; those beyond the chunk or the box are left out.

### `process: func(run: processor-run) -> list<option<string>>`

One answer per block, in order: a block to put instead (before turning, as `world.set-block` takes it), its own state to keep it, or none to give back what the world had. A list of another length changes nothing.

## Интерфейс `generator-handler`

Dimensions whose chunks the mod's code makes: the generator `{"type": "tachyon:code", "generator": "<mod>:<name>", "blocks": [...]}` of a dimension file in its pack. The world is generated on threads of its own, and there each thread has an instance of the mod of its own: `init` is not called in it, and every call of the API traps, but for `get` and `all` of `settings` (API 0.4.218): they give the mod's config as it was when the server started the world's code, so a change counts after a restart. `fill` has only what it is given: the same request must give the same chunk, for a chunk may be asked for more than once and by any thread. Since 0.4.69.

### record `chunk-request`

One chunk of a dimension of the mod.

- `generator: string` — `generator` of the dimension file: `<mod>:<name>`.
- `settings: string` — The generator's object as written (JSON), with fields of the mod's own.
- `dimension: identifier`
- `seed: s64` — The world's seed.
- `chunk-x: s32`
- `chunk-z: s32`
- `min-y: s32` — The lowest y of the dimension and how many blocks it is high.
- `height: u32`

### `fill: func(request: chunk-request) -> list<list<u32>>`

The blocks of the chunk: 256 columns, x fastest, then z (index `z * 16 + x`). Each column is a list of runs from `min-y` up, `place << 16 | count`: `count` blocks of the `place`-th block of `blocks` in the dimension file. A place beyond the list is air, and so is all above the last run; what is above the dimension is left out.

## Интерфейс `biome-handler`

Biomes whose places the mod's code chooses: the biome source `{"type": "tachyon:code", "generator": "<mod>:<name>", "biomes": [...]}` of any generator of a dimension file in its pack, the generator `tachyon:code` among them. It runs as `generator-handler` does: on threads of the world's own, without `init`, and every call of the API but `get` and `all` of `settings` (API 0.4.218) traps there. The same request must give the same biomes. Since 0.4.70.

### record `biome-request`

One chunk of a dimension whose biomes the mod chooses.

- `generator: string` — `generator` of the biome source: `<mod>:<name>`.
- `settings: string` — The biome source's object as written (JSON), with fields of the mod's own.
- `dimension: identifier`
- `seed: s64` — The world's seed.
- `chunk-x: s32`
- `chunk-z: s32`
- `min-y: s32` — The lowest y of the dimension and how many blocks it is high.
- `height: u32`

### `biomes: func(request: biome-request) -> list<u32>`

The biomes of a chunk, one per cell of 4×4×4 blocks: x fastest (4), then z (4), then y, from `min-y` up (`height / 4` layers), each the place of its biome in `biomes` of the biome source. The request's `generator` and `settings` are those of the biome source. A place beyond the list, and every cell the list leaves out, is the first biome.

## Интерфейс `carver-handler`

Caves whose blocks the mod's code chooses: the carver `{"type": "tachyon:code", "carver": "<mod>:<name>", "probability": 0.1}` in `worldgen/carver` of its pack, which biomes list in their `carvers` as any other. It starts as the game's carvers do: every chunk within eight chunks of the one being carved whose biome lists it starts it with `probability`. The server then asks the mod for every chunk and carver, for the far terrain also for chunks nobody has been to, with every start around that chunk, which of the chunk's blocks they cut; those are carved as the game's caves are. It runs as `generator-handler` does: on threads of the world's own, without `init`, and every call of the API but `get` and `all` of `settings` (API 0.4.218) traps there. The same request must give the same blocks. Since 0.4.74.  Since 0.4.99 the file may list the only blocks the carver cuts: `"replaceable"`, a block id, a `#tag` or a list of both. Such a carver is carved after the others, and the blocks it returns that are not in the list stay. Without it, it cuts what the game's carvers cut.  Since API 0.4.244 these calls answer while `carve` runs, for the dimension of the request: `write` of `log`; `height` of `world` for the columns of the chunk being carved, as the surface left them before any carver (of land seen from afar, which has no chunk, as `generated-height`); `generated-height` for any column, so that a crater lies on the ground of the chunk it starts in, whichever chunk is carved; `generated-biome`; all of `registries`. What else a feature may ask finds nothing loaded.

### record `carver-start`

A chunk where the carver starts.

- `chunk-x: s32`
- `chunk-z: s32`
- `seed: s64` — What the game's carvers seed their random (`WorldgenRandom` of `LegacyRandomSource`) with at this start: `setLargeFeatureSeed` of the world's seed plus the carver's place in the biome's `carvers`. The first `nextFloat` of it decided that the carver starts.

### record `carve-request`

One chunk the carver reaches.

- `carver: string` — `carver` of the carver's file: `<mod>:<name>`.
- `settings: string` — The carver's file as written (JSON), with fields of the mod's own.
- `dimension: identifier`
- `seed: s64` — The world's seed.
- `chunk-x: s32`
- `chunk-z: s32`
- `min-y: s32` — The lowest y that may be carved and how many blocks up from it: the lowest block of the dimension and its seven highest are never carved.
- `height: u32`
- `starts: list<carver-start>` — Where the carver starts around the chunk, the chunk itself among them if it does; never empty.

### `carve: func(request: carve-request) -> list<list<u32>>`

The blocks the starts cut into the chunk: 256 columns, x fastest, then z (index `z * 16 + x`). Each column is a list of runs from `min-y` up, `cut << 16 | count`: `count` blocks are carved when `cut` is not 0 and left when it is 0. A missing column and all above the last run are left. Carved blocks become air, or water or lava where the dimension's aquifers or sea are, and blocks caves never cut (bedrock and the like) stay, as do those not in the file's `replaceable` when it has one.

## Интерфейс `feature-handler`

Features whose blocks the mod's code puts while the world is made (API 0.4.193): `{"type": "tachyon:code", "feature": "<mod>:<name>"}` in `worldgen/feature` of its pack. Placed features, biomes, selectors, template pools, `/place feature` and `[blocks.grows]` take it as any other, in any dimension. What a mod for 1.7.10 does in an `IWorldGenerator` and one for NeoForge or Fabric in a `Feature` of its own.  It runs on threads of the world's own, as `generator-handler` does: each thread has an instance of the mod of its own, without `init`. But while `place` runs there is a world around it to look at: the chunk whose features are placed and the eight around it, so at least 16 blocks to each side of any place in that chunk. These calls work then, for the dimension of the request: `write` of `log`; `is-loaded`, `get-block`, `get-blocks`, `biome`, `height`, `bounds`, `is-sturdy`, `block-info` and `block-properties` of `world`, since API 0.4.232 `set-biome`, `generated-biome`, `structures-at` and `structure-starts`, and since API 0.4.244 `generated-height`; all of `registries`. Beyond those nine chunks nothing is loaded. `get` and `all` of `settings` work always (API 0.4.218), with the config as the server started the world's code with it, so that a feature heeds the mod's settings; mark those `restart`. Every other call traps, and a call that traps puts nothing.  The server asks for the same place more than once and from any thread (a chunk is decorated again for its neighbours, and land seen from afar is asked for where nobody has been), so the same request with the same blocks around must give the same answer.

### record `feature-place`

A place a feature of the mod was put at.

- `feature: string` — `feature` of its file: `<mod>:<name>`.
- `settings: string` — The feature's file as written (JSON), with fields of the mod's own.
- `dimension: identifier`
- `seed: s64` — The world's seed.
- `pos: block-pos` — Where its `placement` puts it, or the command, or the sapling that grows into it.
- `random: s64` — Drawn for this place from the random the game draws its features from: the same whenever it is asked for again, another for the next place. For the random of the feature.

### `place: func(at: feature-place) -> option<list<block-change>>`

The blocks of the feature at their places in the world, each written as for `world.set-block`, data of a block entity too, at most 32768; none when it does not fit there. They stand as they are written, and what was at these places goes, so look first. Blocks outside the nine chunks or the height of the world are left out. Leaves learn how far the nearest log of the feature is, as those of a tree do: within six steps of one, from leaf to leaf, they stay, and farther away they decay as any leaves do, unless they are `persistent=true` or a block of the mod with `decays = "touched"`. A block nobody knows puts nothing at all.

## Интерфейс `layout-handler`

Structures whose places, boxes and blocks the mod's code makes while the world is made (API 0.4.269): `{"type": "tachyon:code", "layout": "<mod>:<name>"}` in `worldgen/structure` of its pack, and the placement `{"type": "tachyon:code", "placement": "<mod>:<name>", "spacing": 16}` of a `worldgen/structure_set`. What a mod for NeoForge or Fabric does in a `Structure`, a `StructurePiece` and a `StructurePlacement` of its own: a castle of many rooms, a maze, a tower that grows from the seed.  Unlike one of `builder` (`structure-handler`, which the game builds once a chunk comes in), such a structure is there with the land: it stands in its step, before the features of the biome, which see it, land seen from afar has it, `/locate` finds it before anybody was there, and its pieces are boxes of their own for `structures-at`, `spawn_overrides` and the `location_check` of advancements. `terrain_adaptation` bends the land as for the game's structures; a generator of code bends its own.  It runs on threads of the world's own, as `generator-handler` does, without `init`: the same request must give the same answer, whichever thread asks and however often. `get` and `all` of `settings` work, and `write` of `log`. While `lay` runs, `generated-height` and `generated-biome` of `world` tell of any place and all of `registries` answers. While `build` runs, the land around the chunk answers all that it answers to `place` of `feature-handler`. Every other call traps.

### record `start-cell`

A cell of the grid of a placement of the mod.

- `placement: string` — `placement` of the structure set: `<mod>:<name>`.
- `settings: string` — The placement's object as written (JSON), with fields of the mod's own.
- `dimension: identifier`
- `seed: s64` — The world's seed.
- `x: s32` — Cells are `spacing` chunks wide. The one of 0 begins at the chunk `offset` of the placement says, or at chunk 0.
- `z: s32`
- `chunk-x: s32` — The first chunk of the cell.
- `chunk-z: s32`

### `start-of: func(cell: start-cell) -> option<tuple<s32, s32>>`

The chunk of the cell where a structure of the set may start, or none. A chunk outside the cell is none. `frequency` and `exclusion_zone` of the placement are looked at afterwards, as of any. While it is asked, `world.generated-height`, `generated-biome` and `world-spawn` answer, as for `lay`.

### record `layout-request`

A structure that may start in a chunk.

- `structure: identifier` — Its id, as `/locate structure` takes it.
- `layout: string` — `layout` of its file: `<mod>:<name>`.
- `settings: string` — The structure's file as written (JSON), with fields of the mod's own.
- `dimension: identifier`
- `seed: s64` — The world's seed.
- `chunk-x: s32` — The chunk it starts in.
- `chunk-z: s32`
- `anywhere: bool` — Whether it is put there whatever the biome, as `/place structure` does; else code that looks at the biome itself gives no layout where the structure does not belong.
- `min-y: s32` — The lowest y of the dimension and how many blocks it is high.
- `height: u32`

### record `layout-piece`

A piece of a structure: the blocks from one corner to the other, both among them.

- `low: block-pos`
- `high: block-pos`
- `spawns: option<u32>` — Which list of `piece_spawns` of the structure's file the mobs that appear in this piece by themselves are of, from 0; none for none of them. Where pieces lie over each other the greater number counts.

### record `layout`

- `at: option<block-pos>` — The place whose biome has to be one of `biomes` of the structure; without one the code has looked at the biome itself.
- `pieces: list<layout-piece>` — In the order they are built. The first one is what `structure-starts` calls the first.

### `lay: func(request: layout-request) -> option<layout>`

The structure that starts in the chunk, or none when it cannot stand there. The game looks for the structures that reach a chunk within eight chunks around it, so what lies farther than 128 blocks from the chunk of the start is not built.

### record `piece-request`

One piece of a structure in one chunk.

- `start: layout-request` — What `lay` was asked for the structure.
- `piece: u32` — Which of its pieces, from 0.
- `chunk-x: s32` — The chunk being built, which the piece reaches: what is outside it and is not said to be `beyond` it is left out.
- `chunk-z: s32`
- `random: s64` — Drawn for this piece in this chunk from the random the game builds its structures from: the same whenever it is asked for again.

### record `laid-block`

- `pos: block-pos`
- `block: u32` — Which of `palette`.
- `fits: bool` — Whether the block takes its shape from those beside it once the chunk is whole, as a fence, a pane or stairs do; else it stays as it is written.
- `beyond: bool` — Whether it is placed outside the chunk too, up to 16 blocks from it, as what a feature puts: for what hangs over the edge and the chunk beside it does not build itself.

### record `laid-entity`

- `pos: vec3`
- `entity: string` — Its type and what it is saved as: `minecraft:armor_stand{Rotation:[90f,0f]}`. A mob stays there for good only with `PersistenceRequired:1b`.
- `beyond: bool` — Whether it is put outside the chunk too, as a block is: for a piece that is built whole in one chunk. A piece that names its entities again in every chunk it reaches leaves it off, or there will be several.

### record `laid-piece`

- `palette: list<string>` — The blocks, each written as for `world.set-block`, data of a block entity too.
- `blocks: list<laid-block>` — At most 131072. They stand in this order, the later one over the earlier one.
- `entities: list<laid-entity>`

### `build: func(request: piece-request) -> laid-piece`

The blocks and the entities of a piece in a chunk. What the pieces before it have put there is there to look at.

## Интерфейс `chunk-handler`

An optional export: hears when chunks come into the world and go out of it (API 0.4.232), as mods for NeoForge do from `ChunkEvent.Load` and `Unload` and mods for Fabric from `ServerChunkEvents`. Unlike the handlers above it is called on the game's own thread, with every call of the API there: `storage` says what the mod knows of the world. It hears of a chunk in the tick it comes in, before any player gets it, so what the mod puts there now is there from the first sight. So a mod builds what the generator cannot know of: the rooms of a labyrinth that a player opened. A mod that exports it is built for the world `chunk-mod`. On the server only.

### record `chunk-arrival`

A chunk that came in.

- `x: s32` — Its coordinates: those of a block divided by 16, rounded down.
- `z: s32`
- `made: bool` — The generator made it just now; else it comes from the save.

### `loaded: func(dimension: identifier, chunks: list<chunk-arrival>)`

Chunks of one dimension that came in, at most 1024 at a time: the server starts, a player comes near, a chunk loader starts. Chunks beside them may still be on their way (`world.is-loaded`): what reaches over the border waits for them. A mod that starts again (`/mods reload`) hears of all the chunks there are.

### `unloaded: func(dimension: identifier, chunks: list<tuple<s32, s32>>)`

Chunks of one dimension that went, x and z of each, at most 1024 at a time. They are saved, and nothing of them can be read or changed until they come back. A chunk that went before the mod could hear of it is in neither call, and when the server stops nobody is told.

## Интерфейс `logins`

Server logins for a mod that lets players in (`login-handler`): how a player came in, and what keeps a player who has not signed in yet out of the game. With an offline server (no `online-mode`) such a mod decides per name whether Mojang's session server must confirm the account. Vanilla clients need nothing for any of it. None of it works on the client. Since 0.4.39.

### record `login-info`

How a player came in.

- `premium: bool` — Mojang's session server confirmed the account: the server is in online mode, or `login-handler.on-login` asked for it. Otherwise the UUID is the offline UUID of the name, and anyone may have typed that name.
- `address: string` — The player's address without the port; behind a proxy that forwards players, the address the proxy gave.

### `info: func(player: string) -> option<login-info>`

None when the player is not online.

### `kick: func(player: string, reason: text) -> bool`

Disconnects a player with this reason on their screen, as `/kick` does; whether they were online.

### `hold: func(player: string, held: bool) -> bool`

Holds a player in place or lets them go; whether the player is online. A held player does not move: every move puts them back where they were held, as the game corrects a move it does not accept (they may still look around). Their inventory is kept but shown to them empty, so they cannot use, drop or move what is in it; letting go shows it again. Holding ends when they leave.

### `show-dialog: func(player: string, dialog: string) -> result<_, string>`

Shows a dialog to a player, written as `/dialog show` takes it: the id of a dialog of the data packs (`minecraft:server_links`) or one inline as SNBT. Buttons with the action `{type: "minecraft:custom", id: ..., payload: ...}` come back to `login-handler.on-action`, with what the player typed in the dialog's inputs in the payload.

### `close-dialog: func(player: string) -> bool`

Closes the dialog a player sees; whether they are online.

### record `skin`

A player's skin: the `textures` property value (base64 JSON the session server gives) and its signature. Without a signature the client still shows the skin, but a server with `enforce-secure-profile` may drop it. Since 0.4.76.

- `value: string`
- `signature: option<string>`

### `set-skin: func(player: string, skin: skin) -> bool`

Puts a skin on an online player and shows it to everyone at once: the player's `textures` property becomes this skin and the player is shown anew to all who see them. Whether the player is online. The player sees their own new skin only after they rejoin. Since 0.4.76.

### `clear-skin: func(player: string) -> bool`

Takes a custom skin off a player, back to the skin of their name (the offline default or, for a premium login, their Mojang skin); whether they are online. Since 0.4.76.

### `fetch-skin: func(name: string) -> option<skin>`

Looks a skin up by player name with Mojang's session server, for a mod to store and put on players. None when Mojang has no such name or did not answer. It asks over the network and blocks briefly: call it from a command, never for every join (store what it returns). Since 0.4.76.

### `resolve-profile: func(name: string, request: string) -> result<_, string>`

Looks up a player profile by name in the background (API 0.4.270). Sends `profile-resolved` to the requesting mod with its `request` string. `request` is 1–128 bytes and unique among that mod's pending requests. Server only.

## Интерфейс `database`

SQLite databases of a mod on the server, for data that other programs read too (an AuthMe database, for example). A database is a file in the mod's folder of configs, `config/<mod id>/<file>`, made when it is missing. Statements run at once on the game's thread: keep them small. None of it works on the client, nor in `init`, before the game is there: make tables at the first tick. Since 0.4.39.

### variant `value`

A value of a column or of a parameter.

- `null`
- `integer(s64)`
- `real(f64)`
- `text(string)`
- `blob(list<u8>)`

### `execute: func(file: string, sql: string, params: list<value>) -> result<u64, string>`

Runs statements that change data (`INSERT`, `UPDATE`, `CREATE TABLE`...) with the parameters `?1`, `?2`...: how many rows they changed. `file` is a plain file name such as `authme.db`; an error says what is wrong.

### `query: func(file: string, sql: string, params: list<value>) -> result<list<list<value>>, string>`

Runs a query: its rows, each with the values of the columns in their order.

## Интерфейс `login-handler`

An optional export of a server mod: decides who comes in and how, and hears the custom actions of dialogs (`logins.show-dialog`). Since 0.4.39.

### record `attempt`

A player who wants to come in, before the server checks bans, the whitelist and the player limit. Players a proxy forwards do not come here: the proxy let them in.

- `name: string` — The name as the client sent it.
- `address: string` — The address without the port.
- `offline-uuid: string` — The UUID the player gets without Mojang's check.

### variant `verdict`

- `offline` — In without Mojang's check, with the offline UUID of the name.
- `premium` — Only with Mojang's account of that name: the session server must confirm it, as in online mode, and the player gets the account's UUID and skin. A client that cannot prove it is turned away, as online mode turns it away.
- `auto` — Asks for Mojang's account when there is one of that name: a player who proves it comes in as with `premium`, anybody else as with `offline`. The game's client without an account hangs up when asked; its next try within a minute is not asked. Before API 0.4.234 a player who did not prove the account was turned away.
- `refuse(text)` — Turned away with this reason on the client's screen.

### `on-login: func(attempt: attempt) -> verdict`

Asked only on a server in offline mode that takes players directly: in online mode and behind a proxy someone else checked them already. Every mod that exports this is asked, in load order. The first `refuse` turns the player away; otherwise `premium` wins over `auto` and `auto` over `offline`. A mod that fails or does not answer counts as `offline`. The owner of a single-player world is not asked about (API 0.4.233).

### `on-action: func(player: string, id: string, payload: option<string>)`

A player pressed a button of a dialog with the action `minecraft:custom` or `minecraft:dynamic/custom` (or clicked such a text): its id, and its payload as JSON (a dialog's inputs: `{"password": "..."}`), when it has one. Every mod that exports this hears it.

## Интерфейс `hud`

The client's heads-up display. Ignored on the server.

### enum `anchor`

Where coordinates count from. `x` grows to the right and `y` down from every corner.

- `top-left`
- `top-right`
- `bottom-left`
- `bottom-right`
- `center` — The middle of the screen.

### record `text-op`

- `anchor: anchor`
- `x: s32` — GUI pixels from the anchor; at the right and bottom anchors the text's far edge sits there.
- `y: s32`
- `text: string`
- `color: u32` — `0xAARRGGBB`; an alpha of 0 counts as opaque.
- `shadow: bool`

### record `rect-op`

- `anchor: anchor`
- `x: s32`
- `y: s32`
- `width: u32`
- `height: u32`
- `color: u32` — `0xAARRGGBB`.

### variant `draw-op`

- `text(text-op)`
- `rect(rect-op)`

### `set-text: func(text: string)`

Shows one line of text in the top left corner of the client's screen, below the game's own lines; an empty text hides it. Each mod has one line. Since API 0.4.229 it is not there while the interface is hidden (F1, a lens with `hide-hud`).

### `draw: func(ops: list<draw-op>)`

Replaces this mod's HUD layer. The client draws it every frame until the next call; an empty list clears it. At most 256 operations. Since 0.3. F1 and the F3 screen hide it.

### `draw-in-play: func(ops: list<draw-op>)`

As `draw`, for the same layer (API 0.4.226), but it shows only while the person plays: not under an open menu, the chat or another screen.

### `draw-always: func(ops: list<draw-op>)`

As `draw`, for the same layer (API 0.4.244), but nothing hides it: neither F1 nor the F3 screen. Menus are drawn over it. As a layer of `RegisterGuiLayersEvent.registerAboveAll` of NeoForge that does not ask whether the interface is hidden: for what the person must see whatever happens.

### `size: func() -> tuple<u32, u32>`

How wide and high the screen is in GUI pixels (API 0.4.244): with `gui.text-width` a text stands in the middle of the lower edge. 0 before the first frame and on the server.

### `show-more: func(items: list<tuple<string, u64>>)`

The hotbar and the second hand show more of these items than are in the slot (API 0.4.230): the count of a slot with such an item is its own and this many more, in at most three characters (1234 is `1K`), as AE2 Wireless Terminals adds what the network has. A slot whose sum is 1 shows what it always does. Not in creative mode. It stays until the next call; an empty list ends it. At most 256 items.

## Интерфейс `keys`

Client key bindings. Ignored on the server. Since 0.3.

### `register: func(id: string, default-key: string, description: string) -> result<_, string>`

Registers a key binding; the player can change the key. `default-key` uses the game's option names: `key.keyboard.k`, `key.keyboard.f6`, `key.keyboard.left.alt`. Valid only during `init`; `id` is this mod's own name for the binding.

### `bound: func(id: string) -> option<string>`

The key that one of this mod's bindings is on now, named like `default-key`; `none` when the player took it off every key. Since 0.4.15. `<mod>:<id>` asks for a binding of another mod (API 0.4.226).

### enum `key-modifier`

A modifier key that a binding wants held with its key (API 0.4.229), as `KeyModifier` of Forge. A key that goes down presses the bindings on it that want any of the modifiers held then, but for one that is the key itself, or, if none of them does, those that want none. With no modifier held only those that want none.

- `none`
- `shift`
- `control`
- `alt`

### `register-with: func(id: string, default-key: string, modifier: key-modifier, description: string) -> result<_, string>`

Registers a key binding as `register` does, with a modifier key that goes with its key (API 0.4.229): `register-with("toggle", "key.keyboard.c", key-modifier.shift, "...")` is Shift and C, as a binding of Forge with its `KeyModifier`. In the controls the player binds a key with the modifier held, and a modifier key alone binds itself; the options keep the modifier after the key, `key.keyboard.c:SHIFT`, as Forge writes it, and the controls and `keybind` text show it before the key, `Shift + C`. A modifier that is the key itself, as Shift on `key.keyboard.left.shift`, counts as none. Valid only during `init`.

### `bound-modifier: func(id: string) -> key-modifier`

The modifier key one of this mod's bindings wants with the key it is on now (API 0.4.229); `none` also for a binding on no key. With `bound` it names the binding as the controls show it.

### `game-key: func(name: string) -> option<string>`

The key one of the game's own bindings is on now (API 0.4.194), by its name in the options: `key.use`, `key.attack`, `key.jump`, named like `default-key`; mouse buttons are `key.mouse.left`. For `input-handler`, which hears keys and not what they do. None for a name the game has not and for a binding on no key.

### `held: func() -> list<string>`

The keys of the keyboard that are down now, named like `default-key`: `key.keyboard.left.control` (API 0.4.177). Also while a menu is open: so a tooltip shows more with Control or Alt, as with Shift; the client asks for the lines of a tooltip again when one of them changes. In `key-pressed` the keys that went down just before are in it too (API 0.4.229; those of the last frame before).

### `hide-in-tooltip: func(components: list<string>)`

Called from `tooltip-handler.tooltip-lines` (API 0.4.190): the game's lines of these components of the stack are left out of the tooltip it is asked for, as `tooltip_display` leaves them out, while the same keys are held: `minecraft:attribute_modifiers`, `minecraft:enchantments`. So a tool hides «When in Main Hand» while Shift shows its own stats. What several mods hide adds up; outside that call, and on the server, it does nothing.

### `refresh-tooltip: func(ticks: u32)`

Called from `tooltip-handler.tooltip-lines` (API 0.4.197): the client asks for the lines of this tooltip again after `ticks`, 1 to 20, in place of a second, while it shows it: for lines that follow the world, the light or the height where the player is. The soonest of several mods counts. Outside that call, and on the server, it does nothing.

### `first-in-tooltip: func(lines: u32)`

Called from `tooltip-handler.tooltip-lines` (API 0.4.226): the first `lines` of the lines this mod answers with stand right under the name, where the items of the game have lines of their own, above enchantments, `minecraft:lore` and «When in Main Hand»; the others below all of the game's, as without this call. Outside that call, and on the server, it does nothing.

### `frame-tooltip: func(top: u32, bottom: u32)`

Called from `tooltip-handler.tooltip-lines` (API 0.4.251): the frame of this tooltip has these colors, `0xAARRGGBB`, at its top and at its bottom, and goes from the one to the other at its sides, as with `RenderTooltipEvent.Color` of NeoForge. The last mod that says one counts. The frame is as ever again once the client asks for the lines and nobody says it: with `refresh-tooltip` it can change every tick. Outside that call, and on the server, it does nothing.

### `room-in-tooltip: func(room: tooltip-room)`

Called from `tooltip-things-handler.tooltip-things` (API 0.4.244): the rows this mod answers with take other room than the 17 pixels of a thing. One without things takes it too. For pictures laid out as some mod of Minecraft does. Outside that call, and on the server, it does nothing.

### `slots-in-tooltip: func()`

Called from `tooltip-things-handler.tooltip-things` (API 0.4.269): the things of the rows this mod answers with lie as in the slots of a menu. An item without an `amount` has its count and its bars over it, and an empty stack leaves its place in the row empty. Outside that call, and on the server, it does nothing.

### record `tooltip-room`

In pixels, each 256 at most.

- `width: u32` — Of a row; words that are wider make the tooltip wider, things that are do not.
- `height: u32`
- `step: u32` — From one thing to the next.
- `inset: u32` — From the top of the row to its things.
- `left: u32` — From the left edge of the row to the first of them.
- `label: option<tuple<u32, u32>>` — Where the label of a row with things begins, from its left edge and its top: it has its own color, and the row grows with it. A row of nothing but words is then a line as without this call. Without it a label stands before the things, in gray.

### `lay-in-tooltip: func(pictures: list<tooltip-picture>, places: list<tooltip-place>)`

Called from `tooltip-things-handler.tooltip-things` (API 0.4.260): pictures under the things of every row this mod answers with, and where each of the things stands, for what is no row at all, such as the cartridges in the drum of a revolver. The room comes from `room-in-tooltip`. Outside that call, and on the server, it does nothing.

### record `tooltip-picture`

A sprite of the interface, in pixels from the left top corner of the row; 64 of them at most.

- `sprite: string`
- `x: f32`
- `y: f32`
- `width: f32`
- `height: f32`

### record `tooltip-place`

Where the left top corner of a thing is, from that of the row, and how large it is: 16 as in a slot. 256 of them at most; things without a place stand in the row as without this call.

- `x: f32`
- `y: f32`
- `size: f32`

### record `tooltip-words`

Words in the picture of a tooltip, their upper left corner at `at`.

- `at: tuple<s32, s32>`
- `text: text`
- `color: u32` — `0xAARRGGBB`, for what the text gives no color of its own.
- `shadow: bool`

### record `tooltip-fill`

A box of one color, `0xAARRGGBB`.

- `at: tuple<s32, s32>`
- `size: tuple<u32, u32>`
- `color: u32`

### record `tooltip-stack`

A stack as in a slot, 16 by 16 pixels, without its count and its bar.

- `at: tuple<s32, s32>`
- `item: item-stack`

### record `tooltip-part`

A part of a texture, `<mod>:textures/….png`, as large as it is there, times `color`, `0xAARRGGBB`.

- `at: tuple<s32, s32>`
- `size: tuple<u32, u32>`
- `texture: string`
- `texture-size: tuple<u32, u32>` — Of the whole texture.
- `uv: tuple<u32, u32>` — The upper left corner of the part.
- `color: u32`

### variant `tooltip-piece`

- `words(tooltip-words)`
- `fill(tooltip-fill)`
- `stack(tooltip-stack)`
- `part(tooltip-part)`

### record `tooltip-drawing`

A picture in a tooltip: the room the tooltip has for it, each 1024 pixels at most, and what is on it, one over the other, 1024 pieces at most. Places are in pixels of the GUI from its upper left corner.

- `width: u32`
- `height: u32`
- `pieces: list<tooltip-piece>`

### `draw-in-tooltip: func(what: tooltip-drawing)`

Called from `tooltip-handler.tooltip-lines` (API 0.4.259): the tooltip it is asked for has this picture right under the name, before the lines and the rows of things of mods, as an item of a mod of Minecraft with a `ClientTooltipComponent` of its own (`Item.getTooltipImage`). The tooltip is as wide as the widest of it and its lines: `gui.text-width` tells how wide the words are. Several calls put one under the other. Outside that call, and on the server, it does nothing.

### record `pad-layout`

The buttons and the axes of a gamepad under the names all of them share (API 0.4.244): the buttons A, B, X, Y, the bumpers left and right, back, start, guide, the sticks pressed left and right, the cross up, right, down and left; the axes left stick to the right and down, right stick to the right and down, the triggers left and right, -1 for one that is not touched. A is the lowest of the four, whatever is written on it.

- `buttons: list<bool>`
- `axes: list<f32>`

### record `pad`

A gamepad or a joystick that is plugged in (API 0.4.244).

- `number: u32` — The same while it is plugged in, 0 and up.
- `name: string`
- `buttons: list<bool>` — All it has, in the order the system counts them; the four ways of a cross follow the buttons: up, right, down, left.
- `axes: list<f32>` — -1 to 1.
- `layout: option<pad-layout>` — None for one the client does not know as a gamepad.

### `pads: func() -> list<pad>`

The gamepads and joysticks as they are held at this moment (API 0.4.244); the game itself has no use for them. They are read when a mod asks and at no other time: ask once a tick while a thing of the mod is steered, and not without need. A new one is found within two seconds. On Windows those of XInput have a `layout`; on other systems there are none, and none on the server.

### `tabs-in-tooltip: func() -> list<string>`

Called from `tooltip-handler.tooltip-lines` (API 0.4.237): the titles of the tabs of the creative screen that the tooltip it is asked for names under the name of the item, in their order, as plain texts in the player's language: in the search and over the player's own slots there. The lines of `first-in-tooltip` stand right under them. A mod that writes the name of the item's mod puts it there and leaves it out when a tab says it already, as Jade does. The client asks for the lines anew when the tabs change. Empty for a tooltip that names none, outside that call and on the server.

## Интерфейс `screens`

Simple client screens built from widgets. Ignored on the server. Since 0.3.

### record `button`

- `id: string` — Sent back as `event.screen-action`.
- `label: string`

### variant `widget`

- `label(string)` — A line of text.
- `button(button)` — A full-width button.

### record `screen`

- `title: string`
- `widgets: list<widget>` — Top to bottom; at most 32.

### `open: func(screen: screen)`

Opens a screen over the game, replacing this mod's open screen. Escape closes it.

### `close: func()`

Closes this mod's screen if it is open.

## Интерфейс `view`

What the client's player sees. Nothing of it is there on the server. The interfaces `game`, `world`, `entities`, `inventory` and `registries` answer on the client as well: with what the client knows, that is the loaded chunks around the player and the entities in sight. They change nothing there. Since 0.4.5.

### record `camera`

- `dimension: identifier`
- `position: vec3` — Behind or before the player in the third person.
- `rotation: rotation`
- `field-of-view: f32` — From the lower to the upper edge of the screen, in degrees, as `lenses` narrow it.
- `first-person: bool`

### record `item-tooltip`

What an item tooltip displayed and where it appeared (API 0.4.270).

- `item: item-stack`
- `x: s32` — GUI units from the upper left of the window, excluding the decorative frame.
- `y: s32`
- `width: s32`
- `height: s32`
- `anchor-x: s32` — The point the tooltip was placed by, usually the pointer.
- `anchor-y: s32`

### record `block-target`

- `pos: block-pos`
- `block: string` — `minecraft:oak_log[axis=y]`.
- `face: direction`
- `position: vec3`

### variant `target`

- `block(block-target)`
- `entity(entity)`

### record `map-area`

The land from above, one number per column: rows from the north to the south, each from the west to the east.

- `colors: list<u32>` — The colors maps have for the highest block, `0xFFRRGGBB`; 0 where no chunk is loaded or nothing is below.
- `heights: list<s32>` — The y of that block.
- `depths: list<u32>` — How many blocks of water or lava are over the ground there, 0 for land.

### record `needle-mark`

Where the needle of a mod's compass points (API 0.4.120): a place in the world by its x and z. Item models show such a needle with `"needle": "<mod>:<name>"` in `tachyon:needle`.

- `dimension: option<identifier>` — Only in this dimension; in the others the needle goes round slowly. `none`: in all.
- `x: f64`
- `z: f64`
- `close: f32` — Nearer than so many blocks the needle goes round fast, as the meteorite compass of AE2 does over its meteorite; 0 never.

### record `probe-bar`

A bar under a line of a machine (API 0.4.216).

- `full: f32` — How full, 0 to 1.
- `color: u32` — `0xRRGGBB`.

### record `probe-line`

A `[[machines.probe]]` line of the machine of a mod the player looks at (API 0.4.216).

- `text: string` — In the player's language, with the numbers filled in.
- `bar: option<probe-bar>`

### `own-player: func() -> option<player>`

The player of this client; `none` before the world is there.

### `get-camera: func() -> option<camera>`

### `camera-entity: func() -> option<entity>`

The other entity this client is seeing through (API 0.4.270). None for the ordinary player view, when the entity is out of sight, or on the server.

### `key-rotation: func() -> option<rotation>`

The camera entity's yaw and pitch when a bound key or button was pressed (API 0.4.270). Before presentation transforms such as third-person reversal. None outside that key-pressed callback, when the watched entity is absent, or on the server.

### `active-item-tooltip: func() -> option<item-tooltip>`

The rendered item tooltip of the most recent frame (API 0.4.270). None when the pointer leaves it, another kind of tooltip replaces it, or on the server.

### `set-entity-outline: func(uuid: string, colour: option<u32>) -> bool`

Sets this mod's outline for a tracked entity on this client (API 0.4.270). `0xRRGGBB` draws through blocks, `none` removes this mod's colour. The greatest mod id in lexical order wins if several set one. It lasts until removed, the entity leaves the client or the mod is reloaded. Returns whether the client knows this entity. Client only.

### `looked-at: func() -> option<target>`

What the crosshair is on, as far as the player can reach.

### `land-map: func(`

A map of at most 65536 columns, from its north-western corner on. With `below`, the search starts under that height and first leaves what it is in, as a cave map needs it.

### `block-picture: func(state: string) -> option<identifier>`

The picture a block state shows in the bits that fly off it (the `particle` texture of its model), as the operations of `scene` take it: `minecraft:block/stone` (API 0.4.259). None for a block without one and for one nobody knows; none on the server.

### `set-needle: func(name: string, mark: option<needle-mark>) -> result<_, string>`

Points the needle `<mod>:<name>` (or `<name>` of this mod, `a-z 0-9 _ - /`) at a place, or with `none` lets it go round slowly (API 0.4.120). The engine swings it in every frame; a needle no mod pointed goes round slowly too. At most 16 needles a mod. Ignored on the server.

### enum `hand-look`

How a hand of the player shows in the first person (API 0.4.194).

- `plain` — As the game shows it.
- `hidden` — Not at all, with what it holds: a weapon in the other hand covers it.
- `arm` — An empty hand as an arm, as the game shows the main one: a tool of the off hand does something with nothing in it. With something in it as `plain`, and while a map is held in both hands too.

### `show-hands: func(main: hand-look, off: hand-look)`

Says how the hands show in the first person (API 0.4.194). It stays until the next call, or until the player leaves the world. One for all mods: the last call counts. Ignored on the server.

### `show-crosshair: func(shown: bool)`

Whether the game's crosshair shows (API 0.4.244): not while one aims along the sights of a weapon, or while the mod draws its own. It stays until the next call, or until the player leaves the world. One for all mods: the last call counts. Ignored on the server.

### `move-hotbar-frame: func(to: option<s32>)`

Where the frame of the chosen slot of the hotbar is (API 0.4.266): so many slots, 20 pixels each, from the first one, left of it below 0, -32 to 32, as when the choice went on to what the mod draws beside the hotbar. With none it is at the slot. What is held stays what it is. It stays until the next call, or until the player leaves the world. One for all mods: the last call counts. Ignored on the server.

### `only-sounds: func(kept: option<list<identifier>>)`

While a list is given, only these sounds start (API 0.4.244): no music and no click of a screen either. What plays at that moment stops for good. With `none` everything is heard again. It stays until the next call, or until the player leaves the world. One for all mods: the last call counts. Ignored on the server.

### `general-music: func(sound: option<identifier>, min-delay: u32, max-delay: u32)`

The music that plays where the game would play its general one, `minecraft:music.game` (API 0.4.244): in a world, in a biome without music of its own, and neither in creative mode nor under water. `sound` is an event of `sounds.json`; the pause before the next piece is drawn between `min-delay` and `max-delay` ticks, and a piece that plays is not cut short. `none` is the game's own again. It stays until the next call, or until the player leaves the world. One for all mods: the last call counts. Ignored on the server.

### `muffle-sounds: func(part: f32)`

How loud the player hears (API 0.4.244), 0 to 1 of the volume, as one who was deafened: what plays now and what starts after. Loops, sounds that go with an entity and `sound-streams` stay as loud as they are. 1 is as usual. It stays until the next call, or until the player leaves the world. One for all mods: the last call counts. Ignored on the server.

### `muffle-category: func(category: string, part: f32)`

How loud the player hears sounds of a category (API 0.4.260), 0 to 1 of its volume, as with ear defenders on: `music`, `record`, `weather`, `block`, `hostile`, `neutral`, `player`, `ambient`, `voice` or `ui`. Unlike `muffle-sounds` it holds for loops and sounds that go with an entity too. At 0 nothing of the category starts, so a loop that began then stays silent afterwards: 0.05 is hardly heard and comes back. 1 is as usual. It stays until the next call for the category, or until the player leaves the world. One for all mods: the last call counts. Ignored on the server.

### `left-handed: func() -> bool`

Whether this client's player holds the main hand on the left (API 0.4.194), by the game's options: what stands beside the hotbar for a hand is mirrored then. False on the server.

### `debug-shown: func(entry: string) -> bool`

Whether an entry of the debug screen (F3) shows now (API 0.4.229), by its name in `debug-profile.json`: `entity_hitboxes`, which F3+B turns on, `chunk_borders` of F3+G, or `<mod>:<name>` of a line a mod set with `overlays.set-debug-lines`. A mod asks while it draws and shows boxes of its own together with the game's. False for a name there is no entry of, while the server wants reduced debug info, and on the server.

### `reduced-debug-option: func() -> bool`

Whether the local reducedDebugInfo option is enabled (API 0.4.270). False outside a world and on the server.

### `hud-hidden: func() -> bool`

Whether the player hid the HUD with F1 (API 0.4.229). The game shows no outline of a block then, and the engine no `hud` layers; what a mod draws in the world (`scene`) stays, and a mod that means it as a part of the HUD asks here. A lens that hides the HUD does not count. False on the server.

### `advanced-tooltips: func() -> bool`

Whether the player has advanced tooltips on, with F3+H (API 0.4.237). For what a mod writes itself, a tooltip of `items.tooltip-of` or the registry name in a box of the HUD; `tooltip-handler` is told with each tooltip. False on the server.

### `text-background: func() -> f32`

How opaque the player wants what is behind texts of the HUD (API 0.4.237), «Text Background Opacity» of the accessibility options: from 0, nothing, to 1. The game has 0.5 at first. 0 on the server.

### record `sight-range`

How far this client's player sees now (API 0.4.237).

- `start: f32` — The fog around the camera, in blocks from the eye: it begins at `start` and hides everything from `end` on. That of the air, the water or lava the camera is in, or of blindness and darkness, with a fog of a mod.
- `end: f32`
- `edge-start: f32` — The fog at the edge of the render distance, by the larger of the horizontal and the vertical distance.
- `edge-end: f32`
- `darkness: f32` — How much darker the pulse of the effect «Darkness» makes everything now, 0 to 1, with the option «Darkness Pulsing»: the light of a place is less by so much. 0 without the effect.

### `sight-range-now: func() -> option<sight-range>`

The fog and the darkness as the last frame had them (API 0.4.237), for a mod that marks only what the player can see. None before the first frame of a world and on the server. What `set-own-sight` changes of it is left out (API 0.4.260), so that a mod can reckon from it in every tick.

### record `own-sight`

A sight of its own for this client's player, through whatever fog is there (API 0.4.260): goggles that see through water and lava, a helmet that tints everything.

- `color: option<u32>` — `0xRRGGBB` the colour of the fog goes to, by `share` from 0, none of it, to 1, that colour alone.
- `share: f32`
- `range: option<tuple<f32, f32>>` — Where the fog around the camera begins and where nothing is seen behind it, in blocks from the eye, in place of what `sight-range-now` says: nearer or farther. `start` -64 to 512, `end` above it, up to 65536. The fog at the edge of the render distance stays.

### `set-own-sight: func(sight: option<own-sight>) -> result<_, string>`

Gives the player that sight, or takes it away with none (API 0.4.260). It counts in the air, in water, lava and powder snow, and with blindness and darkness, but not while the camera is another entity. The last call of all mods counts. It stays until the next call and ends with the world. An error for numbers out of those bounds. Ignored on the server.

### record `eye-light`

What this client's player sees the light of the world by, besides the light itself (API 0.4.257). The game makes its table of light (`lightmap`) from it, so blocks and what is drawn with `LIT` follow it by themselves; a mod that gives its drawing a light of its own counts with these numbers.

- `brightness: f32` — The option «Brightness»: 0 is «Moody», 0.5 is where the game begins, 1 is «Bright».
- `night-vision: f32` — How much night vision lifts the dark, 0 to 1, or a conduit does under water: the light of every place is at least this part of the color of night vision. In the last ten seconds of the effect it flickers.
- `darkness: f32` — How much darker the pulse of the effect «Darkness» makes everything now, as in `sight-range`.

### `eye-light-now: func() -> option<eye-light>`

The brightness, the night vision and the darkness of now (API 0.4.257). None on the server.

### `say: func(text: text)`

Writes a line into the chat of this client's player alone, as a message of the game itself (API 0.4.237): what a key turned on or off. It does not go to the server or to other mods' `chat-handler`, and stands there also for a player who hides the messages of the system. A server half has `game.send-message`; ignored on the server.

### `show-now-playing: func(line: text)`

Shows a line above the hotbar as the game shows which song a jukebox plays (API 0.4.251): its color runs through the rainbow and it fades away after three seconds. The words are the mod's own, the translation `record.nowPlaying` with the name of the song among them. Ignored on the server.

### `picked-item: func(block: string) -> option<identifier>`

The item a block is picked as with the middle button (API 0.4.215), `minecraft:wheat_seeds` for `minecraft:wheat[age=3]`, or none for one that is picked as nothing (air, fire). Without the block entity's data. None on the server.

### `probe-lines: func() -> list<probe-line>`

The `[[machines.probe]]` lines of the machine of a mod the player looks at (API 0.4.216), as the engine shows them under the top of the screen, once the server has told its numbers; empty otherwise. A mod that reads them shows them itself, as Jade does: for 150 ms after each call the engine leaves out its own box. Empty on the server.

### `set-entity-lines: func(entity: string, lines: list<text>) -> bool`

What your mod says of somebody this client sees, by the uuid, for a mod that tells players what they look at (API 0.4.269): Jade puts these lines under the name and the hearts, as those of a mod's own plugin for it. At most 8; an empty list takes yours away. Each mod says it for itself. The lines go with whom they are about: say them again when somebody comes back into sight, and when something of them changed. False, and nothing is kept, for who is not seen here and on the server.

### `entity-lines: func(entity: string) -> list<text>`

What all mods say of somebody (API 0.4.269, `set-entity-lines`), a mod's lines together, by the ids of the mods. The engine shows these lines nowhere itself. Empty on the server.

### `show-outline: func(shown: bool)`

Whether the block looked at has its outline (API 0.4.232): with `false` it does not show, until the next call or until the player leaves the world. For a mod that draws what its tool would do in place of the outline, as with `RenderHighlightEvent.setCanceled` of Forge. Each mod says it for itself: the outline shows while none has put it away. The blocks an `aim-handler` outlines with that block go with it, cracks stay. Ignored on the server.

### `side-color: func(pos: block-pos, side: direction) -> option<u32>`

The color the place gives a side of a block, `0xRRGGBB` (API 0.4.226): that of the grass or the leaves of its biome as this client blends it, white for a side the place does not color. None for a block without a face that fills this side whole, where nothing is loaded and on the server. A mod that copies the look of a side puts it into the `texture` of a machine as `block@up#48b518`.

### record `dust`

What the bits that fly off a block look like (API 0.4.244).

- `texture: string` — The texture they are cut from, as an operation of `scene.draw` names one.
- `tint: u32` — What it is multiplied by, `0xRRGGBB`: white for a block the place does not color, and for the grass block, whose bits are of its bare side.

### `dust-of: func(pos: block-pos) -> option<dust>`

The look of the bits of the block that is there (API 0.4.244). None for a block that gives off none (air, a barrier), where nothing is loaded and on the server.

### `set-drawer-distances: func(items: f64, counts: f64, fade: f64)`

How far the fronts of this mod's drawers (`[machines.drawer]`) show (API 0.4.217), in blocks from the eye, as Storage Drawers' client settings: their items and bars up to `items`, their counts up to `counts`, and beyond `fade` the counts fade, from 4 blocks on, to 5 %. 0 is no limit, but fronts show no farther than two chunks. Without a call 20, 10 and 20. Ignored on the server.

### `show-item-activation: func(item: item-stack) -> result<_, string>`

Shows an item activation animation over the client's screen, as the totem of undying does (`displayItemActivation`, API 0.4.227). Refused for an unknown item; ignored on the server.

### `swing-hand: func()`

The player's main hand swings, here at once and for the others through the server (API 0.4.244): for a click that `input-handler` kept from the game and that did something. Ignored on the server.

### record `item-bar`

The bar over the icon of an item (API 0.4.244): how long, 0 to 13 pixels, and its color, `0xRRGGBB`.

- `width: u32`
- `color: u32`

### `show-item-bar: func(item: string, bar: option<item-bar>)`

Shows this bar over every stack of an item this client draws, in place of the one of its wear or of its data (API 0.4.244), until the next call for the item, until this mod ends or until the player leaves the world; none leaves the item its own again. For a bar that is of the player and not of the stack, as Create's tools show the air on the back. Others see nothing of it. Ignored on the server.

### record `item-mark`

Another thing over the icon of an item (API 0.4.244).

- `stack: item-stack` — Drawn without a count and a bar.
- `x: s32` — Its upper left corner, counted from that of the icon, -16 to 16.
- `y: s32`
- `side: u32` — How wide and high it is, 1 to 32 pixels: an icon has 16.

### `show-item-mark: func(item: string, mark: option<item-mark>) -> result<_, string>`

Shows this thing over every stack of an item this client draws in a slot (API 0.4.244), until the next call for the item, until this mod ends or until the player leaves the world; none takes it away. Create's potato cannon shows what it will shoot. An error for an item that is not there. Ignored on the server.

### record `held-thing`

A thing in a posed hand (API 0.4.244).

- `off-hand: bool` — The stack of the off hand instead of that of the main hand; one without a stack is left out.
- `place: list<f32>` — Where it stands: twelve numbers, the three rows of a matrix with its shift as the fourth of each. The `display` of the model counts from there.
- `solid-place: option<list<f32>>` — Instead of `place` for a model with sides, as a block has.
- `carried: bool` — Counted from the middle of the thing before it, after its `display`: what a tool holds.

### record `hand-pose`

How a hand is drawn in the first person (API 0.4.244), counted from the eyes: x to the right, y up, z to the player.

- `arm: option<list<f32>>` — The arm, or none.
- `things: list<held-thing>` — At most 8.
- `sinks: f32` — How far it all goes down while a new stack comes into the hand, 1 as in the game, 0 not at all.

### `pose-hand: func(off-hand: bool, pose: option<hand-pose>) -> result<_, string>`

Draws a hand of the player in the first person as the mod has it, instead of as the game does (API 0.4.244), until the next call for the hand, until this mod ends or until the player leaves the world; none gives it back. Said in every tick of the client while it moves, once while it stands: the frames between two ticks go from the one pose to the other. It does not swing by itself (`swinging`). One for all mods: the last call counts. An error for numbers that make no sense. Ignored on the server.

### `has-sides: func(item: item-stack) -> bool`

Whether the model of a stack has sides, as those of most blocks, and is not a flat picture (API 0.4.244): what decides between `place` and `solid-place` of a `held-thing`. False on the server and for no stack.

### `swinging: func(off-hand: bool) -> f32`

How far the swing of a hand of this client's player is (API 0.4.244), 0 to 1; 0 while it does not swing, and on the server.

### `set-item-value: func(name: string, value: option<f32>) -> result<_, string>`

Keeps a number for the models of items and mobs (API 0.4.244): a `tachyon:turn` with `"clock": "value"` and this name, `<mod>:<name>` or `<name>` of this mod, goes by it as by a time. The frames between two ticks go from the one number to the other. The property `tachyon:value` of `range_dispatch` picks a model by it, 0 while there is none. The script of a mob's own model reads it by a name under `values` of `entity_layers/<id>.json`. None takes it away, as leaving the world or the end of this mod does. At most 64 a mod. An error for a number that is none. Ignored on the server.

### record `own-motion`

How this client's player moves (API 0.4.244).

- `velocity: vec3` — Blocks a tick.
- `on-ground: bool`
- `flying: bool` — As in creative mode, not with an elytra.
- `walks: tuple<f32, f32>` — Where its keys want it to go: to its left and forward, up to 1, 0 without any; less while it sneaks or uses an item.
- `width: f64` — Its box as it stands, sneaks or swims now.
- `height: f64`
- `gliding: bool` — Glides, with an elytra or as a mod lets it.
- `swimming: bool` — Lies as one who swims, under a low ceiling too.
- `sprinting: bool`
- `under-water: bool` — Its eyes are under water.
- `riding: bool` — Sits on something that carries it.
- `body-yaw: f32` — The way its body looks, in degrees: it follows the head, and the steps it takes.

### `get-own-motion: func() -> option<own-motion>`

None before the world is there and on the server.

### record `stance`

How somebody this client sees stands (API 0.4.244).

- `body-yaw: f32` — The way the body looks, in degrees, as `own-motion.body-yaw`; `rotation` of an entity is that of its head.
- `scale: f32` — The attribute `minecraft:scale`: 1 for who is as big as ever.

### `stance-of: func(entity: string) -> option<stance>`

Of a player or a mob by its uuid, the client's own player too. None for who is not seen here and on the server.

### flags `doings`

What somebody does with the whole body (API 0.4.259): what the game poses them by.

- `climbs` — The feet are in a ladder, in vines or the like, and it does not fly.
- `swims` — It swims; one that crawls under a low ceiling does not.
- `lies` — It is flat on the belly: swims or crawls.
- `glides` — With an elytra or as a mod lets it.
- `sleeps`
- `crouches`
- `rides`

### `doings-of: func(entity: string) -> option<doings>`

Of a player or a mob by its uuid, the client's own player too, as of the last tick. None for who is not seen here and on the server.

### record `own-state`

What a client half that follows its player needs to know every tick, in one answer (API 0.4.244).

- `player: player`
- `motion: own-motion`
- `camera: camera`
- `target: option<target>` — As `looked-at`.
- `hud-hidden: bool` — As `hud-hidden`.
- `inventory: u64` — Another number whenever something in the inventory of the player, in their hands or on them is another one. While it stays, and `player.selected-slot` with it, there is no need to ask for a slot again.
- `blocks: u64` — Another number whenever a block this client knows is another one, or a chunk came or went. While it stays, what was read of the world still holds.

### `get-own-state: func() -> option<own-state>`

None before the world is there and on the server.

### `move-player: func(steps: list<vec3>, velocity: option<vec3>) -> option<vec3>`

Moves this client's player by `steps`, one after another, against what stands in the way (API 0.4.244), as `Entity.move` does: what carries it along besides its own walk, a conveyor or a chain. Then its velocity is `velocity`, in blocks a tick, unless that is none. The server learns of it as of any walk. At most 8 steps of up to 8 blocks a call. Answers where the player is then; none while it rides, is dead or its chunk is not there, for a step that is no number and on the server.

### `pass-through: func(block: option<block-pos>, slows: option<vec3>) -> bool`

A block this client's player goes through from now on (API 0.4.244), whatever its boxes, as a block of the game answers `getCollisionShape` by who asks: what a crusher has caught. It takes the place of the one named before, and none ends it. With `slows` the next move is so many times as far along each axis, 0 to 1, as in a cobweb (`makeStuckInBlock`): call it in every tick. The server has to know of it too (`entities.let-through`), or it takes the player back. False while the world is not there and on the server.

### `slow-attacker: func() -> bool`

This client's player loses its step after a blow, as the game does to who knocks somebody back (API 0.4.244): its speed along the ground is 0.6 of what it was, and its sprint is over. For a blow that a mod took for itself (`entity-hit-handler`), whose knockback the game knows nothing of. Once for each blow: false when the game did it for the last one, while the world is not there and on the server.

### `stop-sprint: func() -> bool`

This client's player stops sprinting (API 0.4.251), as `setSprinting(false)` of the game. With the key held it begins again in the next tick, so call it in every tick while it may not sprint. False when it did not sprint, while the world is not there and on the server.

### `turn-player: func(yaw: f32, pitch: f32) -> bool`

Turns the look of this client's player (API 0.4.244), `yaw` to the right and `pitch` down, in degrees, up to 360 a call: what turns whoever stands on it, or a show that leads the eye. It happens frame by frame over the tick that begins, on top of what the mouse does, and never past straight up or down. False while the player looks through the eyes of another and on the server.

### `take-mouse: func() -> tuple<f32, f32>`

Takes the mouse from the look (API 0.4.244): how far it would have turned the player since the last call, in degrees to the right and down, by the player's own settings. Whoever calls this in every tick keeps the look still, as while a wheel or a lever follows the mouse; two ticks after the last call the look has the mouse again. The first call answers zeros, as does the server.

### `set-swim-speed: func(times: f32)`

How many times as fast this client's player swims (API 0.4.244), 0 to 16: its own push in water by the keys, up and down by the keys to jump and to sneak too, as the attribute `swim_speed` of NeoForge has it. What mods ask for multiplies. It holds until that mod says otherwise, ends or the player changes the dimension; 1 is as in the game. Ignored on the server.

### `glide: func(on: bool) -> bool`

Opens the elytra of this client's player in the air, as the key to jump does, or closes it (API 0.4.244). False when it glides so already, cannot glide here, and on the server.

### `hold-elytra: func(held: bool)`

Whether the key to jump opens no elytra now (API 0.4.244): while a key of the mod does (`glide`). It holds as `hold-look` does. Ignored on the server.

### `hold-upright: func(held: bool)`

Whether the key to sneak neither bends this client's player nor counts as sneaking now (API 0.4.244): while it means something else to what they hold. In flight it still leads down. `own-player` says that they do not sneak; `keys.held` has the key. It holds as `hold-look` does. Ignored on the server.

### `hold-sprint: func(held: bool)`

Whether this client's player does not run now (API 0.4.259): it neither begins to nor goes on, whatever the keys say, as one that is too hungry, while it aims a weapon or loads it. It does not swim lying in water either. It holds as `hold-look` does. Ignored on the server.

### `hold-look: func(held: bool)`

Whether the look of this client's player stays where it is whatever the mouse does (API 0.4.244): while the mouse steers something else. It holds while any mod says so, until that mod says otherwise, ends or the player changes the dimension. What `turn-player` and the server turn still turns. Ignored on the server.

### `mouse-travel: func() -> option<tuple<f64, f64>>`

How far the mouse has gone since the player came here (API 0.4.244), to the right and down: in the counts it tells while the game has it, with `hold-look` too, and in pixels of the window while a screen is open. Two answers tell how far it went between them. None before the world is there and on the server.

### `set-camera-distance: func(times: f32)`

How many times as far away as in the game the camera behind the player stands (API 0.4.244), 0.1 to 16; 1 is as in the game. It gets there within a tick, so a slow move is one call a tick. What several mods ask for is multiplied; walls stop the camera as ever. It ends with the mod and with the dimension. Ignored on the server.

### `set-view-width: func(times: f32)`

How many times as wide as in the game this client's player sees (API 0.4.244), 0.1 to 10; 1 is as in the game. What the game itself eases the view towards, when a player sprints or draws a bow, is multiplied by it after the option "FOV Effects", so the view gets there as softly, and the whole stays between a tenth of the field of view and one and a half. What several mods ask for is multiplied. It ends with the mod and with the dimension. Ignored on the server.

### `slow-mouse: func(times: f32)`

The mouse turns this client's player so many times as slowly (API 0.4.251), 0.1 to 100, as if the option "Sensitivity" were divided by it; 1 is as in the game. What several mods and lenses ask for is multiplied. It ends with the mod and with the dimension. Ignored on the server.

### `lean-camera: func(yaw: f32, pitch: f32, roll: f32)`

Leans the picture this client's player sees (API 0.4.244), `yaw` to the right, `pitch` down and `roll` of the head to the right, in degrees, up to 180: what a mod that reckons its own shaking of the view gives in every tick. Only the picture turns: where the player looks and aims stays. It gets there within a tick and stays until the next call, zeros end it. What several mods ask for adds up. It ends with the mod and with the dimension. Ignored on the server.

### `tremble-camera: func(yaw: f32, pitch: f32, roll: f32)`

Shakes the picture this client's player sees (API 0.4.251): in every frame it is turned by chance, up to so many degrees to either side of where it would be. Only the picture turns, as with `lean-camera`. It stays until the next call, zeros end it; say it in every tick while it dies down. What several mods ask for adds up. It ends with the mod and with the dimension. Ignored on the server.

### `machine-value: func(pos: block-pos, name: string) -> option<s32>`

A number of a machine of this mod that its look uses (`values` of `[machines.look]`), by its name, as the server last told it (API 0.4.244). None for a block this client knows no such machine at, for a name the look does not have and on the server.

### `set-machine-value: func(pos: block-pos, name: string, value: option<s32>) -> bool`

This player sees another number of a machine of this mod than the server tells (API 0.4.244): what they do with it shows at once, or to them alone. The number is one its look uses, as for `machine-value`, which goes on to tell what the server said. It stays until `none` gives the server's back, another machine stands there or the chunk goes. False for a block this client knows no such machine at, for a name the look does not have and on the server.

### record `worn-model`

A model file a mob or a player wears (API 0.4.244).

- `model: identifier` — `<mod>:entity/cap`, one of the mod's `part_models`.
- `parts: list<string>` — The parts of the wearer's model down to the one that wears it, `["body", "head"]`: the last the model has counts. Empty, or with none it has: `head`, and without a head the first part.
- `cube: u32` — Which box of that part, from 0; the last one when it has fewer.
- `offset: vec3` — From where the part turns, in pixels of the model, whose y goes down. The height of the box is taken off y besides: with 0 the thing stands on a box that begins where the part turns.
- `scale: f32` — 1 is a block for a box 8 pixels wide; for others it grows with the longer side of the box.
- `shift: vec3` — From there in blocks of the thing, y up, and its turn about the axes in degrees, x first.
- `rotation: vec3`

### `wear-model: func(entity: string, worn: option<worn-model>) -> bool`

Puts a model on the mob or the player with this UUID, or takes it off with `none` (API 0.4.244). Only this client sees it, until it loses sight of the entity. Of each mod an entity wears one, and none shows while something is in its head slot. False for an entity this client does not see and on the server.

### `hide-body: func(entity: string, hidden: bool) -> bool`

Hides the body of the entity with this UUID with all it wears and holds, or shows it again (API 0.4.244). Its shadow stays, and so do the flames on it. Only this client does not see it, until it loses sight of the entity. False for an entity this client does not see and on the server.

### record `body-face`

A flat piece of a body.

- `corners: tuple<vec3, vec3, vec3, vec3>` — In blocks from the feet of a body that looks along -z, y up.
- `uv: tuple<f32, f32, f32, f32>` — The rectangle of the picture: `u0, v0, u1, v1`, each 0 to 1. The corners go as those of the quad of `scene.draw`: (u0, v0), (u0, v1), (u1, v1), (u1, v0).

### record `body-part`

A part of the model of an entity.

- `texture: string` — The texture of the body, as an operation of `scene.draw` names one.
- `faces: list<body-face>`

### `body-part-of: func(entity: string, names: list<string>) -> option<body-part>`

A part of the body of the mob or the player with this UUID as it is posed now (API 0.4.244): the first of `names` the model has with boxes of its own, else the last part with boxes. The names are those of the game's models: `head`, `hat`, `left_front_leg`. None for an entity this client does not see or that has no such body, and on the server.

### record `quaternion`

A turn as a unit quaternion, as `moving.turn` (API 0.4.244). The engine makes it of length 1.

- `x: f64`
- `y: f64`
- `z: f64`
- `w: f64`

### record `laid`

How a mob or a player lies or hangs in the air (API 0.4.244).

- `yaw: f32` — The way its body faces, in degrees.
- `lift: f32` — It is raised by so many blocks and turns there about its feet, by `rotation` in the axes of the world.
- `rotation: quaternion`
- `offset: f32` — Then it goes so many blocks along its own height and is drawn so many times as large.
- `scale: f32`
- `head: option<f32>` — The arms and legs of a humanoid hang straight, and its head is bent down by so many degrees; it shows no cape. None leaves its parts to the game.

### `lay-entity: func(network-id: s32, laid: option<laid>) -> bool`

Draws a mob or a player lying (API 0.4.244), by its `network-id`: who flies through a tube or hangs on a rope. It neither sits on what it rides nor walks then. Only this client sees it so. From one call to the next it turns evenly within a tick, and a second after the last call, or with `none`, it stands again. The box it is hit by stays as it is. False for an entity this client does not see, for numbers that are none and on the server.

### record `orbit`

A camera that goes round this client's player (API 0.4.244).

- `yaw: f32`
- `pitch: f32`
- `part: f32` — 0 is the player's own eyes and look, 1 the camera behind the feet, as far away as in third person; between them it is on its way.
- `eye: option<f32>` — How high over the feet the player's eyes are meanwhile, 0 to 16 blocks; `none` where they are anyway.
- `front: option<f32>` — The yaw while the player has chosen to see themselves from the front; `none` where it is the same.
- `keeps-view: bool` — The game stays in the view the player has chosen. Otherwise it goes to third person as the camera is taken, and to first person once it is let go. F5 works meanwhile either way: it changes whether the hand is drawn, not where the camera is.

### `orbit-camera: func(orbit: option<orbit>) -> bool`

Leads the camera behind this client's player, whatever they look at (API 0.4.244), as in third person: with a call every tick it goes evenly. Walls stop it. The mouse turns nobody meanwhile, `orbit-turned` tells what it wants. `none` ends it. Of several mods the one that began first has it. It ends with the mod and with the dimension. False while another mod has it, while the player looks through the eyes of another and on the server.

### `orbit-turned: func() -> tuple<f32, f32>`

By how many degrees to the right and down the mouse would have turned the player since this was asked last, while `orbit-camera` has the camera (API 0.4.244); 0 without it.

### `orbit-passes: func(blocks: list<string>) -> bool`

Blocks that do not stop the camera of `orbit-camera` (API 0.4.244), by their ids, at most 256: what the player goes through meanwhile. Until the camera is let go; call it after that function. False when this mod does not lead the camera.

### record `head-thing`

A thing on many heads (API 0.4.244), besides what they wear there: goggles over helmets.

- `item: item-stack` — Its model for `head` shows.
- `place: list<f32>` — Where it is, counted from where an item in the slot of the head is: twelve numbers, the three rows of a matrix with its shift as the fourth of each, in blocks of the item.
- `over: list<string>` — Who has it: whoever wears one of these items there, or a helmet with one of these trims, a pattern and a material.
- `trims: list<tuple<string, string>>`
- `creative: bool` — Players in creative mode too, and all of them.
- `everybody: bool`

### `show-on-heads: func(thing: option<head-thing>) -> result<_, string>`

Shows a thing on the heads of players and of the mobs with a body like theirs, unless they sleep (API 0.4.244): zombies, skeletons, piglins, endermen, armor stands. Only this client sees it, until the next call or until it leaves the world or this mod ends; of each mod there is one. The client looks who has it by itself: say it once. An error for an item that is not there or numbers that make no sense. Ignored on the server.

### record `machine-numbers`

The machines of one kind on one kind of block, each with the number asked for (API 0.4.244).

- `machine: identifier` — `mymod:press`.
- `block: identifier` — The block without its properties.
- `values: list<tuple<block-pos, s32>>`

### record `machine-crowd`

Machines that are of one kind, on one kind of block and have the same numbers (API 0.4.244).

- `machine: identifier`
- `block: identifier` — The block without its properties.
- `values: list<s32>` — The numbers asked for, in their order; 0 for one the machine does not have.
- `count: u32`
- `middle: vec3` — The middle of the middles of their blocks.
- `first: block-pos` — The one with the least x, of those the one with the least y, then z.

### `machines-near: func(center: block-pos, distance: f64, name: string) -> list<machine-numbers>`

The machines of this mod around a place with one number of their look, by its name, as the server last told it (API 0.4.244): for what is heard or seen of all that runs around the player together. Those whose block is less than `distance` blocks from the block `center`, 64 at most, in no order. A number of 0 is left out, as is a machine without that number. At most 32768 of them; none on the server.

### `machines-around: func(center: block-pos, distance: f64, numbers: list<string>) -> list<machine-crowd>`

The same machines not one by one but together (API 0.4.244): how many of each kind have the same numbers and where their middle is, as a hum of all that runs around needs to know. 1 to 4 numbers; machines whose first one is 0 are left out. Ten thousand of them are a short answer. At most 4096 crowds: ask for numbers that are alike for many, as a speed. None on the server.

### `machines-told: func(numbers: list<string>) -> list<u64>`

For each of the `numbers` a greater one whenever `machines-near` or `machines-around` may answer otherwise about it (API 0.4.250): the server told another value of it for a machine of this mod, or such a machine came or went. While it stays, an answer still holds, and who looks for machines in every tick asks this once for all names instead. They say nothing by themselves; at most 256 names, each 0 on the server.

### record `thing-holder`

Somebody with a thing in their hands, as this client sees them.

- `uuid: string`
- `kind: identifier`
- `position: vec3`
- `main-hand: item-stack`
- `off-hand: item-stack`

### `holders-in: func(dimension: identifier, min: vec3, max: vec3, kinds: list<string>, items: list<identifier>) -> list<thing-holder>`

The entities whose box touches the given one and that have one of `items`, by their ids, in either hand (API 0.4.250): for what is drawn of a thing in the hands of others, without a question about every mob around. `kinds` holds entity ids and `#tags`; an empty list takes every kind. This client's player is not among them. At most 256 items; none on the server.

## Интерфейс `textures`

Pictures a mod makes while it runs. `<mod id>:<name>` is the id of such a texture for `scene` and wherever else the API takes a texture of the client; it wins over a file with that name. Pixels are `0xAARRGGBB`, row by row from the top. They are gone when the player leaves the world. Ignored on the server. Since 0.4.5.

### `put: func(name: string, width: u32, height: u32, pixels: list<u32>) -> result<_, string>`

Makes a texture or replaces it. The name is 1 to 64 small letters, digits, `_`, `-`, `.` and `/`. A texture has at most 512 by 512 pixels, all those of a mod together 1048576, and there are at most 256 of them.

### `update: func(`

Changes a part of a texture.

### `remove: func(name: string) -> bool`

## Интерфейс `scene`

Drawing in the world, on the client. What a mod draws stays until it draws something else or the player leaves the world, so a mod only runs when something changes. Ignored on the server. Since 0.4.5.

### `draw: func(`

Replaces one of this mod's 64 layers (0 to 63); without operations it is empty. It shows in one dimension. `ops` are drawing operations one after the other, a code and its numbers; a position is three numbers, the bits of `f32` counted in blocks from `origin`, so take an origin nearby. Sizes are `f32` as well. Texts are given by their first byte in `text` and their length in bytes. Colors are `0xAARRGGBB`. All layers of a mod have at most 262144 numbers together.  Flags: 1 also shows through everything in front of it; 2 has the light of its place instead of being fully bright; 4 does not get smaller beyond 8 blocks from the camera; 8 turns slowly about itself; 16 glows (API 0.4.150): its color is added to what is behind it, for the operations 1 to 5, 11, 13 and 15 to 17. With 1 it is added through everything in front of it too, fully bright and without fog (API 0.4.221; before it, it was drawn as without 16). Since API 0.4.209 what the operations 1 to 5, 11, 13 and 15 to 17 of this mod or another one draw in a fully opaque color (alpha 255), neither glowing nor showing through, hides glowing ones behind it, as the cubes of an infusion matrix hide its halo inside them; the clear parts of its texture do not. Those with a see-through color hide nothing. 32 shows only where something is in front of it (API 0.4.174), fully bright and without fog, for the same operations: the edges of an area behind walls, fainter than those in sight. With a shader pack it does not show. 64 shows under water, ice and stained glass as blocks do (API 0.4.229): it is drawn before them, and they color it, as what Forge mods draw at the outline of a block (`RenderHighlightEvent`); without 64 it is drawn over them, and they hide what is behind them. For the same operations; 1, 16 and 32 come first. 128 keeps fog off it (API 0.4.229), as what mods for Minecraft draw with the shader `position_color`: under water, in lava and far away it has the color it was given. For the same operations, and with the others too, but not with 2, nor for 15 or a beam whose texture repeats; a shader pack puts its own fog over it. 256 (API 0.4.232), for all operations but 12 and 14: it does not show while the player hides the interface with F1, as the outline of the block looked at, nor while a lens (`lenses`) hides it: marks and labels on what the player looks at. 512 (API 0.4.232), for the operations 3 to 5, 13 and 15 to 17: it is drawn after the glowing ones and covers them as far as its color and texture are not see-through, a pane in front of lights. Without it glowing ones shine through everything that hides nothing. It does nothing with 1, 16, 32 or 64, and with a shader pack it may be drawn before the glowing ones. 1024 (API 0.4.244), for the operations 3 and 4: it glints as an enchanted item does, by the speed and the strength the player has set for that. Not with 1, 16 and 32.  - 1 line: from, to, color, width in pixels, flags (1) - 2 edges of a box: lower corner, upper corner, color, width in pixels, flags (1) - 3 box: lower corner, upper corner, color, flags (1, 2) - 4 quad: its four corners, counter-clockwise from the upper left one, u and v of the upper left corner, u and v of the lower right one (0 to 1), color, flags (1, 2), texture, length. Seen from both sides. The texture is an id: `minecraft:block/stone`, or one of `textures`. Without one (length 0) the quad has only its color, else the color tints it. - 5 picture that faces the camera: middle, width, height, color, flags (1, 2, 4), texture, length - 6 text that faces the camera: middle, scale (1 is as big as a name over a player), text color, color behind it, flags (1, 2, 4), text, length. `§` formatting codes and line breaks work. - 7 item: middle, size, degrees about the y axis, flags (1, 2, 8), id, length. The components of a stack may follow the id (API 0.4.232), as `item-stack.components` has them: `minecraft:potion{"minecraft:potion_contents":"minecraft:healing"}` shows what such a stack does. At most 16 KiB; ones that cannot be read leave the plain item. - 8 block: lower corner, size, flags (1, 2), block, length. `minecraft:oak_stairs[facing=east]` - 9 flat text (API 0.4.138): middle, right, up, scale, text color, color behind it, flags (1, 2), text, length. Its lines run along `right` and its top is towards `up`, `up` is made square to `right`, and it is seen from the side `right × up` points to: the amount on a storage monitor of AE2. - 10 flat item (API 0.4.138): middle, right, up, size, flags (1, 2), id, length. The item as in a slot of a menu, `size` blocks wide, just in front of that plane: the thing on a storage monitor of AE2. The id may have components as in 7. - 11 beam (API 0.4.150): two ends, width in blocks, blocks for one length of the texture (0 stretches it over the whole beam), lengths of the texture it runs on from the first end in a second, color, flags (1, 16), texture, length. A ribbon that faces the camera. An end is what it hangs on, an entity (text and length of its UUID, length 0 without one) and three numbers: 0 is the origin, the numbers are the place; 1 the feet of the entity, 2 its eyes, 3 its main hand, 4 its off hand, the numbers are added to the place; 5 what the entity looks at, the first block up to so many blocks (the first number, at most 256) from its eyes; 6 (API 0.4.232) its eyes and 7 (API 0.4.232) its feet, with numbers that turn with its look and with its body: x to its left, y up, z ahead, as the axes of the world for one who looks south. The body of a minecart is as it is drawn (API 0.4.259): on its track, tilted on a slope and rocked by a blow. - 12 follow (API 0.4.150): what it hangs on (0 to 7), an entity as above, three numbers. The operations after it count their positions from there instead of the origin, until another 12; with 0 from the origin again. They move with the entity, but do not turn with it. With 6 and 7 they turn as well and have the axes of those numbers: what floats behind somebody's back. The ends of beams and ribbons still count from the origin. - 13 moving picture (API 0.4.150): middle, width, height, color, flags (1, 2, 4, 16), frames, ticks a frame, degrees it turns in a second, texture, length. Like 5; the texture is a strip of so many frames, one under another, shown in turn. The upper 16 bits of the frames are the one that shows at tick 0 (API 0.4.232), 0 up to their count: pictures side by side that do not blink as one. - 14 on an item (API 0.4.153): an entity (text and length of its UUID), 1 for its off hand or 0, the id of the item it is for, length (0 for any item). The operations after it, until another 12 or 14, lie on the item in that hand and tilt, swing and bob with it, in the first person and on the body of the holder. Their positions and sizes are parts of the cell of the item's model, 0 to 1: x to the right, y up, z to the front; the front of a flat item is at z 0.53. It takes 3, 4, 5, 6, 9, 10 and 13; 5, 6 and 13 face the front of the item instead of the camera. The others do not show there, flag 1 does nothing. The entity may be an item frame (API 0.4.244), with 0: they lie on what it holds and turn with it. - 15 tiled quad (API 0.4.232): four corners as in 4, flat; blocks its texture is behind it; what u gets for a block along x, y and z, what v gets; u and v at the origin (of 12, if it follows); what u and v get in a second; color, flags (1, 2), texture, length. The texture repeats both ways. It lies on a plane as many blocks behind the quad, on the side the camera is not on, and the quad is a window to it: what the player sees there is what lies on the line of sight, so it goes with the eye as the stars of an end portal do. With 0 blocks it is on the quad itself: a wall with one texture over many blocks. At most 1024 repeats show on one quad each way, 32 with a shader pack; where there would be more the texture is that much bigger. - 16 strip (API 0.4.232): how many points it has (2 to 1024), for each of them the places of its first and of its second edge, how far along the texture it is, in lengths of it, v of the texture at the first and at the second edge (0 to 1; 0 and 1 show all of it), and its color; then flags (1, 2), texture, length. A ribbon through the points, seen from both sides, as `GL_TRIANGLE_STRIP` and `GL_QUAD_STRIP` drew one: the color goes over from point to point, u of the texture runs along the ribbon and repeats, v goes from edge to edge. Between two points the texture repeats at most 64 times. - 17 ribbon (API 0.4.232): two ends as those of a beam, how many points, for each of them the part of the way from the first end (0 to 1) and then its numbers as in 16; flags (1, 2), texture, length. A strip whose places count from the straight line between the ends, along the axes of the world, so it keeps its waves while the ends move in every frame: the line that `drawFloatyLine` of Thaumcraft drew from a node to a wand. - 18 part (API 0.4.232): two words of a number, the lower one first. What comes after it, up to the next one, is a part of the drawing with that number and counts from the origin again, whatever 12 or 14 said before. Draws nothing itself; `glide` finds the parts of the last drawing by it. - 19 tinted block (API 0.4.244): lower corner, size, color, flags (1, 2), block, length. As 8, its colors multiplied by that one and as see-through as its alpha says: the ghost of a block that is not there yet. Of a see-through one only the sides nearest to the eye show, not those behind them. - 20 home (API 0.4.244): a place of the level, three `f64` of two words each, the lower one first. What comes after it, up to the next 18 or 20, counts from there and not from the origin of the layer: things far from each other in one layer. Draws nothing itself. - 21 turned block (API 0.4.244): lower corner, size, color, four numbers of a quaternion x, y, z, w, flags (1, 2), block, length. As 19, turned about its middle: a block that tumbles through the air. - 22 flame of an engine (API 0.4.244): where it begins, which way it burns, its shape (0 four corners and wide in the middle, fire; 1 round and thin, a needle; 2 four corners and hollow, ions), its power (0 to 1), length and radius in blocks (at most 256), color. The client has the shader for it and moves it in every frame; a mod cannot bring one. How it is painted goes by the color: one with more blue than red and more green than red burns blue with white rings, one with more blue than red and green like plasma, any other like fire. It glows: it is added to what is behind it, hides nothing and has no fog. - 23 trail of an engine (API 0.4.244): half its width, color, half the width of a brighter core in it (0 for none), its color, the ticks a point of it lives, how many points it has (2 to 64), and for each of them, the oldest first, twelve numbers: where it came out, how far it is carried on in a tick, which way it was blown, how far in its first tick, what part of that is left in every next one, and its age in ticks. A glowing ribbon that faces the camera, thinner towards its ends and with the age of its points. In a layer drawn with `glide` its points grow older in every frame and have the age given here when the drawing is reached; in others they stay as they are. - 24 turned item (API 0.4.251): middle, size, four numbers of a quaternion x, y, z, w, flags (1, 2, 8), id, length. As 7, turned about its middle: a thing that tumbles through the air. - 25 fading line (API 0.4.251): two ends, the ARGB color at the first and that at the other, width in pixels, flags as in 1. It goes over from the one color into the other: a line that fades away. - 26 tinted item (API 0.4.259): middle, size, color, four numbers of a quaternion x, y, z, w, what its model is shown as (0 as it is, 1 as in an item frame, 2 as on the ground), flags (1, 2), item, length. As 7, turned about its middle, its colors multiplied by that one and as see-through as its alpha says: the ghost of a thing that would hang there. Size 1 is its block as large as a block.  The blocks of a living body (`physics`) are in a plot far away. A layer whose origin is in one, and what comes after a 20 with a place in one, is seen where the body is and goes and turns with it in every frame (API 0.4.244), with the light its blocks have. What hangs on an entity stays with that.  What hangs on an entity moves smoothly with it in every frame, without a call into the mod, and shows only while the client sees that entity. The player of this client counts too; in the first person its hands are where they are on the screen.  Items and blocks take flag 1 since 0.4.59 (before it they did not show through): then they are fully bright whatever flag 2 says, without the shading of their sides, and only their sides turned to the camera show, so a block that is not a box (stairs) may show a side through another one of its own. Ore scanners and highlights of machines draw so.

### `glide: func(`

Like `draw`, but what the layer shows goes over to the new drawing in so many ticks, 1 to 20 (API 0.4.232). A mod draws once a tick, so what moves in its drawings moves twenty times a second; a layer drawn with `glide` and 1 tick every tick moves in every frame, a tick late as entities are. The client pairs the operations of the two drawings by their order, without asking the mod. Places, sizes, colors, u and v and the degrees of items go over, degrees the shorter way round; flags, textures, texts and their colors, stacks, frames and what a place hangs on are the new ones at once. Of a flame (22) the place, the way, the power, the sizes and the color go over; the points of a trail (23) are the new ones at once, only younger by the ticks that are left.  The two drawings must be alike: the same operations in the same order, in one dimension, with what the operations 12 and 14 name unchanged; the origins may differ. If they are not, all of the new one shows at once. Where things come and go, give each of them a part of its own (operation 18): then each part goes over from the one with its number, wherever that was in the last drawing, and only a new part, or one that is not alike any more, shows at once. A number names one part of a drawing.  An operation whose place is more than 8 blocks from where it was shows at once too, and so do a strip with another number of points and u and v of a quad that change by more than half a texture; those of tiled quads and strips go over by the nearest repeat. A drawing that comes before the last one was reached goes on from what shows. `draw` changes the layer at once.

## Интерфейс `overlays`

Things the client draws by itself into its own interface: icons on the bars of the game and on bars of mods, rows of icons in the tooltips of food and lines on the F3 screen. A mod describes them once, in `init` or when its settings change. The engine fills in the numbers and draws them every frame without a call into the mod. Each function that sets a list replaces all that this mod set with it; an empty list takes it away. A list with a name the engine does not know is refused as a whole. Ignored on the server, but for `set-amount` and `share-ender-chests`. Since 0.4.10.  Amounts of mods (0.4.21) are numbers of a player that a mod gives with `set-amount` and calls `<mod>:<id>`: what a bar shows, what its conditions ask and what F3 lines print. One that was never given is 0.

### record `texture-part`

Where a picture is in a texture.

- `u: u32` — Its upper left corner in pixels.
- `v: u32`
- `width: u32` — The size of the whole texture in pixels.
- `height: u32`

### record `picture`

- `id: identifier` — Without a part the id of a GUI sprite (`minecraft:hud/food_full`), with one of a texture file (`ruby:textures/icons.png`).
- `part: option<texture-part>`
- `color: u32` — `0xAARRGGBB`, multiplies the picture; `0xffffffff` leaves it as it is.

### record `step`

How an icon looks that is filled up to here: 0 is empty, 0.5 half, 1 full.

- `up-to: f32`
- `picture: picture`

### record `icons`

A row of icons, two points each.

- `back: option<picture>` — Drawn under every icon.
- `steps: list<step>` — By rising `up-to`, 1 to 16. An icon has the first step that its filling does not exceed, a fuller one the last.

### record `strip`

A picture that shows more of itself the bigger the amount is. It grows from the side where the bar begins: the left one for health, the right one for food.

- `picture: picture`
- `width: u32`
- `height: u32`
- `full: f32` — The amount that shows all of it.

### variant `shape`

- `icons(icons)`
- `strip(strip)`

### record `bar-layer`

Something on a bar, in the place and size of its icons (9 by 9).  Amounts: `health`, `max-health`, `food`, `saturation`, `exhaustion`, and `health-after`, `food-after`, `saturation-after`. Those are what the player has after eating the food in the main hand or, if that holds none that can be eaten now, in the off hand; without such food they are the same as before. `health-after` counts natural regeneration as far as the food lasts, and the regeneration effect of the food. Health is rounded up, as the hearts show it. Since 0.4.21 also `armor`, `air` (20 is all of it, two to a bubble, as health and food count), `level` and `experience` (of the level, 0 to 1), amounts of mods (`thirst:water`) and numbers written out (`20`, `0.5`).  Conditions, each also with `!` before it for the opposite: `hardcore`, `peaceful`, `main-hand-food` and `off-hand-food` (the food in that hand is the one that counts), `harmful-food` (that food is `harmful`), `well-fed` (18 or more food: health comes back by itself), `effect:<id>` (the player has the effect). Since 0.4.21 also `underwater` (the eyes are) and an amount of a mod (`thirst:shown`), which holds when it is more than 0. API 0.4.244 adds `hurt` (less health than there can be), `saturated` (saturation is more than 0) and `natural-regeneration` (the game rule: food heals).

- `bar: string` — `health` or `food`; since 0.4.21 also `armor` and `air`, the game's rows that show only now and then (armour that is not 0, air under water or not full), and a bar of a mod (`<mod>:<id>`, see `bar` and `placed-bar`). Layers of a bar no mod has are left out. Since 0.4.58 also `experience`: the bar of experience, 182 pixels wide and 5 high, while it shows (not while the locator bar or the jump bar of a mount is in its place). Its icons are 20 places of 9 by 9 from the left, the middle of them on the bar; a strip grows from the left with the middle of its height on the bar. Since 0.4.69 also `locator` and `jump`: the locator bar and the jump bar of a mount (also the dash of a camel or a nautilus) in the same place while they show, with the icons and strips of `experience`.
- `behind: bool` — Under the icons of the game instead of over them.
- `start: option<string>` — Shows from the icon with this amount on (`none`: from the first) ...
- `end: string` — ... to the one with this. Nothing shows when it is not more than the start. A strip has this amount alone.
- `shape: shape`
- `when: list<string>` — Shows only when all of these hold.
- `opacity: f32` — 0 to 1.
- `pulse: bool` — Fades in and out, all such layers together, beginning when food comes into a hand.
- `shakes: bool` — Shakes along with the icons of the game.

### enum `bar-side`

Which side of the hotbar a bar of a mod is on.

- `left` — Above health and armour; the icons go from the left, strips grow from the left.
- `right` — Above food and air, or the health of the mount; from the right, as food.

### record `bar`

A row of a mod's own: ten places for icons of 9 by 9 above the game's rows on its side, as mods for NeoForge and Fabric have them. It shows nothing by itself; `bar-layer`s with its id draw on it. Rows of all mods go up in the order of the mods and of their lists, and take room only while their conditions hold. Like the game's bars, they are not there in creative and spectator mode. Since 0.4.21.

- `id: string` — `a-z 0-9 _ - /`; it is `<mod>:<id>`.
- `side: bar-side`
- `when: list<string>` — Conditions of `bar-layer`; all must hold.

### enum `bar-anchor`

Where on the screen a `placed-bar` is: a corner, the middle of a side, or the middle of the screen.

- `top-left`
- `top`
- `top-right`
- `left`
- `center`
- `right`
- `bottom-left`
- `bottom`
- `bottom-right`

### record `placed-bar`

A row of a mod's own anywhere on the screen, not above the game's rows: ten places for icons of 9 by 9, 81 pixels wide and 9 high, as `bar` has them. The row lies against its anchor (in the corner `top-left` its upper left corner is the screen's, under `top` the middle of its upper side is the middle of the screen's) and then moves by `x` and `y` pixels of the interface, to the right and down. Such rows do not push one another away. Like `bar`, it shows nothing by itself and is not there in creative and spectator mode, nor with the interface hidden (F1). Since 0.4.58.

- `id: string` — `a-z 0-9 _ - /`; it is `<mod>:<id>`, not the id of a `bar` of the same mod.
- `anchor: bar-anchor`
- `x: s32`
- `y: s32`
- `from-right: bool` — Its icons go from the right and strips grow from the right, as food does.
- `when: list<string>` — Conditions of `bar-layer`; all must hold.

### record `tooltip-row`

A row of icons below the lines of a tooltip. Only items with nutrition have them.  Amounts: `nutrition`, `saturation`. Conditions, each also with `!`: `shift` (the key is held), `harmful-food`, `negative` (the amount is less than 0; the icons show it without the sign).

- `amount: string`
- `icons: icons`
- `icon-size: u32` — Width and height of an icon, 1 to 32.
- `height: u32` — Height of the row, 1 to 64.
- `most: u32` — More icons than this, 1 to 64, become one with their number beside it, and so does none at all.
- `when: list<string>`

### record `debug-line`

A line of the F3 screen. Players turn it on in the debug options (F3+F6), where it is `<mod id>:<id>`.

- `id: string`
- `text: string` — `{food}` stands for an amount of `bar-layer` with up to two digits after the point, `{exhaustion:2}` for one with exactly two (0 to 4), `{thirst:water:1}` for an amount of a mod with one.

### record `screen`

A picture over the whole screen (API 0.4.244): over the game's own (the pumpkin on the head, frost, the portal), under the crosshair, the hotbar and the rest. Gone while the interface is hidden (F1).

- `picture: identifier` — The file of the texture: `<mod>:textures/misc/<name>.png`.
- `color: u32` — `0xrrggbb`, multiplied into it: `0xffffff` leaves it as it is.
- `opacity: f32` — 0 to 1.
- `first-person: bool` — Only in first person.

### record `screen-shader`

A shader of the mod over the picture of the world (API 0.4.244), like that of an effect: the file `assets/<mod>/shaders/screen/<name>.wgsl` with `fn effect(uv, scene)`. It goes over the hands and under the interface.

- `name: string` — `<name>` or `<mod>:<name>`.
- `color: u32` — `0xrrggbb`, as `screen.color`.
- `strength: f32` — 0 to 1, as `screen.strength`: how much of what the shader gives shows.
- `age: f32` — In seconds, as `screen.age`. The client counts on from it in every frame.
- `at: option<vec3>` — A place in the world. `screen.at` is where it is on the screen, as `uv` counts; from one call to the next it goes over within a tick. While it is behind the camera or more than half a screen outside of the picture, nothing shows. Without one `screen.at` is the middle.

### variant `toast-icon`

What a toast shows at its left, 16 by 16 (API 0.4.120).

- `item(item-stack)` — The stack as a slot shows it, without its count.
- `fluid(identifier)` — A fluid (`minecraft:water`) as the game draws it in a slot of a tank.

### record `toast`

A toast in the column on the right of the screen, in the picture of the game's recipe toast: the title in purple, the lines in black under it, both wrapped at 125 pixels, and the icon at the left. It grows with its lines, as toasts of AE2 do (API 0.4.120).

- `title: text`
- `lines: list<text>` — At most 8.
- `icon: option<toast-icon>`
- `millis: u32` — How long it shows, 500 to 30000; the game's notification time stretches it.

### record `toast-fill`

A thing a painted toast is made of (API 0.4.244). Places count from the upper left corner of the toast, colors are `0xAARRGGBB`.

- `x: s32`
- `y: s32`
- `width: u32`
- `height: u32`
- `color: u32`

### record `toast-part`

- `x: s32`
- `y: s32`
- `width: u32`
- `height: u32`
- `texture: identifier` — `mymod:textures/icon.png`, how large all of it is, and where the part begins that is drawn as it is.
- `size: tuple<u32, u32>`
- `u: u32`
- `v: u32`

### record `toast-line`

- `x: s32`
- `y: s32`
- `color: u32`
- `shadow: bool`
- `text: text`

### variant `toast-piece`

- `fill(toast-fill)`
- `part(toast-part)`
- `line(toast-line)`

### record `painted-toast`

A toast with a look of the mod's own (API 0.4.244), in the column of the others: it comes, stays and goes as they do, with their sounds, and waits while there is no room.

- `width: u32` — How far it slides in, 1 to 1024.
- `height: u32` — 1 to 160: as many places of 32 pixels as it needs are its own. Pieces may reach out of it.
- `millis: u32` — How long it shows, 500 to 30000, whatever notification time the player set.
- `pieces: list<toast-piece>` — At most 64, drawn in this order.

### record `toast-stack`

A stack on a painted toast as a slot shows it, 16 by 16, without its count (API 0.4.269).

- `x: s32`
- `y: s32`
- `stack: item-stack`

### `set-bar-layers: func(layers: list<bar-layer>) -> result<_, string>`

At most 64, drawn in this order.

### `set-tooltip-rows: func(rows: list<tooltip-row>) -> result<_, string>`

At most 16, from top to bottom.

### `set-debug-lines: func(lines: list<debug-line>) -> result<_, string>`

At most 16.

### `set-screens: func(screens: list<screen>) -> result<_, string>`

At most 8 pictures over the whole screen, in this order (API 0.4.244).

### `set-shaders: func(shaders: list<screen-shader>) -> result<_, string>`

At most 4 shaders over the picture of the world, in this order (API 0.4.244).

### `set-bars: func(bars: list<bar>) -> result<_, string>`

At most 16 bars of this mod, from the bottom up. Since 0.4.21.

### `set-placed-bars: func(bars: list<placed-bar>) -> result<_, string>`

At most 16 rows of this mod anywhere on the screen. Since 0.4.58.

### `set-amount: func(player: string, id: string, value: f32) -> result<_, string>`

Gives an amount of this mod (`<id>` or `<mod>:<id>`, `a-z 0-9 _ - /`) to a player. On the server it goes to the player's client if it is ours (clients of the game hear nothing), when it changed, at the end of the tick; on the client it is for the client's own player alone, and comes before what the server gives. Amounts are not kept: they are gone when the player leaves, and a mod gives them again when it joins. At most 64 a mod for a player. Since 0.4.21.

### `show-toast: func(player: string, toast: toast) -> result<_, string>`

Shows a toast to a player (API 0.4.120). On the server it goes to the player's client if it is ours (clients of the game see nothing); on the client it is for the client's own player alone. A player gets at most 4 toasts of mods in a tick, a further one is an error on the server; a client keeps at most 16 of them waiting and leaves out an icon it does not know.

### `show-painted-toast: func(toast: painted-toast) -> result<_, string>`

Shows the client's own player a toast the mod paints itself (API 0.4.244). Only on a client. It counts among the 16 toasts of mods that wait at most.

### `show-painted-toast-with: func(toast: painted-toast, stacks: list<toast-stack>) -> result<_, string>`

The same with at most 16 stacks over its pieces (API 0.4.269). One the client does not know is left out.

### `point-needle: func(player: string, name: string, mark: option<needle-mark>) -> result<_, string>`

Points a needle of this mod for a player (API 0.4.159), as `view.set-needle` does on the client: a mod on the server alone has a compass so. On the server it goes to the player's client if it is ours (clients of the game see nothing); on the client it is for the client's own player alone. The needle stays where it points until the mod points it elsewhere or the player leaves: point it again when the player joins, and only when its place changed.

### `point-needle-among: func(player: string, name: string, marks: list<needle-mark>) -> result<_, string>`

The same with several places (API 0.4.174), 64 at most: the needle points to the closest of those in its dimension. A compass in other hands, in a frame or on the ground points to the one closest to it. Without any the needle goes round slowly.

### variant `preview-source`

Where the things of a preview come from (API 0.4.214).

- `container` — `minecraft:container` of the stack, slot by slot.
- `bundle` — `minecraft:bundle_contents`: one slot for each stack inside, the oldest first, and only as many slots as stacks are inside; the item picked with the wheel is marked.
- `ender-chest` — The ender chest of the client's own player: what the server sends (`share-ender-chests`) or, without that, what the client saw in it when the player closed it last, kept on disk for each world and server.
- `block-entity(string)` — One stack under this key of `minecraft:block_entity_data`, as a lectern keeps its book under `Book`.

### enum `preview-theme`

How a preview looks (API 0.4.214).

- `framed` — The nine-slice sprite `preview-options.texture` in the preview's `color`, slots of 18 pixels; the free slots of a full preview are darkened.
- `bundle` — As the game shows a bundle: cells of 24 pixels on the game's bundle slot backgrounds, as many as hold something.

### enum `preview-loot`

What a stack with `minecraft:container_loot` shows (API 0.4.214).

- `ignored` — The loot table is not looked at: such stacks are previewed as others.
- `told` — No preview; the lines `preview-options.loot-info` says.
- `masked` — No preview; with `loot-info` `hide` the line `loot-mask` instead, as a shulker box with loot writes `???????`.

### enum `preview-hints`

When a stack gets the lines and the key hints of its preview (API 0.4.214).

- `always`
- `with-component` — When it has the component of its source (`container`, `bundle_contents`, `block_entity_data`).
- `with-preview` — When there is something to preview.

### record `preview`

The previews of some items (API 0.4.214).

- `items: list<string>` — Item ids or `#tags`, at most 256. A stack takes the first preview that names it. One with none is for every stack with `minecraft:container` that no preview names.
- `source: preview-source`
- `slots: u32` — Slots of the full preview, 1 to 256.
- `columns: u32` — Columns of the full and of the compact preview, 0 for `preview-options.columns`.
- `compact-columns: u32`
- `color: u32` — `0xRRGGBB` of the frame while `preview-options.colored`.
- `theme: option<preview-theme>` — None for `preview-options.theme`.
- `loot: preview-loot`
- `hints: preview-hints`
- `count-line: bool` — The count line (`preview-texts.contains` or `empty`) while the full preview is not shown.
- `compact-hint: string` — Translation keys of the hints: what the preview key shows, what the full preview key shows, and what the lock key does.
- `full-hint: string`
- `lock-hint: string`

### enum `preview-place`

Where a preview stands (API 0.4.214).

- `inside` — In the tooltip, right under the name.
- `outside` — Above the tooltip, or below it when there is no room above.
- `outside-top`
- `outside-bottom`

### enum `preview-merge`

How a compact preview merges stacks of the same item that differ in components (API 0.4.214).

- `ignore` — One stack without the components.
- `first-item` — One stack with the components of the first.
- `separate` — Apart.

### enum `preview-order`

The order of a compact preview (API 0.4.214).

- `stack-size` — The most first; the same counts in slot order.
- `slot-order` — As the stacks first stand in the slots.

### enum `preview-lines`

Which lines tell what is inside (API 0.4.214).

- `game` — Those of the game (`minecraft:container` names five stacks).
- `instead` — The preview's count line and loot lines instead of them.
- `none` — Neither.

### enum `preview-loot-info`

What the lines of a stack with `minecraft:container_loot` tell (API 0.4.214).

- `hide`
- `simple` — `preview-texts.loot-simple`.
- `advanced` — `loot-advanced` and the id of the table under it.

### record `preview-texts`

Translation keys of the lines of previews (API 0.4.214).

- `contains: string` — With `%s` for the number of stacks.
- `empty: string`
- `loot-simple: string`
- `loot-advanced: string`
- `loot-mask: string` — The literal text instead of a masked loot table.
- `no-ender-chest: string` — Of an ender chest the client never saw.

### record `preview-options`

What holds for all previews of a mod (API 0.4.214).

- `key: string` — Bindings of this mod (`keys.register`): the key that shows the preview, the one that shows the full preview with it, and the one that holds the tooltip in place.
- `full-key: string`
- `lock-key: string`
- `always-on: bool` — The preview shows without the key.
- `swap-modes: bool` — The key shows the full preview and the key with the full preview key the compact one.
- `merge: preview-merge`
- `order: preview-order`
- `columns: u32` — Columns, 1 to 64.
- `short-counts: bool` — Counts of 1000 and more as `1.2k`.
- `colored: bool` — Frames in the colour of their preview; white otherwise.
- `place: preview-place`
- `theme: preview-theme`
- `lines: preview-lines`
- `key-hints: bool` — The hints of the keys in the tooltips.
- `loot-info: preview-loot-info`
- `hide-lore: list<string>` — Items whose `minecraft:lore` the tooltip leaves out, ids or `#tags`.
- `texture: string` — The sprite of the `framed` theme, `<mod>:<path>` under `textures/gui/sprites`.
- `ask-server: bool` — The client asks a server that shares ender chests for its player's.
- `texts: preview-texts`

### `set-previews: func(previews: list<preview>, options: preview-options) -> result<_, string>`

Client (API 0.4.214): the previews of this mod; an empty list takes them away. At most 64 previews. Ignored on the server.

### record `tooltip-text`

A text on a tooltip picture (API 0.4.220): a number of `minecraft:custom_data` of the stack.

- `key: string` — The key of the number in `custom_data`.
- `x: s32`
- `y: s32`
- `color: u32` — `0xAARRGGBB`; drawn without shadow.
- `short: bool` — From 10000 on as `12.3K`, `123K`, `1.2M`, `2.1G`, as Storage Drawers' `formatApprox`.

### record `tooltip-picture`

A picture under the name in the tooltip of some items (API 0.4.220), as Storage Drawers shows what a pulled drawer holds: a part of a texture of a mod, one stack on it and numbers.

- `items: list<string>` — Ids or `#tags`, at most 256.
- `texture: identifier` — `<mod>:textures/….png`.
- `part: texture-part` — Where the part is, and the size of the whole texture.
- `width: u32` — The size of the part, which is also the size of the picture.
- `height: u32`
- `stack: string` — The key in `minecraft:custom_data` of the saved stack shown, and where; empty for none.
- `stack-x: s32`
- `stack-y: s32`
- `texts: list<tooltip-text>` — At most 8.

### `set-tooltip-pictures: func(pictures: list<tooltip-picture>) -> result<_, string>`

Client (API 0.4.220): the tooltip pictures of this mod; an empty list takes them away. At most 64. A stack with a picture shows no preview of `set-previews`. Ignored on the server.

### enum `ender-sharing`

How a server shares the ender chests of players with their clients (API 0.4.214).

- `none`
- `active` — When they change, at most once a second.
- `passive` — When the client asks, as a preview of it shows.

### `share-ender-chests: func(sharing: ender-sharing)`

Server (API 0.4.214): shares each player's ender chest with their client for its previews, over the channels of the mod Shulker Box Tooltip (`shulkerboxtooltip:*`), so clients with that mod see them too. Only clients that ask get them. The last call of any mod counts. Ignored on the client.

## Интерфейс `lenses`

Lenses bring the world closer, as a spyglass does, while the player plays. A mod describes them once, in `init` or when its settings change. The engine does the rest without a call into the mod: it hears the keys and the wheel, eases the field of view in every frame and lets the mouse, the hand, the bob of the walk and the HUD follow. Ignored on the server. Since 0.4.12.

### enum `curve`

How a way is spread over its time: `-in` begins slowly, `-out` ends slowly, `-in-out` does both. From `sine` over `quad` and `cubic` to `expo` the difference grows.

- `instant` — There at once.
- `linear`
- `sine-in`
- `sine-out`
- `sine-in-out`
- `quad-in`
- `quad-out`
- `quad-in-out`
- `cubic-in`
- `cubic-out`
- `cubic-in-out`
- `expo-in`
- `expo-out`
- `expo-in-out`

### record `travel`

Turned around halfway, the view goes back from where it is.

- `seconds: f32` — 0 to 60.
- `curve: curve`

### record `steps`

Steps nearer and farther while the lens is on.

- `count: u32` — How many there are, 0 to 100 nearer than `closer` of the lens and as many back, the latter only until the world is as far as without the lens.
- `factor: f32` — How much nearer each step is, 1.01 to 10.
- `softness: f32` — 0 goes to a step at once, 1 is the slowest.
- `wheel: bool` — The wheel goes through the steps, and the game does not get it.
- `closer-key: option<string>` — Keys this mod registered with `keys`.
- `farther-key: option<string>`
- `remember: bool` — The lens begins with the step it was turned off with.

### enum `spyglass-rule`

- `apart` — The spyglass and the lens do not know of each other; used together they add up.
- `instead` — A raised spyglass turns the lens on instead of bringing the world closer and slowing the mouse down by itself.
- `held` — Like `instead`, and the lens works only with a spyglass in one of the hands.
- `carried` — Like `instead`, and the lens works only with a spyglass in the inventory.

### enum `scope-picture`

When the round view of the spyglass is over the screen, in the first person.

- `never`
- `held` — While a spyglass is raised and, unless the rule is `apart`, while the lens is on with one in a hand.
- `carried` — While the lens is on with a spyglass in the inventory.
- `always` — While the lens is on.

### enum `scope-sound`

When the lens sounds like a spyglass as it is turned on and off. A spyglass sounds only once along with the lens it turns on.

- `never` — Nor does the spyglass itself.
- `held` — Only the spyglass itself and, unless the rule is `apart`, the lens with one in a hand.
- `picture` — With the round view, unless the rule is `apart`. When that never shows, the spyglass does not sound either.
- `always`

### record `spyglass`

- `rule: spyglass-rule`
- `picture: scope-picture`
- `sound: scope-sound`

### record `lens`

- `key: option<string>` — The key that turns the lens on, one this mod registered with `keys`. `none`: only `on` does.
- `toggle: bool` — The key turns the lens on and off; else the lens is on while the key is held.
- `on: bool` — Turned on by the mod, whatever the key does. To turn it off again the mod sets its lenses anew; they go on from where they are.
- `closer: f32` — How many times closer, 1 to 100: the field of view is divided by it. With steps and all lenses together it is at most 500. Since API 0.4.191 it may be from 0.1: less than 1 makes the view wider than without the lens.
- `into: travel`
- `back: travel`
- `steps: option<steps>`
- `hand: bool` — The hand comes closer as well.
- `mouse: f32` — How much the mouse slows down, 0 to 2. The sensitivity of the options is divided by 1 + `mouse` * (times closer - 1), so 0 leaves it as it is and 1 divides it by as much as the world is closer.
- `bob: f32` — How much the bob of the walk calms down, 0 to 1, reckoned as `mouse` is.
- `glide: f32` — More than 0 is the smooth camera of the game while the lens is on, up to 10. With 1 it glides as far as the one of the game, with 2 twice as far.
- `hide-hud: bool` — No HUD while the lens is on.
- `spyglass: option<spyglass>` — `none` leaves the spyglass as it is.

### `set-lenses: func(lenses: list<lens>) -> result<_, string>`

Replaces all lenses of this mod, at most 8. Those that stay at their place in the list go on from where they are. Refused as a whole when one names a key the mod did not register.

## Интерфейс `tooltip-handler`

An optional export, on the client: adds lines to the tooltips of items. Since 0.4.5.

### record `tooltip`

- `item: item-stack`
- `shift: bool` — Shift is held: mods like to show more then.
- `advanced: bool` — Advanced tooltips are on (F3+H).

### `tooltip-lines: func(of: tooltip) -> list<text>`

The lines below those of the game, 256 at most (32 before API 0.4.179), or some of them right under the name: `keys.first-in-tooltip` (API 0.4.226). The client keeps them while it shows the tooltip and asks again when the stack, Shift, Control or Alt changes (Control and Alt since API 0.4.177, `keys.held` says which are down), and otherwise once a second, or as soon as `keys.refresh-tooltip` says.

## Интерфейс `tooltip-things-handler`

An optional export, on the client: rows of things in the tooltips of items, right under the name, as a storage cell shows what is in it (API 0.4.171).

### record `shown-thing`

- `thing: thing`
- `amount: option<s64>` — Written over it, small and short (`1.2k`), as the lists in menus write amounts: items, or thousandths of a bucket of a fluid. None writes nothing.

### record `things-row`

- `label: option<text>` — Stands before the things, in gray. Without things and `more` it is a line of text right under the name, above the lines of all mods, in its own color (API 0.4.244).
- `things: list<shown-thing>` — At most 16, 16 by 16 pixels each.
- `more: bool` — There are more than these: `…` stands after them.

### `tooltip-things: func(item: item-stack, shift: bool) -> list<things-row>`

At most 32 rows, 4 before API 0.4.254. It is asked with `tooltip-handler.tooltip-lines`, and as often; `shift` is held or not.

## Интерфейс `aim-handler`

An optional export, on the client (API 0.4.194): the blocks a tool takes beside the one the player looks at, as a hammer takes nine. The client outlines them with that one, each by its own shape, and cracks them with it while it is dug. The server takes them by itself, `world.break-as` say; this only shows it.

### record `aim`

- `item: item-stack` — What is in the main hand.
- `pos: block-pos` — The block looked at, `minecraft:oak_log[axis=y]`, and the side of it.
- `block: string`
- `face: direction`

### record `aimed-blocks`

- `outlined: list<block-pos>` — Outlined with the block looked at, while that is.
- `cracked: list<block-pos>` — Cracked with it while the player digs it.

### `aimed: func(aim: aim) -> aimed-blocks`

At most 256 blocks in a list. It is asked when the block looked at, its side, the stack, a quarter of a turn of the player or 15 degrees up or down change, and otherwise twice a second. Empty lists for a stack that is none of the mod's.

## Интерфейс `attack-handler`

An optional export, on the client (API 0.4.229): the player attacked, as the events of a click with the left button of a mod of the game tell. A server hears of a blow that hurts something alive (`item-handler.hit`) and of a block that is being broken, but of a click in the air, a boat or an item frame only this handler tells: a mod sends its server half a message (`channel.to-server`), and that one looks for itself what the player holds. The world `attack-mod`.

### record `attacked-block`

- `pos: block-pos`
- `block: string` — The state of the block, `minecraft:oak_log[axis=y]`, or a mod's block id.
- `face: direction`

### variant `attacked`

- `nothing` — Nothing is in reach: the arm swings in the air.
- `block(attacked-block)` — The player begins to dig it, or breaks it at once.
- `entity(string)` — The UUID of an entity, alive or not.

### record `attack`

- `item: item-stack` — What is in the main hand.
- `target: attacked`

### `on-attack: func(attack: attack)`

Once for a press of the attack key the game acts on, whatever is held: not while a screen is open, an item is in use, the hands are on oars or full (`carrying`), in the half second after a blow in the air outside of creative mode, while the weapon in the hand has to recover first, nor for a spectator. The client has sent the server the attack itself before.

## Интерфейс `click-guess-handler`

An optional export, on the client (API 0.4.229): what a click with an item of this mod comes to, as `Item.useOn` and `Item.use` of a mod of the game answer on the client too. The server decides all the same, with `use-on-handler` and `item-handler.used`; this only lets the arm swing at once, not when the server has answered, and keeps the client from trying the rest of a click that is used up. The world `click-guess-mod`.

### record `clicked-block`

- `pos: block-pos`
- `block: string` — The state of the block, `minecraft:oak_log[axis=y]`, or a mod's block id.
- `face: direction`

### record `own-click`

- `hand: hand`
- `item: item-stack`
- `sneaking: bool`
- `block: option<clicked-block>` — The block the item is used on. None when it is used in the air: also at a block, after the item let it pass.

### enum `click-guess`

- `pass` — Nobody knows: the client goes on as without this handler, and the arm swings when the server says so.
- `done` — It works: the arm swings at once, and nothing else of the click is tried. The swing the server sends for it is not shown again. An item held in use (`use.hold`) is held then as after `pass` (API 0.4.260).
- `refuse` — Nothing comes of the click, and nothing else of it is tried.

### `guess: func(click: own-click) -> click-guess`

Asked for both hands before the player clicks: when the block looked at, its state or side, what is in a hand or the sneaking changes, and otherwise twice a second. So answer from what the world and the player are now, and change nothing. The block itself comes first, as on the server: at one that takes the click (a chest) the answer counts for nothing.

## Интерфейс `steer-handler`

Optional, on the client (API 0.4.269): how a mob with `steered = "code"` goes while this player steers it, for mounts of mods with movement of their own: a dragon that glides, a horse that swims like a fish. The world `steer-mod`. Who steers it says the server half (`riding.set-seat`). The game moves a mount on the client of its rider, and so does this one: before every tick of the ride the mod says where the mob looks, how fast it is and whether it goes on its legs or flies, the engine moves it and tells the server where it came. Blocks stop it, it steps up its `step_height`, webs hold it and slime throws it as any mount.

### record `steered-mob`

The mob before the tick.

- `uuid: string`
- `kind: identifier`
- `position: vec3` — Its feet.
- `velocity: vec3` — What is left of its speed, in blocks a tick.
- `yaw: f32` — Where it looks, in degrees.
- `pitch: f32`
- `on-ground: bool`
- `blocked: bool` — Something to its side stopped it in the last tick.
- `in-water: f64` — How deep its feet are in water and in lava, in blocks; 0 outside of them.
- `in-lava: f64`
- `fall-distance: f64` — Blocks it fell so far.
- `width: f32`
- `height: f32`
- `movement-speed: f64` — Its attributes, with what effects and items change of them.
- `flying-speed: f64`
- `look-yaw: f32` — Where the player looks.
- `look-pitch: f32`
- `sideways: f32` — The keys of the player, held in its last tick as the game's mounts have them: to the left (1) or to the right (-1), and forward (1) or back (-1). Slower with both.
- `forward: f32`
- `jump: bool`
- `sneak: bool`
- `sprint: bool`

### record `walk`

On its legs, as an animal walks.

- `input: vec3` — Where it pushes itself, turned with its yaw: to its left, up and forward, each -1 to 1.
- `speed: f32` — How hard: as `movement-speed`, the speed the attribute gives.

### variant `going`

- `walks(walk)` — It walks, falls and steps up, and in fluids it swims, with the drag of the ground, the air or the fluid.
- `flies(vec3)` — Nothing pulls it down and no current takes it: it moves by its velocity. The value is what of the velocity is left on each axis after the tick, 0 to 1.

### record `way`

How it goes in the next tick.

- `yaw: f32`
- `pitch: f32`
- `velocity: vec3` — The speed it sets off with in this tick, in blocks a tick.
- `going: going`
- `seat: option<vec3>` — Where the player sits on it from now on, as the seat of `riding.set-seat`: at once, without the way to the server and back. The server goes on by its own seat. None: the seat the server gave.

### `steer: func(mob: steered-mob) -> option<way>`

None: it stands where it is, and falls, as a mount without keys. So does one whose mod has no time left, and a number that is none or too large is none of this.

## Интерфейс `slot-handler`

An optional export, on the client: the mouse over the slots of menus, for mods that move items their own way. Since 0.4.9.  The client calls it when a button goes down or up and when the wheel turns over a slot, and while a button is held each time the mouse comes to another slot or leaves one. It does not call for frames or for moves inside a slot. A mouse that jumped between two of its events is followed over every slot in between. All about the slots comes with the call, and what the mod wants done goes back with the answer: nothing has to be asked.  Mods with a `gui-handler` get the mouse first. A wheel over a bundle with items in it picks one of them and does not get here. While the client still reads the rules of the menus (the first moments in a world) and in menus it has no rules for, nothing is called.

### enum `gesture`

- `press`
- `enter` — The mouse came to another slot, or to none, with a button held.
- `release`
- `scroll`
- `more` — The clicks of an answer with `more` are done, and this is what came of them.

### record `slot-event`

- `gesture: gesture`
- `slot: option<u32>` — The slot under the mouse: its index in the menu.
- `button: u32` — 0 left, 1 right, 2 the button that picks blocks. The held one for `enter`, 0 for the wheel.
- `amount: f32` — How far the wheel turned, above 0 away from the player. Sensitivity is in it.
- `shift: bool`
- `control: bool`
- `alt: bool`
- `carried: u32` — The stack on the mouse as `slots` numbers stacks; 0 with none.
- `carried-count: u32`
- `carried-most: u32` — The size of a full stack of it.
- `carried-bundle: bool` — It is a bundle: clicks with it put items in and take them out.

### record `slot-click`

- `slot: u32`
- `button: u32`
- `kind: click-kind`

### record `slot-answer`

- `taken: bool` — Keeps the gesture from the game: a press with its release, the wheel. With `enter` the game's own spreading of the carried stack ends without a trace.
- `clicks: list<slot-click>` — Clicks for the client to make now, in this order, 1024 at most. They do what the player's own clicks do: the client shows the outcome at once and the server has the last word.
- `more: bool` — Calls again with `more` after the clicks, 64 times for one gesture at most.

### `on-slot: func(event: slot-event, slots: list<u32>) -> slot-answer`

`slots` has seven numbers for each slot on the screen, in the menu's order: - its index in the menu - x and y on the screen, as `s32` - its stack: 0 without one, else the same number for stacks of the same item with the same components. The numbers are good for this call only. - how many items it has - how many of that item it holds at most; for an empty slot of the item under the mouse, or else of the carried one (0 without either) - flags: 1 the slot is one of the player's inventory, 2 it shows what the menu makes, 4 it takes the carried stack, 8 it takes the stack under the mouse, 16 the player may take what is in it, 32 a click of either button swaps the carried stack for the one in it  The creative screen shows the player's own slots only; the items to choose from are none. A mod that neither takes the gesture nor clicks leaves it to the next mod.

## Интерфейс `transfer-handler`

An optional export, on the client (API 0.4.229): recipes a viewer lays out in the menus of this mod, as the `IRecipeTransferHandler` that JEI takes for a container. For a menu that gets what is missing from elsewhere than the player's slots: a network, a store of energy. Without it `menus.arrange` moves things between the player's slots and those of the menu. The world `transfer-mod`.

### record `transfer`

What a recipe viewer asked `menus.arrange` for.

- `recipe: option<tuple<string, string>>` — The kind and the id of the recipe the viewer asked `menus.recipe-slots` about last in the same call; none when it asked about none.
- `wishes: list<wish>` — What each slot of the menu shall hold, as the viewer works it out from `recipe-slots`.
- `times: u32` — How many times over at most: above 1 for a click with Shift.

### `on-transfer: func(transfer: transfer) -> option<result<_, refusal>>`

Another mod calls `arrange` while a menu of this one is open: of a machine, an item, a creature or `[[player_menus]]`. An answer is what the viewer gets: `ok` when this mod lays the recipe out, mostly with a message to its server half, else why not, as `arrange` says it; the viewer marks the places in `missing`. None leaves the recipe to the engine.

## Интерфейс `input-handler`

An optional export, on the client: the keys and the mouse while the player plays, with no menu or chat open. For mods with tools that use the mouse and with combinations of keys; a single key is easier with `keys`. Since 0.4.11.

### variant `world-input`

- `press(string)` — Names as in the key binds: `key.keyboard.m`, `key.mouse.left`. A key that is held comes once.
- `release(string)`
- `wheel(f32)` — How far the wheel turned, above 0 away from the player.

### `on-input: func(input: world-input, held: list<string>) -> bool`

`held` are all keys and buttons that are down, in the order they went down, the one that was pressed among them and the one that was released not. `true` keeps a press (with its release) or the wheel from the game and from the mods after this one; for a release the answer means nothing.

## Интерфейс `animation-handler`

An optional export, on the client: what the keyframes of animations ask for, as GeckoLib's keyframe handlers get it (API 0.4.185): the `sound_effects`, `particle_effects` and `timeline` of the animations of GeckoLib that the models of entities of mods play. A keyframe comes once a round of its animation, when the animation is drawn, a tick after at most, and a transition early, as in GeckoLib.  Mods hear of it in turn until one answers `true`. When none does, the client does what GeckoLib's `AutoPlayingSoundKeyframeHandler` does with a sound: `<sound>|<volume>|<pitch>` is played at the entity's feet, among hostile sounds for a mob of the category `monster`, else among neutral ones. A particle whose `effect` is a particle the client knows appears once where `at` is, standing. An instruction does nothing.

### record `particle-cue`

A particle of `particle_effects`, as it is in the file.

- `effect: string`
- `locator: string` — The bone it comes from; empty without one.
- `script: string` — `pre_effect_script`; empty without one.

### variant `cue`

- `sound(string)` — The `effect` of `sound_effects`.
- `particle(particle-cue)`
- `instruction(string)` — What `timeline` says at that time: the text, and several of one time as `[a, b]`.

### record `keyframe`

- `entity: string` — The entity whose model plays it: its UUID as text.
- `model: string` — The model, `<namespace>:<name>`.
- `animation: string` — The animation with its namespace: `<namespace>:<model>.<name in the file>`, `beetles:beetle.attack.pinch`.
- `cue: cue`
- `at: vec3` — Where the bone of the particle's locator was in the world, else the entity's feet.

### `on-keyframe: func(keyframe: keyframe) -> bool`

`true`: the mod did what it asks; neither the mods after it nor the client do it.

## Интерфейс `book-handler`

An optional export, on the client: pages that the mod's code makes for books of Mantle, as the section transformers of the original do (Tinkers' Construct makes its pages of materials, tools and modifiers so). API 0.4.190.  A book of Mantle comes with its mod as files (`assets/<mod>/book/<book>/`); when the player opens one the first time in a session, the client asks every running mod with this handler, in load order, and does what they answer in that order. Each mod sees the book as its files are, before anything is changed. The call may take ten times the instructions of another (2 billion): it comes once in a session, and the book waits for it. Then the client makes the index of the sections and drops the paddings that stand on the wrong side, as Mantle does after the transformers. API 0.4.191: the call comes again the next time the book opens after the server's data was read anew (`/reload`), and sections whose `condition` a tag of the world fails are gone before it.

### record `book-page`

A page of a book as the files have it.

- `name: string` — Lowercase, unique in its section; links name a page `<section>.<page>`.
- `kind: string` — `mantle:text`, `tconstruct:modifier`…: the type in the section, or the one the page's file names.
- `content: string` — The page's file, JSON in the player's language; empty without one (`no-load`).
- `extra-data: string` — `extraData` of the page in its section, JSON; empty without it.

### record `book-section`

- `name: string` — Lowercase.
- `extra-data: string` — `extraData` of the section in `index.json`, JSON; empty without it. Sections that a transformer fills have `"data": "no-load"` and say here what goes in them.
- `icon: string` — `icon` of the section in `index.json`, JSON; empty without one.
- `pages: list<book-page>`

### record `book`

- `id: string` — `tconstruct:materials_and_you`.
- `language: string` — The player's language: `ru_ru`.
- `sections: list<book-section>`
- `texts: list<book-text>` — The texts of its `language.lang`: titles of sections (`tools`), of pages (`tools.pickaxe`) and others (`tools.subtext`).
- `appearance: string` — Its `appearance.json` (that of the player's language, if there is one); empty without one. Titles of pages are large (`largePageTitles`) and centred (`centerPageTitles`) by it, and slots of recipes are tinted with `slotColor`.
- `files: list<book-file>` — Every file of JSON of the book, as the book finds a path: in the player's language, in English, or beside `index.json`. For pages of files that sections name by a path, as Tinkers' Construct's `upgrades/general/tconstruct_haste.json`.

### record `book-file`

A file of a book: its path in the book and its JSON.

- `path: string`
- `content: string`

### record `made-page`

A page the mod makes: `content` is the JSON of a page file of Mantle of the type `kind` (`mantle:text`, `mantle:showcase`, `mantle:crafting`…), or of `tachyon:elements`, whose `elements` stand where the mod says (see «Книги Mantle» in MODS.md).

- `name: string`
- `kind: string`
- `content: string`

### record `added-pages`

- `section: string`
- `after: option<string>` — After this page; at the end of the section without it.
- `pages: list<made-page>`

### record `added-section`

- `name: string`
- `after: option<string>` — After this section; at the end of the book without it.
- `icon: string` — What the index shows for it, the JSON of an image of Mantle: `{"item": "<item>"}` or `{"file": "<namespace>:<path>.png"}`.
- `pages: list<made-page>`

### record `replaced-page`

- `section: string`
- `page: string`
- `by: made-page` — Takes the old page's place and its `extraData`.

### record `removed-page`

- `section: string`
- `page: string`

### record `book-text`

A text of `language.lang`.

- `key: string` — A section (`tools`) or a page (`tools.pickaxe`): their titles.
- `text: string`

### variant `placed-page`

A page of `set-pages`: one of the section's own, by name, or a new one.

- `kept(string)`
- `made(made-page)`

### record `section-pages`

All pages of a section in the order they stand: the section's own keep their file and `extraData`; those not named are gone. So a transformer puts its pages before the section's own, as Mantle's grouping index does.

- `section: string`
- `pages: list<placed-page>`

### record `section-icon`

The picture of a section in the index of the book.

- `section: string`
- `icon: string` — The JSON of an image of Mantle: `{"item": {"item": "<item>", "components": {…}}}`.

### variant `book-change`

- `add-pages(added-pages)`
- `add-section(added-section)`
- `replace-page(replaced-page)`
- `remove-page(removed-page)`
- `texts(list<book-text>)`
- `set-pages(section-pages)`
- `set-icon(section-icon)`

### `book-changes: func(book: book) -> list<book-change>`

What the mod changes in a book. Changes that name a section or a page the book does not have are left out and written in the client's log.

## Интерфейс `held-looks`

Things in hands drawn by a model of GeckoLib whose controllers the client half of a mod drives (API 0.4.244), as `GeoItemRenderer` draws an item that is animated for its holder: a gun that is loaded, a drill that runs. What a holder shows stays as it was said until the next call for that hand, or until this mod or the world is gone. It shows only while the hand holds `item`, by the engine frame by frame between two ticks: say it again only when something else is to be seen. Client only.  Sounds, particles and instructions among the keyframes come to `animation-handler`, with the holder as the entity; what no mod takes the client does as for a mob.

### record `place`

A step from the eye of the holder to the thing in the first person. x is to the right, y up and z to the viewer. It gets where it is to be within a tick.

- `offset: vec3` — Blocks.
- `turn: tuple<f32, f32, f32, f32>` — A quaternion: x, y, z, w.
- `scale: f32`
- `as-lowered: bool` — Only as much of it as the main hand is lowered, as when another thing comes into it: nothing of it when that hand is up. The off hand goes by the main one too (API 0.4.250).
- `bobs: option<f32>` — After it the bob of the walk is taken back, and turns it so many times as far as the game does, 0 not at all, without a shift: for a weapon that rocks in its own way. None leaves it as it is, and so does the option of the player that switches the bob off.

### enum `ending`

How an animation ends.

- `as-file` — As its file says.
- `loops` — Round and round (`thenLoop`).
- `holds` — It stays on its last frame (`thenPlayAndHold`).
- `once` — Once, whatever the file says; then the next step, or the parts are let go.

### record `animation-step`

- `animation: string` — As in the file, `reload_start`; with a `:` the whole name of keyframes of another file, `mymod:item.staff.spin`.
- `ending: ending`

### record `layer`

A controller without a transition: steps one after another (`RawAnimation`). A later layer moves the parts over an earlier one. The same steps go on when they are said again, others begin anew. Without steps it does nothing.

- `steps: list<animation-step>`
- `speed: f32` — Times as fast as the file.
- `again: u32` — Another number begins the same steps anew.

### record `part-look`

What is done to a bone besides. Bones are named as parts are: `muzzleFlash` is `muzzle_flash`.

- `part: string`
- `hidden: bool` — It and what is on it does not show.
- `offset: vec3` — Pixels it stands further off, as `position` of its keyframes would move it.
- `more-light: u8` — Levels of block light more than there are, up to 15 in all.

### record `limb`

A limb of the holder in place of how the game has it: `right_arm`, `left_arm` or `head`.

- `part: string`
- `turn: vec3` — Degrees about x, y and z, as the parts of the game's models turn.
- `with-head: bool` — The turn of the head comes to it.
- `pivot: option<vec3>` — Where it turns, in pixels from the origin of the player's model, y down; none leaves it where it is.

### record `stance`

How a player or a mob built like one stands.

- `body: option<f32>` — Degrees the body is turned from where the holder looks; none leaves it to the game.
- `limbs: list<limb>` — At most 8.

### record `arm`

An arm of the holder, with the sleeve and what is worn on the chest, in place of a bone: only in the first person, where the game's own arms do not show then.

- `part: string`
- `right: bool` — The right arm, or else the left one.
- `offset: vec3` — From where the bone turns, in blocks along its axes, y up: there stands the origin of the player's model.
- `turned-again: f32` — So much of the turn of the bone once more, about x, y and z one after another; 0 for none.

### record `look`

- `item: identifier` — Shows only while this item is in the hand.
- `model: identifier` — A model of GeckoLib as `tachyon:geo` names it, `mymod:item.staff`.
- `texture: identifier` — `mymod:item/staff` for `textures/item/staff.png`; it may be see-through.
- `glows: bool` — `<texture>_glowmask.png` lies over it at full light.
- `layers: list<layer>`
- `parts: list<part-look>`
- `offset: vec3` — Blocks it is moved by in the cell of the item, before the model.
- `hand: list<place>` — In the first person: from the eye to the item, one after another, in place of how the game holds, swings and lowers it. Then comes `display` of the item's model. In the third person they lead from the hand, whose y looks along the arm away from the body as the game turns it for an item, in place of the step the game takes from there; an empty list leaves that as it is. A hand of others is never lowered and has no bob.
- `arms: list<arm>`
- `stands: option<stance>` — How the holder stands with it. Read in the third person only.

### `show: func(holder: string, off-hand: bool, first-person: option<look>, third-person: option<look>) -> result<_, string>`

How what the player or mob `holder` (a UUID) has in a hand looks to its own eyes and to others, or with `none` as the game would show it. At most 16 layers of 32 steps, 256 parts, 32 places and 4 arms.

### `animation-length: func(model: identifier, animation: string) -> option<f32>`

Seconds an animation of a model takes, by its name as in a step; none for one there is not.

### `animation-sounds: func(model: identifier, animation: string) -> list<tuple<f32, string>>`

Its `sound_effects`, by time: seconds from its start, and the `effect` as the file has it. The client plays none of them by itself in a hand.

### `part-at: func(holder: string, off-hand: bool, part: string) -> option<vec3>`

Where in the world a bone of what `holder` has in a hand turns, as it was drawn last: where a shot leaves a barrel. None while it was never drawn, for a bone there is not, or one that did not show.

### `has-stepped: func(holder: string) -> bool`

Whether the legs of `holder` have gone since the client knows them: `limbSwing` of a model is not 0. It is 0 for one who has not moved sideways yet, for a passenger and for the dead. False for one the client does not see.

### `is-left-handed: func(holder: string) -> bool`

Whether the main hand of `holder` is the left one (API 0.4.244): a player who chose so, or a mob born so. False for one the client does not see.

## Интерфейс `lights`

Lamps that go about (API 0.4.249): light the client adds to its picture around a thing that shines, as it does for a torch in a hand. No block is placed and no chunk is built anew, so a lamp may move every frame and costs little; mobs, crops and other players know nothing of it. What an item, a block or an entity of a mod always shines with needs no code: `assets/<namespace>/lights.json` says it. Client only.  Nothing shows while the player has the option "Dynamic lights" off, and all lamps are white while it says "Plain".

### variant `lamp-spot`

- `at(vec3)` — A place in the world the player is in.
- `on(tuple<string, f64>)` — So many blocks over the feet of an entity, by its UUID, or of the player itself: the lamp goes with it from frame to frame. Dark while the client does not see that one.

### record `lamp`

- `key: u32` — Tells the lamps of this mod apart: one that keeps its number moves, another number is another lamp.
- `spot: lamp-spot`
- `level: f32` — 0 to 15 as for blocks, and between them: a flicker needs no whole levels.
- `color: u32` — `0xRRGGBB`. Only the hue counts, how bright it is `level` says: 0x800000 is as red as 0xff0000.
- `through: bool` — Blocks do not hold it, and it is gone 7.75 blocks away whatever the level: cheaper, for what is large and far. Else it goes around blocks as light does.

### `set: func(lamps: list<lamp>) -> result<_, string>`

All the lamps of this mod from now on, in place of those before; an empty list ends them. At most 1024. They stay until the next call, or until this mod or the world is gone: say them again only when they are others.

### `set-declared-enabled: func(enabled: bool) -> result<_, string>`

Enables or disables the caller's `assets/<mod id>/lights.json` in this client world (API 0.4.270). The underlying game lighting and lamps from `set` are separate.

## Интерфейс `held-models`

Models in a hand whose every part the client half of a mod places by itself (API 0.4.259), for a mod with an animation of its own: a gun whose scripts blend animations, with sights and magazines on its bones, shells in the air and light at the muzzle. The mod says what is to be seen, the engine draws just that until the next call: say it anew in every frame from `frame-handler`, or once for what stands still in the hands of others. For what the files of GeckoLib animate by themselves `held-looks` is easier. Client only.  Parts are the bones of a model of GeckoLib, by number: their place in `parts`. They measure as the parts of the game's models do: pixels from where the parent turns, y down, the feet of the model at 24.

### `type triple = tuple<f32, f32, f32>`

x, y and z.

### `type rgba = tuple<u8, u8, u8, u8>`

Red, green, blue and alpha.

### record `matrix`

Four columns: where the axes of what is placed point to, and where its origin is, in blocks.

- `x: triple`
- `y: triple`
- `z: triple`
- `w: triple`

### record `part`

A bone as the file has it.

- `name: string` — In small letters with `_` between words, as everywhere: `muzzleFlash` is `muzzle_flash`.
- `parent: option<u32>` — The number of the bone it is on, always less than its own.
- `offset: triple` — Pixels from where the parent turns.
- `turn: triple` — Radians, about x, then y, then z.
- `has-cubes: bool` — It has cubes of its own.

### record `part-place`

Where a part is in place of how the file has it.

- `part: u32`
- `offset: triple` — Pixels from where the parent turns.
- `turn: tuple<f32, f32, f32, f32>` — A quaternion: x, y, z, w.
- `scale: triple`

### enum `paint`

- `cut-out` — A texel shows or does not; from both sides.
- `cut-out-fronts` — The same, but the backs of the cubes do not show, as those of the game's guns and mobs.
- `blended` — See-through as its alpha says.
- `added` — Its light is added to what is behind it.

### record `warmth`

What a lens with an eye for warmth sees as warm.

- `cold: list<identifier>` — Living things that are cold all the same: `minecraft:armor_stand`. At most 256.
- `also: list<identifier>` — What does not live and is warm. At most 256.

### record `lens`

A shader of the mod makes something else of the picture in a glass, hands and all, once they are drawn: colors at the rim, a look through a camera. The cross-hair and words `within` the glass come over it.

- `shader: identifier` — `mymod:night` for `assets/mymod/shaders/glass/night.wgsl`.
- `values: list<f32>` — Numbers for it; at most 16.
- `warmth: option<warmth>` — It asks where warm things are seen.

### record `glass`

The glass of a sight or a scope, in the first person only: what lies behind it shows just through it.

- `glass: u32` — The part that is the glass, with what is on it but the cross-hair; as the eye sees it, it counts as one round thing without dents.
- `tube: option<u32>` — The part that the eye does not see through the glass: the tube of a scope.
- `ring: option<u32>` — The part round the glass that stands before its edge, as the ring of a scope: what it hides of the glass is not of the glass then. What shows within the glass and what a lens changes ends where the ring begins.
- `reticle: option<u32>` — The part that shows only within the glass, and only within the hole when there is one: the cross-hair.
- `hole: option<triple>` — A round hole in the glass, which is drawn around it then, for a scope that is dark but for where the eye is behind it: how far its middle is to the right and up, and how wide it is from there, in blocks at one block from the eye. Without one the glass is clear and is not drawn.
- `over: bool` — The cross-hair is no further off than the glass, so that nothing behind the glass hides it.
- `alone: bool` — Within its hole nothing else of the view shows but the piece it is of: not the gun under a scope, nor an arm, smoke or words. The world does.
- `lens: option<lens>` — What the glass makes of all that is seen through it, within its hole when there is one.

### record `piece`

- `model: identifier` — A model of GeckoLib as `held-looks` names it, `mymod:gun.ak47`.
- `texture: identifier` — `mymod:gun/ak47` for `textures/gun/ak47.png`.
- `root: matrix` — From blocks of the model, y down, to where the view counts from.
- `places: list<part-place>` — Parts that are not where the file has them; at most one of each.
- `hidden: list<u32>` — Parts that do not show, nor what is on them.
- `bright: list<u32>` — Parts at full light, that no side of them is darker, without what is on them.
- `light: option<tuple<u8, u8>>` — The sky and the block light it is in, 0 to 15 each, in place of the holder's.
- `paint: paint`
- `color: rgba` — Red, green, blue and alpha it is multiplied by.
- `glasses: list<glass>`

### record `face`

A flat face: its corners one after another round it, seen from both sides.

- `corners: tuple<triple, triple, triple, triple>`
- `uv: tuple<tuple<f32, f32>, tuple<f32, f32>, tuple<f32, f32>, tuple<f32, f32>>` — u and v, 0 to 1, of the corners.
- `colors: tuple<rgba, rgba, rgba, rgba>` — Red, green, blue and alpha at the corners; between them they go from one to another.

### record `sheet`

Faces with one picture, placed by themselves: smoke, a beam.

- `texture: identifier`
- `light: option<tuple<u8, u8>>`
- `paint: paint`
- `faces: list<face>`
- `within: option<u32>` — A glass of the view, counted over all its pieces from 0, that it shows only within, as its cross-hair does; a face that is cut so has the color of its first corner.

### record `words`

A line in the game's font.

- `text: string`
- `root: matrix` — From pixels of the font, x to the right and y down from the upper left corner of the line.
- `align: f32` — How much of its width it is moved to the left by: 0, 0.5 for the middle, 1.
- `color: rgba`
- `light: tuple<u8, u8>`
- `shadow: bool`
- `within: option<u32>` — As that of a sheet.

### record `bare-arm`

An arm of the holder with its sleeve. First person only.

- `right: bool` — The right arm, or else the left one.
- `dressed: bool` — With what is worn on the chest, which the game does not draw on the arms of the first person.
- `root: matrix` — From blocks of the player's model, y down, whose arm hangs from its shoulder there.
- `light: option<tuple<u8, u8>>` — The sky and the block light it is in, 0 to 15 each, in place of the holder's.

### record `limb`

A limb of the holder turned otherwise than the game has it: arms that hold up a gun. Third person only.

- `part: string` — A part of the player's model: `right_arm`, `left_arm`, `head`, `body`, `right_leg` or `left_leg`.
- `turn: tuple<option<f32>, option<f32>, option<f32>>` — Radians about x, y and z as the parts of the game's models turn; an axis with none stays as the game has it.
- `along: option<string>` — To each of those comes what another part is turned by then about the same axis: `head` for arms that go where the holder looks.
- `around: bool` — Where it hangs goes round the middle too as far as `along` is turned about y, as shoulders do with a body.

### record `view`

What a hand shows. In the first person places count from the eye: x to the right, y up and z to the viewer; the bob of the walk and the lag of the hand are the mod's to add (`frame`), the tilt of a hit comes by itself. In the third person they count from the hand as the game turns it for an item, before `display` of its model; the arms are not drawn then.

- `item: option<identifier>` — Shows only while this item is in the hand; with none, whatever is in it, in the first person nothing too: for what still goes on when the item is no longer there.
- `pieces: list<piece>` — At most 64. What is cut out is drawn first, then what is blended, then what is added, then words; those of one kind one after another.
- `sheets: list<sheet>` — At most 64 with 4096 faces.
- `words: list<words>` — At most 64.
- `arms: list<bare-arm>` — At most 4.
- `stands: list<limb>` — How the holder stands with it, as others see it; at most 16, one after another. It holds in every pose of the game: `view.doings-of` tells when somebody swims, climbs or sleeps.

### `show: func(holder: string, off-hand: bool, first-person: option<view>, third-person: option<view>) -> result<_, string>`

What the player or mob `holder` (a UUID) has in a hand looks like to its own eyes and to others, in place of the item and of what `held-looks` says; with `none` as without this call. When a view without `item` is gone from the main hand, what is in the hand comes up from below, as after a switch.

### `carry: func(holder: string, what: option<view>) -> result<_, string>`

What the player or mob `holder` (a UUID) has about its body besides what is in its hands, a gun on the back, as others see it and as menus show the player: the pieces of a view, the rest of it does not count; `none` for nothing. Places count from the middle of its model as it stands, in blocks, y down, the feet at 1.5; they go with the whole of it, not with a part that bends.

### `parts: func(model: identifier) -> option<list<part>>`

The bones of a model, in their order; none for a model there is not. New resource packs may change it.

### record `hand-place`

Where a hand is in the world: where a view of the third person counts from.

- `at: vec3`
- `x: triple` — Where its axes point to, in blocks.
- `y: triple`
- `z: triple`

### `hand-of: func(holder: string, off-hand: bool) -> option<hand-place>`

Where a hand that shows a view of the third person was in the last picture, by the UUID of its holder: for smoke at the muzzle of a gun. None when it was not in that picture.

### `lean-now: func(yaw: f32, pitch: f32, roll: f32)`

Turns the picture this client's player sees at once, as `view.lean-camera` does within a tick: `yaw` to the right, `pitch` down and `roll` of the head to the right, in degrees. It stays until the next call; the two add up.

### `turn-now: func(yaw: f32, pitch: f32)`

Turns the player's look at once by so many degrees, `yaw` to the right and `pitch` down: the kick of a shot.

### `set-views: func(around: option<f32>, hands: option<f32>)`

How wide what is `around` is seen, and what is in the `hands`, in degrees from the bottom of the picture to its top, 1 to 170, in place of what `frame` says; none leaves it to the game. It stays until the next call and ends with the mod.

### `set-hurt-tilt: func(times: f32)`

How many times as far as in the game the picture and the hands tilt when the player is hurt, 0 to 16. It stays until the next call and ends with the mod.

### `set-mouse: func(times: f32, pitch: option<tuple<f32, f32>>)`

How many times as far as in the game the mouse turns this client's player, 0 to 16, and the highest and the lowest pitch it leads the look to, in degrees: -90 is straight up, 90 straight down. A look that is past one of them already only comes back. It stays until the next call and ends with the mod.

### record `unseen`

A stack that is to be seen somewhere else than in a hand that `show` speaks of: on the ground, in a frame, on a head, in the hand of a mob, in a menu.

- `id: u32`
- `item: item-stack`
- `place: string` — Where: `ground`, `fixed` (frames and shelves), `on_shelf`, `head`, `gui`, `thirdperson_righthand`, `thirdperson_lefthand`, `firstperson_righthand`, `firstperson_lefthand` or `none`, as the files of item models name them.

### `wanted: func() -> list<unseen>`

The stacks of this mod whose look nobody said yet, at most 16 at once, the longest waiting first. Only those come here whose file in `items/` has the special model `tachyon:posed`; until the answer they are not seen. Ask in every frame: when nothing waits it costs next to nothing.

### `answer: func(id: u32, what: option<view>) -> result<_, string>`

What such a stack looks like: the pieces of a view, the rest of it does not count; none for nothing. Places count from the middle of the block that a model of an item fills, x to the right, y up and z to the viewer, after `display` of its model. The engine keeps it for all stacks alike in this place, and one that is no longer known by its number is refused.

### `ask-anew: func()`

Forgets all answers of this mod: its stacks look otherwise now, for a setting or for new resource packs.

## Интерфейс `frame-handler`

An optional export, on the client (API 0.4.259): every frame of the picture while a world is there, before anything of it is drawn, after the ticks that fell into it. Meant for `held-models`: what it says shows in this very frame. It costs as often as there are frames, hundreds of times a second: do little here. The layer of the HUD (`hud.draw`) and those of the scene show in it as well; what else a mod says here comes with the next tick. The world `frame-mod`.

### record `frame`

- `seconds: f64` — Seconds of the pictures since the world was entered; it goes on while the game is paused.
- `partial: f32` — The part of the next tick that is over.
- `look: tuple<f32, f32>` — How the player looks, in degrees: yaw and pitch.
- `lag: tuple<f32, f32>` — How many degrees the hands lag behind that, yaw and pitch: the game turns them back by a tenth of it.
- `walk: tuple<f32, f32>` — How far the player walked, for the bob of the walk, and how strongly it shows; 0 with the option off.
- `bobs: bool` — The option "View Bobbing" is on.
- `lowered: f32` — How far the main hand is lowered for another thing, 0 to 1.
- `hurt-from: f32` — Where the last hit came from, in degrees as the game has them: 90 is from the front, 270 from behind.
- `views: tuple<f32, f32>` — Degrees from the bottom of the picture to its top as the game has them now: of the world, and of the hands.
- `pace: f32` — How many times as wide the world is seen for how fast the player goes and for a drawn bow, 1 for one that walks: it is in `views` already.
- `size: tuple<u32, u32>` — Pixels of the picture.
- `paused: bool` — The world stands still.
- `first-person: bool` — The player sees by its own eyes.

### `on-frame: func(frame: frame)`

## Интерфейс `text-grids`

Text in a grid of cells, as terminals and screens of computers have it (API 0.4.244): a letter, its color and the color behind it for every cell. The mod says what the cells hold, the client draws them: a grid costs one quad in the world whatever it shows, and a change only its three bytes a cell. `<mod id>:<name>` is the id of a grid: for the operation 50 of `gui.draw`, and in place of a texture for the operations 4 and 5 of `scene.draw`. Grids are gone when the player leaves the world. Ignored on the server.

### record `grid-font`

The picture the letters are in, 256 of them in rows: letter `n` is in column `n % columns`.

- `texture: string` — Its id as `scene` has it: `computercraft:gui/term_font` is `assets/computercraft/textures/gui/term_font.png`. White letters on nothing.
- `columns: u8`
- `first: tuple<u8, u8>` — Where the letter 0 is, its left and upper edge, in pixels.
- `step: tuple<u8, u8>` — How far it is from one letter to the next, to the right and down.
- `size: tuple<u8, u8>` — The size of a letter, which is that of a cell.

### record `grid-cursor`

A letter that blinks over a cell, 8 ticks there and 8 ticks not, all of them together.

- `x: u8`
- `y: u8`
- `letter: u8`
- `color: u8`

### record `text-grid`

- `width: u32` — In cells, at most 255 each way.
- `height: u32`
- `cells: list<u8>` — Three bytes for each cell, row by row from the top: the letter, the number of its color and that of the color behind it, 0 to 15; 16 behind it is nothing, for letters on a picture.
- `palette: list<u32>` — The 16 colors, `0xRRGGBB`.
- `font: grid-font`
- `margin: tuple<f32, f32>` — Room around the cells in the colors of the cells at the edge, in pixels of the font, at most 255: to the left and the right, above and below.
- `cursor: option<grid-cursor>`

### `put: func(name: string, grid: text-grid) -> result<_, string>`

Makes a grid or replaces it. The name is one of a texture (`textures.put`) and wins over such a texture. At most 256 grids with 1048576 cells together.

### `remove: func(name: string) -> bool`

## Интерфейс `keyboard`

The whole keyboard for a menu or a window of this mod (API 0.4.244), for things that are typed on.

### `hold: func(held: bool)`

Takes the keyboard while a menu of this mod or its window is open, or gives it back. All keys but Escape go to `keyboard-handler` then and not to the game, `gui-event.key` or other mods. It is given back by itself when the menu or the window closes. Ignored on the server.

## Интерфейс `keyboard-handler`

An optional export, on the client: hears what `keyboard.hold` took (API 0.4.244). The mod's world is `keyboard-mod`.

### record `key-stroke`

- `code: s32` — The number of the key in GLFW, as mods for Minecraft know keys: 65 is A, 257 Enter. A key is where it is on an American keyboard, whatever the layout says. -1 for one GLFW has no number for.
- `letter: option<string>` — What the layout writes on it, when that is a latin letter or a digit, as the capital: for shortcuts, which go by the letter.
- `shift: bool`
- `control: bool`
- `alt: bool`

### record `dropped-file`

A file the player dropped on the window of the game.

- `name: string`
- `size: u64` — In bytes.
- `content: option<list<u8>>` — None for one that is larger than 8 MiB, or too much with those before it, or cannot be read.

### variant `keyboard-event`

- `press(key-stroke)`
- `repeat(key-stroke)` — The key is held; the system says how often.
- `release(key-stroke)`
- `text(string)` — What was typed, after the press that typed it.
- `paste(string)` — The clipboard, with the keys that paste. Their press is not told.
- `files(list<dropped-file>)`
- `lost` — The keyboard is given back or the window of the game lost it: nothing is held any more.

### `on-keyboard: func(event: keyboard-event)`

## Интерфейс `sound-streams`

Sounds a mod makes while they play (API 0.4.244): it hands over samples piece by piece. Ignored on the server.

### record `sound-stream`

- `rate: u32` — Samples a second, 1000 to 192000.
- `category: string` — The slider it goes by, as for `world.play-sound`: `record`, `block`...
- `at: option<vec3>` — None plays it at the player's ear.
- `volume: f32` — How far it carries is 16 blocks times this, at least 16; louder than 1 it is not.
- `pitch: f32` — 0.5 to 2.

### `start: func(name: string, sound: sound-stream) -> result<_, string>`

Starts a sound under a name of 1 to 64 bytes; one with this name ends at once. The game has room for 8 streams at a time, music among them: one too many is not heard. A mod has at most 64.

### `push: func(name: string, samples: list<s16>) -> bool`

Hands over samples of one channel, at most 1048576 at once. When they run out the sound waits silently for more. False when there is no such sound.

### `move: func(name: string, at: option<vec3>, volume: f32) -> bool`

Moves it and changes how loud it is.

### `finish: func(name: string) -> bool`

It ends when all it has was heard.

### `stop: func(name: string) -> bool`

It ends now.

## Интерфейс `web`

HTTP requests and websockets (API 0.4.244), for the mods the owner of the server allows them by name in `mod-web.toml`, and to the addresses the rules there allow: without a word of theirs nothing that is private, and everything else. The engine looks at the address a name leads to, not at the name, and again at every redirect. Threads of the engine do the work and the game never waits. Everything that is begun has a number, and `next` says what became of it.  Both copies of a mod have it (`background`): what one began, the other may hear of and close. On the client nobody is allowed.

### record `request`

A request.

- `url: string` — `http://` or `https://`, whose certificate is checked.
- `method: string`
- `headers: list<tuple<string, list<u8>>>` — Names and values, in their order. `host`, `connection`, `content-length` and `transfer-encoding` are the engine's.
- `body: option<list<u8>>`
- `redirects: u32` — How many redirects to follow; 0 for none.
- `timeout: u32` — Milliseconds to wait for a connection, and then for more of the answer; 0 for ever.

### record `response`

The answer to a request, unpacked if it came packed.

- `status: u16`
- `reason: string`
- `headers: list<tuple<string, list<u8>>>`
- `body: list<u8>`

### record `opened`

A websocket that is open.

- `headers: list<tuple<string, list<u8>>>`
- `most: u32` — The bytes a message may have, either way.

### record `closed`

Why a websocket is no longer open.

- `status: option<u16>`
- `reason: option<string>`

### record `message`

A message of a websocket.

- `binary: bool`
- `bytes: list<u8>`

### variant `event`

What became of something. Nothing follows any but `opened` and `message`.

- `allowed` — The rules allow the address of `check`.
- `answered(response)`
- `opened(opened)`
- `message(message)`
- `closed(closed)`
- `failed(string)` — It came to nothing: an address nobody may ask, no connection, no answer in time, too much of one, or no websocket there.

### `allowed: func() -> bool`

Whether the owner of the server allows this mod to ask the web.

### `check: func(url: string) -> result<u64, string>`

Asks whether the rules allow an address: its number. `allowed` or `failed` follows. An error when it is no address, or too much is under way.

### `ask: func(request: request) -> result<u64, string>`

Sends a request: its number. `answered` or `failed` follows.

### `open: func(`

Opens a websocket, `ws://` or `wss://`: its number. `opened` or `failed` follows, then messages and `closed`. `timeout` is that of a request.

### `say: func(socket: u64, binary: bool, bytes: list<u8>) -> result<_, string>`

Sends a message through a websocket. An error when it is not open, the message is too large, or 512 are on their way already.

### `close: func(number: u64) -> bool`

Ends something: nothing more is heard of it, not even what came already. False when it is over.

### `close-all: func()`

Ends everything, for a copy that begins anew and knows no numbers.

### `next: func() -> option<tuple<u64, event>>`

The next thing that became of something, with its number. What nobody asks for waits; past 64 MiB of it websockets are read no further.

## Интерфейс `web-handler`

An optional export beside `web` (API 0.4.244): the world `web-mod`.

### `news: func()`

Something waits for `web.next`. Called once a tick at most, and only when something came since.

## Интерфейс `pulses`

Lights running along cables, as AE2 Traffic Monitor shows what moves through a network (API 0.4.230). A mod gives the way once: the blocks it goes through and how thick the cable is in each. The engine moves the light, finds it a lane beside the others, draws it with its halo and forgets it at the end, so a light costs the mod nothing while it runs. Only our clients see them; clients of the game are told nothing.  Called on the server for the players near the way, on the client for its own player.

### enum `effect`

How a light looks.

- `plain` — A short light of one color on one of eight lanes of the cable.
- `rgb` — The colors of the rainbow, along the cable and in time.
- `fire`
- `aurora`
- `ocean`
- `twinkle`
- `synthwave`
- `heat` — From blue to red by `heat`.
- `glitch`

### record `stop`

A block of a way.

- `dimension: u32` — Its number in `run.dimensions`.
- `pos: block-pos`
- `half: f32` — Half as thick as the cable, in blocks; with 0 the light does not show in this block.
- `arms: u32` — The sides the cable goes to from its middle: 1 down, 2 up, 4 north, 8 south, 16 west, 32 east.
- `straight: bool` — The two arms are one straight piece without a core: the light shows in the middle too.
- `color: u32` — `0xRRGGBB`: the color of a light here that has none of its own.

### record `sweep`

A run over the whole way at once instead of one light, as a network that wakes: red flicker spreads from the first block, flashes green when `seconds` are over and fades. Runs from one block share their caption and flash together.

- `seconds: f32` — 1 to 60.
- `speed: f32` — Blocks a second, 0.1 to 1000.
- `skip: u32` — So many blocks from the first one another run shows already.
- `caption: list<string>` — Three lines over the first block or none: one typed letter by letter at the start, one with how much is done (`%s` is the percent), one typed at the end.

### record `run`

- `dimensions: list<identifier>` — `minecraft:overworld`; 1 to 16.
- `stops: list<stop>` — 2 to 1024. Between blocks that do not touch, and between dimensions, the light jumps.
- `color: option<u32>` — `0xRRGGBB`, or none for the colors of the stops.
- `effect: effect`
- `heat: u32` — 0 to 255, for `effect.heat`.
- `sweep: option<sweep>` — `effect` and `color` do nothing then.

### `show: func(run: run, range: f64) -> result<u32, string>`

Shows a run to the players of its dimensions who are at most `range` blocks (up to 1024) from the box around its stops there. How many were told.

### `cancel: func(dimension: identifier, pos: block-pos) -> result<_, string>`

Ends the sweeps from this block, with their captions, for all players of the dimension.

### record `spill`

Lights of this mod light up the blocks around them; not with a pack of shaders, which does that by itself (API 0.4.240).

- `strength: f32` — 0 to 2.
- `radius: f32` — Blocks, 0.5 to 8.

### record `look`

How this client shows the runs of this mod: its settings.

- `shown: bool`
- `sweeps: bool` — Sweeps show too.
- `speed: f32` — Blocks a second, 1 to 200.
- `length: f32` — Of a plain light, in blocks, 0.0625 to 0.25.
- `cable-color: bool` — Lights without a color of their own take that of the cable, else a pale blue one.
- `glow: bool`
- `spill: option<spill>`
- `jitter: u32` — A run starts up to so many ticks later, so that not all start together; 0 to 20.
- `most: u32` — Lights at once, 8 to 4096; the oldest go.

### `set-look: func(look: look)`

How this client shows the runs of this mod, until the next call. Without one: speed 24, length 0.125, the colors of the cables, glow without spill, jitter 4, at most 256. Ignored on the server.

### `sample: func(effect: effect, behind: f32, along: f32, seconds: f32, base: u32, heat: u32) -> u32`

The color of an effect, `0xAARRGGBB`, `behind` the head of the light (0 to 1) and `along` blocks along the cable after `seconds`: for a sample in a window. `base` is the color of the light.

## Интерфейс `emitters`

Emitters (API 0.4.270): what makes particles tick after tick in a shape, along the way of a projectile, over a field, around a lamp. A mod says once what an emitter is and what it goes with; every client of ours makes the particles itself, so that a hundred spells in flight cost no message for their light. Clients of the game see nothing.  An emitter is JSON: `{"shape": "trail", "particle": {"id": "magic:spark", "color": "#ff19b4"}, "density": 100, "radius": 0.1, "far": true}`. What it may have is told in the guide, «Излучатели». The same text is the same emitter, so make it once and keep it.  On the server for the players near by; on the client for its own player alone.

### record `spot`

A place where an emitter is, and how it is turned: degrees, as an entity has them.

- `at: vec3`
- `pitch: f32`
- `yaw: f32`

### enum `facing`

How an emitter on an entity is turned.

- `south` — It is not: it looks south.
- `looks` — As the entity looks.
- `flies` — The way it goes, as projectiles are turned.

### record `carried`

An emitter that goes with something.

- `emitter: string`
- `offset: vec3` — Blocks from the feet of an entity, or from the middle of a block; at most 64 each way.
- `strays: vec3` — Each tick it is up to so far from there along each axis, by chance; 0 to 16.
- `delay: u32` — Ticks before it begins, up to 72000.
- `once: bool` — It works for one tick only.
- `facing: facing`

### `puff: func(dimension: identifier, emitter: string, at: list<spot>) -> result<u32, string>`

Lets an emitter work for one tick at each of these places, up to 4096: a burst where a spell strikes. How many players were told; those who have the place loaded are.

### `with-entity: func(entity: string, name: string, emitters: list<carried>) -> result<bool, string>`

These go with an entity from now on, up to 16, in place of those said before by this mod under the same name; none of them ends it. Whoever comes to see the entity later is told too. The same again is nothing new and costs nothing, so it may be said every tick. They go with the entity, are not saved, and are forgotten when it changes its dimension or the mod stops. False when it is not there or the entity's snapshot would exceed 1 MiB.

### `at-block: func(dimension: identifier, pos: block-pos, emitters: list<carried>) -> result<bool, string>`

At a block, whatever block it is: a lamp, a brazier. Each mod owns a separate set at that position. An empty list clears that mod's set. The set disappears when the chunk unloads or the mod stops. False when the chunk is not loaded or this position's snapshot would exceed 1 MiB.

### `go: func(name: string, dimension: identifier, emitter: string, at: spot) -> result<_, string>`

One tick of an emitter that the mod moves itself, known by its name: between two calls it leaves its trail. Client only, for windows with a stage (`tachyon:stage` as the dimension) and for what only this player sees. Another emitter under the name begins anew.

### `stop: func(name: string)`

Forgets one that was moved with `go`.

## Интерфейс `catalog`

Everything the game and its mods have items and recipes for, on the client. Kinds of stacks are numbered from 0: first the ones the creative inventory lists, in its order, then those only recipes know, and last the items neither of them has. Big answers are a few long texts and lists of numbers on purpose: they cross into the mod at once, however many stacks there are. Empty on the server. Since 0.4.6.

### enum `field`

What a stack can be found by. Texts are in lower case, with `е` for `ё`.

- `name` — The name in the player's language.
- `english-name` — Also the other names mods give it.
- `id` — `minecraft:oak_planks`.
- `mod-name` — The name of the mod the item is from, its id, and what else mods want it found by (API 0.4.244).
- `tags` — Its item tags with spaces between them, `minecraft:planks minecraft:logs`.
- `tooltip` — The lines under the name, with spaces between them.
- `tabs` — The titles of the creative tabs that list it, with spaces between them.

### enum `comparison`

- `contains` — The text is somewhere in the field.
- `word-start` — The field has a word that starts like the text.
- `nearly` — The field has a word that starts like the text, but for one letter that is wrong, missing or too many, or two that are swapped. Texts of fewer than four letters must be right.

### record `catalog-size`

- `listed: u32` — The first so many stacks are in the creative inventory.
- `stacks: u32`

### record `recipe-table`

Recipes of every type and what else turns items into items, as numbers.

- `kinds: string` — The kinds of recipes, one line each: `minecraft:crafting`, `minecraft:smelting`, `minecraft:blasting`, `minecraft:smoking`, `minecraft:campfire_cooking`, `minecraft:stonecutting`, `minecraft:smithing`, `minecraft:brewing`, the types mods declare, and what the game has no recipe files for: `tachyon:fuel`, `tachyon:brewing_fuel`, `tachyon:composting`, `tachyon:anvil`, `tachyon:grindstone`. Since 0.4.7 also where items come from: `tachyon:ores`, `tachyon:digging`, `tachyon:hunting`, `tachyon:finding`, `tachyon:trading`, and what mods write about them, `tachyon:info`; see `recipe-details`.
- `stations: string` — Where each kind is made, a line per kind: item ids with spaces between them.
- `ids: string` — The ids, one line per recipe. What has no file has an id of `tachyon`.
- `groups: list<u32>` — The groups of stacks that stand for one another, one after the other: how many stacks there are, then their numbers.
- `tags: string` — The tag behind each group, one line per group; an empty line when a recipe lists its items itself.
- `recipes: list<u32>` — One recipe after the other: - how many numbers follow; - the line of its kind, counted from 0; - the width and the height of its pattern, 0 and 0 without one; - the ticks it takes, 0 at once; - the bits of an `f32`: the experience of cooking, the chance of composting; - how many inputs and how many outputs; - for each input, the group and the count. The group counts from 1, 0 is an empty cell of a pattern; - for each output, the same.  Smithing has the template, the base and the addition as inputs, brewing the bottle and the reagent, anvils the two slots in their order. When a group of an input and one of an output have the same length, their stacks go together in pairs.

### `version: func() -> u32`

Changes when the numbers mean something else: a new world, another language, the first time the catalogue is ready. 0 while there is none. `gui-event.catalog-ready` tells.

### `size: func() -> catalog-size`

How many stacks there are. The `listed` ones are what the search tab of the creative inventory finds, every potion and every level of every enchanted book among them, but for what mods hide in their files for the catalogue: with `get` a mod goes through all of them.

### `lines: func(field: field) -> string`

A field of every stack, one line each.

### `names: func() -> string`

The names as the game writes them, one line each.

### `mods: func() -> list<tuple<string, string>>`

The mods the items are from: the namespace of their ids and the name.

### `numbers: func() -> list<u32>`

Three numbers for each stack: the item (stacks of the same item have the same), how many fit one slot, the rarity from 0 to 3.

### `find: func(field: field, text: string, comparison: comparison) -> list<u32>`

The stacks whose field matches a text, one bit each, the lowest bit of the first number first. Faster than a search in the mod.

### `get: func(number: u32) -> option<item-stack>`

One stack with its components.

### `number-of: func(stack: item-stack) -> option<u32>`

The number of a stack. Without one like it, that of its item.

### `recipes: func() -> recipe-table`

### record `recipe-details`

What `recipe-table` has no numbers for. Since 0.4.7.

- `kinds: string` — What each kind is called in the player's language, a line per kind. Empty when neither a machine nor a file of a mod says it, as for the game's own.
- `notes: string` — A line per recipe, empty for most. Line breaks are written `\n`, as two characters. The text of `tachyon:info`; the block or the mob of `tachyon:digging` and `tachyon:hunting`; the id of the loot table of `tachyon:finding`; the villager and their level of `tachyon:trading`. `tachyon:ores` has the lowest and the highest block and between which heights most of it is, four numbers (two when it is the same everywhere), and after a line break the biomes, when it is only in a few.
- `outputs: list<u32>` — Four numbers for each output of each recipe, in their order: the bits of an `f32`, how likely it is without enchantments; the least and the most there are then; and what it needs: 1 the player has to kill the mob, 2 silk touch, 4 shears, 8 a block in a certain state (a grown crop), 16 something else.

### record `view-slot`

- `slot: u32` — Its number in the menu.
- `x: s32`
- `y: s32`

### record `view-bar`

- `x: s32`
- `y: s32`
- `width: s32`
- `height: s32`
- `color: u32` — `0xRRGGBB`.
- `toward: u32` — Where it grows to: 0 right, 1 left, 2 up, 3 down.

### record `kind-view`

Where the menu of a mod's machine has what a kind of recipes needs.

- `kind: u32` — The line of the kind, counted from 0.
- `menu: string` — `gui.layout.menu` while it is open.
- `inputs: list<view-slot>`
- `outputs: list<view-slot>`
- `progress: option<view-bar>` — The first bar that fills up to another value of the machine: the progress.

### `details: func() -> recipe-details`

More about the recipes of `recipes`. Since 0.4.7.

### `views: func() -> list<kind-view>`

The kinds machines of mods make (`recipes` in `mod.toml`) and where. Since 0.4.7.

### `kind-icons: func() -> list<list<u32>>`

What stands on the tab of each kind, in the order of `recipe-table.kinds` (API 0.4.244): numbers of groups, counted as in `recipe-table.recipes`, from `icon` of `kinds` in `assets/<mod>/catalog/*.json`; 0 for items that are not there. The first is drawn whole; the second, when there is one, over it half as large, its corner 9 pixels right and down of that of the first. Empty for a kind that names none: its first station stands there.

### record `recipe-fluid`

An input or an output of a recipe that is a fluid. Its group is the fluid's bucket, or an empty bucket when it has none, and its count thousandths of a bucket. Since 0.4.30.

- `recipe: u32` — The recipe, counted from 0 in `recipe-table.recipes`.
- `place: u32` — Among its inputs and then its outputs, counted from 0.
- `fluid: identifier`
- `name: string` — In the player's language. A fluid with data has the name its data gives it (API 0.4.182), that of the potion in it.

### `recipe-fluids: func() -> list<recipe-fluid>`

The fluids of the recipes, in their order. Since 0.4.30.

### record `recipe-fluid-look`

How a fluid of `recipe-fluids` looks (API 0.4.182).

- `data: string` — Its data, an SNBT compound of components, as a recipe file or a code recipe gives it; empty for a fluid without. A fluid with data has a bucket with the components of its data the fluid names in `components` of `[[fluids]]`, a group of its own.
- `color: u32` — `0xRRGGBB`: the colour of the fluid, or the one its data gives it, that of the potion in it.

### `recipe-fluid-looks: func() -> list<recipe-fluid-look>`

How the fluids of `recipe-fluids` look, in the same order (API 0.4.182).

### record `recipe-fluid-kind`

A fluid with its name and its look (API 0.4.244).

- `fluid: identifier`
- `name: string` — In the player's language, as `recipe-fluid.name`.
- `look: recipe-fluid-look`

### `recipe-fluid-others: func() -> list<tuple<u32, recipe-fluid-kind>>`

The other fluids of a recipe that takes any of several, a tag for the most part: the number of the fluid in `recipe-fluids`, counted from 0, and one that may stand in its place, in their order (API 0.4.244). `recipe-fluids` has the first of them. The operation 59 of `gui` draws all in turn.

### `listed-fluids: func() -> list<recipe-fluid-kind>`

The fluids a list of everything shows beside the stacks (API 0.4.244): every one of the game and of the mods in the order of `networks.fluids`, then those of `set-listed-fluids`. The operation 59 of `gui` draws them too: the first of them has the number after the last of `recipe-fluids`.

### `set-listed-fluids: func(fluids: list<string>) -> result<_, string>`

More fluids for `listed-fluids`, in place of those this mod gave before (API 0.4.244): fluids with data, each its id and its data right after it, as in `terminals.thing`, say every potion of a fluid that is any of them. One without data and one nobody declared are left out. At most 4096 a mod. The catalogue is built again as after `set-recipes`, once for both when they come in one call, and they stay as long.

### `set-listed-stacks: func(stacks: list<item-stack>) -> result<_, string>`

More stacks for the list of everything, in place of those this mod gave before (API 0.4.244): such as no tab has, say what is only data in the world, with a name and a look of its own. They come after the stacks of the tabs and are among the `listed`; one that is there already does not come again. At most 4096 a mod. The catalogue is built again as after `set-recipes`, once for both when they come in one call, and they stay as long.

### `vessels: func() -> list<u32>`

The numbers of the `listed` stacks that hold a fluid or may take one (API 0.4.244): buckets and bottles of fluids, the empty ones, potions, items with `[items.fluid]`. `items.fluid-named` says which and how much.

### `colors: func() -> list<u32>`

The main colours of each stack's picture in menus, two numbers per stack: the colour most of it has and the next one, `0xRRGGBB` with `0x1000000` added. A colour that is not there (a second one under a fifth of the picture, a stack without a picture) is 0. Empty until the client has drawn them all, which takes a moment after `catalog-ready`. Since 0.4.66.

### record `look-spot`

A place on a recipe, from its top left corner. Since 0.4.66.

- `x: s32`
- `y: s32`

### record `look-label`

A text a recipe viewer writes on a recipe, with what it knows of the recipe put in: `{seconds}` and `{ticks}` it takes, `{amount}` (the experience of cooking, the chance of composting: the `f32` of `recipe-table`) and `{note}` (its line of `recipe-details.notes`). Since 0.4.66.

- `x: s32`
- `y: s32`
- `color: u32` — `0xAARRGGBB`.
- `flags: u32` — As those of the operation 4 of `gui.draw`: 1 a shadow, 2 x is the middle, 4 x is the right edge.
- `widest: u32` — A text wider than this ends with three dots; 0 is no limit.
- `text: string`

### record `look-area`

A place of a recipe that shows lines while the mouse is on it. Since 0.4.66.

- `x: s32`
- `y: s32`
- `width: s32`
- `height: s32`
- `tooltip: string`

### record `look-progress`

A GUI sprite that fills up over the ticks the recipe takes (two seconds when it takes none), as the operation 14 of `gui.draw`. Since 0.4.66.

- `x: s32`
- `y: s32`
- `width: s32`
- `height: s32`
- `flags: u32` — 0 from left to right, 1 from the top down, 2 disappears from the top down, 3 from the bottom up (API 0.4.226).
- `sprite: string` — `minecraft:container/furnace/burn_progress`.

### record `kind-look`

How recipe viewers draw every recipe of a kind, in place of their own way: the recipe category of a mod. Since 0.4.66.

- `kind: string` — The kind, a line of `recipe-table.kinds`: `mymod:grinding`.
- `width: s32` — The size of one recipe, from 1 by 1 to 262 by 200 (API 0.4.264). API 0.4.231 allowed 240 by 200, and earlier versions allowed 160 by 120.
- `height: s32`
- `ops: list<u32>` — What is under the items: operations of `gui.draw` from the top left corner of the recipe and their texts. Without areas, buttons, fields, maps and the operations 18 and 19, items and groups only with area 0, every clip closed again. At most 4096 numbers and 16 KiB of text.
- `text: string`
- `inputs: list<look-spot>` — The top left corners of the slots of the inputs and the outputs, in the order of the recipe's. The viewer draws a slot there and the item in it; an input or output without a place is not shown.
- `outputs: list<look-spot>`
- `progress: option<look-progress>`
- `labels: list<look-label>`
- `areas: list<look-area>`

### record `recipe-look`

More to draw over one recipe of a kind with a look, after it: the energy it takes, say. The same rules as for `kind-look`. Since 0.4.66.

- `recipe: string` — Its line of `recipe-table.ids`.
- `ops: list<u32>`
- `text: string`
- `labels: list<look-label>`
- `areas: list<look-area>`

### `set-kind-look: func(look: kind-look) -> result<_, string>`

Gives a kind of recipes a look, or another one. Works while the mod runs, also over worlds; a kind that two mods give a look has that of the one that gave it last. At most 256 kinds a mod. Fails, and changes nothing, when the look breaks the rules. Since 0.4.66.

### `remove-kind-look: func(kind: string)`

Takes this mod's look of a kind away. Since 0.4.66.

### `set-recipe-look: func(look: recipe-look) -> result<_, string>`

Draws more over a recipe. At most 4096 recipes a mod. Since 0.4.66.

### `remove-recipe-look: func(recipe: string)`

### record `layout-slot`

A slot of a `recipe-layout` (API 0.4.244).

- `x: f32` — Its top left corner, from that of the recipe.
- `y: f32`
- `tooltip: string` — Lines under those of what is in it; empty without.
- `bare: bool` — What is in it stands on the page by itself: no slot is drawn under it.

### record `recipe-layout`

Where the slots of recipes stand, in place of those of the `kind-look` (API 0.4.244): one layout for all recipes of a kind with the same number of inputs and outputs, or one for a single recipe. For machines whose recipes make one thing or twelve. An input or output with nothing in it has no slot.

- `kind: string` — A kind with a look.
- `recipe: string` — The only recipe it is for, its line of `recipe-table.ids`; empty for all of the kind with as many inputs and outputs as there are slots here, empty cells of a pattern counted, and `columns`.
- `columns: u32` — The width of their pattern; 0 without one.
- `inputs: list<layout-slot>`
- `outputs: list<layout-slot>`
- `scale: f32` — How large the slots of the inputs are, with what is in them: from 0.1 to 1, the 18 pixels of a slot.
- `ops: list<u32>` — More to draw under the slots, after the `ops` of the look and by the same rules: the arrow, where it goes with the slots.
- `text: string` — The texts of `ops` and `unsure`.
- `unsure: list<u32>` — What an output that is not sure has under it in place of a slot, from the corner of the slot and by the same rules; empty for a slot as the others have.
- `chance: string` — The line under the tooltip of such an output, its chance in whole percent in place of the first `%s`, rounded down and `<1` below one; empty for the viewer's own line.

### `set-recipe-layouts: func(layouts: list<recipe-layout>) -> result<_, string>`

Gives recipes their layouts, in place of all this mod gave before; at most 4096. Works while the mod runs, also over worlds, and grows `looks-version`. Fails, and changes nothing, when one breaks the rules. (API 0.4.244) Slot coordinates can reach 262 pixels (API 0.4.264).

### record `tag-part`

So many items of a tag (API 0.4.179).

- `tag: identifier` — An item tag, without `#`.
- `count: u32`

### record `fluid-part`

So much of a fluid (API 0.4.179).

- `fluid: identifier` — A fluid with data is its id and its data right after it (API 0.4.182), as in `terminals.thing`. Several that stand for one another are one a line, and take turns as the stacks of a group (API 0.4.244).
- `amount: u32` — Thousandths of a bucket.

### variant `recipe-part`

An input or an output of a recipe a mod gives the catalogue (API 0.4.179).

- `empty` — Nothing: an empty cell of a pattern.
- `stacks(list<item-stack>)` — Stacks that stand for one another, each with its components and its count.
- `tag(tag-part)` — The items of a tag.
- `fluid(fluid-part)` — A fluid, shown as its bucket as the fluids of recipe files are: it is in `recipe-fluids`.
- `entity(identifier)` — An entity, shown as its spawn egg; one without an egg leaves its place empty, and its name goes to the note.

### record `code-recipe`

A recipe a mod gives the catalogue from its code, for what no recipe file says in a way the catalogue reads: casting, alloys, melting a mob, building a tool of parts (API 0.4.179).

- `id: string` — Unique among this mod's: `tconstruct:casting/gold_ingot`. Its line in `recipe-table.ids`.
- `kind: identifier` — Its kind, a line of `recipe-table.kinds`: one of the mod's (`tconstruct:casting`) or of the game. A file `assets/<mod>/catalog/*.json` names it and its blocks (`kinds`).
- `inputs: list<recipe-part>`
- `outputs: list<recipe-part>`
- `chances: list<f32>` — How likely each output is, from 0 to 1, in their order; outputs past the end are sure.
- `width: u32` — Columns of a pattern of the inputs, row by row; 0 without one. At most 9.
- `ticks: u32` — Ticks it takes; 0 at once.
- `amount: f32` — The `f32` of `recipe-table`: the experience of cooking, a chance; 0 without.
- `note: string` — What `recipe-details.notes` says of it: a translation key or the text itself; empty without.

### `set-recipes: func(recipes: list<code-recipe>) -> result<_, string>`

Replaces the recipes this mod gives the catalogue, at most 16384, with at most 128 inputs and 128 outputs each (API 0.4.231), 64 before. The catalogue is built again in the background, and `catalog-ready` tells when it is there; until then the numbers are those of the last one. The recipes stay while the mod runs, also over worlds. Refused as a whole when one breaks the rules. (API 0.4.179) A recipe with the id of a recipe file takes the place of what the catalogue read of the file. (API 0.4.191) Those of `put-recipes` come first and count among the 16384. (API 0.4.244)

### `put-recipes: func(first: u32, recipes: list<code-recipe>) -> result<_, string>`

Puts recipes aside for the next `set-recipes`, which gives them all at once, and says nothing to the catalogue itself. All recipes of a big mod in one call are copied for longer than a frame; a hundred a tick are not felt. `first` is how many are put aside already: 0 begins anew and forgets what was there. A piece that breaks the rules or has another `first` is refused, and nothing is put aside any more. (API 0.4.244)

### `kind-looks: func() -> list<kind-look>`

The looks of all mods, one per kind and recipe, for recipe viewers. Since 0.4.66.

### `recipe-looks: func() -> list<recipe-look>`

### `recipe-layouts: func() -> list<recipe-layout>`

The layouts of all mods (API 0.4.244). Of two that fit a recipe the one for it alone goes first, then the later one.

### `looks-version: func() -> u32`

Grows whenever a look comes, changes or goes, so a viewer knows when to read them again. Since 0.4.66.

## Интерфейс `gui`

Drawing over the game's menus and in windows of the mod's own. What a mod draws stays until it draws something else, and the client answers hovering by itself, so a mod only runs when something happens. Positions are GUI pixels from the top left corner. Ignored on the server. Since 0.4.6.

### record `rect`

- `x: s32`
- `y: s32`
- `width: s32`
- `height: s32`

### record `layout`

What is on the screen.

- `width: s32`
- `height: s32`
- `menu: option<string>` — The open menu: `minecraft:inventory`, `minecraft:generic_9x3`, `minecraft:crafting`, ..., or `tachyon:creative`.
- `window: option<rect>` — Where its window is.
- `taken: list<rect>` — What else of the game is next to the window: the recipe book, effects, and the column of buttons (`toolbar`) of a machine's menu (API 0.4.230).
- `language: string` — `en_us`, `ru_ru`, ...

### enum `layer`

- `hud` — Over the game, also without a menu. Hidden while chat is open and on the F3 screen, but for what `keep-hud` keeps there (API 0.4.229). Its areas (10) are for the mouse while a screen is open over it (API 0.4.244): the chat, a menu, the pause screen, whichever. A click there comes as `mouse-down` with the area, and the screen gets it too, whatever the mod answers. In the chat and over a menu of the game they light up and tell their tooltips; what covers them there has the mouse for itself.
- `menu` — Over the open menu.
- `window` — This mod's window (`open-window`), over everything else.

### `draw: func(layer: layer, ops: list<u32>, text: string) -> result<_, string>`

Replaces what this mod shows on a layer. `ops` are drawing operations one after the other, a code and its numbers. Texts are given by their first byte in `text` and their length in bytes; `§` formatting codes work. Colors are `0xAARRGGBB`. Signed numbers are given as their bits.  - 1 fill: x, y, width, height, color - 2 gradient: x, y, width, height, top color, bottom color - 3 outline: x, y, width, height, color - 4 text: x, y, color, flags, widest, text, length. Flags: 1 a shadow, 2 x is the middle, 4 x is the right edge, 8 the letters of `minecraft:uniform` (API 0.4.232), 16 the runes of the enchanting table, `minecraft:alt` (API 0.4.232). A text wider than `widest` ends with three dots; 0 is no limit. The codes of the game work in every text of a layer (`§9`, `§l`, `§r`), and `§x` with six digits after a `§` each is a color of any kind: `§x§5§5§9§e§f§f` (API 0.4.260). - 5 sprite: x, y, width, height, color, text, length. The text is the id of a GUI sprite, `minecraft:widget/button`. - 6 item: x, y, stack, count, flags, area. The stack is a number of `catalog`. Counts above 1 are written on it. An area above 0 can be hovered and clicked: it shows the item's tooltip with the lines of mods. Flags: 1 a red background, 2 half hidden, 4 no tooltip, 16 it does not light up under the mouse as a slot does (API 0.4.232); 32 it lights up evenly there, half white over all of it, as lists of many mods have it (API 0.4.260). - 7 group: x, y, group, count, flags, area. Like 6, with the stacks of a group of `catalog.recipe-table` (counted from 1) in turn, one each second. All groups change together, and none does while Shift is held. - 8 clip: x, y, width, height. What follows shows only there, until - 9 unclip. - 10 area: x, y, width, height, area, flags. Something to hover and click without a look of its own. Flags: 1 lights up under the mouse; 2 takes stacks a recipe viewer drags onto it (`drop-stack`, since 0.4.62); 4 a click or a turn of the wheel the mod does not take goes to the slot of the menu under it, which other mods still see under the mouse, and the tooltip of the slot does not show (API 0.4.244); 8 the text fields drawn before it get no clicks there, as under a list or a menu that lies over them (API 0.4.244); 1 and 16 it lights up with the pictures a slot has (API 0.4.260), without 16 evenly. - 11 tooltip: text, length. Lines for the operation 6, 7, 10 or 12 before it, under those of the item. - 12 button: x, y, width, height, area, flags, text, length. Flags: 1 cannot be pressed, 2 looks hovered. - 13 field: x, y, width, height, field, text, length. A text field; the text is shown while it is empty. - 14 progress: x, y, width, height, flags, ticks, text, length. A sprite that appears over so many ticks, again and again. Flags: 0 from left to right, 1 from the top down, 2 disappears from the top down, 3 from the bottom up (API 0.4.226). - 15 texture: x, y, width, height, u, v, texture width, texture height, text, length. A part of a texture, `minecraft:textures/gui/container/furnace.png`. - 16 map: x, y, width, height, map. A map of `maps.set-sheet` that the player can move and zoom; only in a window. Since 0.4.14. - 17 tinted texture: x, y, width, height, color, hovered color, flags, text, length. A whole texture times a color, another one while the mouse is on the area before it (0 for the same). Flags: 1 smooth; 2 (API 0.4.244) it turns the colors behind it around, as the crosshair of the game does. Since 0.4.15. - 18 move: x, y. The places of what follows move by so much more, until another 18 moves them back. Since 0.4.66. - 19 texts from: byte. The texts of what follows are counted from this byte of `text`, not from its start. Since 0.4.66. With these two a recipe viewer puts the operations of a `catalog.kind-look` among its own as they are. - 20 own stack: x, y, stack, flags, area, text, length (API 0.4.121). A stack of this mod's `set-stacks`, counted from 0, with all its components; the text is written where 6 writes the count, and an empty one writes nothing. Flags: 1, 2, 4, 16 and 32 as for 6; 8 writes the text small, as terminals write amounts (`1.2k`). The tooltip is the whole of the stack's, with the lines of mods, and those of an 11 after it. Not in looks of `catalog`. On the layer `hud` it shows what a player wears or carries over the hotbar, as a hotbar slot shows it: the text is the count, and the bar of the damage is there. - 21 game map: x, y, size, map, flags (API 0.4.179). A map of the game by its number, the `map_id` of a filled map, as the map in the hand shows it: `size` pixels a side, with the markers of players, banners and structures turned as on it, without the names of banners; flag 1 leaves the markers out. A map the client has not been sent draws nothing. On any layer, as a minimap in the HUD too; not in looks of `catalog`. - 22 scaled text: x, y, color, flags, widest, scale, text, length (API 0.4.190). As 4, with letters `scale` thousandths as large, from 100 to 4000: 778 writes the small text of the panels of Tinkers' Construct. `widest` counts the pixels as drawn. - 23 keys: mask, want (API 0.4.191). What follows, until a 24, is there (drawn, hovered and clicked) only while of the keys in `mask` (1 Shift, 2 Control, 4 Alt) those in `want` are held and the others not. The client follows the keys every frame. Groups nest, and those left open close at the end; clips (8, 9) work inside hidden ones, fields and maps (13, 16) do not look at the keys. - 24 end of keys (API 0.4.191). - 25 under (API 0.4.191). What follows, until a 26, is drawn on the layer `menu` after the picture of the menu but under its slots and their items, and on the layer `hud` under the hotbar of the game but over its crosshair (API 0.4.251, before as the rest); on other layers as the rest. - 26 end of under (API 0.4.191). - 27 big item: x, y, size, stack, flags (API 0.4.191). A stack `size` pixels a side, 1 to 512: of `catalog` as for 6, or with flag 1 of this mod's `set-stacks` as for 20; no count and no tooltip. - 28 tinted part of a texture: x, y, width, height, u, v, texture width, texture height, color, text, length (API 0.4.191). As 15, times the color: its alpha makes it see-through. - 29 fluid: x, y, width, height, color, text, length (API 0.4.194). The still picture of a fluid, by its id in the text, `minecraft:lava`, over the place in tiles of 16 from its lower left corner, as tanks in menus draw it; times the color, white for the fluid's own. A fluid nobody knows draws nothing. - 30 fine fill: x, y of one corner, x, y of the other, color (API 0.4.215). The places are the bits of `f32`, in parts of GUI pixels: the lines half a pixel thick of Jade. - 31 fine sprite: x, y, width, height, sprite width, sprite height, u, v, part width, part height, color, text, length (API 0.4.215). The part `u, v` to `u + part width, v + part height` of a GUI sprite, seen as `sprite width × sprite height` units, over the place, times the color; all numbers but the color are the bits of `f32`. A sprite with `tile` or `nine_slice` scaling is drawn whole at its size and cut to the place. Jade's progress bars. - 32 colored button: x, y, width, height, area, flags, color, hover color, disabled color, text color, text, length (API 0.4.227). A flat filled button whose colour changes while hovered or disabled, with centred shadowed text. Flags: 1 cannot be pressed, 2 looks hovered. - 33 plain field: x, y, width, height, field, text, length (API 0.4.227). As 13, without the border and background box of a text field. - 34 two sprites: x, y, width, height, color, hovered color, text, length, hovered text, length (API 0.4.227). A sprite as 5, and another one in another color while the mouse is on the area before it (6, 7, 10, 12 or 32); without a second text the same sprite in the other color. - 35 label: x, y, width, height, middle, color, text, length (API 0.4.227). A text with a shadow in the middle of the height, as labels of buttons are: around `middle`, but inside its place, and running to and fro when it is wider. - 36 two parts of a texture: x, y, width, height, u, v, texture width, texture height, color, dx, dy, hovered u, hovered v, hovered color, text, length (API 0.4.230). As 28, and while the mouse is on the area before it (6, 7, 10, 12 or 32) another part of the same size in another color, moved by `dx` and `dy`: the buttons of the original mods that sink as they light up. - 42 tooltip: flags, text, length (API 0.4.229). As 11, and says how the tooltip shows. Flags: 1 it stands under or over the item, area or button before it and clear of it, as the tooltip of a button of the game (`MenuTooltipPositioner`), not beside the mouse; 2 it shows while the mouse carries a stack too. After a 6, 7 or 20 this holds for the whole tooltip of the item, and an empty text adds no lines to it. - 43 colored field: x, y, width, height, field, color, text, length (API 0.4.229). As 33, with its text in this color (`EditBox.setTextColor`), for a search field that is painted on the picture of a window: the text starts at `x`, `y` itself. - 44 turn: x, y, degrees, scale, degrees a second, from tick, over ticks, degrees at first, scale at first (API 0.4.232). What follows, until a 45, counts its places from the point `x, y` and is drawn about it, turned clockwise and `scale` times as large (0 to 64): `translate`, `mulPose` and `scale` of a pose stack. The client moves it in every frame: it turns on by so many degrees a second, and over so many ticks from the tick with this number (`event.tick`) on it comes evenly from the degrees and the scale at first; 0 ticks, and it is there at once. What is hovered and clicked moves with it. All numbers but the tick are the bits of `f32`. Groups nest, so the things on a wheel stay upright, and those left open close at the end; a 18 inside counts until the 45. No fields and maps (13, 16, 33, 43, 64, 67, 72) inside, and clips (8) only where nothing is turned: put the clip around. - 45 end of turn (API 0.4.232). - 46 tint: color (API 0.4.232). What follows, until a 47, is drawn times the color, items too: grey and half see-through what a table would make. Groups nest, and those left open close at the end. - 47 end of tint (API 0.4.232). - 48 at the mouse: area, x, y, width, height (API 0.4.232). What follows, until a 49, is drawn only while the mouse is on the area with this number (0: while the layer can be clicked), and counts its places from the mouse, moved by `x, y`: a tooltip of the mod's own, with pictures, that the client moves with the mouse in every frame. A box `width × height` large stays on the screen as tooltips do: it goes to the other side of the mouse at the right edge and up from the lower one; 0 and 0 lets it leave. It is drawn in its turn, so put it last. Nothing in it can be hovered: no areas, buttons, fields and maps (10, 12, 13, 16, 32, 33, 43, 64, 67, 72). Not in a group of 44, and not in looks of `catalog`. It does not close by itself, and what is opened inside closes before the 49. - 49 end of what is at the mouse (API 0.4.232). - 50 comes in: from tick, over ticks, x, y, power, alpha at first (API 0.4.244). What follows, until a 51, comes to its place from `x, y` beside it within so many ticks from the tick with this number (`event.tick`), and from `alpha at first` (0 to 1) of its colors to all of them. The client moves it in every frame. The way left goes with that power (1 to 8) of the time left: 1 evenly, 3 fast at first and slowly in the end; the alpha goes evenly. The first tick and the power are whole numbers, the others the bits of `f32`. The mouse finds what is in it at its place from the first. Groups nest. - 51 end of what comes in (API 0.4.244). - 52 quadrangle: x and y of four corners one after another around it, then a color for each (API 0.4.244). Places are the bits of `f32`. The colors go into one another; it is drawn as two triangles that meet between the first corner and the third. Rings, arrows and slanted bars are made of these. - 53 block: x, y, edge, pitch, yaw, text (API 0.4.244). The block with the state of the text, `minecraft:piston[facing=down]`, as it stands in the world, with the parts of its machine's look at rest, its middle at `x, y`, a block `edge` pixels long (1 to 512), turned by `yaw` and then by `pitch` degrees and lit as an item in a slot: `30, 225` shows it as a slot does, the player's own pitch and yaw + 180 as the player sees it. All five are the bits of `f32`. The client makes the picture once for each state, size and turn, for the frame after the first that wants it. - 54 text grid: x, y, width, height, id, length (API 0.4.244). A grid of `text-grids` with its margin, stretched to the area: a grid is as large as its cells and margins in pixels of its font. The cursor blinks by itself. A grid that is not there draws nothing. - 55 creature: x, y, width, height, size, offset, above, below, entity (API 0.4.244). A creature the client knows, by its `network-id`, as the player stands in the inventory: as it is now, in the middle of the box and cut to it, `size` pixels a block, `offset` blocks lower, turned to the mouse. Its eyes follow the mouse up and down only from `above` to `below` pixels off the middle; 0 and 0 are no limit. Size, offset, above and below are the bits of `f32`. One in a frame, the last on the layer in front; a creature that is not there draws nothing. Not in a group of 44 or 48, and not in looks of `catalog`. - 56 block of the world: x, y, width, height, edge, pitch, yaw, facing, block x, y, z (API 0.4.244). The block at a place the client knows, also one of a living body by its place in the level, as it is now, with the parts of its machine's look moving on as they do in the world: its middle in the middle of the box, cut to it, sized and turned as by 53. What turns to the viewer (`stands = "viewer"`) looks to `facing` degrees about y from the south, 90 for the east. What code says of parts (`look-parts`) does not show. Edge, pitch, yaw and facing are the bits of `f32`. One in a frame, of these and of 55; not where 55 may not be. - 57 block with models: x, y, edge, pitch, yaw, text, how many, and for each of them x, y, z, turn x, y, z, w, text (API 0.4.244). As 53, and in the same picture models listed in `part_models` that stand with it: a flag, a lid. The middle of a model is `x, y, z` blocks from the lower north-west corner of the block, at most 16 each way, and it is turned about that by a quaternion of the length 1. At most 16 of them; one that is not listed draws nothing. A model that a part of the block's look has too stands instead of that part. All but the texts and the count are the bits of `f32`. - 58 thing: x, y, size, text (API 0.4.244). A stack that need not be in the catalogue, its middle at `x, y`, `size` pixels a side, 1 to 512: the text is its id and after it the `components` of `item-stack`, `minecraft:clock{"minecraft:item_model":"create:page/press"}`. Its look may move, as `tachyon:turn` does: the client draws it anew in every frame then. The three numbers are the bits of `f32`. No tooltip. Several, one a line, take turns as the stacks of a group. - 59 fluid of a recipe: x, y, fluid, flags, area (API 0.4.244). The fluid with this number in `catalog.recipe-fluids`, counted from 0, as itself and not as its bucket: its still picture in its color over the 16 × 16 pixels of a slot, and where the recipe takes any of several, each of them in turn, as the stacks of a group. It is pointed at, clicked and has a tooltip as an item (6): its name, and for a potion what it does; a 11 or a 42 after it adds to that. Flags: 1, 2, 4 and 16 as for 6. Numbers after those of `recipe-fluids` are the ones of `catalog.listed-fluids`. Not in looks of `catalog`. - 60 stage: x, y, width, height (API 0.4.244). The stage of `stages` as it is looked at now, its middle in the middle of the area; what is not there is seen through. Only one a frame, on the layer `window`, and it shows from the frame after the first with it. - 61 blur (API 0.4.244): all that was drawn before it, the world too, is blurred as behind the menus of the game, as much as the player has set. Only the first in a frame. Not in looks of `catalog`. - 62 lights: x, y, z, x, y, z (API 0.4.244). The directions from a block to the two lights on the blocks that follow (53, 57, 66), x right, y up, z to the viewer, in place of those of a slot; six zeros give these back, and a look of `catalog` does so before its end. The bits of `f32`. Things (58) have lights of their own (`tachyon:lit`). - 63 shown tooltip: first, count, turn, x, y (API 0.4.244): the whole tooltip of one of `count` stacks (at most 64) of this mod's `set-stacks` from `first` on, as if the mouse were at `x, y`, so over a hotbar too. Only a stack with more to say than its name has one, or (API 0.4.259) one a mod draws in (`keys.draw-in-tooltip`). With `n` such stacks it is that of the stack `first + turn % n`, or none if that one has only a name. Not in looks of `catalog`. - 64 soft field: x, y, width, height, field, color, text, length (API 0.4.244). As 43, drawn as the fields of DragonLib are: without a shadow and half a pixel higher, the cursor a line of eleven pixels wherever it is, marked text under a clear blue. Its hint, the text, is grey whatever the color. - 65 widen: x, y, times (API 0.4.244). As 44, until a 45, but what follows is only so many times as wide (more than 0, up to 64), and as high as ever: a line squeezed into its room. The bits of `f32`. - 66 things: x, y, edge, pitch, yaw, how many, and for each of them x, y, z, turn x, y, z, w, scale, text (API 0.4.244). Stacks as they hang in a frame (the place `fixed` of their models) together in one picture whose middle is at `x, y`, sized and turned as by 53, under the lights of 62. The middle of a stack is `x, y, z` blocks from that of the picture, at most 64 each way, it is turned about that by a quaternion of the length 1 and is `scale` times as large, 0 to 64. The text is that of 58. At most 64 of them; one the client does not know is left out, and what moves by a clock stands still. All but the texts and the count are the bits of `f32`. - 67 field of several lines: x, y, width, height, field, color, text, length (API 0.4.245). As 43, for a longer text: it wraps at the width, Enter starts a new line, Up and Down go from line to line, and the wheel scrolls it while it is longer than the area, with a thin bar at the right edge, for which six pixels are always left free. Lines are nine pixels high. Enter with Control or Alt types nothing and comes only as `gui-event.key`. The text of the field (`set-field`, `field-value`, `gui-event.typed`) has its line breaks as `\n` then; drawn by another operation it is a line without them. - 68 glowing part of a texture: x, y, width, height, u, v, texture width, texture height, color, text, length (API 0.4.248). As 28, but its color, by its alpha, is added to what is under it, as with `glBlendFunc(GL_SRC_ALPHA, GL_ONE)`: sparks and lights brighten what they fly over. - 69 passes: id (API 0.4.251). What follows, until a 70, goes over in every frame of a tick from what stood in the group with the same number when the mod drew in a tick before: the colors of 1, 2, 3, 4, 28, 30, 46 and 52, their places and those of 8, and the point, the angle and the sizes of 44 and 65, when they do not come from somewhere by themselves. Places in whole pixels stay so. A mod says only what is there at the end of the tick. Both groups have the same operations in the same order, or else the new one is there at once; so is what no list before had. One such group is not inside another, others may begin and end in it: a 46 alone in it fades all until the 47. Not in looks of `catalog`. - 70 end of what passes (API 0.4.251). - 71 stage before: x, y, width, height (API 0.4.251). The stage of `stages` there was before this one was opened, as the window showed it last, over the area; nothing without one. It is kept while it is drawn, but for a few frames, so one scene can leave while the next comes. Not in looks of `catalog`. - 72 scaled field: x, y, width, height, field, color, scale, text, length (API 0.4.260). As 43, with letters `scale` times as large, 0.1 to 8, the bits of `f32`: the text starts at `x` as before and shrinks to the middle of its line, and as much more of it fits. Not where 43 may not be. - 73 creature type: x, y, width, height, text, length (API 0.4.270). Preview an entity by its type identifier, for example `minecraft:zombie`, using a fresh model posed toward the mouse and fitted to the box. One preview per frame, shared with 55 and 56. The type must exist on the client; it need not have an entity in the world. Not where 55 may not be.  At most 65536 numbers and 1 MiB of text. Fails, and changes nothing, when the numbers make no sense.

### `set-stacks: func(stacks: list<item-stack>) -> result<_, string>`

Replaces this mod's own stacks for the operation 20 of `draw` (API 0.4.121): stacks with all their components, as a terminal shows what its network holds; their counts do not matter. At most 4096; an empty list takes them away. A stack of an item the client does not know draws nothing. They show at once and stay when the catalogue is built anew (API 0.4.237; before, a call earlier than the first `catalog-ready` of a world showed nothing, and each new catalogue took them away); until the first catalogue the stack under the mouse has no number. They are gone when the player leaves the world and when the mod stops.

### `open-window: func()`

Shows this mod's window over the game and takes the mouse and the keys. An open menu stays open under it, out of reach. Closes the window of another mod, and the chat (API 0.4.244).

### `close-window: func()`

### `open-window-alone: func()`

As `open-window`, but in place of the open menu, as one screen of the game takes the place of another (API 0.4.244): the menu is not drawn, only the world and what is over it without a menu, and Escape and the key of the inventory close both. `close-window` comes back to the menu. Without a menu it is `open-window`.

### `leave-menu: func()`

Closes this mod's window and the menu under it (API 0.4.244). Nothing without a window of this mod.

### `pause-game: func(pauses: bool)`

Whether the world stands still behind the open window of this mod (API 0.4.244), as behind a screen with `isPauseScreen`: only a world of the player's own that is not open to others. Meanwhile no mod has ticks, and this one gets `window-tick-handler.window-ticked` in their place, if it exports it. It ends with the window. Nothing without a window of this mod.

### `set-field: func(field: u32, value: string, longest: u32)`

Text fields belong to the client: it draws them and handles typing, selecting, copying and pasting, and tells `gui-event.typed`. Makes a field or changes its text; texts are cut to `longest` characters. At most 32 fields.

### `field-value: func(field: u32) -> string`

### `field-cursor: func(field: u32) -> option<tuple<u32, u32>>`

Where the cursor of a field is and where the text marked with it begins, in characters (API 0.4.244): the same number twice when nothing is marked. For a mod that draws the text itself, in several lines, and leaves the typing to the field. None for a field nobody made.

### `place-cursor: func(field: u32, cursor: u32, mark: u32)`

Puts the cursor of a field there, with the text from `mark` on marked (API 0.4.244); the same number twice marks nothing. Behind the end is at the end.

### enum `field-edit`

What `edit-field` does to a text field (API 0.4.244).

- `cut` — The marked text goes onto the clipboard and out of the field.
- `copy` — The marked text goes onto the clipboard.
- `paste` — The text on the clipboard comes in place of the marked one, or to the cursor.
- `clear` — The whole text goes.

### `edit-field: func(field: u32, edit: field-edit) -> result<_, string>`

Does to a field what a line of its menu for the right button says (API 0.4.244). The client does it itself with the next frame, as with Control and a key, and tells `gui-event.typed` when the text is another one; the clipboard itself is not given to the mod. It counts as something the player did: only while the mod hears of a `mouse-down`, a `mouse-up` or a `key`, once in each, and only for a field that is drawn in the open window of this mod, or on its layer `menu` over an open menu. `paste` needs `clipboard = true` under `[permissions]` in `mod.toml`, or in that of a mod whose code this one has. Fails otherwise.

### `focus: func(field: option<u32>)`

Gives the keys to a field, or takes them back.

### `focused: func() -> option<u32>`

### `share-search: func(field: option<u32>)`

Says that a field is the search of a list of all things beside the menus, as a catalog has it (API 0.4.170). The lists in menus of mods can look for the same then, as the player wants it in their settings: what they put into the field comes as `gui-event.typed`. Of several mods the last one has it; none gives it up.

### `shared-search: func() -> option<string>`

What the list of all things beside the menus looks for (API 0.4.229): the text of the field some mod shares with `share-search`; none when none does.

### `search-shared: func(text: string) -> bool`

Has that list look for something else (API 0.4.229), as the search of a menu of a mod does with JEI's. The field takes the text, cut to its length, and its mod hears `gui-event.typed` when this call of this mod is over; a mod that shares the field itself hears nothing, nor does anybody when the text is there already. False when no mod shares a field.

### `take-areas: func(areas: list<rect>)`

Says where this mod draws panels of its own beside the window of the open menu (API 0.4.194), in place of what it said before: they come to all mods in `layout.taken`, and a recipe viewer leaves them free, as `getGuiExtraAreas` of JEI. At most 64. Another menu forgets them.

### `leave-free: func(areas: list<rect>)`

Says which places beside the window of the open menu a list of things is to leave free (API 0.4.244), in place of what this mod said before: where its window shows something large, as the block it belongs to. They come to all mods in `layout.taken` too, and `left-free` tells them apart: a list has no things there and goes on around them, while a panel of `take-areas` makes it narrower from top to bottom. They are no part of the window either: a click there with a stack on the cursor throws it out, as beside any menu. At most 64. Another menu forgets them.

### `left-free: func() -> list<rect>`

The places all mods said with `leave-free` beside the open menu (API 0.4.244).

### record `pause-button`

A small button of this mod in the pause menu (API 0.4.244), 20 by 20 beside a row of the game's buttons.

- `id: string` — Pressed, it closes the pause menu, and the event `key-pressed` comes with this id, as for a key of `keys.register`. It may be the id of one, and need not.
- `item: identifier` — The item on it.
- `name: string` — What it does, in the language of the player: the text under the mouse. An empty one shows none.
- `row: u32` — The row from the top, 1 for `Back to Game`.
- `left: bool` — To the left of the row, or to the right.
- `offset: s32` — Moves it to the right, in pixels: a negative number leaves a gap on the left side.

### `set-pause-buttons: func(buttons: list<pause-button>)`

Has these buttons in the pause menu (API 0.4.244), in place of those before; at most 8. They stay until the player leaves the world.

### record `panel-sprite`

A picture under a `hud-panel` (API 0.4.215): a GUI sprite over the whole box as it moves, grown by `outset` pixels on every side. Sprites with `nine_slice` in their `.png.mcmeta` stretch so.

- `id: string`
- `outset: s32`

### record `panel-bar`

A thin bar along the lower edge of a `hud-panel` (API 0.4.215), as Jade shows how far a block is broken.

- `fill: f32` — 0 to 1 of the width.
- `per-tick: f32` — How much it grows in a tick: the client moves it on by itself between two calls of the mod, as the game's cracks grow between ticks, up to one tick ahead.
- `color: u32` — `0xAARRGGBB`.
- `offsets: tuple<f32, f32, f32, f32>` — How far its edges lie from those of the box: up, right, down and left, in pixels of the panel.

### record `panel-hint`

A small picture that breathes at the middle of the lower edge of a `hud-panel` (API 0.4.215): Jade's sign that a key shows more, as its `SneakyDetails` with `breath`. With b the time into the period, in fifths of a tick, less 2: while b is at most 4 it shows `distance` times b pixels lower, with an alpha of 1 less half of |b|; else it is not there.

- `id: string`
- `width: s32`
- `height: s32`
- `offset-x: f32`
- `offset-y: f32`
- `distance: f32`
- `period: f32` — In fifths of a tick, at least 6.

### enum `boss-bar-room`

What a `hud-panel` does where the bars of bosses are (API 0.4.215).

- `overlap` — Nothing.
- `push-down` — It moves down under them when they meet.
- `hide` — It does not show while there are any.

### record `hud-panel`

A box of the HUD that the client moves, grows and fades by itself in every frame (API 0.4.215), so a mod says only now and then where it is to be: the box of Jade. While a mod has one, what it draws on the layer `hud` is drawn in it: moved to the box's corner, made `scale` times as large, cut to the box as it grows and faded with it; items do not show while it is less than half there.

- `x: f32` — Where it stands, as Jade places its box: the point `x` of the screen's width from the left and `y` of its height from the top (0 to 1) is the point `anchor-x` of the box's width and `anchor-y` of its height. A new place or size starts a move of 75 milliseconds from where the box is now; the client follows the size of the screen by itself.
- `y: f32`
- `anchor-x: f32`
- `anchor-y: f32`
- `width: f32` — Its size in pixels of the layer, before `scale`.
- `height: f32`
- `scale: f32` — 1 draws the layer as it is.
- `auto-scale: f32` — When the box would be higher than this part of the screen (0 to 1), it is made smaller: to half its scale, or to just that height if that is larger. 0 never.
- `backgrounds: list<panel-sprite>` — Drawn first, in this order, at the size the box has in each frame.
- `background-alpha: f32` — 0 to 1: of the backgrounds and the bar.
- `bar: option<panel-bar>`
- `hint: option<panel-hint>`
- `shown: bool` — Whether it is there. It shows on for `linger` ticks after this turns false.
- `linger: f32`
- `animated: bool` — Moves, grows and fades in about four frames; without it the box jumps and shows at once.
- `boss-bars: boss-bar-room`
- `hide-in-screens: bool` — It goes while a screen of the game is open: a menu, the chat, the pause screen.
- `hide-with-tab-list: bool` — It goes while the list of players (Tab) shows.

### `set-hud-panel: func(panel: option<hud-panel>)`

Puts this mod's HUD panel in place of the one before (API 0.4.215); `none` takes it away at once. Only one panel a mod.

### `keep-hud: func(with-chat: bool, with-debug: bool)`

Whether what this mod draws on the layer `hud` stays there while the chat is open, and on the F3 screen (API 0.4.229), as the overlays of Forge mods do. At first both hide it, but for a `hud-panel` on the F3 screen. F1 hides it but for `show-hidden-hud`. The first is what `set-hud-in-chat` says: the last of the two calls counts. It holds until the mod says otherwise, in every world: once in `start` is enough.

### `show-hidden-hud: func(show: bool)`

Whether what this mod draws on the layer `hud` shows while the interface is hidden too (API 0.4.244): by F1, or by a lens with `hide-hud`. For a picture that is there in place of the interface, as a scope of its own, and for what the game's mods draw without asking. False at first and in every new world. The mod leaves out of the layer what F1 should hide (`client.hud-hidden`).

### `screen-open: func() -> bool`

Whether any screen is open in front of the world (API 0.4.244): a menu, the chat, the pause screen, a window of a mod. For what shows on the layer `hud` only while the person plays.

### `set-hud-in-chat: func(show: bool)`

Whether this mod's `hud` layer stays visible while chat is open (API 0.4.227). False by default.

### `hide-boss-bars: func(hidden: bool)`

Whether the bars of bosses at the top of the screen are gone (API 0.4.237): with `true` they do not show until the mod says `false`, or until the player leaves the world or the mod stops. For a mod whose own box is to stand in their place while it shows, as Jade's can; `boss-bar-room` of a panel is for a box that gives way to them. While any mod hides them, they are hidden, and panels see none.

### enum `effects-side`

Where the list of the player's effects is beside the player's own inventory and the creative screen (API 0.4.241), and how it looks.

- `right` — Right of the window, as in the game.
- `left` — Left of the window.
- `above` — Over the window, in rows.

### record `effects-look`

- `side: effects-side`
- `compact: bool` — Each effect is its icon with the time left under it, in small digits; while the mouse is on it, the whole box with the name opens out of it, over what is beside it, in a tenth of a second.

### `set-effects-look: func(look: option<effects-look>)`

How the client lists the effects beside the player's inventory (API 0.4.241): for a recipe viewer that wants the room beside the window. `taken` of `layout` has the place the list takes, a compact one without its opened box, and while a box is open, the place of that box as wide as it is in that frame (API 0.4.243), so that a list makes room for it. None is the game's list. It holds in every world until the mod says otherwise or stops; when several mods say it, the last one counts.

### `fluid-units: func(fluid: string, amount: u32) -> list<tuple<string, u32>>`

An amount of a fluid in the units its mod gives it (`units` of `[[fluids]]`, API 0.4.195), as the tooltips of tanks tell it: the key of each text, or the text itself, with how many stands for its `%s`; what is left over, and all of it for a fluid without units, in millibuckets. Empty for a fluid nobody knows.

### record `shift-units`

The same while Shift is held, and the line that says so while it is not.

- `units: list<tuple<string, u32>>`
- `hint: string` — A translation key, or the text itself.

### `fluid-units-shift: func(fluid: string, amount: u32) -> option<shift-units>`

An amount of a fluid as tooltips tell it while Shift is held (`shift` of `[[fluids]]`, API 0.4.197). None for a fluid that has no other units then.

### `text-width: func(text: string) -> u32`

How wide a text is.

### `uniform-width: func(text: string) -> u32`

How wide a text is in the letters of `minecraft:uniform` (API 0.4.260), those of the flag 8 of the texts of `draw`: for a mod that breaks the pages of a book into lines itself.

### `wrap: func(text: string, width: u32) -> list<string>`

A text broken into lines. Each starts without formatting codes.

### `translate: func(key: string) -> option<string>`

A text of the game or a mod in the player's language, `container.inventory`. Works in `init` too, to name keys.

### `copy: func(text: string)`

Puts a text on the clipboard.

### `open-chat: func(text: string)`

Closes the mod's window and opens the chat with this text in its line, a message or a command: the player reads it and sends it. At most 256 characters; nothing happens while another screen of the game is open.

### `open-guide: func(page: string) -> bool`

Opens a page of a guide (`[[guides]]`) over the mod's window, which is there again after it, by its name, `mymod:machines/press.md`, or a place on it, `mymod:machines/press.md#fuel` (API 0.4.230). False, and nothing happens, when no guide here has the page.

### `open-link: func(url: string)`

Opens a web page in the browser of the player (API 0.4.244), as a link in the chat does: the game asks first, as the settings of the chat say, and the mod's window is there again after it. Only `http` and `https`, and only while this mod's window is open.

### `click-sound: func()`

The sound of a pressed button.

### `play-sound: func(sound: identifier, volume: f32, pitch: f32)`

A sound of a window or of the screen, near nobody and for this player only, among the sounds of the interface (API 0.4.244): the click of a wheel that turns, a page. `volume` 0 to 1 — 0.25 is that of a button — and `pitch` 0.5 to 2. At most 16 a tick are played. A sound of nobody is silent.

### record `mouse-place`

Where the mouse is over the menus of the game and the windows of mods (API 0.4.232).

- `x: s32` — In GUI pixels.
- `y: s32`
- `area: option<u32>` — The area of this mod under it, as `gui-handler` tells it with a click; none where another mod or nothing to click is.

### `mouse: func() -> option<mouse-place>`

The mouse in the last frame (API 0.4.232), for what depends on where it rests without a click: a wheel that takes the thing under the mouse when its key is let go, a picture that grows while the mouse is on it. None while the game has the mouse, and until the first frame of a menu or a window that has just opened.

### `place-mouse: func(x: f32, y: f32)`

Puts the mouse at a place, in GUI pixels (API 0.4.244), while a menu or a window of this mod is open, or just opened by the same call: a board that opens with the mouse on the value of today, a wheel that moves it from value to value. It is there from the next frame on. Nothing happens while the player is in another window.

### `skip-loading-screen: func(ticks: u32)`

For so many ticks, at most 600, the loading screen of another dimension does not come, and one that is there goes (API 0.4.244): the player goes on in the game while the chunks of the new place arrive. For a ship that goes to another dimension with everybody on it. 0 ends it.

### enum `cursor-look`

What the mouse looks like (API 0.4.244).

- `arrow`
- `text` — Over a text that can be typed into.
- `crosshair` — Over a picture a point of is taken.
- `hand` — Over what a click does something with.
- `resize-sideways` — Over an edge that moves to the sides, or up and down.
- `resize-upright`
- `move` — Over what goes along with the mouse.
- `forbidden`

### `set-cursor: func(look: cursor-look)`

How the mouse looks over the window of this mod (API 0.4.244), until the next call or the end of the window, which begins with the arrow. Players who turned off changes of the cursor in the options always see the arrow. Nothing happens while no window of this mod is open.

### `scale: func() -> u32`

How many pixels of the player's window a GUI pixel is wide (API 0.4.244): 1 and more, by the option "GUI Scale" and the size of the window. For what is as big as so many pixels whatever the scale. The event `layout` tells of another one.

### record `recipe-area`

A place of the open menu whose click shows recipes, as the arrow of a furnace does in recipe viewers (`[[machines.menu.recipes]]` in `mod.toml`). Since 0.4.52.

- `area: rect` — On the screen, as `layout.window`.
- `types: list<string>` — Recipe types, as `catalog.recipes` names them.

### `recipe-areas: func() -> list<recipe-area>`

The places of the open menu that show recipes; empty without them. Since 0.4.52.

### `drop-targets: func() -> list<rect>`

Where other mods take a stack dragged from a recipe viewer: their areas with flag 2 on the layer that can be clicked now, cut to what is shown. A recipe viewer lights them up while it drags. Since 0.4.62.

### `drop-stack: func(x: s32, y: s32, stack: u32) -> bool`

Drops a stack of `catalog` at a place: the mod whose area with flag 2 is on top there gets `mouse-up` with button 3, its area and the stack in `at`, once this call of this mod is over. False when no other mod takes stacks there. Since 0.4.62.

## Интерфейс `menus`

The menu the player has open, or their own inventory, as the client sees it. Ignored on the server. Since 0.4.6.

### record `wish`

What a slot should hold after `arrange`.

- `slot: u32`
- `items: list<u32>` — Numbers of `catalog`; any of them will do. A stack with components of its own (a potion) must be the same, others are found by their item alone. Without any the slot is emptied.
- `count: u32`

### variant `refusal`

Why `arrange` did nothing.

- `missing(list<u32>)` — The positions in `wishes` nothing is left for.
- `no-room` — What is in the slots now does not fit into the inventory.
- `impossible` — No menu is open, the slots are not the menu's own, or the server only knows clicks and `clicks` is not set or the mouse holds a stack.

### enum `click-kind`

- `pickup` — Button 0 takes or puts everything, button 1 half or one.
- `quick-move` — A click with Shift.
- `swap` — The button is a slot of the hotbar, or 40 for the off hand.
- `throw` — Button 1 throws the whole stack.
- `pickup-all` — Collects items like the carried ones.

### `slots: func() -> list<u32>`

Six numbers for each slot: its index, x and y on the screen, the stack (a number of `catalog` counted from 1, 0 without any), the count, and 1 when it is a slot of the player's inventory. The player's own inventory when no menu is open.

### `carried: func() -> option<tuple<u32, u32>>`

The stack on the mouse and its count.

### `carried-stack: func() -> option<item-stack>`

The stack on the mouse as it is, with its components (API 0.4.229): `carried` tells only which thing of `catalog` it is, and neither the name an anvil gave it nor the damage.

### `stack-in: func(slot: u32) -> option<item-stack>`

What is in a slot of the open menu, by the index `slots` gives, as it is, with its components (API 0.4.229). None for an empty slot and for one that is not there.

### `looked-at: func() -> option<u32>`

The block or entity the player looks at, as the item it would be picked as.

### `click: func(slot: u32, button: u32, kind: click-kind) -> bool`

Clicks a slot of the open menu like the player. In the creative inventory too (API 0.4.249, before it `false`), on the slots its open tab shows: the player's own, or the hotbar alone, where quick-move and pickup-all have nowhere to go and are refused.

### `click-outside: func(button: u32) -> bool`

Clicks outside the window of the open menu with the stack on the mouse, which throws it (API 0.4.229): all of it with button 0, one of it with button 1. For a mod that draws a window of its own over the slots and takes the clicks beside it. False for other buttons, without a menu, and in the creative inventory.

### `arrange: func(wishes: list<wish>, times: u32, clicks: bool) -> result<_, refusal>`

Fills slots of the open menu from the player's inventory, each with the items and the count it wishes for, `times` times as often if the items last and fit; what was in the slots goes back first. Nothing moves when the items are not enough for once. Tachyon servers do it in one go. Other servers get clicks, as many as a player would need, and only with `clicks`: some have rules against that. Slots that are all `config` get pictures of the things instead (API 0.4.231): nobody needs to have them, and `times` does nothing. While a menu of another mod with a `transfer-handler` is open (API 0.4.229), that mod is asked first and may lay the recipe out itself: it learns which one from the last `recipe-slots` of the same call.

### `say-why: func(text: string)`

In `on-transfer`: why the recipe is refused, in words the player reads (API 0.4.244), at most 512 characters, as "Order slots already full". Beside an answer that refuses; elsewhere nobody asks for it.

### `why: func() -> option<string>`

What the mod whose menu it is said so of the last `arrange` of any mod, if it was refused (API 0.4.244). A recipe viewer shows it in place of words of its own.

### `can-give: func() -> bool`

Whether `give` works: the player is in creative mode or may use `/give`.

### `give: func(stack: u32, count: u32, carry: bool) -> result<_, string>`

Gives the player a stack, onto the mouse if they are in creative mode and `carry` is set, else into the inventory.

### `picture-slots: func() -> list<u32>`

The slots of the open menu that only hold a picture of a thing, the `config` slots of machines, items, players and entities (filters, the things a bus or a pattern asks for): a player sets them with a click without giving the thing away, and a recipe viewer can drop a stack of `catalog` on them (JEI's ghost ingredients). Their indexes in the menu, as `slots` has them; a slot hidden now is among them, but not among `slots`. Empty when no menu is open. Since 0.4.60.

### `set-picture: func(slot: u32, stack: u32, count: u32) -> result<_, string>`

Makes such a slot the picture of a stack of `catalog`, as a click with it in the hand would, in any game mode and without the stack: its item with its components (without them before API 0.4.244), `count` of it in a slot that counts (more than the slot takes is as much as it takes), else one. The server decides, as with clicks: a slot that does not take the item stays as it was. Only Tachyon servers have such slots. Since 0.4.60.

### record `menu-block`

The block whose use opened the menu. Since 0.4.62.

- `dimension: string` — `minecraft:overworld`.
- `x: s32`
- `y: s32`
- `z: s32`
- `block: string` — `minecraft:chest`, as it was when the menu opened.

### `opened-at: func() -> option<menu-block>`

The block the player used just before the open menu came, within a second: a chest, a furnace, a machine. For a big chest, the half that was clicked. None for the player's own inventory, a mount, a menu the server opened by itself or with a command, and when no menu is open. Recipe viewers remember what lies where by it. Since 0.4.62.

### `value: func(name: string) -> option<s32>`

A number of the open menu of a machine or an item of this mod, by its name in `values` (API 0.4.230), as the server last told it. None for a name it has not, and when no such menu is open.

### `turn-page: func(page: u32) -> bool`

Opens a page of the open menu, when that is one of this mod's (API 0.4.244), as a button with `opens` does: counted from 1 as they stand in `pages`, 0 for the window itself. A menu that shows another set of slots, or none of the player's, has a page for each. False when there is no such page.

### record `energy-unit`

A unit of `[[terminals.units]]` in `mod.toml` (API 0.4.230).

- `symbol: string` — What stands after a number: `FE`.
- `rate: f64` — How many of it are one of the unit the mod counts in.

### `unit-of-energy: func() -> option<energy-unit>`

The unit the player wants energy told in, in the open menu of a machine (API 0.4.230), for a window the mod draws itself. None when no such menu is open or its mod has no `[[terminals.units]]`.

### record `slot-place`

Where a slot of the open menu is after `reshape` (API 0.4.121).

- `slot: u32` — The slot, as `slots` counts them.
- `x: s32` — From the upper left corner of the window, as in `[[machines.slots]]`.
- `y: s32`
- `shown: bool`

### record `menu-cover`

One picture for the whole window instead of the menu (API 0.4.121), as a terminal shows a window of its own over it: no slot shows then.

- `texture: string` — A texture file of 256 by 256, `ae2:textures/guis/craftingcpu.png`.
- `width: u32`
- `height: u32`

### record `menu-shape`

How the open menu of a machine of this mod looks otherwise than declared (API 0.4.121).

- `from: s32` — What is declared at this height of the window or lower (slots, bars, texts, buttons, pictures, places of recipes, the field of the name, the player's inventory) moves down by `by`, and the window grows by as much; a negative `by` moves it up.
- `by: s32`
- `strips: list<tuple<s32, s32>>` — Parts of the menu's texture, each its `v` and height, drawn one under another from the top of the window instead of the whole picture, as terminals stretch the rows; empty draws the picture as it is. At most 64.
- `slots: list<slot-place>` — Places of slots after the move, at most 256; the other slots stay where it put them.
- `cover: option<menu-cover>`

### `reshape: func(shape: option<menu-shape>) -> result<_, string>`

Changes how the open menu looks while it stays open (API 0.4.121): only the menu of a machine of this mod (`<mod>:<id>`). `none` brings back the declared menu. Each shape is worked out from the declared menu, not from the one before; the new size of the window comes in `gui-event.layout`. Slots that do not show stay slots on the server. Gone when the menu closes. A menu with a list (`[machines.menu.terminal]`) is stretched by its list, so a shape only moves its slots or covers it (API 0.4.155): `by` and `strips` are refused there.

### `place-title: func(x: s32, y: s32) -> result<_, string>`

Moves the title of the open menu, counted from the corner of its window (API 0.4.194): for a window that grows above its slots. Only with the menu of a machine or an item of this mod, after `reshape`, whose next call puts the title back where it is declared.

### record `recipe-place`

Where the inputs of recipes go in the open menu (API 0.4.180): for a station whose slots change with what the player chose, as the Tinker Station of Tinkers' Construct shows other slots for each tool.

- `kind: string` — A kind of recipes, as `catalog.recipe-table.kinds` names it: `tconstruct:tool_building`.
- `recipe: string` — One recipe of it, its line of `catalog.recipe-table.ids`; empty for every recipe of the kind.
- `inputs: list<u32>` — The slots its inputs go to, in their order, as `slots` counts them; an input past their end has no place. At most 128 (API 0.4.231), 64 before.

### `set-recipe-slots: func(places: list<recipe-place>) -> result<_, string>`

Says where the inputs of recipes go in the open menu of a machine of this mod (API 0.4.180), in place of its `input` slots: what a recipe viewer puts there with `arrange`. Each call takes the place of the last; an empty list goes back to the slots shown. Gone when the menu closes. At most 256. Refused for another menu, as `reshape` is.

### `recipe-slots: func(kind: string, recipe: string) -> option<list<u32>>`

The slots of the open menu the inputs of a recipe go to now, in their order (API 0.4.180): those `set-recipe-slots` gave for the recipe, else for its kind; else, in the menu of a machine that makes the kind (`recipes` in `mod.toml`), its `input` slots that show now (`when`), or its `config` slots when it has no such ones (API 0.4.231). None when the open menu has no place for the kind: the menus of the game, for one, where a recipe viewer knows the slots itself.

## Интерфейс `files`

Files of a mod on the client, in `config/<mod id>/` of the game folder. Ignored on the server, which has `storage`. Since 0.4.6.

### `read: func(name: string) -> option<list<u8>>`

Names are up to 64 characters of `a-z 0-9 _ . -` and do not start with a dot.

### `write: func(name: string, data: list<u8>) -> result<_, string>`

At most 1 MiB each and 256 files. The client writes it while the game goes on; the other functions here see it at once.

### `remove: func(name: string) -> bool`

### `list: func() -> list<string>`

### `current-world: func() -> string`

A name for the world or server the player is on that can be a part of a file name, the same every time. Empty in the main menu.

## Интерфейс `resource-files`

The JSON files of the resource packs on the client (API 0.4.179): `assets/<namespace>/<folder>/`, with the folders and ids of `pack-files`. The game's own assets are lowest, then those of the client's mods and of the server's mods, then the resource packs of the server and those the player chose; a pack that hides a file hides it here too. `resource-reload-handler` tells when they change. Empty on the server.

### `list: func(folder: string) -> list<identifier>`

The ids of the files of a folder, of every namespace, sorted.

### `read: func(folder: string, id: identifier) -> option<string>`

A file, from the highest pack that has it.

### `copies: func(folder: string, id: identifier) -> list<string>`

Every copy of a file, from the lowest pack to the highest.

### `files: func(folder: string) -> list<pack-file>`

Every file of a folder, each from the highest pack that has it, by id; at most 64 MiB of text in one answer.

### record `picture`

API 0.4.195: a picture of the packs.

- `width: u32`
- `height: u32` — Of all the frames of an animated one, as the file has them.
- `pixels: list<u32>` — `0xAARRGGBB`, row by row from the top.
- `animation: option<string>` — The text of the `.png.mcmeta` beside it.

### `read-picture: func(id: identifier) -> option<picture>`

API 0.4.195: the picture of a texture, `a:item/b` for `assets/a/textures/item/b.png`, from the highest pack that has it. None for no texture, a broken one and one of more than 4096 by 4096 pixels.

### variant `made-content`

API 0.4.195: what a file of a pack holds.

- `text(string)`
- `picture(picture)` — A PNG; its `animation` is written beside it.

### record `made-file`

API 0.4.195: a file of a pack the mod makes.

- `path: string` — `assets/<namespace>/...` with the ending of its name, in small letters, digits and `_-.`.
- `content: made-content`

### `make-pack: func(name: string, description: string, files: list<made-file>) -> result<string, string>`

API 0.4.195: writes files into a resource pack of the mod's own, a folder `name` (64 letters, digits, `_` and `-`) of the player's `resourcepacks`, with its `pack.mcmeta`: the folder it lies in. More files come to those of earlier calls. The player has to choose the pack. Refused for a folder the mod did not make, a path that is none, more than 4096 files or 64 MiB in one call, and on the server.

## Интерфейс `gui-handler`

What happens around the menus (interface `gui`). Optional: a mod that exports it is built for the world `client-mod`. Since 0.4.6.

### record `pointer`

Where the mouse is and which keys are held.

- `x: s32`
- `y: s32`
- `area: option<u32>` — The area of this mod under it.
- `slot: option<u32>` — The slot of the menu under it.
- `stack: option<u32>` — The stack shown in that area or slot, a number of `catalog`. Also the one another mod shows there, on top of the menu or in its window, with neither `area` nor `slot` (API 0.4.229): a recipe viewer finds recipes for it.
- `shift: bool`
- `control: bool`
- `alt: bool`

### record `press`

- `at: pointer`
- `button: u32` — 0 left, 1 right, 2 middle; 3 a stack another mod dropped on an area of this one that takes them (`gui.drop-stack`, since 0.4.62), only with `mouse-up`.

### record `scroll`

- `at: pointer`
- `amount: f32` — Above 0 away from the player.

### record `key-press`

- `at: pointer`
- `key: string` — `key.keyboard.r`. Also of a mouse button that no mod took with `mouse-down` (API 0.4.229): `key.mouse.4` and `key.mouse.5`, the side ones, which come only here, and any other that a mod has a binding on, `key.mouse.middle`.
- `bindings: list<string>` — This mod's bindings (`keys.register`) the key is for; with a modifier key held, those that it presses, as for `key-pressed` (API 0.4.229).
- `typing: bool` — A text field of this mod has the keys.

### record `typed`

- `field: u32`
- `value: string`

### variant `gui-event`

- `catalog-ready` — The catalogue is ready, or another one.
- `layout(layout)` — A menu opened, closed or moved, or the size of the screen or the language changed. Also without a menu.
- `contents` — Slots of the menu or the inventory or the stack on the mouse changed; at most once a tick. Also without a menu.
- `mouse-down(press)` — `true` keeps the click from the menu, and this mod gets `drag` and `mouse-up`. A left click on a text field and any click on a map do not come: the client answers them itself.
- `mouse-up(press)` — Also of a button that was held in the world when this mod opened its window (API 0.4.244): it belongs to the window, with every `drag` until it is let go. So a thing opens while the button is held on a block and closes with it.
- `drag(pointer)` — The mouse moves with a button that went down on this mod.
- `scroll(scroll)` — `true` keeps it from the menu.
- `key(key-press)` — `true` keeps the key from text fields and the menu.
- `typed(typed)` — The text of a field changed.
- `window-closed` — This mod's window is closed: by Escape, by the window of another mod or by its own `close-window`; not when it is opened again at once.

### `on-gui: func(event: gui-event) -> bool`

The mouse and the keys come only while a menu or a window of this mod is open; keys in the world are the event `key-pressed`. In front of other screens only clicks come, those on an area of this mod's layer `hud` (API 0.4.244).

## Интерфейс `window-tick-handler`

An optional export, on the client (API 0.4.244): hears time go by in a window of this mod that holds the world still (`gui.pause-game`), where nobody has ticks. Without it such a window works all the same, but only the mouse and the keys move it. The world `window-tick-mod`.

### `window-ticked: func()`

A twentieth of a second went by. Not called while the world goes on: there is the event `tick` then.

# Справочник API модов: `tachyon:api@0.4.0`

Создан из файлов WIT в `wit`; правьте их, а не этот. Описания — из комментариев WIT.



## Интерфейс `builds`

Files of builds, on the client and on the server (API 0.4.244): a mod reads and writes them itself, sends them from one side to the other and says what stands where. `schematics` keeps a build in the client and shows it as a ghost; here it is a value.  All mods of a side have one folder: `schematics` in the folder of the game, and in that of the server. A world a player plays alone has the folder of the game. Names are names of folders and of a file, divided by `/`; none leads out of the folder. A file ends with `.nbt`, `.schem`, `.litematic` or `.schematic`.

### record `build-file`

- `name: string` — Without the folder.
- `folder: bool`
- `size: u64`
- `modified: s64` — Milliseconds since 1970.

### record `build-block`

- `pos: block-pos` — From the lowest corner.
- `state: u32` — Its place in `build.palette`.

### record `build-data`

- `pos: block-pos`
- `data: string` — SNBT with `id`, without `x`, `y` and `z`.

### record `build-entity`

- `position: vec3` — From the lowest corner.
- `data: string` — SNBT with `id`.

### record `build-body`

A ship that is in the box of a build and stands askew there. A structure file keeps it as the mod Sable does (`sub_levels`); files of the other formats have none.

- `position: vec3` — Where the lowest corner of its own box is, from that of the build.
- `rotation: tuple<f64, f64, f64, f64>` — How it is turned about that corner: x, y, z and w.
- `size: block-pos`
- `palette: list<string>`
- `blocks: list<build-block>`
- `data: list<build-data>`
- `entities: list<build-entity>`

### record `build`

- `size: block-pos`
- `palette: list<string>` — Block states, `minecraft:oak_log[axis=y]`.
- `blocks: list<build-block>` — The blocks in it. What is not in the list is left alone where the build is put down; air is in it when the build clears a block.
- `data: list<build-data>`
- `entities: list<build-entity>`
- `bodies: list<build-body>`

### enum `build-reader`

Who is to read a structure file.

- `current` — This version of the game.
- `v1-21-1` — Minecraft 1.21.1, for what is in it: the file names its blocks as that version does. The data of blocks and entities stays as it is. We read it as a file of our own.

### `files: func(folder: string) -> list<build-file>`

What a folder has, folders first, by name. The folder is empty or like `uploaded/Alex`.

### `read: func(path: string) -> result<list<u8>, string>`

The bytes of a file, 64 MiB at most.

### `write: func(path: string, data: list<u8>) -> result<_, string>`

Writes a file and the folders it is in; one of that name is replaced once the new one is whole.

### `remove: func(path: string) -> result<_, string>`

### `unpack: func(name: string, data: list<u8>) -> result<build, string>`

What the bytes of a file say, brought up to this version of the game: the format is that of the ending of `name`. Refused above four million blocks.

### `pack: func(build: build, reader: build-reader) -> result<list<u8>, string>`

The bytes of a `.nbt` structure.

### `contents: func(schematic: u32) -> result<build, string>`

What a schematic of the interface `schematics` has. Refused on the server, and above four million blocks.

### `show-folder: func(folder: string) -> result<_, string>`

Opens a folder, empty for the first of them, in the file manager of the player's machine: for a button that was clicked. It is made if it is not there. Refused on the server.

## Интерфейс `schematics`

Schematics: builds kept in files, shown in the world as a ghost and compared with it. The client does all the work: it reads the files, draws the ghost, finds what is missing, counts and builds. A mod says what stands where and how it looks, and only runs when that changes. Everything here ends when the player leaves the world. On the server all of it is refused or empty. Since 0.4.11.  Schematics and jobs have numbers of one kind. Reading a file, capturing, saving, counting, comparing and building happen in the background; `schematic-handler` tells when they are done.

### enum `format`

What a file can be written as: `.litematic`, Sponge's `.schem` and the game's `.nbt`. The `.schematic` files of old are only read.

- `litematic`
- `sponge`
- `structure`

### record `file-entry`

- `name: string` — Without the folder.
- `folder: bool`
- `size: u64`
- `modified: s64` — Milliseconds since 1970.

### enum `turn`

Seen from above.

- `none`
- `clockwise`
- `half`
- `counter-clockwise`

### enum `flip`

Mirrored before it is turned: `left-right` swaps north and south, `front-back` west and east.

- `none`
- `left-right`
- `front-back`

### enum `axis`

- `x`
- `y`
- `z`

### record `region`

- `name: string`
- `position: block-pos` — Its first corner from the origin of the schematic.
- `size: block-pos` — From the first corner to the second, with the sign of the direction, never 0.
- `blocks: u64`

### record `details`

- `name: string`
- `author: string`
- `description: string`
- `created: s64` — Milliseconds since 1970, 0 when the file does not say.
- `modified: s64`
- `data-version: s32` — The data version of the file.
- `size: block-pos` — The box around all regions.
- `volume: u64` — Blocks of all regions, with air and without.
- `blocks: u64`
- `block-data: u64` — Blocks with data, such as chests, and entities.
- `entities: u64`
- `regions: list<region>`
- `path: string` — The file it was read from or written to last, empty without one.
- `changed: bool` — Changed since then.

### record `area`

A box by two of its corners.

- `name: string`
- `first: block-pos`
- `second: block-pos`

### record `region-placement`

A region that is not where and how the schematic has it.

- `region: u32` — Its place in `details.regions`.
- `position: block-pos` — Its first corner from the origin, before the placement turns it.
- `rotation: turn`
- `mirror: flip`
- `enabled: bool`

### record `placement`

- `id: u32` — The mod's own number for it.
- `schematic: u32`
- `dimension: identifier`
- `origin: block-pos`
- `rotation: turn`
- `mirror: flip`
- `shown: bool` — The ghost has it. Boxes, counting and building work without.
- `regions: list<region-placement>` — The regions that are different.

### record `placed-box`

Where a region of a placement is in the world.

- `placement: u32`
- `region: u32`
- `low: block-pos`
- `high: block-pos`
- `enabled: bool`

### record `mark-colors`

`0xAARRGGBB` for each kind of difference.

- `missing: u32`
- `extra: u32`
- `wrong-block: u32`
- `wrong-state: u32`

### record `layers`

The blocks between two heights, or between two positions along another axis.

- `axis: axis`
- `low: s32`
- `high: s32`

### enum `overlap`

What counts where regions overlap.

- `later` — The later one, with its air.
- `later-blocks` — The later one, where it has a block.
- `first` — The first one that has a block.

### record `look`

- `shown: bool` — The ghost is there at all.
- `blocks: bool` — Missing blocks are drawn.
- `opacity: f32` — Of those blocks, 0 to 1. Chests, signs and other blocks with models of their own are always opaque.
- `sides: option<mark-colors>` — Sides and edges of the blocks that are not right.
- `lines: option<mark-colors>`
- `line-width: f32` — Width of the edges in pixels.
- `through: bool` — Sides and edges show through blocks in front of them.
- `merged: bool` — No edges between blocks that lie flat against each other.
- `layers: option<layers>` — Only this part of the placements counts: for the ghost, picking, placing and `cell-at`, and where a job says so.
- `ignore-fluids: bool` — Fluids in the way of other blocks count as air.
- `ignore-states: bool` — The right block is right in any state.
- `overlap: overlap`

### enum `mark`

- `right`
- `missing` — The schematic has a block where the world has none.
- `extra` — The world has a block where the schematic has air.
- `wrong-block`
- `wrong-state` — The right block in another state.

### record `cell`

A block as the shown placements want it and as it is.

- `wanted: string`
- `found: string`
- `mark: mark`
- `placement: u32`
- `region: u32`

### record `aim`

- `pos: block-pos`
- `face: direction`
- `position: vec3`
- `cell: cell`

### enum `placed`

What came of `place-aimed`.

- `nothing` — The player looks at no missing block in reach.
- `done`
- `no-item` — The player does not have the item.
- `impossible` — Nothing the player can click there makes the block that is wanted.

### enum `scope`

What an edit of a schematic changes besides the block itself.

- `one`
- `same-state` — Every block of the region in the same state.
- `same-block` — Every block of the same kind; the new one keeps the properties both have.
- `others` — Everything in the region but blocks of the same kind.

### variant `subject`

What to count.

- `placements(list<u32>)` — What the placements take and what is missing of it.
- `schematic(u32)` — What a schematic takes.
- `areas(list<area>)` — The blocks that are in the world.

### record `material`

- `item: identifier` — What to bring: the item of the block, or a bucket for a fluid.
- `total: u64`
- `missing: u64` — Not there yet.
- `wrong: u64` — Something else is there.

### record `mistake`

- `mark: mark`
- `wanted: string`
- `found: string`
- `count: u64`
- `places: list<block-pos>` — The first of them, as many as `compare` was asked for.

### record `report`

- `right: u64`
- `missing: u64`
- `extra: u64`
- `wrong-block: u64`
- `wrong-state: u64`
- `columns: u32` — Chunk columns the placements reach, and those that are not loaded and not compared.
- `not-loaded: u32`
- `mistakes: list<mistake>` — The most frequent first, 4096 at most.

### enum `builder`

How the world can be changed here.

- `nobody` — Not at all: the player may not.
- `commands` — With `/setblock` and `/fill`: the server does not know better. Without the contents of chests and without entities.
- `server` — The server builds by itself, quickly and exactly.

### enum `replacing`

Which blocks of the world building replaces.

- `all` — Everything, also by air.
- `with-blocks` — Everything, but not by air.
- `air` — Air alone.

### `files: func(folder: string) -> list<file-entry>`

What a folder below `schematics` in the game's folder has: its folders and the files that can be schematics, by name. The folder is empty or like `castles/old`.

### `make-folder: func(path: string) -> result<_, string>`

### `rename-file: func(path: string, to: string) -> result<_, string>`

### `remove-file: func(path: string) -> result<_, string>`

A file, or a folder with nothing in it.

### `load: func(path: string) -> result<u32, string>`

Reads a file. The answer is the number the schematic will have.

### `capture: func(`

Makes a schematic of what is in the world around the player: one region for each box. With `data`, the contents of chests and the entities are in it as far as the server tells them; ours tells operators all of it.

### `unload: func(schematic: u32)`

Lets go of a schematic and of the placements that have it.

### `get-details: func(schematic: u32) -> option<details>`

`none` while it is being read.

### `set-details: func(`

### `rename-region: func(schematic: u32, region: u32, name: string) -> result<_, string>`

### `save: func(schematic: u32, path: string, format: format, replace: bool) -> result<u32, string>`

Writes a schematic into a file, as a job. A file that is there is only replaced with `replace`. `sponge` and `structure` have one region: all of them become one.

### `place: func(placements: list<placement>) -> result<_, string>`

All placements of this mod, in place of those before. Where they overlap, they count in this order. The engine only works out again what is different. At most 1024.

### `boxes: func() -> list<placed-box>`

The boxes of the regions of this mod's placements, in every dimension.

### `set-look: func(look: look)`

How the ghost looks from now on.

### `cell-at: func(pos: block-pos) -> option<cell>`

What is wanted at a position and what is there; `none` where no shown placement is or the chunk is not loaded.

### `aimed-at: func(reach: f32, through: bool) -> option<aim>`

The first wanted block on the player's line of sight, up to `reach` blocks away (256 at most), whether it is there already or not. Blocks of the world in front of it hide it, unless `through` is set.

### `hold: func(block: string, slots: list<u32>) -> bool`

Takes the item of a block into the main hand, as picking a block does: from the hotbar, from the rest of the inventory into one of `slots` (0 to 8; none for the selected one), in creative mode out of nothing. Whether the player holds it now.

### `place-aimed: func(slots: list<u32>) -> placed`

Places the missing block the player looks at, as one click: takes its item as `hold` does and clicks where the block comes out in the wanted state. Which way blocks such as furnaces face still depends on where the player looks.

### `guard: func(placing: bool, breaking: bool)`

Keeps the player from mistakes where this mod's placements are shown: with `placing` from placing blocks that are not wanted there, with `breaking` from breaking blocks that are right.

### `edit: func(pos: block-pos, block: string, scope: scope) -> result<u64, string>`

Changes the schematic under a position of a shown placement, and with it every placement of that schematic. `block` is how the block shall be in the world there. How many blocks changed.

### `count: func(subject: subject, layered: bool) -> result<u32, string>`

Counts materials, as a job; with `layered` only in the layers of `look`.

### `materials: func(job: u32) -> option<list<material>>`

What a finished count found, the largest totals first.

### `carried: func(items: list<identifier>) -> list<u64>`

How many of each item the player has, in shulker boxes and bundles too.

### `compare: func(placements: list<u32>, places: u32, layered: bool) -> result<u32, string>`

Compares placements with the loaded chunks, as a job; `places` is how many positions each kind of mistake lists, 4096 at most.

### `get-report: func(job: u32) -> option<report>`

What a finished comparison found.

### `get-builder: func() -> builder`

### `paste: func(`

Builds placements into the world, as a job. With `entities` also theirs.

### `fill: func(`

Fills boxes with a block, as a job. With `only` it replaces nothing but that block; one without properties is meant in any state. With `entities` those inside are removed, but no players.

### `move-areas: func(areas: list<area>, by: block-pos) -> result<u32, string>`

Moves what is in boxes, with the contents of chests and the entities, as a job. Only where the server builds.

### `stop: func(job: u32)`

Ends a job, or lets go of what it found.

## Интерфейс `schematic-handler`

An optional export, on the client: hears how the jobs of `schematics` go. Since 0.4.11.

### record `progress`

- `job: u32`
- `part: f32` — 0 to 1.

### record `failure`

- `job: u32`
- `why: string`

### record `finish`

- `job: u32`
- `blocks: u64` — Blocks changed by building; 0 for other jobs.

### variant `schematic-event`

- `progress(progress)` — At most four times a second for each job.
- `done(finish)` — A schematic is ready, or a job is done.
- `failed(failure)`

### `on-schematic: func(event: schematic-event)`

## Интерфейс `maps`

Maps of the land the player has seen. The client does all the work: it looks at chunks in the background as they come and change, keeps what it saw in files for each world, paints the maps and draws them in every frame, with mobs, players and markers on them. A mod says once what there is and how it looks, and runs again only when that changes or the player clicks on a map. Ignored on the server. Since 0.4.14.  Distances are in blocks, sizes in pixels of the GUI, colors `0xAARRGGBB`.

### record `survey`

What the client takes down of the land.

- `surface: bool` — The land under the open sky.
- `caves: bool` — What is up to 8 chunks around the player in the layer of 16 blocks they are in, while they are under a roof or in a dimension with a ceiling.
- `radius: u32` — Chunks around the player, 1 to 64; farther ones stay as they were seen last.
- `plants: bool` — Grass, flowers and the like cover what they grow on.
- `crops: bool`

### record `look`

How maps are painted from what was taken down. Maps that are there already follow.

- `relief: f32` — How much slopes are lit and shaded, 0 to 2; 1 is usual.
- `clear-water: bool` — The ground shows through the water, darker the deeper it is. Else water has one color.
- `dark-caves: bool` — Caves are as dark as they are in the world; else everything in them can be seen.
- `land-over-caves: bool` — Where a layer of caves has nothing, the land above shows dimly.
- `contour: u32` — Blocks between two lines of the topographic map, 1 to 64.

### variant `kind`

Dimensions with a ceiling have no land under the sky: there `day`, `night` and `sun` are `own-cave`, and the others show the layer the player is in.

- `day` — The land by day and by night, with the light of lamps.
- `night`
- `sun` — Day or night as it is in the world.
- `topography` — Heights in colors with lines between them.
- `biomes`
- `cave(s32)` — The layer of caves with this height divided by 16.
- `own-cave` — The layer of caves the player is in.
- `automatic` — `own-cave` under a roof and in dimensions with a ceiling, else `sun`.

### enum `group`

- `hostile`
- `peaceful` — Animals and other peaceful mobs.
- `villagers` — Villagers and wandering traders.
- `pets` — Tame mobs.
- `ambient` — Bats, fish and the like.
- `players`

### enum `figure`

- `dot`
- `face` — The face of the mob or the player; a dot for those without one.

### record `blip`

Mobs or players on a map.

- `group: group`
- `figure: figure`
- `color: u32` — Of the dot, and of the edge around a face; 0 for none.
- `size: f32` — Width and height, 2 to 32.
- `heading: bool` — An arrow shows where they look.
- `names: names` — Their names are written under them: never, those that were given one, all.
- `most: u32` — The nearest ones, 1 to 1024.

### enum `names`

- `none`
- `given`
- `all`

### record `radar`

- `blips: list<blip>`
- `reach: f32` — How far it reaches to the sides and up and down.
- `height: f32`
- `hide-sneaking: bool` — Those who sneak are not shown. Invisible ones never are.
- `fade: bool` — Who is higher or lower fades.
- `players-at-edge: bool` — Players out of the map are at its edge.

### record `grid`

- `chunks: u32` — The lines between chunks; not shown when they would be closer than 4 pixels.
- `regions: u32` — The lines between regions of 32 by 32 chunks.

### record `contents`

What every map may show.

- `kind: kind`
- `radar: option<radar>`
- `grid: option<grid>`
- `markers: bool` — The markers of this mod with their names.
- `marker-names: bool`
- `marker-size: f32` — Width and height of the pictures of markers, 4 to 32; since 0.4.15 up to 160.
- `arrow-size: f32` — The arrow of the player, 4 to 32, and its color.
- `arrow-color: u32`
- `opacity: f32` — 0 to 1.
- `background: u32` — Where nothing was seen yet.

### enum `corner`

- `top-left`
- `top`
- `top-right`
- `left`
- `right`
- `bottom-left`
- `bottom`
- `bottom-right`

### record `ring`

A ring of the frame around a map, from the map outwards.

- `width: u32` — 1 to 16.
- `color: u32`

### record `info`

A line of text. In it stand for themselves:  - `{x}`, `{y}`, `{z}`: the player's block; `{section}`: its height divided by 16 - `{chunk-x}`, `{chunk-z}`, `{region-x}`, `{region-z}` - `{mouse-x}`, `{mouse-y}`, `{mouse-z}`, `{mouse-biome}`: the land under the mouse on the map of a window; `{mouse-y}` and `{mouse-biome}` are `?` where nothing was seen, and the line is not there while the mouse is not on the map - `{biome}`, `{dimension}`: their names in the player's language - `{time}`, `{time-12}`: the time of the day in the game; `{clock}`, `{clock-12}`: the one of the player's computer; `{day}`: the number of the day - `{moon}`, `{weather}`: a word of `words` - `{light}`: the light of blocks at the player's feet; `{fps}`; `{speed}`: blocks a second  Since 0.4.15 also:  - `{time:HH:mm:ss}`, `{clock:h:mm a}`: the same times in a format of `HH`, `H`, `hh`, `h`, `mm`, `ss` and `a`; `{ticks:mm:ss}`: minutes and seconds since the day began - `{phase}`: `day`, `sunset`, `night` or `sunrise` as `set-phases` calls them - `{sky-light}`, `{full-light}`: the light of the sky, and the stronger of both - `{ground-speed}`: blocks a second to the sides, with two digits - `{dimension-id}`, `{player}`, `{zoom}`: pixels for a region of 512 blocks - `{mouse-block}`: the name of the block seen there; `{mouse-section}`, `{mouse-region-x}`, `{mouse-region-z}` - `{mouse-block: at }`, `{mouse-biome:}`: with what is behind the colon after it, and nothing of it where nothing was seen

- `text: string`
- `color: u32`
- `background: u32` — Behind the text.
- `above: bool` — Over the map instead of under it.
- `scale: f32` — 0.5 to 2, since 0.4.15 up to 5.

### record `words`

- `moon: list<string>` — From the full moon on, eight of them; others stay as empty texts.
- `weather: list<string>` — Clear, rain, thunder.
- `sides: list<string>` — North, east, south, west.

### record `minimap`

A map on the HUD that has the player in its middle. It is hidden with the HUD and under F3.

- `contents: contents`
- `corner: corner`
- `x: s32` — From that corner to the map with its frame and infos, towards the middle of the screen. In the upper right corner it goes out of the way of the icons of effects.
- `y: s32`
- `width: u32` — 32 to 1024, and never more than fits on the screen.
- `height: u32`
- `round: bool` — An ellipse instead of a rectangle.
- `turns: bool` — The map turns so that the player looks up; else north is up.
- `scale: f32` — Pixels of the GUI for a block, 0.03125 to 16; since 0.4.15 1/256 to 32.
- `frame: list<ring>`
- `side-color: u32` — The letters of the sides of the world on the frame; 0 for none.
- `cross-color: u32` — Lines through the middle; 0 for none.
- `infos: list<info>`
- `over-menus: bool` — Also while a menu is open.

### record `sheet`

A map in a window (`gui.draw`, operation 16). The client moves it with the left button and zooms with the wheel at the mouse, without a call into the mod.

- `contents: contents`
- `dimension: identifier`
- `x: f64` — The middle of the map.
- `z: f64`
- `scale: f32`
- `follow: bool` — Keeps the player in the middle until the map is moved.
- `infos: list<info>` — Over the lower edge of the map, those that are `above` at the upper one.
- `chosen: option<u32>` — The marker drawn bigger.

### record `sheet-state`

- `dimension: identifier`
- `x: f64`
- `z: f64`
- `scale: f32`
- `follow: bool`

### record `spot`

- `dimension: identifier`
- `position: vec3`

### record `marker`

A place with a name, on maps and in the world.

- `id: u32` — Any number of the mod's own.
- `name: string`
- `spots: list<spot>` — Where it is in each dimension it shows in. The client does not convert positions.
- `color: u32`
- `picture: option<identifier>` — A texture, tinted with the color (`mymod:textures/marker.png`); a diamond without one.
- `in-world: bool` — Is drawn in the world, if `signs` are set.
- `beam: bool` — Has a beam up to the sky there.
- `at-edge: bool` — Stays at the edge of maps it is not on.

### record `signs`

How markers show in the world.

- `size: f32` — Width of the picture, 4 to 64; it is as big from everywhere.
- `text-scale: f32` — 0.25 to 4; 0 for no text.
- `text: string` — `{name}` and `{distance}`.
- `text-angle: f32` — The text shows only within so many degrees around the crosshair; 180 for always.
- `nearest: f32` — Markers nearer or farther do not show; 0 for no limit.
- `farthest: f32`
- `beam-opacity: f32` — 0 to 1.
- `opacity: f32`

### flags `survey-options`

What is taken down of blocks and their light. Since 0.4.15.

- `bathymetry` — The ground under water counts, however deep it is.
- `see-through` — One sees through glass, water and the like.
- `biome-water` — Water has the color of its biome.
- `mix-grass` — Colors go over into each other where biomes meet.
- `mix-foliage`
- `mix-water`
- `plant-shadows`
- `shadows`
- `snow` — Snow covers what it lies on.
- `glass-is-open` — A roof of glass does not make a cave.
- `cave-light` — Caves show only where there is light.
- `nether-light` — The same on the roof of the Nether.
- `always-caves` — Caves are taken down under the open sky too.
- `always-surface` — The land is taken down also while the player is in a cave.
- `in-circle` — Chunks are taken down in a circle around the player, not in a square.

### record `survey-details`

Goes with `survey`. What was taken down already stays as it is. Since 0.4.15.

- `options: survey-options`
- `cave-radius: u32` — Chunks around the player whose caves are taken down, 0 to 64; 0 is only their own.
- `delay: u32` — Milliseconds a chunk that changed waits for more changes, 100 to 60000.
- `roof: u32` — So many blocks over the player make a cave, 1 to 100.
- `moonlight: f32` — The light of nights, 0 to 15; 3.5 is usual.
- `daylight: f32` — Added to the light of days, 0 to 5; 0.06 is usual.
- `lamps: f32` — How much brighter than their textures lamps are, 0 to 5; 1.2 is usual.
- `night-water: f32` — The least light of water at night, 0 to 5; 0.25 is usual.
- `water-blend: f32` — How much of its color water gives to the ground under it, 0 to 1; 0.5 is usual.
- `nether-tone: u32` — Added to nights: in the Nether, in the End and everywhere else.
- `end-tone: u32`
- `tone: u32`

### flags `shading-options`

- `smooth` — Flat ground beside a slope gets a little of its shadow.
- `land-over-caves` — Where a layer of caves has nothing, the land above shows dimly.
- `clear-caves` — Where a layer of caves has nothing, the map is clear and not black.

### record `shading`

How slopes are lit and heights are colored. Maps that are there already follow. With it the `look` does not count. Since 0.4.15.

- `options: shading-options`
- `least: f32` — What slopes multiply colors with: at least and at most, 0 to 5.
- `most: f32`
- `down: f32` — For ground that is lower than the one to the north-west, and for higher one.
- `up: f32`
- `smooth-down: f32` — The same for the ground beside slopes.
- `smooth-up: f32`
- `top: u32` — The height of the last color; 0 for the top of the world.
- `land: list<u32>` — Colors from the height 0 up, at most 2048.
- `water: list<u32>`
- `low-land: list<u32>` — From the bottom of the world up to 0.
- `low-water: list<u32>`
- `land-line: option<u32>` — Between two colors, and along shores; none without.
- `water-line: option<u32>`

### record `tinted`

A texture of the game or a mod, `mymod:textures/marker.png`, times a color. Since 0.4.15.

- `texture: identifier`
- `color: u32`
- `width: f32`
- `height: f32`

### record `writing`

How a text looks. Since 0.4.15.

- `color: u32` — 0 for the color of what it belongs to, where there is one.
- `background: u32` — Behind the text; 0 for none.
- `scale: f32` — 0.25 to 8.
- `shadow: bool`
- `bold: bool`

### enum `grid-lines`

- `none`
- `chunks`
- `chunks-and-regions`
- `regions`

### enum `filter`

Changes the colors of the land when it is drawn.

- `none`
- `grayscale`
- `sepia1`
- `sepia2`
- `sepia3`
- `brightness`

### record `kind-style`

What one kind of map has of its own.

- `grid: grid-lines`
- `grid-color: u32`
- `filter: filter`

### enum `blip-look`

- `dot`
- `icon`
- `outlined-icon` — With a black edge.
- `icon-on-pin`
- `outlined-icon-on-pin`

### flags `blip-options`

- `heading`
- `fade` — Who is higher or lower fades, down to a tenth 32 blocks away.
- `given-name` — What is written: the name it was given, the one of its team, the one of its kind, and the one of its kind where it has no icon.
- `team-name`
- `kind-name`
- `name-without-icon`

### record `blip-style`

- `group: group`
- `look: blip-look`
- `color: u32`
- `name-color: u32`
- `scale: f32` — 0.01 to 5.
- `options: blip-options`
- `most: u32` — The nearest ones, 1 to 1024.

### record `blip-pictures`

The pictures mobs and players are drawn with, turned to where they look. All are squares.

- `dot: identifier`
- `dot-heading: identifier`
- `chevron: identifier` — Over dots of those who are lower; upside down for those who are higher.
- `pin: identifier` — Over an icon, and under it in the color of the group.
- `pin-back: identifier`
- `pin-heading: identifier`
- `pin-heading-back: identifier`
- `outline: identifier` — Around the faces of players.

### flags `radar-options`

- `hide-sneaking`
- `hide-spectators`
- `hide-ridden` — Mobs that carry someone are not shown.
- `team-colors`
- `players-at-edge`

### record `radar-style`

- `blips: list<blip-style>`
- `pictures: blip-pictures`
- `options: radar-options`
- `reach: f32` — Half the width and half the height of the box around the player that it reaches.
- `height: f32`
- `names: writing` — The color is that of the blip.

### record `notes`

Two columns of text in the lower right corner of a map in a window. They pale under the mouse and let it through. Since 0.4.15.

- `rows: list<tuple<string, string>>` — At most 64.
- `colors: tuple<u32, u32>` — Of the two columns.
- `background: u32`
- `scale: f32` — 0.25 to 8.
- `margin: tuple<f32, f32>` — To the right and to the lower edge.
- `bar: option<tuple<f32, f32>>` — The upper and the right edge of a toolbar at the lower edge, in pixels of the GUI. The notes are above it when they would reach it.

### record `map-style`

The look of a map that is drawn with pictures. With it the grid, the radar and the arrow of the `contents` do not count, and all sizes and scales of the map are in pixels of the screen, whatever the GUI scale is. `opacity` is the one of the land alone. Since 0.4.15.

- `day: kind-style`
- `night: kind-style`
- `topography: kind-style`
- `biomes: kind-style`
- `caves: kind-style`
- `nether: kind-style` — Caves of a dimension with a ceiling.
- `radar: option<radar-style>`
- `player: list<tinted>` — The player, turned to where they look: one picture over the other.
- `marker-names: writing` — The names of markers, over them.
- `pointed: option<tinted>` — On maps in windows behind the marker under the mouse or the `chosen` one, which is not bigger then. The color 0 is that of the marker.
- `info-room: tuple<f32, f32>` — On maps in windows from the upper and the lower edge to the infos, in pixels of the GUI.
- `notes: option<notes>`

### enum `map-shape`

- `square`
- `wide` — As much wider than high as the window is, and the same on end.
- `tall`
- `circle`

### variant `map-place`

- `corner` — The `corner` of the minimap.
- `middle`
- `free(tuple<f32, f32>)` — The upper left corner as parts of the window, 0 to 1.

### enum `map-top`

- `north`
- `west`
- `ahead` — What the player looks at. Only circles turn.

### record `rim`

A picture over a whole round map.

- `picture: tinted`
- `inset: f32` — The land ends so far inside of the edge, as a part of the width, 0 to 0.2.
- `turns: bool` — It turns with the map.

### variant `map-frame`

- `rings` — The rings of the minimap.
- `sides(list<tinted>)` — Eight pictures with their middles on the edge, from the upper left corner on clockwise. The sides are stretched.
- `rim(rim)`

### flags `compass-sides`

- `north`
- `east`
- `south`
- `west`

### record `compass`

- `point: option<tinted>`
- `offset: f32` — From the edge outwards.
- `letters: writing`
- `sides: compass-sides`

### record `reticle`

Four lines that leave the middle open.

- `color: u32`
- `width: f32`
- `heading-color: u32` — The line to the north, or ahead of the player.
- `heading-width: f32`
- `inner: f32` — From the middle and from the edge.
- `outer: f32`
- `ahead: bool`

### flags `minimap-options`

- `inside-above` — Infos are on the map and not over or under it.
- `inside-below`
- `info-shadow`

### record `effect-icons`

The icons of effects on the HUD while the minimap is there.

- `hidden: bool`
- `offset: option<tuple<s32, s32>>` — How far they move; without it they are left of a minimap in the upper right corner.
- `vertical: bool` — Below each other, and from the other end.
- `reversed: bool`

### record `minimap-style`

Goes with `minimap`: its `width`, `height`, `round`, `turns`, `side-color`, `cross-color`, `x` and `y` do not count. Since 0.4.15.

- `base: map-style`
- `shape: map-shape`
- `size: f32` — A part of the height of the window, 0.01 to 1; never less than 128 pixels.
- `place: map-place`
- `margin: f32` — To the edge of the window, and to the infos.
- `top: map-top`
- `frame: map-frame`
- `compass: option<compass>`
- `reticle: option<reticle>`
- `options: minimap-options`
- `info-gap: f32` — Between two infos.
- `effects: option<effect-icons>` — `none` leaves them where they are.

### flags `waypoint-parts`

- `on-map`
- `picture`
- `name`
- `deviation` — `sign-style.deviation`.
- `on-bar` — On the locator bar of the game.
- `untinted` — The picture has its own colors.

### record `waypoint`

A marker with more to it. Since 0.4.15.

- `marker: marker`
- `name-color: u32`
- `beam-color: u32`
- `parts: waypoint-parts`

### flags `beam-parts`

- `still` — The inner part, which stands still, and the outer one, which turns. With one of them both are drawn and turn or do not. None for no beams.
- `turning`

### record `sign-style`

Goes with `signs`: beams are those of beacons, sizes are in pixels of the screen, texts are over the pictures, distances are those from the player's feet. Since 0.4.15.

- `beam: beam-parts`
- `fade: f32` — Who comes nearer than `signs.nearest` and so many blocks sees them fade.
- `text: writing`
- `height-angle: f32` — The text also needs to be within so many degrees up and down, 90 for always; `signs.text-angle` is to the sides then.
- `picture-angle: f32` — The picture shows within so many degrees to the sides, 180 for always.
- `deviation: string` — Under the picture: `{dx}`, `{dy}`, `{dz}` from the player to the marker.
- `in-view: bool` — What is farther than the player sees is drawn as if it were there.

### record `auto-map-state`

Land from the files of the world that is being taken down.

- `done: u32` — Regions of 32 by 32 chunks.
- `all: u32`
- `running: bool`

### record `land`

What was seen at a place.

- `y: s32` — Of the highest block, or of the water.
- `water-depth: u32`
- `biome: identifier`

### `set-survey: func(survey: option<survey>)`

`none` takes nothing down. What was seen already stays. With several mods each thing is taken down that one of them asks for.

### `set-look: func(look: look)`

With several mods the look of the first one counts.

### `set-survey-details: func(details: option<survey-details>)`

With several mods those of the first one count. Since 0.4.15.

### `set-shading: func(shading: option<shading>) -> result<_, string>`

With several mods the first one counts. A list without colors is an error. Since 0.4.15.

### `set-minimap: func(minimap: option<minimap>) -> result<_, string>`

At most 8 infos and 8 rings.

### `set-words: func(words: words)`

### `set-phases: func(words: list<string>)`

The words for day, sunset, night and sunrise. Since 0.4.15.

### `set-markers: func(markers: list<marker>) -> result<_, string>`

Replaces all markers of this mod, at most 4096, with 16 spots each.

### `set-signs: func(signs: option<signs>)`

### `set-minimap-style: func(style: option<minimap-style>) -> result<_, string>`

Since 0.4.15.

### `minimap-place: func() -> option<tuple<s32, s32, s32, s32>>`

Where the minimap is with its style as they were set last, also when it was not drawn yet: x, y, width and height as in `gui.layout`. Since 0.4.15.

### `set-sheet-style: func(id: u32, style: option<map-style>) -> result<_, string>`

For a map of `set-sheet`; it goes with the map. The wheel doubles and halves the scale then, markers with `at-edge` stay at the edge, who is under the mouse has a tooltip, and the block of a click is outlined until the mouse leaves it. Since 0.4.15.

### `set-waypoints: func(waypoints: list<waypoint>) -> result<_, string>`

Like `set-markers`, instead of them. Since 0.4.15.

### `set-sign-style: func(style: option<sign-style>)`

Since 0.4.15.

### `flash: func(picture: option<tinted>, text: string, milliseconds: u32)`

Shows a picture or a text in the middle of the minimap for so many milliseconds, at most 10000. Since 0.4.15.

### `set-sheet: func(id: u32, sheet: option<sheet>) -> result<_, string>`

Makes or changes a map for windows, at most 8. The place, the scale and whether it follows are those of the record, so begin with `sheet-state-of` to leave them as the player set them.

### `sheet-state-of: func(id: u32) -> option<sheet-state>`

### `pointed-at: func(id: u32) -> option<tuple<s32, s32>>`

The block under the mouse, x and z, while the mouse is on this map. Since 0.4.15.

### `mapped: func() -> list<identifier>`

The dimensions there are maps of in this world.

### `land-at: func(dimension: identifier, x: s32, z: s32) -> option<land>`

### `forget: func(dimension: option<identifier>)`

Forgets the maps of a dimension, or of all of them, in this world. They cannot be brought back; what is around the player is taken down anew.

### `save-picture: func(dimension: identifier, kind: kind) -> result<_, string>`

Paints all that is known of a dimension into one PNG in the folder of screenshots, a pixel for a block, or for 2, 4, ... blocks when it would have more than 65536 to a side or 2^30 in all. The map handler hears when it is done.

### `forget-region: func(dimension: identifier, x: s32, z: s32)`

Forgets one region of 512 by 512 blocks, by its number, in all its layers. Since 0.4.15.

### `heights-of: func(dimension: identifier) -> tuple<s32, s32>`

The lowest and the highest block of a dimension. Since 0.4.15.

### `in-cave: func() -> bool`

Whether the player is in a cave, as the maps see it. Since 0.4.15.

### `auto-map: func(layers: bool) -> result<_, string>`

Takes down all chunks that the files of the player's own world have of the dimension they are in, from the player outwards; with `layers` also all caves. Only in a world of this client. Since 0.4.15.

### `stop-auto-map: func()`

### `auto-mapped: func() -> option<auto-map-state>`

`none` before the first one. Since 0.4.15.

## Интерфейс `map-handler`

What the player does on maps in windows. Optional: a mod that exports it is built for the world `map-mod`. Since 0.4.14.

### record `map-click`

- `sheet: u32`
- `dimension: identifier`
- `x: s32` — The block under the mouse, and its height if it was seen.
- `y: option<s32>`
- `z: s32`
- `marker: option<u32>` — The marker there.
- `button: u32` — 0 left, 1 right, 2 middle.
- `double: bool` — The second of two quick clicks at one place.
- `mouse-x: s32` — The mouse on the screen.
- `mouse-y: s32`
- `shift: bool`
- `control: bool`

### variant `map-event`

- `click(map-click)` — A button came up where it went down; moving a map is no click.
- `moved(u32)` — The player moved or zoomed a map; at most once a tick.
- `saved(result<string, string>)` — `save-picture` is done: the name of the file, or why there is none.

### `on-map: func(event: map-event)`

## Интерфейс `stages`

A stage (API 0.4.244): a small world of bodies that no server knows of, seen from one side without perspective in the mod's window. A mod shows with it how its machines work: blocks look and turn there as they do in the world.  A client has one stage, and the mod that opened it last has it. What is on it are bodies of `moving`, made with `create` in the dimension `tachyon:stage`: there the client takes `create`, `set-places`, `change-blocks`, `set-machine` and `remove` too. Their blocks do not tick; what a machine does the mod says with `numbers`, `look-parts.set` for the body, and `moving.change-blocks`. Lines, planes and texts come with `scene`, drawn in the dimension `tachyon:stage`. `numbers`, `slots` and `light` are also for bodies a mod of a client makes in the world (`moving`). The particles of `effects.spawn-particles` with that dimension fly there, through blocks and in full light, and go on with `tick`.  It shows where the window draws the operation 60 (`gui.draw`). On a server everything here is refused.

### `open: func() -> bool`

Opens an empty stage in place of the one there was; whether there can be one.

### `close: func()`

The stage is gone with all that was on it.

### `tick: func()`

A tick of the stage begins. What is said of places until the next one is seen on its way there from where it was.

### record `sight`

How it is looked at: a point `p` of the stage is `scale` pixels of the window times `Rx(pitch) · Ry(yaw) · (p - middle)` from the middle of the picture, x to the right, y up and z to who looks.

- `yaw: f32` — Degrees about y, and after that about x.
- `pitch: f32`
- `scale: f32` — How many pixels of the window a block is long, above 0 and up to 1024.
- `middle: vec3`

### `look: func(sight: sight, at-once: bool) -> bool`

Looks from somewhere else from this tick on, or `at-once`.

### `lights: func(ways: option<tuple<vec3, vec3>>) -> bool`

The ways to the two lights on everything there, x to the right, y up and z to who looks: they stand still when the stage turns. A side is as bright as 0.4 and 0.6 of what it faces of the two, at most 1. Without them, as at first, the sides of blocks are as bright as in the world.

### `numbers: func(body: body-id, pos: block-pos, values: list<s32>) -> bool`

All numbers of a machine of a body, in the order of its `values` in `mod.toml`: its look shows them, and they move as those of a machine of the world do when the server tells of new ones. An empty list takes back what was said (API 0.4.256): the numbers that come next stand there at once.

### `slots: func(body: body-id, pos: block-pos, stacks: list<item-stack>) -> bool`

What is in the slots of a machine of a body, from its first slot on: its look shows them.

### `light: func(body: body-id, level: option<u32>) -> bool`

How bright a body is from now on, 0 to 15; without a level it stands in the sun on a stage and in the light of the world there, as all do at first.

### `crack: func(body: body-id, pos: block-pos, stage: option<u32>) -> bool`

How far a block of a body is dug, 0 to 9: it has the cracks of a block of the world. Without a stage it has none again.

### `break-effects: func(pos: block-pos, block: string) -> result<_, string>`

The pieces a block breaks into fly there, without a sound: a state as in `set-block`, and a place of the stage.

### record `actor`

Somebody on the stage.

- `kind: identifier` — The type of the entity, as `minecraft:parrot`.
- `at: vec3` — Where its feet are.
- `yaw: f32` — Degrees.
- `head-yaw: f32`
- `pitch: f32`
- `data: list<tuple<u32, s32>>` — Numbers of its entity data by their index, as the protocol of the game has them.
- `on-ground: bool` — It stands on something. One that does not beats its wings, if it has some.
- `dances: bool` — As beside a jukebox that plays: a parrot dances.
- `hurt: bool` — It was hurt just now: it is red for ten ticks, as in the world.
- `stack: option<item-stack>` — What a `minecraft:item` is. It turns and bobs by itself.

### `put-actor: func(id: u32, actor: actor) -> result<_, string>`

Puts somebody on the stage under a number of the mod, or moves who has it.

### `remove-actor: func(id: u32) -> bool`

### `names: func(id: u32, names: list<tuple<u32, string>>) -> bool`

What its entity data calls by a name and not by a number (API 0.4.260), by the index: what a `minecraft:villager` is, its people, its work and its level, `minecraft:plains minecraft:farmer 2` (19, and 20 of a zombie villager), or which cat or wolf somebody is, `minecraft:pale`. Names not told stay as they are. False when there is no such number.

### `begin-actor: func(id: u32, stride: f32, body-yaw: f32) -> bool`

How somebody who was put on the stage just now begins (API 0.4.251): `stride` is how fast its legs go, 1 as on a walk, which comes to rest by itself, and its body looks to `body-yaw`, in degrees, and turns after its head by itself as ever. Without this call it stands at rest, its body under its head. False when there is no such number.

### `wear: func(id: u32, worn: option<worn-model>) -> bool`

Puts a model on somebody on the stage, as `view.wear-model` does in the world, or takes it off with `none`. They wear it until they go. False when there is no such number, or no such place on them.

### `equip: func(id: u32, slots: list<tuple<u32, item-stack>>) -> bool`

What somebody on the stage holds and wears, by the numbers the protocol of the game has for its slots: 0 and 1 the main hand and the other, 2 to 5 feet, legs, chest and head, 6 the body, 7 the saddle. An empty stack takes it off, slots not named stay as they are. False when there is no such number or no such slot.

### `resemble: func(id: u32, save: string, size: f32) -> result<_, string>`

API 0.4.254: how a mob on the stage looks by what the save of the game has of it, as `entities.data` gives it for an empty path: its variant, color, size, age, trade and the like, over what the numbers of `actor` say. What it holds and wears is for `equip`. And how many times bigger it stands there than its kind, above 0 and up to 100. It stays so while the type of the actor does. Refused for a number nobody has and what is no SNBT of a compound, of up to 64 KiB.

## Интерфейс `skies`

The sky as a mod draws it (API 0.4.244): planets, stars of its own, a haze. What it draws is behind the whole world, over the sky of the game, and goes with the eye: it never comes nearer. Ignored on a server. A shader pack draws the pieces with its own programs, without `cut` and `grain`, and what the sky becomes is up to it. A view through a portal shows them too: `others` says into which other dimensions somebody looks.  A mod keeps shapes under names and says once a tick where they are; the client moves them in between, in every frame, without asking the mod. `textures` makes the pictures on them.

### `put-shape: func(`

Keeps a shape under a name of 1 to 64 small letters, digits, `_`, `-`, `.` and `/`, in place of the one that had it. It is made of quads. `corners` has five numbers for each corner: its place x, y, z and u, v on the texture, which repeats beyond 0 and 1. From the side they are counter-clockwise from a quad is its front. `colors` has a color for each corner, `0xAARRGGBB`, or nothing: all are white then.  `twinkles` has three numbers for each corner, or nothing: how much `m` it twinkles (0 to 1), how fast `s` and from where `o`. Its alpha is then multiplied by `1 - m + m * sin(s * seconds + o)`, not below 0.  A shape has at most 65536 corners, all those of a mod together 262144, and there are at most 256 of them. Those that are drawn already keep the shape they had.

### `remove-shape: func(name: string) -> bool`

### record `piece`

One shape in the sky.

- `number: u32` — Which one of the last drawing this was: the client moves it here from there. Those of a number that was not there, or had another shape, are here at once. Numbers are different within a drawing.
- `shape: string`
- `texture: option<identifier>` — `minecraft:block/stone`, or one of `textures`; without one it has only its colors.
- `place: tuple<f32, f32, f32>` — Counted from the eye, along the axes of the world. Only the direction matters, and how big it is for how far: nothing hides behind the world or in front of it.
- `turn: tuple<f32, f32, f32, f32>` — A quaternion: x, y, z, w.
- `size: f32`
- `shift: tuple<f32, f32>` — What u and v get.
- `color: u32` — Multiplies those of the corners, `0xAARRGGBB`.
- `glows: bool` — Its color is added to what is behind it.
- `smooth: bool` — The pixels of its texture go over into each other.
- `both-sides: bool` — Seen from behind too.
- `cut: f32` — What is less opaque than this, 0 to 1, is not drawn at all, as `alpha < 0.1` in the game's old shader `position_tex_color`. 0 draws everything.
- `grain: u32` — A `smooth` texture is as if each of its pixels were so many by so many, 1 to 16: with 4 the pixels stay squares and go over into each other only in the outer eighths of them, as those of a picture painted four times as large.

### record `look`

What becomes of the sky and the fog of the game. Each number is 0 to 1.

- `sky: u32` — The color the sky goes to; its alpha says how far.
- `fog: u32` — The same of the fog.
- `fog-range: option<tuple<f32, f32, f32>>` — Where the fog begins and where it hides everything, in blocks, and how far it goes to that. The sky lies in it as well, some 100 to 500 blocks away.
- `sunrise: f32` — How much of the sunrise, of the sun and the moon, and of the stars is left.
- `lights: f32`
- `stars: f32`
- `clouds: bool` — Whether the clouds show.
- `hidden: bool` — Nothing of the game's sky is drawn, neither its color nor its lights: behind the pieces is the color of the fog (`SkyType.NONE`). A shader pack still draws its own, with the sun it may have, as Iris has it.

### `draw: func(dimension: identifier, pieces: list<piece>, look: option<look>, ticks: u32) -> result<_, string>`

The sky of a dimension is this from now on, in place of the one this mod had drawn there. The skies of different dimensions are apart, at most 8 of a mod; one of another dimension than the player's shows only through portals. The pieces are drawn in their order, at most 1024, whatever hides the sky hides them too. They and the look go over from the last drawing in so many ticks, 0 to 20; one that draws once a tick says 1. Of two mods with a look for one dimension the one loaded last has it.

### `clear: func()`

The sky is that of the game again, in all dimensions.

### `set-horizon: func(dimension: identifier, height: option<f32>) -> result<_, string>`

From an eye below this height the lower half of the sky of a dimension is black (API 0.4.269): 63 in the game, the bottom of the world in a superflat one. `none` leaves it to the game. It needs no drawing, `clear` takes it back too. At most 8 dimensions of a mod, together with those of `set-dark-edges`.

### `set-dark-edges: func(dimension: identifier, darken: bool) -> result<_, string>`

Whether the edges of the screen darken in this dimension with the darkness at the eye (API 0.4.269), as they do in the game. They still redden at the border of the world. `clear` brings them back.

### record `beyond`

A dimension that shows through a portal now, and where the eye is in it: carried through the nearest portal that leads there.

- `dimension: identifier`
- `eye: tuple<f64, f64, f64>`

### `others: func() -> list<beyond>`

The other dimensions the player sees through portals now, for a mod that draws the sky there too.

## Мир `game-mod`



- import `log`
- import `host`
- import `storage`
- import `scheduler`
- import `game`
- import `world`
- import `entities`
- import `inventory`
- import `registries`
- import `commands`
- import `events`
- import `hud`
- import `mods`
- import `permissions`
- import `channel`
- import `keys`
- import `screens`
- import `machines`
- import `recipes`
- import `settings`
- import `view`
- import `textures`
- import `scene`
- import `pulses`
- import `emitters`
- import `food`
- import `overlays`
- import `lenses`
- import `networks`
- import `pack-files`
- export `handler`
## Мир `events-next-mod`

A mod that receives additional event hooks (API 0.4.270).

- include `game-mod`
- import `events-next`
- export `event-next-handler`
## Мир `machine-mod`

A mod with machines.

- include `game-mod`
- export `machine-handler`
## Мир `mob-mod`

A mod that drives mobs of its own. Since 0.4.3.

- include `game-mod`
- import `mobs`
- export `mob-handler`
## Мир `client-mod`

A mod with an interface on the client. Since 0.4.6.

- include `game-mod`
- import `catalog`
- import `gui`
- import `menus`
- import `files`
- import `resource-files`
- export `gui-handler`
## Мир `settings-mod`

A mod that hears when its settings change. Since 0.4.5. A mod that wants several handlers at once writes a world of its own: `include tachyon:api/game-mod@0.4.0;` and an `export` for each.

- include `game-mod`
- export `settings-handler`
## Мир `tooltip-mod`

A mod that adds lines to the tooltips of items. Since 0.4.5.

- include `game-mod`
- export `tooltip-handler`
## Мир `tooltip-things-mod`

A mod that shows rows of things in the tooltips of items (API 0.4.171).

- include `game-mod`
- export `tooltip-things-handler`
## Мир `aim-mod`

A mod that shows which blocks a tool takes beside the one looked at (API 0.4.194).

- include `game-mod`
- export `aim-handler`
## Мир `attack-mod`

A mod that hears of every attack of the player on the client (API 0.4.229).

- include `game-mod`
- export `attack-handler`
## Мир `click-guess-mod`

A mod whose items swing the arm of the player at once (API 0.4.229).

- include `game-mod`
- export `click-guess-handler`
## Мир `steer-mod`

A mod that moves its mobs itself while the player steers them (API 0.4.269).

- include `game-mod`
- export `steer-handler`
## Мир `transfer-mod`

A mod that lays the recipes of a viewer out in its menus itself (API 0.4.229).

- include `client-mod`
- export `transfer-handler`
## Мир `slot-mod`

A mod that changes what the mouse does to the slots of menus. Since 0.4.9.

- include `game-mod`
- export `slot-handler`
## Мир `schematic-mod`

A mod that works with schematics and hears the keys and the mouse in the world. Since 0.4.11.

- include `client-mod`
- import `schematics`
- import `builds`
- export `schematic-handler`
- export `input-handler`
## Мир `map-mod`

A mod with maps that hears the clicks on them. Since 0.4.14.

- include `client-mod`
- import `maps`
- export `map-handler`
## Мир `item-mod`

A mod with items that do something. Since 0.4.8.

- include `game-mod`
- import `items`
- export `item-handler`
## Мир `effect-mod`

A mod that hears what happens to effects. Since 0.4.17.

- include `game-mod`
- import `effects`
- export `effect-handler`
## Мир `lying-mod`

A mod that makes something of things that lie in the world (API 0.4.159).

- include `game-mod`
- import `lying`
- export `lying-handler`
## Мир `expiry-mod`

A mod that hears of things whose time in the world is up (API 0.4.232).

- include `game-mod`
- import `lying`
- export `expiry-handler`
## Мир `lying-tick-mod`

A mod that hears in every tick of things that lie in the world (API 0.4.244).

- include `game-mod`
- import `lying`
- export `lying-tick-handler`
## Мир `tnt-mod`

A mod whose TNT goes off in its own way (API 0.4.159).

- include `game-mod`
- export `tnt-handler`
## Мир `projectile-mod`

A mod that shoots projectiles by itself and hears of hits. Since 0.4.18.

- include `happening-mod`
- import `projectiles`
## Мир `riding-mod`

A mod that puts players and mobs on vehicles and seats. Since 0.4.22.

- include `game-mod`
- import `riding`
## Мир `terminal-mod`

A mod whose machines have menus with a list of what a storage holds (API 0.4.155).

- include `machine-mod`
- import `terminals`
- export `terminal-handler`
## Мир `crafting-window-mod`

A mod with crafting orders in the menus of its machines (API 0.4.160).

- include `terminal-mod`
- import `crafting-windows`
- export `crafting-window-handler`
## Мир `entity-menu-mod`

A mod whose entities carry menus with slots (API 0.4.150).

- include `game-mod`
- import `entity-menus`
- export `entity-menu-handler`
## Мир `merchant-mod`

A mod whose mobs trade with players as villagers do (API 0.4.269).

- include `game-mod`
- import `merchants`
- export `merchant-handler`
## Мир `login-mod`

A server mod that lets players in: logins, its databases and dialogs. Since 0.4.39.

- include `game-mod`
- import `logins`
- import `database`
- export `login-handler`
## Мир `structure-mod`

A mod whose code builds structures and runs template processors. Since 0.4.67.

- include `game-mod`
- export `structure-handler`
## Мир `block-mod`

A mod whose blocks hear of their random ticks. Since 0.4.78.

- include `game-mod`
- export `block-handler`
## Мир `tree-mod`

A mod whose code makes the trees of its saplings (API 0.4.178).

- include `game-mod`
- export `tree-handler`
## Мир `dig-mod`

A mod that hears how players dig (since 0.4.79).

- include `game-mod`
- export `dig-handler`
## Мир `harvest-mod`

A mod that lends tools enchantments for the loot of blocks and changes the experience players get (API 0.4.190).

- include `game-mod`
- export `harvest-handler`
## Мир `pickup-mod`

A mod that takes what players pick up (since 0.4.83).

- include `game-mod`
- export `pickup-handler`
## Мир `hands-mod`

A mod that fills up what the hands of players use (API 0.4.230).

- include `game-mod`
- export `hands-handler`
## Мир `dig-speed-mod`

A mod that says how fast players dig (since 0.4.96).

- include `game-mod`
- export `dig-speed-handler`
## Мир `pick-mod`

A mod that says which item the pick-block key gives for its blocks (API 0.4.124).

- include `game-mod`
- export `pick-handler`
## Мир `touch-mod`

A mod that hears who is in its blocks and fluids or stands on them (API 0.4.168).

- include `game-mod`
- export `touch-handler`
## Мир `note-mod`

A mod that hears note blocks play (API 0.4.150).

- include `game-mod`
- export `note-handler`
## Мир `use-on-mod`

A mod whose items do something to blocks (API 0.4.145).

- include `game-mod`
- export `use-on-handler`
## Мир `click-mod`

A mod that hears clicks on blocks with its items' left button or with an empty hand (API 0.4.194).

- include `game-mod`
- export `click-handler`
## Мир `stacking-mod`

A mod whose items do something to the stacks they are clicked on in a menu (API 0.4.157).

- include `game-mod`
- export `stacking-handler`
## Мир `dispense-mod`

A mod that says what dispensers do with its items (API 0.4.130).

- include `game-mod`
- export `dispense-handler`
## Мир `bone-meal-mod`

A mod that says what bone meal does to its blocks (API 0.4.244).

- include `game-mod`
- export `bone-meal-handler`
## Мир `entity-hit-mod`

A mod that hears players hit entities (API 0.4.244).

- include `game-mod`
- export `entity-hit-handler`
## Мир `sleep-mod`

A mod that has its say in who sleeps (API 0.4.266).

- include `game-mod`
- export `sleep-handler`
## Мир `crafting-mod`

A mod whose code makes recipes of crafting grids (API 0.4.137).

- include `game-mod`
- export `crafting-handler`
## Мир `assembly-mod`

A mod whose code says what crafting recipes make (API 0.4.229): those of its types and of its items.

- include `game-mod`
- export `assembly-handler`
## Мир `station-mod`

A mod whose code says what grindstones and anvils make (API 0.4.269).

- include `game-mod`
- export `station-handler`
## Мир `ingredient-mod`

A mod whose code tests ingredients of recipes of the game's types (API 0.4.190).

- include `game-mod`
- export `ingredient-handler`
## Мир `item-predicate-mod`

A mod whose code tests item predicates of advancements (API 0.4.190).

- include `game-mod`
- export `item-predicate-handler`
## Мир `background-mod`

A mod that does long work on a thread of its own (API 0.4.151).

- include `game-mod`
- import `background`
- export `background-handler`
## Мир `web-mod`

A mod that asks the web and hears when something came from there (API 0.4.244).

- include `game-mod`
- import `web`
- export `web-handler`
## Мир `looting-mod`

A mod that says how much looting counts for what a mob leaves (API 0.4.194).

- include `game-mod`
- export `looting-handler`
## Мир `block-hit-mod`

A mod that hears players hit its blocks (API 0.4.125).

- include `game-mod`
- export `block-hit-handler`
## Мир `generator-mod`



- include `game-mod`
- export `generator-handler`
## Мир `biome-mod`

A mod whose code chooses the biomes of dimensions. Since 0.4.70.

- include `game-mod`
- export `biome-handler`
## Мир `carver-mod`

A mod whose code cuts caves. Since 0.4.74.

- include `game-mod`
- export `carver-handler`
## Мир `feature-mod`

A mod whose code puts the blocks of features (API 0.4.193).

- include `game-mod`
- export `feature-handler`
## Мир `layout-mod`

A mod whose code makes structures while the world is made (API 0.4.269).

- include `game-mod`
- export `layout-handler`
## Мир `happening-mod`

A mod that hears of more than `events` has. Since 0.4.8.

- include `game-mod`
- import `happenings`
- export `happening-handler`
## Мир `chunk-mod`

A mod that hears chunks come into the world and go out of it (API 0.4.232).

- include `game-mod`
- export `chunk-handler`
## Мир `machine-life-mod`

A mod that hears its machines come and go with their chunks (since API 0.4.110).

- include `game-mod`
- export `machine-life-handler`
## Мир `machine-settle-mod`

A mod that keeps in memory what its machines hold (API 0.4.147).

- include `game-mod`
- export `machine-settle-handler`
## Мир `machine-world-mod`

A mod that has all its machines work in one call a tick (API 0.4.226).

- include `game-mod`
- export `machine-world-handler`
## Мир `old-data-mod`

A mod whose machines were saved in another way by its older versions (API 0.4.162).

- include `game-mod`
- export `old-data-handler`
## Мир `old-item-mod`

A mod that says what single things of worlds of Forge become (API 0.4.232).

- include `game-mod`
- export `old-item-handler`
## Мир `old-entity-mod`

A mod that reads what Forge saved of the entities it has others for now (API 0.4.193).

- include `game-mod`
- export `old-entity-handler`
## Мир `data-reload-mod`

A mod that hears that the data packs were loaded again (since API 0.4.110).

- include `game-mod`
- export `data-reload-handler`
## Мир `menu-mod`

A mod that hears players open and close its menus (since API 0.4.114).

- include `game-mod`
- export `menu-handler`
## Мир `inventory-mod`

A mod whose machines keep their own containers (API 0.4.134).

- include `game-mod`
- export `inventory-handler`
## Мир `menu-text-mod`

A mod that hears what players type into the fields of its menus (API 0.4.158).

- include `game-mod`
- export `menu-text-handler`
## Мир `carry-mod`

A mod that says what players may lift and carry about (API 0.4.225): `carrying`.

- include `game-mod`
- import `carrying`
- export `carry-handler`
## Мир `keyboard-mod`

A client mod whose menus or windows take the whole keyboard (API 0.4.244): `keyboard`.

- include `game-mod`
- import `keyboard`
- export `keyboard-handler`
## Мир `moving-mod`

A mod with bodies of blocks off the grid (API 0.4.244): `moving`.

- include `game-mod`
- import `moving`
- export `body-handler`
## Мир `physics-mod`

A mod with bodies of blocks that live (API 0.4.244): `physics` and `moving`.

- include `moving-mod`
- import `physics`
- export `physics-handler`
## Мир `look-parts-mod`

A mod that moves models from code (API 0.4.244): `look-parts`.

- include `game-mod`
- import `look-parts`
## Мир `stage-mod`

A client mod with a stage in its window (API 0.4.244): `stages`, `moving` and `look-parts`.

- include `client-mod`
- import `stages`
- import `moving`
- import `look-parts`
## Мир `window-tick-mod`

A client mod with windows that hold the world still and go on by themselves (API 0.4.244).

- include `client-mod`
- export `window-tick-handler`
## Мир `sky-mod`

A client mod with a sky of its own (API 0.4.244): `skies`.

- include `client-mod`
- import `skies`
## Мир `held-looks-mod`

A client mod that animates what is held (API 0.4.244): `held-looks`.

- include `game-mod`
- import `held-looks`
## Мир `held-models-mod`

A client mod that poses what is held by itself (API 0.4.259): `held-models`.

- include `game-mod`
- import `held-models`
## Мир `frame-mod`

A client mod that hears every frame of the picture (API 0.4.259).

- include `held-models-mod`
- export `frame-handler`
## Мир `lights-mod`

A client mod with lamps that go about (API 0.4.249): `lights`.

- include `client-mod`
- import `lights`
## Мир `menu-slot-mod`

A mod that takes part in clicks on the menus of its machines (since API 0.4.115).

- include `game-mod`
- export `menu-slot-handler`
## Мир `resource-reload-mod`

A client mod that hears that the resource packs changed (API 0.4.179).

- include `game-mod`
- export `resource-reload-handler`
## Мир `motion-mod`

A mod that hears how players jump and land (API 0.4.179).

- include `game-mod`
- export `motion-handler`
## Мир `rail-mod`

A mod that hears of minecarts on its rails (API 0.4.179).

- include `game-mod`
- export `rail-handler`
## Мир `loot-mod`

A mod with loot by code: functions, conditions, entries and modifiers of loot tables, and what mobs drop (API 0.4.179).

- include `game-mod`
- export `loot-handler`
## Мир `damage-mod`

A mod that hears every hit before it is dealt, with what struck, a critical blow and the push (API 0.4.179).

- include `game-mod`
- export `damage-handler`
## Мир `living-mod`

A mod that asks more of living things (API 0.4.194): `living`.

- include `game-mod`
- import `living`
## Мир `step-mod`

A mod that hears when living things it watches come to another block (API 0.4.194).

- include `living-mod`
- export `step-handler`
## Мир `lightning-mod`

A mod that hears where lightning strikes (API 0.4.244).

- include `game-mod`
- export `lightning-handler`
## Мир `lightning-spawn-mod`

A mod that hears lightning bolts enter the world (API 0.4.264).

- include `game-mod`
- export `lightning-spawn-handler`
## Мир `launch-mod`

A mod that hears the arrows the game's bows, crossbows and dispensers shoot (API 0.4.190).

- include `game-mod`
- export `launch-handler`
## Мир `shot-tick-mod`

A mod whose projectiles of `[[projectiles]]` with `tick = true` run its code every tick (API 0.4.229).

- include `game-mod`
- export `shot-tick-handler`
## Мир `hurt-mod`

A mod that hears what hits do to the health, after armour, and that they were dealt (API 0.4.190).

- include `game-mod`
- export `hurt-handler`
## Мир `spared-mod`

A mod that hears hits that do nothing to a player in creative mode (API 0.4.239).

- include `game-mod`
- export `spared-handler`
## Мир `impact-mod`

A mod that hears projectiles before they hit (API 0.4.179).

- include `game-mod`
- export `impact-handler`
## Мир `dig-progress-mod`

A mod that hears players start and stop digging (API 0.4.179).

- include `game-mod`
- export `dig-progress-handler`
## Мир `fluid-offer-mod`

A mod whose code says how much fluid its ports with `asks` take (API 0.4.179).

- include `game-mod`
- export `fluid-offer-handler`
## Мир `fluid-store-mod`

A mod whose code is the tanks behind its ports with `code` (API 0.4.244).

- include `game-mod`
- export `fluid-store-handler`
## Мир `shot-mod`

A mod that hears every projectile before it hits somebody or a block (API 0.4.180).

- include `game-mod`
- export `shot-handler`
## Мир `teleport-mod`

A mod that hears entities about to teleport, and stops them or sends them elsewhere (API 0.4.180).

- include `game-mod`
- export `teleport-handler`
## Мир `suggestion-mod`

A mod whose code works out what arguments of its commands suggest from what is typed (API 0.4.180).

- include `game-mod`
- export `suggestion-handler`
## Мир `portal-mod`

A mod that hears entities about to go through portals, and stops them or sends them elsewhere (API 0.4.182).

- include `game-mod`
- export `portal-handler`
## Мир `animation-mod`

A mod that does what keyframes of the animations of its models ask for (API 0.4.185).

- include `game-mod`
- export `animation-handler`
## Мир `book-mod`

A mod that makes pages of books of Mantle by its code, as the original's transformers do (API 0.4.190).

- include `game-mod`
- export `book-handler`
