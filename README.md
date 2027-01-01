# SDK для модов Invasion

[In English](#in-english)

Tachyon — независимые клиент и сервер на Rust, совместимые с Minecraft: Java Edition 26.3; Invasion — надстройка над ним. Мод для них — не Java, а компонент WebAssembly и описание в `mod.toml`. Он работает на сервере, на клиенте или там и там. Здесь лежит всё, что нужно его коду.

| Папка | Что в ней |
|---|---|
| [`sdk`](sdk) | крейт `tachyon-sdk` — слой над API для модов на Rust; обзор — в начале [`sdk/src/lib.rs`](sdk/src/lib.rs); схема `mod.toml` для редакторов — [`sdk/mod.schema.json`](sdk/mod.schema.json) |
| [`wit`](wit) | описание API с пояснениями: пакет из файлов по темам, общее и описание пакета — в [`api.wit`](wit/api.wit), миры — в [`worlds.wit`](wit/worlds.wit); привязки берут всю папку. Моды, собранные для прежних версий 0.1–0.3, не запускаются |
| [`examples`](examples) | примеры модов |
| [`libs`](libs) | открытые крейты со своими версиями, см. ниже |
| [`docs`](docs) | руководства, см. ниже |

## Руководства

- [`MODS.md`](docs/MODS.md) — главное: что пишут в `mod.toml`, что делает код, какие файлы игра понимает и какие есть пределы.
- [`MOD_API.md`](docs/MOD_API.md) — справочник всех функций и типов API.
- [`MODDING.md`](docs/MODDING.md) — что появилось в каждой версии API, обещания совместимости и чего пока нет.
- [`PORTING.md`](docs/PORTING.md) — как перенести мод с Minecraft.

В API 0.4.264 пример `selftest` показывает оба события молнии: появление сущности (`lightning-spawn-handler`) и удар в первом тике (`lightning-handler`).

В них часто встречается `cargo tachyon` — программа из набора разработчика, которая создаёт мод из шаблона, пакует его и проверяет в игре. Здесь лежит её открытая часть, `new` и `build` ([`libs/cargo-tachyon`](libs/cargo-tachyon)); собрать мод можно и без неё.

## Свой мод

Нужен Rust с [rustup.rs](https://rustup.rs) и цель сборки:

```sh
rustup target add wasm32-wasip2
```

`Cargo.toml`:

```toml
[package]
name = "greeter"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
tachyon-sdk = "0.4.272"

[profile.release]
opt-level = 3            # для скорости: с "s" мод медленнее на 3–10 % и меньше на 2–9 %
lto = true
codegen-units = 1
strip = "debuginfo"      # имена функций остаются: с ними падение мода понятно
```

`mod.toml`:

```toml
#:schema https://gitlab.com/invasion-mc/sdk/-/raw/v0.4.272/sdk/mod.schema.json

[mod]
id = "greeter"
name = "Greeter"
version = "0.1.0"
api = "^0.4"
environment = "server"   # client, server или both
entry = "greeter.wasm"
```

`src/lib.rs`:

```rust
use tachyon_sdk::prelude::*;

struct Greeter {
    greeting: String,
}

impl Mod for Greeter {
    fn start(config: Config) -> Result<Self, String> {
        subscribe(&[EventKind::PlayerJoin]);
        Ok(Self {
            greeting: config.text("greeting", "Привет!"),
        })
    }

    fn event(&mut self, event: Event) -> Outcome {
        if let Event::PlayerJoin(player) = event {
            game::send_message(&player.uuid, &self.greeting.as_str().into());
        }
        Outcome::Pass
    }
}

tachyon_sdk::run!(Greeter);
```

Сборка:

```sh
cargo build --release --target wasm32-wasip2
```

Игра выполняет и инструкции SIMD WebAssembly, компилятор сам ставит их в циклы над массивами. Их включает `.cargo/config.toml` рядом с `Cargo.toml`, так делает и шаблон `cargo tachyon new`:

```toml
[target.wasm32-wasip2]
rustflags = ["-C", "target-feature=+simd128"]
```

В `[items.charge]` поле `hide_full = true` (API 0.4.206) скрывает полоску на значке полностью заряженной стопки. Строкой в подсказке независимо управляет `line`.

В API 0.4.204 для зарядки экипировки есть `items::distribute_charge`, для переноса заряда ингредиентов есть рецепт `tachyon:crafting_shaped_charged`. Пределы передачи, приём от предметов и замену при полном заряде задают поля `receive`, `extract`, `portable` и `filled` секции `[items.charge]`. Генератор понимает `burn_step` и `warmup`. `machines::strike_in` наносит удар без передачи списка целей. Для часов и полок есть `world::add_day_time` и `world::bookshelves`. В момент попадания `projectiles::carried_by` видит и удаляемый снаряд.

Для машины с большим инвентарём укажите в `[[machines]]` только нужные на каждом ходу слоты, например `tick_slots = [0, 1]` (API 0.4.204). Остальные доступны через `machines::get`. Без поля в ход попадают все непустые слоты.

Для взрывов в API 0.4.204 есть `lying::blast_damage(&uuid)` и `world::clear_columns`. Первый даёт урон вещи внутри `things_blasted`. Второй убирает вертикальные отрезки без лута и урона за один вызов на 32 768 позиций. Модам защиты доступны `Explosion` и `Blast`.

API 0.4.205 добавляет `lying::attract(&uuid, 8, 4, &[])` для сбора вещей и опыта за один вызов на сервере. Трёхмерная модель снаряда получает `shake` в тиках после удара.

Что ещё влияет на скорость мода — в [`MODS.md`](docs/MODS.md), «Скорость кода».

Положите `mod.toml` и `target/wasm32-wasip2/release/greeter.wasm` в папку `mods/greeter` игры или сервера. Можно и одним файлом: `greeter.tachyonmod` — это обычный zip с тем же внутри, `mod.toml` лежит в его корне.

Проще всего начать с готового инструмента: `cargo install cargo-tachyon`, затем `cargo tachyon new my_mod` и `cargo tachyon build my_mod` ([`libs/cargo-tachyon`](libs/cargo-tachyon)). Он создаёт мод из шаблона и собирает его в один файл.

SDK не обязателен: подойдёт любой язык, который собирается в компонент `wasm32-wasip2` для мира `game-mod` из пакета в `wit/`.

Для дополнительных событий (API 0.4.270) реализуйте `tachyon_sdk::EventsNext::event_next` и добавьте `events_next` в `run!(MyMod, events_next)`. Подписка в `start` идёт через `api::events_next::subscribe` или `subscribe_filtered`. Для прямых привязок WIT подключите мир `events-next-mod` или импорт `events-next` и экспорт `event-next-handler` в своём мире.

## Примеры

Что показывает пример, написано в начале его `mod.toml` и `src/lib.rs`. С чего начать:

- на SDK: `belts` (API 0.4.244) — пресс, рука и лента с вещами, которые двигает код, а рисует видеокарта, `scout` — мод клиента, `factory` — машины, их стороны и редстоун, жидкости в рецептах, зарядка батарейки в слотах и улучшения скорости, ингредиент и предикат достижения из кода и снятие рецепта, а в мире 1.7.10 — замена машин мода Forge, `works` — сети энергии, жидкостей и предметов, цветные кабели, бур, который копает киркой, и мясорубка, которая бьёт мечом, как игрок, бак с вёдрами в слоте, который уносит воду в предмете и толкает её через выбранные грани, гаечный ключ и стороны труб и кабелей с фильтром и очередью, `gear` — предметы, которые что-то делают, и надетое, видное на игроке, `alchemy` — эффекты (у одного свой шейдер экрана), зелья, атрибут и добавка к луту, `arsenal` — снаряды и частицы, удары и стрелы до попадания, `skylands` — измерение, портал, жидкость в мире, чанки, структуры, которые строит код, и измерение, чанки и биомы которого делает код, с пещерами и галереями, которые прорубает код, `thirst` — своя шкала и число, которое даёт сервер, и еда, которая сытит меньше, `furniture` — сиденья, модели OBJ и звёзды портала Края; `movers` — подвижные тела: лифт и поворотный круг, которые везут тех, кто на них стоит; `rafts` (API 0.4.244) — живые тела: постройка становится судном, плывёт и не пускает воду в трюм; `garden` — случайные тики блока мода, где блок стоит, его звуки, смена биома и дерево, которое строит код; `excavator` — ломание за игрока, дроп и износ; `wings` — полёт в выживании, прыжки в воздухе, отскок и шаг с предметом, `pouch` — что игроки подбирают, `prices` — команда с правом, предметом или тегом и большим числом и критерий табло, `jars` — рецепты в файлах, результат которых код собирает по стопкам в сетке, `primes` — долгая работа в своём потоке, `vault` — хранилище, которое показывает свои вещи списком с поиском, `reactor` — вид, который меняет цвет и виден издалека, моб в блоке, длящийся звук и тряска камеры; `emotes` — анимации тела самого игрока из файлов форматов Emotecraft и Bedrock, как у playerAnimator, с наклоном удара за взглядом и стартом удара на клиенте без задержки, как у Better Combat;
- на SDK, обе стороны: `drake` (API 0.4.269) — скакун, который летит, как скажет мод (`steer-handler`), с крыльями, которые считает клиент;
- без кода: `gears` (API 0.4.185) — валы, шестерни, коробка передач, редуктор, мотор, водяное колесо и жернов, которые вертятся вместе, как в Create, `minerals` — руда, блоки и кирка, `vehicles` — лодка, вагонетка, ездовая лошадка без седла и машина со своим приводом, все со своими id, `recipes-datapack` — дата-пак, `beetles` — моб с моделью и анимациями GeckoLib, как в моде для Minecraft, и сценарием `.mdl` поверх них с контроллером, который меняет анимации плавно;
- прямо на `wit-bindgen`: `lumber` — события и блоки мира, `snails` — свой моб, который применяет предметы, и вещь, которая не моб, `wyrm` (API 0.4.187) — моб из нескольких частей: голова, которой удар вдвое больнее, и хвост, которым машет код, `selftest` — почти каждый вызов API по разу, с API 0.4.180 и снаряды до попадания, телепорты, копание и лут, с API 0.4.182 — путь через портал.

Все сразу собирает `cargo build --release --target wasm32-wasip2` в папке `examples`.

В `minerals` есть и книга Patchouli: движок читает её файлы, как они лежат в jar мода (API 0.4.186). В `handbook` — книга Mantle, как у Tinkers' Construct, с разделом, который заполняет код мода (API 0.4.190).

## Открытые крейты

В [`libs`](libs) лежат крейты, которые выходят на crates.io отдельно, со своими версиями:

- [`cargo-tachyon`](libs/cargo-tachyon) — `cargo tachyon`: `new`, `build`, `dev` (сборка после каждого изменения), `update` (новый SDK), `inspect` (что делает мод Minecraft и чем это заменить) и `import` (перенос его файлов);
- [`tachyon-engine`](libs/engine) — открытые части движка: NBT, модели OBJ и карты для мира, части которого тикают в разных потоках;
- [`tachyon-pulse`](libs/pulse) — ровный такт игрового сервера с TPS и временем тика;
- [`tachyon-client`](libs/client) — запрос к серверу Minecraft: описание, игроки, версия, задержка.

## Версии

Версия SDK — это версия API. Сюда выкладываются готовые версии, каждая с тегом `v<версия>`; сама разработка идёт в закрытом репозитории игры.

## Лицензия

`sdk`, `wit`, `libs` и `examples` — под MIT, текст — в [`LICENSE`](LICENSE). Свой мод можно выпускать под любой лицензией, в том числе с закрытыми исходниками. В собранном моде есть код SDK, поэтому положите этот текст рядом с `mod.toml` под именем `LICENSE-tachyon-sdk`. На руководства в `docs` и на саму игру MIT не распространяется.

Проект не связан с Mojang AB и Microsoft и не одобрен ими. Minecraft — товарный знак Mojang AB.

## In English

Invasion (working title: Tachyon) is an independent client and server in Rust, compatible with Minecraft: Java Edition 26.3. A mod for it is not Java but a WebAssembly component and a description in `mod.toml`; it runs on the server, on the client or on both.

- [`sdk`](sdk): the crate `tachyon-sdk`, a layer over the API for mods in Rust. Start with [`sdk/src/lib.rs`](sdk/src/lib.rs). [`sdk/mod.schema.json`](sdk/mod.schema.json) is the JSON Schema of `mod.toml`: editors on taplo (Even Better TOML) read it from the first line `#:schema …` and check keys and types as you type.
- [`wit`](wit): the API, with comments: one package in files by topic, the common part and the description in [`wit/api.wit`](wit/api.wit), the worlds in [`wit/worlds.wit`](wit/worlds.wit). Bindings take the whole folder.
- [`examples`](examples): mods to learn from and to copy. Each says at the top of its `mod.toml` and `src/lib.rs` what it shows.
- [`docs`](docs): the guides. They are in Russian, except the descriptions in the reference, [`MOD_API.md`](docs/MOD_API.md). The `cargo tachyon` they often mention is the tool of the engine's authors; its open part is the crate `cargo-tachyon`.
- [`libs`](libs): crates with versions of their own on crates.io: `cargo-tachyon` (starts, builds and packs a mod, looks into Minecraft mods and carries their files over), `tachyon-engine` (NBT, OBJ models, maps for a world on several threads), `tachyon-pulse` (a steady tick) and `tachyon-client` (the server list ping).

The three files above are a whole mod. Build it with `cargo build --release --target wasm32-wasip2` and put `mod.toml` and the `.wasm` into the folder `mods/greeter` of the game or the server. The profile in `Cargo.toml` is for speed: with `opt-level = "s"` a mod runs 3–10 % slower for 2–9 % less size. A `.cargo/config.toml` beside it with `rustflags = ["-C", "target-feature=+simd128"]` under `[target.wasm32-wasip2]` lets the compiler put the SIMD instructions of WebAssembly, which the game runs, into loops over arrays; `cargo tachyon new` writes both.

`sdk`, `wit`, `libs` and `examples` are under the MIT licence. Your mod may have any licence; keep the text of [`LICENSE`](LICENSE) beside it as `LICENSE-tachyon-sdk`, because the built mod contains code of the SDK. The guides in `docs` and the game itself are not under MIT.

The project is not affiliated with, endorsed, sponsored or supported by Mojang AB or Microsoft. Minecraft is a trademark of Mojang AB.
