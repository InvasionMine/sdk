# Моды для mc-rust: руководство автора

Мод для mc-rust — это папка или файл `.mcrmod` с манифестом `mod.toml`, кодом (WebAssembly-компонент) и данными (`data/` в формате дата-пака); код и данные необязательны. Код пишется на любом языке, который собирается в компонент `wasm32-wasip2`; для Rust есть SDK. Интерфейс между модом и игрой описан на WIT: [wit/api.wit](../wit/api.wit), пакет `mcr:api@0.4.0`, мир `game-mod` (с машинами — `machine-mod`, со своими мобами — `mob-mod`, с тем и другим — `machine-and-mob-mod`, с интерфейсом над меню — `client-mod`, с предметами, которые что-то делают, — `item-mod`, с `happenings` — `happening-mod`, с эффектами — `effect-mod`, с выстрелами из кода — `projectile-mod`, с другими обработчиками — см. «Несколько обработчиков»). Что нового в 0.3 и 0.4 и почему API устроено так — [MODDING.md](MODDING.md); справочник всех функций, созданный из WIT, — [MOD_API.md](MOD_API.md); как перенести мод с Minecraft, самому или с ИИ-помощником, — [PORTING.md](PORTING.md).

Готовые примеры лежат в [examples](../examples):

| Папка | Что показывает |
|---|---|
| `welcome` | событие `player-join`, сообщение и титр, конфиг |
| `homes` | команды с аргументами, `reply`, хранилище, телепорт |
| `protect` | отмена событий `block-break` и `block-place`, уровень прав команды, конфиг |
| `recipes-datapack` | мод без кода: рецепт, функция и тег `#minecraft:load` |
| `tour` | обзор API: замена и отмена чата, урон от падения, смерти, отмена предмета, планировщик, поиск игрока, строка на HUD клиента |
| `hello-wasm` | старый мод на API 0.1; движок запускает его через адаптер |
| `gems` | API 0.3: предмет и блок из `mod.toml` с моделью из `assets/`, права, `replace-block`, `replace-command`, повторяющаяся задача, сообщение модов |
| `clock` | API 0.3, клиент: слой HUD, привязки клавиш, экран с кнопками |
| `waypoints` | API 0.3, обе стороны: канал между клиентской и серверной половиной мода |
| `lumber` | API 0.4: подписка с фильтром `#minecraft:logs`, чтение и ломание блоков, звук и частицы, ответ на `mods.call` |
| `vehicles` | API 0.4.25, без кода: расписная лодка и рудная вагонетка со своими id, текстурами, предметами и рецептами, и заводная лошадка, на которую садятся без седла |
| `minerals` | API 0.4.1, без кода: руда, блок, лампа и кирка со своими id (`like`), рецепты, генерация руды через `biome_modifier`, переводы |
| `factory` | API 0.4.13, на SDK: генератор и дробилка — машины со слотами, энергией, меню и своим типом рецептов; на дробилке двигается пресс и видны предметы, а улучшения скорости в её слоте ускоряют её и добавляют расход (0.4.44); на клиенте рисует свой вид дробления в каталогах (0.4.66) |
| `works` | API 0.4.24, на SDK: генератор, кабель, насос, бак без кода и трубы — сети энергии, жидкостей и предметов; бак берёт вёдра в слот и уносит воду в своём предмете; красный и синий кабель не соединяются, краситель перекрашивает кабель (0.4.45) |
| `gear` | API 0.4.8, на SDK: жезл с удержанием и зарядом, рюкзак со слотами и кнопкой, жилет, который тратит заряд на защиту, кольца и свои слоты экипировки |
| `alchemy` | API 0.4.71, на SDK: эффекты «Холод» (со своим шейдером экрана: мир бледнеет, края покрывает иней) и «Возвращение», зелья с варкой, атрибут и оберег с ним, свой тип урона с сообщением о смерти, добавка к луту зимогоров |
| `skylands` | API 0.4.70, на SDK: измерение летающих островов из генератора игры со своим небом, портал в него из рамки светокамня, туман, который течёт как вода, ведро для него, `/anchor` — держать чанк загруженным, святилища над вишнёвыми рощами, которые строит код мода (`mcr:code`), и измерение террас `skylands:terraces`, чанки и биомы которого делает код (генератор и источник биомов `mcr:code`), с пещерами |
| `arsenal` | API 0.4.18, на SDK: огненный посох, прыгающая граната с осколками, морозные стрелы для лука, эффект со своими частицами и `/volley` — выстрел из кода |
| `snails` | API 0.4.3: моб со своим id, моделью, анимациями и поведением из кода; пустая раковина — вещь, которая поворачивается к игроку и слышит щелчки (0.4.68) |
| `selftest` | API 0.4.8: `/selftest` проверяет почти каждый вызов 0.4 в том измерении, где её выполнили; нужен мод `lumber`. Он меняет мир вокруг, не пускает зомби, отнимает опыт и пишет в чат о каждом событии, поэтому это мод для проверки, а не для игры |
| `scout` | API 0.4.5, клиент, на SDK: чтение мира, рисование в мире и своя текстура, строки в подсказках предметов, настройки из `mod.toml` |
| `thirst` | API 0.4.21, обе стороны, на SDK: жажда — своё число, которое считает сервер, и своя шкала капель над голодом |
| `furniture` | API 0.4.22, на SDK: дубовый стул, на котором сидят (`seat` у блока), посадка на ступени и `/sit` кодом |

Ещё семь модов приходят с игрой: «Каталог» (API 0.4.7, клиент) — список всех предметов с поиском рядом с меню, окно рецептов и план изготовления, см. «Интерфейс над меню»; Mouse Tweaks (API 0.4.9, клиент, на SDK) — протягивание и колесо мыши над слотами, см. «`slot-handler` — мышь над слотами»; AppleSkin (API 0.4.10, клиент, на SDK) — свойства еды в подсказках и на шкалах, см. «`overlays` — шкалы, подсказки еды и F3»; Litematica (API 0.4.11, клиент, на SDK) — схемы построек, см. «`schematics` — схемы построек»; Zoomify (API 0.4.12, клиент, на SDK) — приближение по клавише, см. «`lenses` — приближение»; JourneyMap (API 0.4.15, клиент, на SDK) — миникарта, большая карта и точки, см. «`maps` — карты»; Applied Energistics 2 (API 0.4.16, сервер, без кода) — порт на машинах движка, приходит выключенным, см. «Машины движка». Исходники Mouse Tweaks, AppleSkin и Zoomify показывает `read_example` ([PORTING.md](PORTING.md), «Помощник с ИИ»).

`welcome`, `homes`, `protect` и `tour` собраны для API 0.2 (`wit/v0.2`), `gems`, `clock` и `waypoints` — для 0.3 (`wit/v0.3`); они работают через переходники — так движок держит обещание, что старые моды не ломаются.

## Быстрый старт

Цель сборки ставится один раз:

```powershell
rustup target add wasm32-wasip2
```

Инструмент автора модов — `cargo mcr`. Это программа `cargo-mcr.exe` из набора разработчика ([PORTING.md](PORTING.md), «Что понадобится»): положите её в папку из `PATH`, и cargo найдёт её сам. Без неё мод тоже можно собрать, см. «Без `cargo mcr`».

```powershell
cargo mcr new greeter --server
```

Появится папка `greeter`: манифест `mod.toml`, код в `src/lib.rs`, копия SDK в `sdk/`, описание API в `wit/` и `AGENTS.md` с правилами для ИИ-помощников. Мод собирается сам по себе. `--client` делает мод клиента, `--both` (и без флага) — мод для обеих сторон.

```powershell
cargo mcr build greeter --install server/mods
```

Это собирает компонент, пакует мод в `greeter/dist/greeter-0.1.0.mcrmod` и кладёт его в папку модов игры (здесь — `server/mods`) как `greeter.mcrmod`.

| Команда | Что делает |
|---|---|
| `cargo mcr new <id> [--client \| --server \| --both] [--dir <папка>]` | новый мод из шаблона |
| `cargo mcr build [<папка мода>] [--install <mods>]` | собрать и упаковать; с `--install` — ещё и положить в игру |
| `cargo mcr dev [<папка мода>] --install <mods>` | собирать и класть в игру после каждого изменения файлов; сервер и клиент с `--dev-mods` сразу подхватывают новое |
| `cargo mcr update [<папка мода>]` | заменить копию SDK и WIT в моде на те, что у этой версии движка |
| `cargo mcr inspect <jar>` | разобрать мод Minecraft: лицензия, что он добавляет, чем это заменить здесь |
| `cargo mcr mcp` | сервер MCP для ИИ-помощников: код оригинала, данные игры, документы, примеры, сборка и игра, в которой помощник сам проверяет мод ([PORTING.md](PORTING.md)) |
| `cargo mcr tool <инструмент> [<JSON>]` | запустить один из инструментов этого сервера из терминала |

Мод без `Cargo.toml` (только данные или компонент, собранный иначе) `build` пакует как есть.

Сервер ищет моды в `./mods` (другая папка — `--mods <папка>`), конфиги — в `./config` (`--mod-config <папка>`). После запуска `/mods` показывает, что загрузилось.

### Без `cargo mcr`

Мод собирает и обычный cargo:

```powershell
cargo build --release --target wasm32-wasip2
```

В папку `mods/<id>` игры кладут то же, что лежит в `.mcrmod` (см. «Мод одним файлом»): `mod.toml`, `assets/`, `data/` и компонент из `target/wasm32-wasip2/release` под именем, которое стоит в `entry`. Как выглядят `Cargo.toml` и код такого мода — в README открытого репозитория <https://gitlab.com/invasion-mc/sdk>.

### SDK

Крейт `mcr-mod` ([sdk](../sdk)) — тонкий слой над WIT для модов на Rust. Мод — это тип с трейтом `Mod`, компонент из него делает `run!`:

```rust
use mcr_mod::prelude::*;

struct Greeter {
    greeting: String,
}

impl Mod for Greeter {
    fn start(config: Config) -> Result<Self, String> {
        subscribe(&[EventKind::PlayerJoin]);
        Command::new("greet", "Здоровается с игроком")
            .then(argument("who", ArgumentKind::Player).runs())
            .register()?;
        Ok(Self { greeting: config.text("greeting", "Привет!") })
    }

    fn event(&mut self, event: Event) -> Outcome {
        if let Event::PlayerJoin(player) = event {
            game::send_message(&player.uuid, &self.greeting.as_str().into());
        }
        Outcome::Pass
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let who = call.player_at("who").ok_or("нет такого игрока")?;
        game::send_message(&who.uuid, &Styled::new(&self.greeting).color("gold").into());
        Ok(1)
    }
}

mcr_mod::run!(Greeter);
```

- Другие обработчики — трейты того же типа, их перечисляют в `run!`: `run!(Factory, machines)`. `machines` — `Machines`, `mobs` — `Mobs`, `items` — `Items`, `happenings` — `Happenings`, `gui` — `Gui`, `slots` — `Slots`, `settings` — `Settings`, `tooltips` — `Tooltips`. Мод экспортирует только то, что перечислил.
- Интерфейсы API — модули с теми же именами, что в [MOD_API.md](MOD_API.md): `game`, `world`, `inventory` и так далее; почти всё есть в `prelude`, остальное в `mcr_mod::api`.
- `Config` даёт значения по ключу со значением по умолчанию: `text`, `integer`, `number`, `flag`, `color`, `texts`. `Command`, `literal` и `argument` описывают команду деревом, аргументы берутся по имени (`call.integer_at("count")`). `Styled` — цветной текст с подсказкой и действием по щелчку, `Drawing` — рисование в мире (`scene`), `info!`, `warn!`, `error!` и `debug!` пишут в лог.
- `run!` делает компонент только для `wasm32`. Для своего компьютера тот же крейт собирается как обычная библиотека, и логику, которая не зовёт игру, проверяют тесты: `cargo test --target host-tuple`. Без `--target` тест в моде из шаблона не запустится: `.cargo/config.toml` велит собирать всё для WebAssembly.
- Примеры на SDK — `scout`, `factory`, `works`, `gear`, `alchemy`, `arsenal`, `skylands`, `thirst` и `furniture`; остальные примеры пользуются `wit-bindgen` напрямую, и так тоже можно.

Чего в SDK нет: построителя списков для `gui` и `hud`. На crates.io крейта нет, поэтому шаблон кладёт его копию в мод.

Без шаблона крейт берут из открытого репозитория <https://gitlab.com/invasion-mc/sdk>, где лежат ещё описание API, примеры и эти руководства: `mcr-mod = { git = "https://gitlab.com/invasion-mc/sdk.git", tag = "v<версия SDK>" }`. Папки `sdk/` в таком моде нет, поэтому текст MIT кладут рядом с `mod.toml` сами, под именем `LICENSE-mcr-mod`.

SDK, описание API, заготовка `cargo mcr new` и примеры из `examples` — под лицензией MIT. Лицензию своего мода выбираете вы; файлы `LICENSE` в `sdk/` и `wit/` остаются.

### Манифест

`mod.toml` лежит рядом с `Cargo.toml`:

```toml
[mod]
id = "greeter"           # [a-z][a-z0-9_]{1,63}; minecraft и mcr заняты
name = "Greeter"
version = "0.1.0"        # semver
api = "^0.4"             # версии API, с которыми мод работает
environment = "server"   # client | server | both (по умолчанию both)
entry = "greeter.wasm"   # путь к компоненту внутри мода
description = "Здоровается с игроками"
authors = ["я"]

[dependencies]           # необязательно: другие моды и их версии
# homes = "^0.1"
```

### Мод одним файлом

`.mcrmod` — обычный zip с тем же, что лежит в папке мода: `mod.toml` в корне, компонент, `assets/`, `data/` и папки руководств (`[[guides]]`). `cargo mcr build` берёт ещё `README*`, `LICENSE*`, `CREDITS*` и `*.example.toml`, а `sdk/LICENSE` кладёт как `LICENSE-mcr-mod`: в компоненте есть код SDK. Исходники в файл не попадают. Игра принимает и папки, и такие файлы; если мод с одним id лежит дважды, загрузка сообщает об этом.

Файл распаковывается один раз в `mods/.unpacked/<SHA-256 файла>`, и только если мод включён и работает на этой стороне (клиент распаковывает ещё мод, чьё руководство нужно в этой игре); папки, которыми неделю никто не пользовался, удаляются. Пределы: 128 МиБ файл, 512 МиБ и 20 000 файлов после распаковки; сжатие — deflate или никакого. Файл с именами вроде `../x` или `con` не загружается.

### Без SDK

Мод — компонент `wasm32-wasip2` для мира из `api.wit`, поэтому SDK не обязателен, а язык может быть любым. На Rust без него — библиотека с `crate-type = ["cdylib"]` и `wit-bindgen = "0.63"`, с файлом `wit/api.wit` в своей папке `wit/`:

```rust
wit_bindgen::generate!({ path: "wit", world: "game-mod" });

use exports::mcr::api::handler::Guest;
use mcr::api::commands::Invocation;
use mcr::api::events::{subscribe, Event, EventKind, Outcome};
use mcr::api::game::send_message;
use mcr::api::types::{ConfigEntry, Text};

struct Greeter;

impl Guest for Greeter {
    fn init(_config: Vec<ConfigEntry>) -> Result<(), String> {
        subscribe(&[EventKind::PlayerJoin]);
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        if let Event::PlayerJoin(player) = event {
            send_message(&player.uuid, &Text::Plain(format!("Привет, {}!", player.name)));
        }
        Outcome::Pass
    }

    fn command(_: Invocation) -> Result<i32, String> {
        Err("у этого мода нет команд".into())
    }
}

export!(Greeter);
```

`cargo mcr build` собирает и пакует и такой мод. Примеры кода ниже написаны в терминах WIT (`init`, `handle`, `command`); в SDK это `start`, `event` и `command` трейта `Mod`.

## Как мод живёт

- **`init(config)`** вызывается один раз после загрузки. Здесь мод регистрирует команды (`commands.register`) и подписывается на события (`events.subscribe`, `events.subscribe-filtered`): позже это запрещено. Мира в `init` ещё нет: запросы ничего не находят, изменения не выполняются. `Err(текст)` из `init` значит «мод не запустился»; причина попадает в лог и в `/mods`.
- **`handle(event)`** получает события, на которые мод подписан, и задачи планировщика (`scheduled`, приходят без подписки). Ответ — `Outcome`.
- **`command(invocation)`** вызывается, когда игрок или консоль выполняет команду мода. `Ok(n)` — результат команды (его видит `execute store result`), `Err(текст)` показывается красным тому, кто выполнял.

Вызовы мода идут на игровом потоке по очереди, в порядке загрузки модов (зависимости раньше зависящих, дальше по id). Вызовы API 0.4 действуют сразу: запрос видит мир таким, какой он сейчас, со всеми изменениями, которые мод уже сделал, а изменение к возврату из функции выполнено или отклонено. События, которые оно вызвало, другие моды получают до возврата; сам мод своих событий не получает. Исключение — переход игрока в другое измерение: он случится после текущего события.

У модов 0.3, 0.2 и 0.1 всё как раньше: запросы видят мир на начало вызова, а изменения копятся и применяются по порядку после возврата из обработчика.

Состояние держите в хранилище движка (`storage`), а не в памяти экземпляра: хранилище сохраняется вместе с миром, память — нет. Это же переносит состояние через перезагрузку мода.

### Перезагрузка во время игры

`/mods reload` (уровень прав 3) ищет изменения в папке модов: запускает заново моды, у которых изменились `mod.toml` или компонент, запускает новые и те, что не работают, останавливает убранные, перечитывает изменённые `data/` и `assets/`. `/mods reload <мод>` запускает этот мод заново, даже если его файлы те же. Сервер с флагом `--dev-mods` делает это сам, когда файлы изменились и перестали меняться; итог видят лог и игроки с уровнем 3. Вместе с `cargo mcr dev` изменённый код попадает в игру сразу после сборки.

Папка читается и код компилируется в отдельном потоке, игра в это время идёт; новый мод встаёт между двумя тиками. Для мода это перезапуск:

- старый получает `ServerStopping`, новый — `init` и `ServerStarted` (если подписаны). `PlayerJoin` для тех, кто уже в игре, не повторяется: их список — `game::players()`;
- остаются хранилище, конфиг, данные у сущностей и машин. Пропадают память, задачи планировщика, строки HUD; команды, подписки и права новый мод регистрирует сам;
- о мобах своих видов новый мод узнаёт из `appeared` заново, машины получают ход;
- если новый не запустился (ошибка в `init`, компонент не собран для нужной версии API), дальше работает старый.

Что ждёт перезапуска сервера: другие `[[items]]`, `[[blocks]]`, `[[entities]]`, `[[projectiles]]`, `[[particles]]`, `[[machines]]`, `[[recipe_types]]`, `[[equipment_slots]]`, `[[player_layers]]` и `[[tabs]]`. Мод с ними до перезапуска работает прежний, новый не запускается, а убранный остаётся. Данные перечитываются как при `/reload`: рецепты, лут, функции, теги; биомы и другие реестры — нет.

На клиенте то же самое делает флаг `--dev-mods` (в одиночной игре он действует и на моды мира), а без флага — выход из списка «Моды»: включённые там, новые и изменённые моды запускаются, выключенные останавливаются. Итог пишется в чат. Отличия от сервера:

- старый мод получает `Disconnected`, новый — `init`, `Connected`, а с `gui-handler` — ещё `catalog-ready`, если каталог уже собран, и раскладку открытого меню;
- хранилище переходит к новому, если мод изменился; у мода, который выключили и включили, оно пустое, как после нового входа в мир. Слои, окна и картинки старого пропадают, клавиши новый регистрирует сам;
- если изменились `assets/`, клиент перечитывает ресурсы, как при смене ресурс-пака;
- моды, которые дал сервер, не меняются до нового входа, а мод игрока с тем же id ждёт выхода с сервера.

Выход из списка «Моды» так же запускает и останавливает моды мира одиночной игры, как `/mods reload`: когда игра снимается с паузы. Выключенный мод, чьи предметы или блоки есть в реестрах, работает до выхода из мира, а включённый с новыми предметами ждёт нового входа. Итог видит и владелец мира без прав на команды.

## Конфиг мода

Файл `config/<id>.toml` читается при запуске и передаётся в `init` списком `ConfigEntry { key, value }`. Вложенные таблицы превращаются в ключи через точку, элементы массивов получают номер: `[region] min = [1, 2, 3]` даёт `region.min.0 = 1`, `region.min.1 = 2`, `region.min.2 = 3`. Значения — `ConfigValue::Text`, `Integer`, `Number`, `Boolean` (даты приходят текстом). Нет файла — пустой список; файл с ошибкой TOML — мод не запускается, ошибка в логе.

```rust
fn number(config: &[ConfigEntry], key: &str) -> Option<i64> {
    config.iter().find(|e| e.key == key).and_then(|e| match e.value {
        ConfigValue::Integer(n) => Some(n),
        _ => None,
    })
}
```

### Настройки в `mod.toml`

С API 0.4.5 мод объявляет в `mod.toml`, что игрок может настроить (`[[settings]]`). Клиент сам делает из этого экран: «Моды» → «Настройки...». Значения лежат в том же `config/<id>.toml`, под `id` настройки.

```toml
[[settings]]
id = "map.size"          # ключ в конфиге: size в таблице [map]
default = 96             # значение по умолчанию; по нему видно и вид настройки
min = 32
max = 256
step = 16
name = "Map size"        # подпись без перевода; без name — «Size» из id
description = "How many blocks the map shows"
group = "Map"            # заголовок, под которым стоит настройка
restart = true           # подействует со следующего запуска мода

[[settings]]
id = "map.corner"
default = "top_right"
choices = ["top_left", "top_right"]
group = "Map"

[[settings]]
id = "frame_color"
default = "#80ff0000"    # #rrggbb или #aarrggbb
color = true
```

| `default` | Что ещё можно указать | На экране |
|---|---|---|
| `true` или `false` | — | кнопка «Вкл»/«Выкл» |
| целое число | целые `min`, `max`, `step` | ползунок, если есть и `min`, и `max`; иначе поле |
| число с точкой | `min`, `max`, `step` | то же; шаг ползунка без `step` — сотая часть диапазона |
| текст | `max_length`, 1–4096 знаков, без него 256 | поле |
| текст | `choices` — до 64 слов из `a-z`, `0-9`, `_`, `-` | кнопка, которая перебирает слова (с Shift — назад) |
| текст | `color = true` | поле и образец цвета рядом |

- `id` — до 64 знаков, слова из `a-z`, `0-9`, `_`, `-` через точку. `permissions` занято правами; `map` и `map.size` вместе быть не могут. Настроек у мода — до 256.
- `name` и `group` — до 64 знаков, `description` — до 256. Настройки показываются в порядке файла, заголовок ставится там, где начинается другая группа; поэтому настройки одной группы пишут подряд, а те, что без группы, — первыми.
- Ошибка в `[[settings]]` — мод не загружается, причина видна в логе и на экране «Моды».
- Переводы берутся из `assets/<мод>/lang/<язык>.json`: `settings.<мод>.<id>` — подпись, `settings.<мод>.<id>.tip` — описание, `settings.<мод>.group.<group>` — заголовок, `settings.<мод>.<id>.<слово>` — слово из `choices`. Без перевода показывается то, что в `mod.toml`; слово `top_left` — как «Top left».
- Подсказка настройки — описание, значение по умолчанию и, с `restart`, предупреждение, что нужен новый вход в мир.
- Число из файла за пределами `min` и `max` экран показывает как ближайший предел, другое неподходящее значение — как значение по умолчанию.

Экран пишет файл, когда его закрывают («Готово» или Escape), и только изменённые ключи: остальные строки и комментарии остаются. Текст, который не подходит, краснеет и не сохраняется — остаётся прежнее значение. «Сбросить» возвращает все значения по умолчанию. Файл с ошибкой TOML экран не трогает, а показывает ошибку. Если записать не удалось, экран остаётся открытым и называет причину; второй выход отказывается от изменений.

В `init` мод получает значения файла вместе со значениями по умолчанию, то есть все свои настройки, даже если файла нет. Число за пределами `min` и `max` приходит ближайшим пределом, другое неподходящее значение — значением по умолчанию, с предупреждением в логе.

### `settings` — конфиг во время игры

С API 0.4.5, на обеих сторонах. Раз в секунду движок смотрит, не изменился ли `config/<id>.toml`, поэтому правка файла владельцем сервера действует без перезапуска, а то, что игрок выбрал на экране, — сразу.

| Функция | Что делает |
|---|---|
| `all()`, `get(key)` | то же, что получил `init`, с изменениями с тех пор; `[permissions]` тоже действует сразу |
| `set(key, &value)` | изменить значение; в файл оно попадает в течение секунды и при остановке, а из `settings_changed` — сразу; комментарии и остальные строки остаются. Ошибка — если объявленная настройка такого значения иметь не может |

О чужих изменениях мод узнаёт, если экспортирует `settings-handler` (мир `settings-mod`): `settings_changed(changed)` приходит со списком изменённых значений, уже действующих. О своих `set` он не сообщает. Настройки с `restart = true` ждут следующего запуска.

## События

Подписка: `subscribe(&[EventKind::Chat, EventKind::BlockBreak])` в `init`; с отбором — `subscribe_filtered`, см. ниже. Отменяемые события останавливает `Outcome::Cancel`; после отмены следующие моды событие уже не видят. Замены (`ReplaceMessage`, `SetDamage`) передаются дальше: следующий мод видит изменённое событие. Для неотменяемых событий ответ игнорируется.

| Событие (`Event::…`) | Данные | Когда | Ответ |
|---|---|---|---|
| `ServerStarted` | — | мир загружен, до первого тика | — |
| `ServerStopping` | — | сервер останавливается, игроки ещё в игре | — |
| `Tick(u64)` | номер тика | в начале каждого тика сервера (на клиенте — каждого тика клиента) | — |
| `PlayerJoin(Player)` | игрок | после сообщения о входе | — |
| `PlayerLeave(LeaveEvent)` | `player`, `reason` | игрок уходит, он ещё в списке | — |
| `Chat(ChatEvent)` | `player`, `message` | перед рассылкой сообщения | `Cancel`, `ReplaceMessage(text)` |
| `BlockBreak(BlockEvent)` | `player`, `dimension`, `pos`, `block` (состояние, `minecraft:oak_log[axis=y]`) | перед тем как блок сломан | `Cancel`: блок остаётся |
| `BlockPlace(BlockEvent)` | `player`, `dimension`, `pos`, `block` (что встанет) | перед установкой | `Cancel`: блок не ставится, предмет не тратится; `ReplaceBlock(state)` |
| `BlockInteract(InteractEvent)` | `player`, `dimension`, `pos`, `block`, `hand`, `item`, `face` (сторона), `point` (точка клика) | правый клик по блоку, до реакции блока и установки | `Cancel` |
| `EntityDamage(DamageEvent)` | `victim`, `amount`, `cause` (`minecraft:fall`), `attacker` | до нанесения урона | `Cancel`, `SetDamage(f32)` |
| `EntityDeath(DeathEvent)` | `victim`, `cause`, `attacker` | сущность умерла | — |
| `ItemUse(ItemUseEvent)` | `player`, `hand`, `item` | правый клик предметом в воздух | `Cancel` |
| `EntityInteract(EntityInteractEvent)` | `player`, `target`, `hand`, `item` | правый клик по сущности, до её реакции (0.4) | `Cancel` |
| `EntitySpawn(SpawnEvent)` | `entity`, `reason`: `natural`, `chunk-generation`, `spawn-egg`, `command`, `mod`, `spawner`, `breeding`, `other` | появляется моб или то, что призвала команда либо мод; сущности, загруженные с чанком, не считаются | `Cancel` |
| `PlayerCommand(CommandEvent)` | `player`, `command` | до разбора команды | `Cancel`, `ReplaceCommand(text)` |
| `InventoryClick(ClickEvent)` | `player`, `container`, `slot`, `button`, `mode`, `item` (что лежало в слоте) | до клика в окне; `mode` `arrange` (0.4.6) — до раскладки рецепта, для каждого слота, который она изменит | `Cancel` |
| `PlayerRespawn(Player)` | игрок | игрок возродился после смерти (0.4) | — |
| `PlayerChangeDimension(DimensionEvent)` | `player`, `from` | игрок прибыл в другое измерение; приходит и тем, кто вышел из игры вне верхнего мира и вошёл снова (0.4) | — |
| `Scheduled(String)` | тег задачи | пришло время задачи из `scheduler.schedule` или `repeat` | — |
| `ModMessage(ModMessage)` | `sender`, `kind`, `payload` | сообщение `mods.send` | — |
| `ModCall(ModMessage)` | `sender`, `kind`, `payload` | другой мод ждёт ответа на `mods.call` (0.4) | `Answer(bytes)`, `Refuse(text)` |

`Player` — снимок игрока: `uuid` (строка с дефисами), `network_id`, `name`, `position`, `rotation` (`yaw`, `pitch`), `dimension`, `game_mode`, `health`, `food`, `experience_level`, `sneaking`, `selected_slot`, `permission` (0–4). `Entity` — `uuid`, `network_id`, `kind` (`minecraft:zombie`), `name`, `player` (для игроков), `dimension`, `position`, `rotation`, `velocity`, `health` (у живых). `ItemStack` — `item`, `count` и `components`: компоненты стака как SNBT (`{"minecraft:damage":5}`), пустая строка без них.

Пример: чат без ругательства и с заменой.

```rust
fn handle(event: Event) -> Outcome {
    match event {
        Event::Chat(chat) if chat.message.contains("редиска") => Outcome::Cancel,
        Event::Chat(chat) if chat.message.starts_with('!') => {
            Outcome::ReplaceMessage(chat.message.to_uppercase())
        }
        Event::EntityDamage(d) if d.cause == "minecraft:fall" => Outcome::SetDamage(d.amount / 2.0),
        _ => Outcome::Pass,
    }
}
```

С API 0.4.8 `EntityDamage` приходит для любого урона игрокам, мобам и стойкам для брони: удары, огонь, стрелы, взрывы, зелья, падение. Моды более ранних версий 0.4 получают его так же. Отмена убирает только урон: стрела всё равно тратится, а её эффект, поджог и отбрасывание остаются. Пока хоть один мод подписан на это событие, несколько мобов, убитых одной пронзающей стрелой, не засчитываются вместе в достижении. Снаряды по эндерменам не приходят: они им не вредят.

### `happenings` — ещё события

С API 0.4.8, для отдельного обработчика `happening-handler` (мир `happening-mod`, в SDK — трейт `Happenings`): список `Event` менять нельзя, не сломав собранные моды. Подписка — `happenings::watch(&[HappeningKind::…])` в `init`, с отбором — `watch_filtered(kind, &filter)`: `items` — предмет (у экипировки — прежний или новый), `entities` — кто носит, что взорвалось или чем попали; `blocks` не совпадает никогда.

| Событие (`Happening::…`) | Данные | Когда | Ответ (`Verdict::…`) |
|---|---|---|---|
| `ItemCrafted` | `player`, `item` (сколько сделано за щелчок) | игрок забрал результат верстака, печи, камнереза, стола кузнеца или торговли | — |
| `ItemPickedUp` | `player`, `item`, `entity` | перед тем как игрок подберёт предмет, стрелу или трезубец | `Cancel`: остаётся лежать |
| `ItemDropped` | `player`, `item` | игрок выбрасывает предмет из руки или инвентаря; выпавшее при смерти не считается | `Cancel`: возвращается в инвентарь |
| `ItemConsumed` | `player`, `item` (каким был до того) | игрок доел или допил | — |
| `EquipmentChanged` | `wearer`, `slot` (`armor.head`, `worn.gear:ring.0`), `before`, `after` | игрок или моб держит или носит другой предмет; другое число, износ или заряд не считаются | — |
| `Explosion` | `dimension`, `center`, `power`, `fire`, `breaks`, `source` | перед взрывом, в том числе от эффекта `explode` чар (Порыв ветра булавы); взрывы зарядов ветра не приходят | `Cancel`, `Amount(сила)` |
| `Blast` | `explosion`, `blocks` | взрыв нашёл блоки, которые сломает | `Cancel`: блоки целы, `Spare(блоки)`: целы эти |
| `ProjectileHit` | `projectile`, `owner`, `point`, `block` или `target` | стрела, снежок или другой снаряд попал; снаряд мода ещё и отскочил от блока или сработал по времени (тогда нет ни `block`, ни `target`) | — |
| `ExperienceGained` | `player`, `amount` (очки) | перед тем как игрок получит опыт от сферы | `Cancel`, `Amount(очки)` |
| `AdvancementDone` | `player`, `advancement` | игрок получил достижение | — |

```rust
impl Happenings for Guard {
    /// Взрывы не ломают сундуки.
    fn happened(&mut self, happening: Happening) -> Verdict {
        let Happening::Blast(blast) = happening else {
            return Verdict::Pass;
        };
        let dimension = blast.explosion.dimension.as_str();
        let chest = |pos: &BlockPos| {
            world::get_block(dimension, *pos).is_some_and(|b| b.starts_with("minecraft:chest"))
        };
        Verdict::Spare(blast.blocks.into_iter().filter(chest).collect())
    }
}
```

Порывы зарядов ветра сюда не попадают. Предмет, подбор которого отменён, спрашивается снова каждый тик, пока игрок стоит на нём.

### Подписка с фильтром

`subscribe_filtered(kind, &filter)` просит событие только для нужных блоков, предметов или сущностей; для остальных мод даже не вызывается, и топливо не тратится. В списках — id и `#теги`, все непустые списки должны совпасть, несколько фильтров одного вида складываются.

```rust
subscribe_filtered(EventKind::BlockBreak, &Filter {
    blocks: vec!["#minecraft:logs".into()],
    items: vec![],
    entities: vec![],
});
```

`blocks` действует на `BlockBreak`, `BlockPlace`, `BlockInteract`; `items` — на `BlockInteract`, `EntityInteract`, `ItemUse`, `InventoryClick`; `entities` — на `EntityDamage`, `EntityDeath`, `EntitySpawn`, `EntityInteract`. Фильтр по тому, чего у события нет, не совпадает никогда. Предметы и блоки модов с `base` совпадают только по своему id: в теги они не входят; с `like` — и по тегам.

## Команды

Команда описывается узлами в духе Brigadier: литералы и типизированные аргументы. Узлы идут плоским списком, родитель — индекс более раннего узла; первый узел — имя команды.

```rust
use mcr::api::commands::{register, ArgumentKind, CommandNode, CommandSpec};

fn node(parent: Option<u32>, name: &str, argument: Option<ArgumentKind>, executes: bool) -> CommandNode {
    CommandNode { parent, name: name.into(), argument, executes, permission: 0, suggestions: vec![] }
}

// /warp            — список
// /warp <name>     — перейти
// /warp set <name> — запомнить (только операторы)
register(&CommandSpec {
    nodes: vec![
        node(None, "warp", None, true),                                   // 0
        CommandNode { suggestions: vec!["spawn".into()], ..node(Some(0), "name", Some(ArgumentKind::Word), true) }, // 1
        CommandNode { permission: 2, ..node(Some(0), "set", None, false) }, // 2
        node(Some(2), "name", Some(ArgumentKind::Word), true),            // 3
    ],
    description: "Точки телепорта".into(),
})?;
```

- `executes` — можно ли закончить команду на этом узле.
- `permission` — уровень прав (0–4), нужный, чтобы видеть и выполнять узел и всё под ним. Операторы получают 4.
- `suggestions` — слова, которые клиент подскажет по Tab для аргумента. Они заменяют подсказки самого типа (у `player` это ники, у `item` — предметы), поэтому у таких аргументов их лучше не задавать.
- Имя команды не может совпадать с командой игры или другого мода: `register` вернёт ошибку.

Типы аргументов (`ArgumentKind`) и что приходит в `Invocation.arguments` (`ArgumentValue`):

| `ArgumentKind` | Ввод | `ArgumentValue` |
|---|---|---|
| `Boolean` | `true` | `Boolean(bool)` |
| `Integer` | `5` | `Integer(i32)` |
| `Number` | `2.5` | `Number(f64)` |
| `Word` | `abc_1` | `Text` |
| `Text` | `abc` или `"с пробелами"` | `Text` |
| `GreedyText` | всё до конца строки | `Text` |
| `Player` | ник, UUID, `@p` | `Players` (один) |
| `Players` | `@a`, ники | `Players` (не пусто) |
| `BlockPosition` | `~ ~1 ~` | `BlockPosition(BlockPos)` (уже абсолютные) |
| `Position` | `0.5 64 0.5` | `Position(Vec3)` |
| `Item` | `minecraft:diamond_sword[damage=5]` | `Item(ItemStack)`, количество 1 |
| `Block` | `oak_stairs[facing=east]` | `Block(String)` |
| `Entity` | ник, UUID, `@n` (0.4) | `Entities` (одна) |
| `Entities` | `@e[type=pig]` (0.4) | `Entities` (не пусто) |

`Invocation` содержит ещё `command` (имя), `path` (имена пройденных узлов, например `["warp", "set", "name"]`), `player` (кто выполнил; `None` у консоли и функций), `entity` (UUID того, от чьего имени она идёт), `dimension`, `position`, `permission` и `input` (строка без `/`). Ответ тому, кто выполнил команду, — `commands::reply(text)`.

```rust
fn command(inv: Invocation) -> Result<i32, String> {
    let player = inv.player.ok_or("только для игроков")?;
    if inv.path.get(1).map(String::as_str) == Some("set") {
        // ...
        reply(&Text::Plain("Точка сохранена".into()));
    }
    Ok(1)
}
```

Встроенная команда `/mods` есть на сервере, который запускает или раздаёт моды, или с `--dev-mods`. Если сервер запущен без модов, первый мод подхватит перезапуск. Она показывает моды, их версии, API, число вызовов и топливо на вызов, отключённые моды с причиной и ошибки загрузки. `/mods reload [<мод>]` загружает изменённые моды, см. «Перезагрузка во время игры».

## Вызовы движка

Текст для игроков — `Text::Plain("…")` (коды `§` работают как в игре) или `Text::Formatted("…")`: текстовый компонент в SNBT или JSON, `{"text":"Привет","color":"gold"}`. Измерение задаётся id (`minecraft:the_nether`), сущности и игроки — UUID, NBT и компоненты предметов — SNBT. Полные подписи и мелкие правила — в [MOD_API.md](MOD_API.md).

### `game` — игроки и сервер

| Функция | Что делает |
|---|---|
| `players()`, `get_player(uuid)`, `player_by_name(name)` | игроки онлайн во всех измерениях (ник — без учёта регистра) |
| `send_message(uuid, &Text)`, `broadcast(&Text)` | строка в чат игроку; всем и в лог |
| `send_title(uuid, &Title { title, subtitle, fade_in, stay, fade_out })` | титр; времена в тиках (в игре 10, 70, 20) |
| `send_action_bar(uuid, &Text)` | надпись над хотбаром |
| `give_item(uuid, &ItemStack)` | предметы с компонентами в инвентарь; что не влезло, падает под ноги |
| `set_game_mode(uuid, mode)`, `add_experience(uuid, amount, levels)` | режим игры, опыт очками или уровнями |
| `run_command(command, source)` | выполнить команду; `CommandResult` — успех, число и вывод. Без `source` — от имени сервера с уровнем 4 |
| `show_layer(uuid, layer, shown)`, `player_layers(uuid)` | дать игроку слой `[[player_layers]]` любого мода или снять его; слои игрока по порядку (с 0.4.20, см. [«Как выглядит надетое»](#как-выглядит-надетое)) |

### `world` — блоки и места

| Функция | Что делает |
|---|---|
| `dimensions()`, `game_time()`, `day_time(dim)` | измерения и время |
| `is_loaded(dim, pos)` | загружен ли чанк: блоки читаются и меняются только в загруженных |
| `get_block(dim, pos)`, `get_blocks(dim, from, to)` | состояние блока или id блока мода; область до 32 768 блоков с палитрой |
| `set_block(dim, pos, block)`, `set_blocks(dim, &changes)` | поставить блок; можно с данными, как в `/setblock` |
| `break_block(dim, pos, drops)` | сломать с эффектами; с `drops` выпадают лут и то, что лежало в контейнере, без него пропадает и то и другое |
| `block_data(dim, pos, path)`, `merge_block_data(dim, pos, snbt)` | NBT блок-сущности |
| `biome`, `light`, `height` | биом, свет блоков и неба, высота столбца. Свет — каким его оставил прошлый тик: лампа, поставленная в этом, светит со следующего, как и для механик игры |
| `raycast(dim, from, to, fluids)` | первый блок на отрезке до 256 блоков: позиция, сторона, точка |
| `play_sound`, `spawn_particles`, `drop_item` | звук, частицы игры и модов (пишутся как в `/particle`), выпавший предмет |

| `force_chunk(dim, x, z, keep)`, `forced_chunks(dim)` (0.4.19) | держать чанк загруженным и тикающим без игроков, как `/forceload`, или отпустить; `x`, `z` — номера чанков (координата блока, делённая на 16 с округлением вниз). Чанк держится и после перезапуска, пока мод его не отпустит или его не уберут с сервера; мод держит не больше 4096 чанков. На клиенте ничего не делает |

Пока в измерении никто не был и мод не держит там чанк, чтение ничего не находит, а изменения отклоняются.

### `entities` — сущности

| Функция | Что делает |
|---|---|
| `get(uuid)`, `in_box(dim, min, max, &kinds)` | сущность; все в области, с отбором по id и `#тегам` |
| `spawn(dim, kind, pos, data)`, `remove(uuid)`, `kill(uuid)` | призвать как `/summon`, убрать без смерти (не игроков), убить |
| `teleport(uuid, dim, pos, rotation)`, `set_velocity(uuid, v)` | переместить (в другое измерение — только игроков), задать скорость |
| `damage(uuid, amount, cause, attacker)` | урон с типом, `minecraft:magic` |
| `data(uuid, path)`, `merge_data(uuid, snbt)` | NBT; у игроков только чтение |
| `attribute`, `set_attribute_base`, `add_attribute_modifier`, `remove_attribute_modifier` | атрибуты и модификаторы |
| `add_effect`, `remove_effect` | дать и снять эффект, и свой тоже; какие есть — `effects::of_entity` (0.4.17) |
| `add_tag`, `remove_tag`, `has_tag` | метки `/tag` |

### `riding` — посадка и сиденья

С API 0.4.22, в мире `riding-mod`. Сущности задаются UUID.

| Функция | Что делает |
|---|---|
| `ride(rider, vehicle)` | посадить на сущность, как `/ride ... mount`: `false`, если нельзя (сущность не возит, места нет, посадка по кругу) |
| `dismount(rider)` | ссадить; `false`, если сущность ни на чём не сидела |
| `vehicle(uuid)`, `passengers(uuid)` | на чём сущность сидит; кто сидит на ней, по порядку |
| `sit(player, position, yaw, on_block)` | посадить игрока на сиденье в точке `position`, лицом к `yaw` (`None` — куда смотрит). Возвращает UUID сиденья или ошибку: игрока нет, он крадётся или спит, место не загружено, сиденье занято. Игрок, который уже на чём-то сидит, сначала слезает |

Сиденье — невидимый `item_display` с меткой `mcr_seat`: его видят и ванильные клиенты, игрок сидит на нём так же, как на лодке. Сиденье исчезает, когда игрок встал (Shift) или вышел. С `on_block = true` оно привязано и к блоку под точкой: сломали или заменили блок — сиденья нет.

Блоку стул из кода не нужен: хватает `seat` в `[[blocks]]`. Код нужен, чтобы сажать на чужие блоки, как пример `furniture` сажает на ступени: событие `BlockInteract` с пустой рукой и `riding::sit`.

### `mobs` — мобы модов

С API 0.4.3, в мире `mob-mod`. Вызовы действуют на любого моба, и на мобов игры тоже; мобы задаются UUID.

| Функция | Что делает |
|---|---|
| `get(uuid)`, `loaded(kind)` | `Mob`: вид, место, здоровье, возраст, детёныш ли, на земле ли, в воде ли, идёт ли, на кого нападает; все загруженные мобы вида |
| `nearest_player(uuid, distance, seen)`, `can_see(uuid, other)` | ближайший игрок в выживании или приключении; видят ли друг друга |
| `walk_to`, `walk_to_entity`, `head_for`, `stop` | путь к месту или сущности (`false`, если пути нет); прямо к месту без пути, на один тик; забыть путь |
| `look_at`, `look_at_entity`, `jump` | взгляд и прыжок |
| `set_target(uuid, target)`, `attack(uuid, target)` | на кого нападают цели моба; один удар сразу |
| `set_goals(uuid, on)` | выключить и включить собственное поведение моба; сохраняется с мобом |
| `want_goal(uuid, goal, on)`, `running_goals(uuid)` | пустить или остановить цель кода `do = "code"` (0.4.63), см. «Мобы в `mod.toml`»; какие цели кода идут сейчас |
| `remove_goal(uuid, goal, removed)` | убрать цель или поведение мозга у одного моба по имени или вернуть (0.4.73): как `remove` у `[[game_mobs]]`, но для этого моба, любого, и моба мода тоже; сохраняется с мобом |
| `goals(uuid)` | все цели моба в том порядке, в каком он их перебирает, или все поведения его мозга (0.4.72): `name` (имя для `remove` у `[[game_mobs]]`, у цели кода — `mcr:code`), `place` (`goals`, `targets` или занятие мозга: `core`, `idle`, `work`…), `priority`, `running`, `removed` — мод убрал её из мобов игры |
| `play(uuid, name)`, `stop_playing(uuid, name)` | анимация для всех, кто видит моба |
| `set_variable(uuid, name, value)`, `variable(uuid, name)` | число для сценария модели; сохраняется с мобом |
| `get_data`, `set_data`, `remove_data` | данные мода у сущности, байты по ключам; сохраняются с ней. У игроков их нет: для игроков есть `storage` |

### `inventory` — слоты

Владелец — `Owner::Entity(uuid)` или `Owner::Block(BlockRef { dimension, pos })`; слоты нумеруются как в `/item` (`slot_index("armor.head")` даёт номер). С 0.4.8 здесь есть и слоты экипировки модов: `worn.<мод>:<слот>.<номер>`, номера считаются с 0.

| Функция | Что делает |
|---|---|
| `size(container)`, `contents(owner)` | число слотов контейнера; занятые слоты |
| `get(owner, index)`, `set(owner, index, &stack)` | прочитать и заменить слот |
| `insert(owner, &stack)` | доложить; возвращает, сколько не влезло |
| `take(owner, item, count)` | забрать до `count` предметов по id или `#тегу`; возвращает, сколько забрал |

### `items` — заряд, жидкость, инвентарь в предмете, удержание

С API 0.4.8, в мире `item-mod`. Что предметы умеют, пишется в `mod.toml`, см. «Предметы, которые что-то делают». Владелец и номер слота — как в `inventory`; вызовы действуют на предметы всех модов.

| Функция | Что делает |
|---|---|
| `charge(owner, index)`, `set_charge(owner, index, n)` | заряд предмета; задать его, не больше `max` |
| `add_charge(owner, index, n)` | прибавить или отнять, сколько можно; возвращает, на сколько заряд изменился |
| `fluid(owner, index)`, `set_fluid(owner, index, id, amount)` | с 0.4.50: жидкость в предмете с `[items.fluid]` — id (пустой, когда её нет), сколько и сколько влезает; налить, не больше `capacity` (0 или пустой id выливает всё) — возвращает, сколько теперь. Отказ для жидкости, которой предмет не берёт, которой никто не объявил, и для стопки больше одного |
| `contents(owner, index)`, `set_content(owner, index, slot, &stack)`, `insert(owner, index, &stack)` | что лежит внутри предмета; заменить слот; доложить — возвращает, сколько не влезло |
| `open(uuid, index)` | открыть игроку инвентарь предмета из его слота |
| `worn(uuid)` | что надето в слоты экипировки модов |
| `cooldown(uuid, item)`, `set_cooldown(uuid, item, ticks)` | сколько тиков предмет ещё не работает; задать ожидание, до часа, как у жемчуга Края |
| `using(uuid)`, `stop_using(uuid)` | что игрок сейчас держит в деле (лук, еда, предмет с `hold`) и сколько тиков; прервать |

### `food` — еда и голод

С API 0.4.10, на сервере и на клиенте.

| Функция | Что делает |
|---|---|
| `value_of(&stack)` | что даёт один предмет: сытость, насыщение, можно ли есть сытым, бывает ли от него вредный эффект (`harmful`), сколько здоровья вернёт его эффект регенерации; `None` для несъедобного |
| `hunger_of(uuid)` | сытость, насыщение, истощение игрока и восстанавливается ли здоровье само (правило `natural_health_regeneration`); на клиенте — только о своём игроке |
| `change_value(item, player, change)` | что даёт съеденный предмет вместо своего (0.4.75, только на сервере): `FoodChange { nutrition, saturation }` для игрока с этим UUID или (`None`) для всех; `None` вместо `change` возвращает как было |
| `value_for(&stack, uuid)` | `value_of` для одного игрока, с его собственными изменениями (0.4.75); на клиенте — только для своего игрока |

Сытость и насыщение берутся из компонентов стака; с 0.4.75 — с изменениями модов. `change_value` меняет только сытость (может быть 0 и меньше — тогда еда отнимает голод) и насыщение (прибавляется, но не выше сытости, как в игре); что предмет можно есть, как долго его едят, его эффекты и что от него остаётся, не меняется, и несъедобного это съедобным не делает. Изменение игрока важнее изменения для всех. Изменения общие для всех модов: последний, кто изменил, тот и прав; `value_of` и `value_for` их показывают. Изменение для всех живёт, пока работает сервер, изменение игрока — пока он в игре; ничего не сохраняется, поэтому мод ставит их снова при запуске и когда игрок входит. Всего до 1024 изменений для всех и до 1024 у одного игрока; незнакомый предмет или игрок не в сети — ошибка. Наш клиент получает изменения своего игрока по каналу `mcr:food` и показывает их в подсказках еды и на шкалах `overlays` (`food-after`, `saturation-after`), так что порт AppleSkin видит, что изменил другой мод; клиент игры их не получает, но шкалу голода сервер ему заполняет по-новому. Так переносятся Spice of Life, Diet и подобные моды, которые меняют, сколько даёт еда: что игрок съел, мод слышит в `happenings` (`item-consumed`) и меняет числа для следующей еды. Пример — `thirst`: пока у игрока нет воды, хлеб, печенье и сушёная ламинария сытят его вдвое меньше. Эффекты еды и сервер, и клиент берут из `consumable` самого стака: свой компонент у стака важнее компонента предмета. Истощение и правило клиент знает, только если какой-нибудь мод что-то показывает через `overlays`, а сервер их присылает; иначе приходят 0 и `true`.

### `registries` — реестры и теги

`exists`, `ids`, `tag`, `in_tag` по имени реестра (`minecraft:item`, `minecraft:worldgen/biome`), вместе с дата-паками. Предметы и блоки модов есть в реестрах; с `like` они и в тегах, с `base` — ни в одном.

```rust
use mcr::api::{entities, world};
use mcr::api::types::{BlockPos, Text};

// Погасить огонь под игроком и вылечить его.
let dim = &player.dimension;
let feet = BlockPos { x: player.position.x.floor() as i32, y: player.position.y.floor() as i32, z: player.position.z.floor() as i32 };
if world::get_block(dim, feet).is_some_and(|b| b.starts_with("minecraft:fire")) {
    let _ = world::set_block(dim, feet, "minecraft:air");
    entities::add_effect(&player.uuid, "minecraft:regeneration", 100, 0, true);
    send_action_bar(&player.uuid, &Text::Formatted(r#"{"text":"Потушено","color":"aqua"}"#.into()));
}
```

### `machines` — машины

Блоки с `[[machines]]` в `mod.toml` (0.4.2), см. «Машины в `mod.toml`». Слоты машины — это слоты контейнера, их меняет и `inventory`.

| Функция | Что делает |
|---|---|
| `get(&block)`, `in_box(dim, min, max)` | машина любого мода: вид, состояние, числа, слоты, сигнал редстоуна; все в области до 4096 чанков |
| `set_value(&block, name, value)` | изменить число и разбудить машину |
| `data(&block)`, `set_data(&block, &bytes)` | до 64 КиБ данных мода в самой машине; пропадают вместе с блоком |
| `wake(&block, ticks)` | дать ход не позже чем через `ticks` |
| `open(uuid, &block)` | открыть меню игроку в том же измерении, на любом расстоянии |
| `place(&hand)` | с 0.4.32: поставить блок предмета из слота машины в `hand.at`, как поставил бы игрок, стоящий со стороны `hand.face`; минус один предмет |
| `use_on(&hand)` | с 0.4.32: применить предмет из слота к блоку `hand.at`: мотыга, топор и лопата меняют блок и изнашиваются, ведро выливает и набирает, огниво поджигает, костная мука растит, ножницы и кисть работают как в раздатчике, соты вощат медь, вёдра и бутылки наполняют и опустошают баки машин; во что предмет превратился, остаётся в слоте |
| `dig(&hand)` | с 0.4.32: сломать блок `hand.at` предметом из слота как инструментом или пустой рукой; инструмент изнашивается, его чары считаются, блок, которому нужен верный инструмент, без него ничего не оставляет; добытое возвращается моду, а не выпадает |
| `strike(&blow)` | с 0.4.33: ударить живое существо `blow.target` (UUID) предметом из слота `blow.slot`, как игрок в полную силу: урон и отбрасывание предмета, его чары (острота, небесная кара, заговор огня, отдача, чары модов), тип урона предмета; оружие изнашивается; удар считается ударом игрока; ударил ли |
| `pick_up(&block, &slots, min, max)` | с 0.4.33: забрать предметы, лежащие в области `min..max`, в слоты `slots`, сколько поместится; сколько предметов взято |
| `pick_up_experience(&block, min, max)` | с 0.4.33: забрать сферы опыта из области; сколько очков в них было |

`hand` — `machines::Hand { machine, slot, at, face }`: машина, номер слота с 0, блок не дальше 16 блоков от машины по каждой оси в её измерении и грань этого блока, с которой машина работает, как грань, по которой щёлкает игрок. Так переносятся «фальшивые игроки» модов (`FakePlayer` Forge и NeoForge): установщики блоков, буры, фермы, разрушители. Без игрока не делается: щелчок по блоку пустой рукой (рычаги, кнопки, двери), предметы, которые игрок использует в воздухе (луки, еда, зелья), удары по мобам до 0.4.33. Опыт за сломанный блок не выпадает. Что содержалось в сломанном контейнере, выпадает у блока, как при ломании игроком. Слот, с которым машина работала в своём ходе, не возвращайте в ответе `tick`: ответ заменит то, что сделал движок.

`blow` — `machines::Blow { machine, slot, target }`: цель не дальше 16 блоков от машины по каждой оси, игроков и стойки для брони машина не бьёт. Удар машины — удар игрока: смерть оставляет то, что оставляет только убийство игроком (черепа скелетов-иссушителей, стержни ифритов), выпадает опыт, «Добыча» оружия считается, выпавшее лежит там, где существо умерло, — забирайте его `pick_up` и `pick_up_experience`. Без критических ударов, взмахов меча и удара булавой с высоты; сила удара всегда полная, событие `item-hit` не приходит, `entity-damage` приходит без нападавшего. Существо злится на машину не больше, чем на никого. Область `pick_up` и `pick_up_experience` обрезается до 16 блоков от машины по каждой оси. `pick_up` кладёт предметы как сама машина: на тип и фильтр слотов не смотрит, только на размер стопки и `limit` слота; что не поместилось, остаётся лежать.

### `recipes` — рецепты

Файлы `data/*/recipe` всех типов, игры и модов (0.4.2); `/reload` читает их заново.

| Функция | Что делает |
|---|---|
| `get(id)`, `of_kind(kind)` | рецепт или все рецепты типа: id, тип (`minecraft:smelting`, `factory:crushing`) и весь файл как JSON — в нём свои поля мода |
| `find(kind, &inputs)` | рецепт, которому хватает этих стаков: что откуда взять (`taken`) и что получится (`results`) |
| `find_with_fluids(kind, &inputs, &fluids)` | с 0.4.30 — то же с жидкостями в баках: сколько слить из какого (`drained`) и какие жидкости получатся (`fluid_results`) |
| `craft(width, height, &grid)` | крафт в сетке, как на верстаке: результат и то, что остаётся в слотах |

`find` понимает такие файлы:

```json
{
  "type": "factory:crushing",
  "ingredients": [{ "tag": "minecraft:stone_crafting_materials", "count": 2 }, "minecraft:flint"],
  "results": [{ "id": "minecraft:gravel", "count": 3 }]
}
```

Вместо списков можно `ingredient` и `result`. Ингредиент — id, `#тег`, список или объект с `item`, `tag` или `ingredient` и `count`; результат — id или объект с `id` (или `item`), `count` и `components`. Каждый ингредиент берётся из одного входа, лишние входы не мешают; если подходят несколько рецептов, побеждает тот, где ингредиентов больше, затем первый по id. Рецепты в другой форме (узор верстака) `find` не находит, но `get` и `of_kind` их отдают. Тип объявляется в `mod.toml` (`[[recipe_types]]`); файл с необъявленным типом не загружается, сервер пишет об этом в лог. В книгу рецептов рецепты своих типов не попадают.

**Жидкости** (0.4.30). Ингредиент или результат с полем `fluid` или `amount` — жидкость, как в рецептах Thermal и NeoForge:

```json
{
  "type": "factory:crushing",
  "ingredients": ["minecraft:gravel", { "fluid": "minecraft:water", "amount": 250 }],
  "results": [{ "item": "minecraft:clay_ball", "count": 2 }, { "fluid": "works:mud", "amount": 100 }]
}
```

- `amount` — в тысячных ведра, без него — ведро. В ингредиенте `fluid` — id, `#тег` жидкостей или их список; вместо него бывает `tag` вместе с `amount`. В результате жидкость — `fluid` или `id`.
- `find_with_fluids` получает жидкости как пары «номер и сколько»: номер тот же, что в числе `kind` порта и в `networks::fluids`, так что бак машины передаётся как есть. Каждый жидкий ингредиент берётся из одного бака. Ответ: `drained` — сколько из какого бака, `fluid_results` — номера и количества. Рецепт, чья жидкость-результат никому не известна, не подходит.
- `find` рецептов с жидкими ингредиентами не находит, а жидкие результаты в его `results` не попадают.
- Сливать, наливать и проверять место в баке — дело кода: движок только находит рецепт. Каталог показывает жидкость её ведром (пустым, если ведра у неё нет) и количеством в подсказке.

Пример — дробилка в `factory`: с водой в баке она промывает гравий в глину (`washing_gravel.json`).

### `mods` — другие моды

- `version(id)`, `running()` — какие моды запущены.
- `send(target, kind, &payload)` — сообщение без ответа: `Event::ModMessage` придёт после возврата из текущего вызова, в том же тике.
- `call(target, kind, &payload) -> Result<Vec<u8>, String>` — вопрос с ответом. Мод получает `Event::ModCall` и возвращает `Outcome::Answer(bytes)` или `Outcome::Refuse(text)`. Ошибка — если мод не запущен, собран для API до 0.4, отказал, не ответил или сам ждёт конца этого вызова. До 64 КиБ в каждую сторону.

```rust
// Сколько брёвен срубил игрок: отвечает пример lumber.
let bytes = mods::call("lumber", "count", player.uuid.as_bytes())?;
let felled = u32::from_le_bytes(bytes.try_into().map_err(|_| "не те байты")?);
```

### `storage` — данные мода

Хранилище — байты по строковым ключам; сервер сохраняет его вместе с миром в `data/mcr/mods/<id>.dat` (gzip NBT, как данные самой игры).

| Функция | |
|---|---|
| `get(key) -> Option<Vec<u8>>`, `set(key, &[u8])`, `remove(key)` | значения мода |
| `keys(prefix) -> Vec<String>` | ключи с префиксом, по порядку |
| `block_get(dimension, pos, key)`, `block_set(dimension, pos, key, &[u8])`, `block_remove(dimension, pos, key)` | значения, привязанные к месту в измерении; смена блока их не стирает. У модов до 0.4 это всегда верхний мир |

```rust
let key = format!("home:{}:{}", player.uuid, name);
storage::set(&key, format!("{} {} {}", p.x, p.y, p.z).as_bytes());
let homes = storage::keys(&format!("home:{}:", player.uuid));
```

### `scheduler` — отложенные задачи

`schedule(ticks, tag)` присылает моду `Event::Scheduled(tag)` через `ticks` тиков (0 считается за 1), `repeat(ticks, tag)` — каждые `ticks` тиков; `cancel(tag)` отменяет задачи с этим тегом и возвращает их число. Задачи живут в движке.

```rust
scheduler::schedule(20 * 60, "reminder");
// ...
Event::Scheduled(tag) if tag == "reminder" => { broadcast(&Text::Plain("Минута прошла".into())); Outcome::Pass }
```

### `log`, `host`, `hud`

- `log::write(Level::Info, "текст")` — строка в лог сервера с id мода.
- `host::current_side()`, `host::api_version()` (`"0.4.19"`), `host::mod_id()`, `host::current_tick()`.
- `hud::set_text(text)` — строка мода в левом верхнем углу экрана клиента (только у клиентских модов; на сервере ничего не делает). Пустая строка убирает её.

## Блоки и предметы в `mod.toml`

У мода есть два способа объявить блок или предмет:

| | `base` | `like` |
|---|---|---|
| Что это | состояние или стак игры с отметкой мода | запись реестра со своим id, состояниями и тегами |
| Кто заходит на сервер | любой клиент 26.3 | только клиент mc-rust; остальным сервер отказывает с объяснением |
| `/setblock`, `/give`, рецепты, лут, генерация мира | нет: свой id знают только вызовы и события API | как у блоков и предметов игры |
| С какой версии | API 0.3 | API 0.4.1 (`api = "^0.4.1"`) |

`base` описан в [MODDING.md](MODDING.md). Для переноса модов с Minecraft обычно нужен `like`:

```toml
[[items]]
id = "ruby_pickaxe"                 # minerals:ruby_pickaxe
like = "minecraft:iron_pickaxe"     # компоненты и поведение железной кирки
name = "Ruby Pickaxe"               # имя, если нет перевода
components = { max_damage = 900, rarity = "uncommon" }  # поверх компонентов like; "!id" = true убирает компонент

[[blocks]]
id = "ruby_lamp"
like = "minecraft:glowstone"        # форма, звук, поведение и состояния светящегося камня
name = "Ruby Lamp"
drops = "ruby_lamp"                 # без таблицы лута: предмет мода, id игры или "none"
properties = { dim = ["false", "true"] }  # свойства сверх тех, что у like; первое значение — по умолчанию
light = 15
[[blocks.when]]                     # что отличается в части состояний
state = "dim=true"
light = 5
```

**`like` — блок или предмет игры, на который похожа запись.** Правила игры, которые действуют по имени, берутся у него: блок `like = "minecraft:oak_log"` ставится по оси и обтёсывается, `like = "minecraft:wheat"` растёт. Остальные поля блока меняют свойства:

| Поле | Что задаёт |
|---|---|
| `hardness`, `resistance` | время ломания (камень 1.5, −1 — не ломается) и стойкость к взрывам |
| `light` | свет, 0–15 |
| `shape`, `collision` | коробки `[x0, y0, z0, x1, y1, z1]` в пикселях модели (16 на блок); `collision = false` пропускает сущностей |
| `transparent` | свет проходит, грани соседей видны |
| `friction`, `speed_factor`, `jump_factor` | скольжение, скорость ходьбы и прыжок |
| `sound` | тип звука игры: `metal`, `wood`, `glass` |
| `requires_tool` | без подходящего инструмента ничего не выпадает |
| `replaceable` | на место блока можно поставить другой, как в траву |
| `map_color` | номер цвета карты |
| `item` | чем ставится блок, если не предметом со своим id (семена), или `"none"` |
| `wall` | блок, который предмет ставит на стену (факелы) |
| `drops` | что выпадает без таблицы лута |
| `inherit_tags` | `false` — не вступать в теги `like` |
| `turns` (0.4.16) | как блок поворачивается, когда его ставят: `"full"` — лицом к игроку и с поворотом вокруг лица (`facing` и `spin`), `"click"` — от стороны, по которой щёлкнули (`facing`), `"player"` — лицом к игроку по сторонам света, `"held"` — блок держится за середину стороны соседа, как рычаг (`facing` — от неё, в том числе вверх и вниз), и без опоры ломается |
| `checker` (0.4.16) | имя свойства `true`/`false`: блоки стоят шахматной доской |
| `joins` (0.4.16) | список блоков: у блока появляются свойства `north`, `south`, `east`, `west`, `up`, `down`, и каждое `true`, когда с той стороны стоит один из них |
| `bus` (0.4.16) | `true`: в блоке стоят кабель и части на его сторонах, для машины с `runs = "cable_bus"`. Форму, свет и вид такого блока движок берёт из того, что в нём стоит |
| `bays` (0.4.16) | `"drive"`: на передней стороне блока видны ячейки хранения и их огоньки, для машины с `runs = "drive"`; `"chest"`: то же для одной ячейки, для машины с `runs = "me_chest"` |
| `push` (0.4.16) | что делает с блоком поршень, теми же словами, что в данных игры: `"push_pull"` — толкает и тянет, `"push"` — только толкает, `"popped"` — ломает, `"immoveable"` — не может сдвинуть |
| `light_signal` (0.4.16) | блок меряет свет: `{ less = 6, every = 31 }` — каждые 31 тик сигнал редстоуна становится равен свету минус 6. Сигнал слабый, на все стороны, и лежит в свойстве `power`, которое блок получает сам |

| `seat` (0.4.22) | на блоке можно сидеть: `{ y = 9 }` — щелчок пустой рукой сажает игрока на высоту 9 пикселей над низом блока, по середине. Лицом игрок смотрит туда же, куда блок (`facing`), с `back = true` — в обратную сторону. Встать — Shift; сломали блок — игрок встаёт сам |

Блок со своим свойством `waterlogged = ["false", "true"]` может стоять в воде, как лестница (с 0.4.16).

В `[[blocks.when]]` бывают `hardness`, `light`, `shape`, `collision` и `transparent`.

**Кристаллы на блоке** (0.4.16). Блок с `[blocks.buds]` растит на своих сторонах почки, как цветущий аметист:

```toml
[blocks.buds]                       # относится к последнему [[blocks]] выше
stages = ["small_bud", "medium_bud", "large_bud", "cluster"]  # блоки мода со свойством facing
chance = 5                          # одна случайная попытка из стольких растит почку
decays_to = "chipped_budding"       # во что блок превращается после роста
decay_chance = 12                   # один раз из стольких; без decays_to — никогда
```

Правила из этих полей работают в симуляции, и на сервере, и там, где клиент предсказывает постановку; код мода для них не вызывается.

**Предмет блока** создаётся сам. Если у `like` предмета нет (посевы), он похож на камень; свой предмет можно объявить в `[[items]]` с тем же id, тогда его имя — тоже перевод `block.<мод>.<id>`.

**Свои чары** (0.4.16). `intrinsic = { "minecraft:fortune" = 1 }` в `[[items]]`: предмет ведёт себя так, будто на нём есть эти чары, пока в самом стаке нет своих такого же вида. Компонент `enchantments` не меняется, поэтому предмет зачаровывается как обычно, а блеска от этого нет. В подсказке — строка «Всегда не хуже, чем Удача I» (ключ `item.mcr.intrinsic`).

**Теги.** Запись вступает в теги игры, где есть `like`: кирка — в `#minecraft:pickaxes`, руда — в `#minecraft:mineable/pickaxe`. Теги о материале не наследуются (`*_ores`, `*_logs`, `*_tool_materials`, `repairs_*`, `trim_materials`, `beacon_payment_items`, `crimson_stems`, `warped_stems`, `bamboo_blocks`): бревно мода не даёт дубовых досок, но остаётся в `#minecraft:logs`. Свои теги и добавления к тегам игры лежат в `data/`, как обычно.

**Лут.** Таблица `data/<мод>/loot_table/blocks/<блок>.json` важнее всего, затем `drops`, затем таблица `like`, где сам блок заменён на блок мода. Урожай, который собирают кликом (ягоды), берётся из `<мод>:harvest/<блок>`.

**Вид.** Клиент получает `assets/` мода от сервера. Чего в них нет, клиент делает сам:

- Блок: `blockstates/<id>.json`; иначе модель `models/block/<id>.json`; иначе, если у `like` нет свойств, — куб из `textures/block/<id>.png`; иначе вид `like`.
- Предмет: `items/<id>.json`; иначе `models/item/<id>.json`; иначе плоская иконка из `textures/item/<id>.png` (инструмент держится как инструмент); иначе модель блока; иначе вид `like`.
- Имя: переводы `lang/*.json` мода по ключам `block.<мод>.<id>` и `item.<мод>.<id>`, иначе `name`.

В творческом инвентаре предмет стоит в конце первой вкладки, где есть его `like`, а если такой нет — в «Ингредиентах». У мода может быть и своя вкладка.

**Вкладки творческого инвентаря** (0.4.16):

```toml
[[tabs]]
id = "main"                         # ключ перевода — itemGroup.<мод>.<id>
name = "Камни"                      # если перевода нет
icon = "ruby"                       # предмет на вкладке
items = ["ruby", "ruby_pickaxe", "minecraft:diamond"]
shared = ["ruby_pickaxe"]           # из items: остаются и во вкладках игры
hidden = ["ruby_dummy"]             # не показывать ни в одной вкладке и в поиске
```

Предметы стоят в том порядке, в каком перечислены. Id без пространства имён — свои; предметы, которых нет, пропускаются, а вкладка без единого предмета не показывается. Из вкладок игры перечисленные предметы модов уходят, кроме `shared`; кто не перечислен, стоит по своему `like`. Предмет с зарядом, который не полон с самого начала, стоит дважды: как есть и полный.

Вкладки модов идут после вкладок игры на отдельных страницах, по десять на странице. Страницы листают кнопки `<` и `>` над окном; без таких вкладок кнопок нет. Сохранённые хотбары, поиск, операторская вкладка и инвентарь выживания есть на каждой странице.

**Руководство** (0.4.16) — книга из страниц Markdown, которую показывает клиент. Кода для неё не нужно:

```toml
[[guides]]
id = "guide"
folder = "guide"                    # папка страниц в моде, не в assets/ и не в data/
start = "index.md"                  # первая страница; так и по умолчанию
item = "guide"                      # необязательно: предмет, который открывает книгу в руке
```

Сервер страницы не рассылает: клиент читает их из своей копии мода, поэтому вход в мир дольше не становится. Нужна копия и тогда, когда мод работает только на сервере (`environment = "server"`), причём выключенная тоже годится. Книга есть в игре, если её мод работает на клиенте или у сервера есть предметы этого мода.

В начале страницы между двумя строками `---` написано, где она стоит:

```markdown
---
navigation:
  title: Накопитель                 # без navigation страницы нет в оглавлении, но ссылки на неё работают
  parent: items/index.md            # страница выше, путь от папки руководства
  position: 10                      # меньшие выше, равные — по названию
  icon: drive                       # предмет
categories:
- storage
item_ids:                           # о чём страница: сюда ведут <ItemLink> и клавиша над предметом
- drive
---

# Накопитель

Вмещает десять <ItemLink id="cell" />, см. [энергию](../energy.md#расход).
```

Id без пространства имён — предметы мода. Предмет, которого в игре нет, ничего не ломает: вместо ссылки стоит его имя из id, картинки и рецепты с ним не показываются. О ссылках и файлах, которых нет, клиент пишет в лог, когда читает книгу.

Из Markdown понимаются заголовки, абзацы, списки, таблицы, цитаты, код, линии, ссылки, картинки PNG, `**жирный**`, `*курсив*`, `~~зачёркнутый~~`. Теги:

| Тег | Что показывает |
|---|---|
| `<ItemLink id="" />` | имя предмета, ссылка на его страницу |
| `<ItemImage id="" scale="2" />`, `<ItemIcon id="" />` | предмет |
| `<ItemGrid>` с `<ItemIcon>` внутри | предметы в слотах |
| `<BlockImage id="" scale="4" p:facing="north" />` | блок с его моделью; `p:` — свойства состояния |
| `<Recipe id="" />`, `<RecipeFor id="" />`, `<RecipesFor id="" />` | рецепт по id, первый рецепт предмета (сначала верстак), все его рецепты |
| `<Row gap="5">`, `<Column gap="5">` | содержимое в ряд или столбиком |
| `<SubPages />`, `<CategoryIndex category="" />` | ссылки на страницы ниже этой или на страницы категории |
| `<GameScene zoom="4" interactive={true}>` | постройка; с `interactive` её крутят мышью |

Внутри `GameScene`: `<ImportStructure src="drive.snbt" />` (структура игры текстом NBT), `<Block id="" x="0" y="0" z="0" />`, `<RemoveBlocks id="" />`, `<IsometricCamera yaw="195" pitch="30" />` и пометки `<BoxAnnotation min="0 0 0" max="1 1 1" color="#ff0000">`, `<BlockAnnotation>`, `<LineAnnotation from="" to="">`, `<DiamondAnnotation pos="">`; текст внутри пометки виден под мышью. Незнакомый тег показывает то, что в нём написано.

Перевод страницы лежит по тому же пути в папке языка: `guide/_ru_ru/items/drive.md` вместо `guide/items/drive.md`. Картинки и ссылки в нём пишутся так же, как в исходной странице. Чего на языке игрока нет, то показывается из исходных.

Формат — тот, в котором пишут руководства для мода GuideME, поэтому готовые страницы обычно подходят как есть. Не поддержаны поиск по тексту, обтекание картинок (`float`), звуки и теги, которые добавляют сами моды.

Игрок открывает книгу предметом или держит клавишу `G` («Руководства» в «Управлении») над предметом, о котором есть страница: об этом говорит строка в его подсказке. Снимок без окна: `--join … --snapshot … --client-mods <папка модов> --screen guide:items/drive`.

**Мир.** Блоки сохраняются по имени. Если убрать мод, мир откроется, на месте его блоков будет воздух, а в сохранении они останутся: с модом блоки вернутся.

Что не работает:

- `like` с блок-сущностью (сундук, печь, табличка), воздух и жидкости: такой блок сервер не создаёт и пишет причину в лог и в `/mods`. Блок со своим инвентарём — машина, см. ниже.
- Клики по блокам, похожим на котёл, цветочный горшок, торт со свечой и статую медного голема, ничего не делают.
- Костная мука не действует на блок, если его `like` от неё становится другим блоком (низкая трава, факелоцвет, морская трава).
- Бревно обтёсывается в `<мод>:stripped_<имя>`, только если такой блок есть.
- Блоки модов не бывают рабочими местами и кроватями жителей (точками интереса).
- Все моды вместе добавляют не больше 28 000 состояний, один блок — не больше 4096.

Пример — `examples/minerals`.

## Предметы, которые что-то делают

С API 0.4.8 предмет мода с `like` (не `base`) может то, чего нет у предмета игры. Что именно — пишется в `mod.toml`, и ведёт это движок; код нужен там, где надо решать.

```toml
[mod]
api = "^0.4.8"

[[items]]
id = "wand"
like = "minecraft:stick"
name = "Wand"

[items.use]                         # правую кнопку держат
hold = 72000                        # тиков до конца; 72000 — пока игрок не отпустит
animation = "bow"                   # none | eat | drink | block | bow | trident | crossbow | spyglass | toot_horn | brush | spear
tick = 5                            # каждые столько тиков вызывать held; 0 — никогда

[items.charge]                      # число в стаке и полоска на значке
max = 100
start = 100                         # у нового предмета; по умолчанию 0
color = "#b070ff"
# bar = false                       # без полоски на значке (0.4.16)
# stacks = true                     # предметы с равным зарядом складываются в стопку (0.4.16)

[items.carried]                     # ход, пока предмет у игрока
tick = 10
in = ["hands"]                      # hands | worn | inventory; без него — везде

[[items]]
id = "canister"
like = "minecraft:bucket"
name = "Canister"
[items.fluid]                       # с 0.4.50: жидкость в стаке, полоска и строка в подсказке
capacity = 4000                     # сколько влезает, в миллиедрах (ведро — 1000)
# fluids = ["minecraft:water", "steam"]  # какие жидкости берёт; без него — любые
# bar = false                       # без полоски на значке

[[items]]
id = "backpack"
like = "minecraft:leather"
name = "Backpack"
[items.inventory]                   # слоты внутри; открываются щелчком
[[items.inventory.slots]]           # как у машин, но без sides
x = 8
y = 18
grid = [9, 3]
# [items.inventory.menu]            # как у машин; без него — простая панель по размеру слотов
# terminal = true                   # в [items.inventory]: меню — терминал портативной ячейки или беспроводного терминала ME (0.4.16)

[[equipment_slots]]                 # слот рядом с бронёй
id = "ring"
name = "Ring"                       # подсказка пустого слота; перевод — equipment_slot.<мод>.<id>
count = 2                           # одинаковых подряд, до 9
# accepts = ["gear:speed_ring"]     # id и теги; по умолчанию тег предметов #gear:ring
icon = "gear:container/slot/ring"   # assets/gear/textures/gui/sprites/container/slot/ring.png
# acts_as = "head"                  # действует как слот брони игры: head | chest | legs | feet (0.4.20)
```

**Удержание.** Игрок держит предмет, как лук или еду: рука, замедление и анимация те же, их видят и другие. Кончается оно тем, что игрок отпустил кнопку, время вышло или удержание прервали: другой предмет в руке, смерть, выход, мод.

**Заряд** лежит в самом стаке (`custom_data`, ключ `mcr_charge`), поэтому сохраняется и переходит из рук в руки вместе с ним. Полоска видна всегда (если нет `bar = false`), в подсказке есть строка «Заряд: 90 / 100» (ключ `item.mcr.charge`). Выдать предмет с зарядом можно командой: `/give @s gear:wand[custom_data={mcr_charge:5}]`. Модель предмета в `items/<id>.json` может зависеть от заряда: `range_dispatch` со свойством `mcr:charge` получает долю от 0 до 1 (с 0.4.16). Ключ `mcr_charge_max` в `custom_data` (с 0.4.16) задаёт предел этого стака вместо `max`: так карты энергии увеличивают заряд портативной ячейки.

**Инвентарь внутри.** Содержимое лежит в компоненте `container`, как у шалкера. Щелчок с предметом в руке открывает меню; `items::open` открывает его из любого слота игрока. Пока меню открыто, сам предмет нельзя сдвинуть, а если он всё же пропал из слота, меню закрывается. Предметы с инвентарём и шалкеры друг в друга не кладутся. Если новая версия мода уменьшила инвентарь, лишнее остаётся в предмете и вернётся вместе со слотами. Название меню — имя предмета. В полосах и текстах меню доступно одно число — `charge`, если у предмета есть заряд. С `terminal = true` (0.4.16, нужен `charge`) к нему добавляются `sort_by`, `view`, `direction` и `types`, и их переключают кнопки; так описаны портативные ячейки и беспроводные терминалы ME, у других предметов терминал пуст.

**Жидкость в предмете** (0.4.50) лежит в стаке, в `custom_data`: id жидкости под ключом `mcr_fluid` и сколько её — под `mcr_fluid_amount`; у пустого предмета ключей нет. Так делаются переносные баки и ячейки жидкостей. Наполняют и выливают его слоты машин с `charges` и `drains` (см. «Сети: энергия, жидкости, предметы») и код мода через `items::fluid` и `items::set_fluid`. Полоска на значке — цвета жидкости (у лавы — оранжевая) и видна, если у предмета нет полоски заряда; в подсказке есть строка «Вода: 500 / 4000 мБ» или «Пусто: 0 / 4000 мБ» (ключи `item.mcr.fluid` и `item.mcr.fluid_empty`). Выдать полный: `/give @s mymod:canister[custom_data={mcr_fluid:"minecraft:water",mcr_fluid_amount:4000}]`. Ванильный клиент полоски и строки не видит.

С 0.4.53 такой предмет в руке работает в мире как ведро, но вмещает больше. Щелчок по источнику воды, лавы или жидкости мода, у которой есть `bucket`, набирает 1000 мБ, если столько влезает и жидкость подходит: есть в `fluids` и такая же, как уже внутри. Источником считается и вода в блоке, который её держит. Полный котёл воды и котёл лавы отдают ему по 1000 мБ. Если набрать нечего, предмет выливает 1000 мБ, как ведро, туда, куда смотрит игрок (вода может уйти и в блок, который её держит), а в пустой котёл — воду или лаву, и котёл становится полным. Меньше 1000 мБ не выливается. Звуки, события игры, защита спавна и права на блок — как у ведра. Щелчок по машине — см. «Сети: энергия, жидкости, предметы».

Предметы с зарядом, жидкостью или инвентарём не складываются в стопку. С `stacks = true` складываются те, у кого заряд одинаковый; изменить заряд мод может только у одного предмета, у стопки — нет.

**Слоты экипировки** всех модов собраны в одном меню «Экипировка». Его открывает кнопка в инвентаре (в творческом — на вкладке выживания), которая есть, только если слоты есть хоть у одного мода. В слот входит один предмет. Что надето, сохраняется с игроком, а при смерти выпадает, как остальной инвентарь. Модификаторы атрибутов (`attribute_modifiers`) действуют, если их `slot` — `armor` или `any`, поэтому кольцу скорости код не нужен; два одинаковых кольца считаются оба. По умолчанию в слот `gear:ring` входит всё из тега `#gear:ring`, и другой мод добавляет туда своё обычным файлом тега. Если мод убрать, надетое в его слоты останется в файле игрока и вернётся вместе с модом. С 0.4.57 меню открывает и закрывает ещё клавиша «Открыть экипировку» (раздел «Экипировка» в настройках управления); она есть, только если слоты есть, и по умолчанию не назначена.

Слот с `acts_as` (с 0.4.20) считается слотом брони игры. Модификаторы атрибутов предмета с этим `slot` действуют (шлем в слоте с `acts_as = "head"` даёт свою броню), чары дают свои модификаторы атрибутов, защищают от урона и дают неуязвимость, как в том слоте. Проклятие несвязываемости держит предмет в слоте, кроме творческого режима. Чары, которые действуют сами по себе, при ударе или на ходу, тоже работают, как в том слоте: шипы бьют в ответ, ледоход морозит воду, скорость души ускоряет, починка чинит опытом. Когда игрока ранят, вещь с компонентом `equippable` (у которого `damage_on_hurt`) теряет прочность, как броня игры; шипы тратят прочность самой вещи в слоте мода. Сломанная вещь пропадает со звуком и крошками.

В слоте без `acts_as` (с 0.4.57) действуют чары, которые в игре действуют в любом слоте (`slots` у чар — `any`): шипы бьют в ответ и тратят прочность вещи, починка чинит её опытом, как и свои чары модов для любого слота. Чары брони и рук — защита, ледоход, проклятие несвязываемости — там не действуют, а модификаторы атрибутов предмета — только со `slot` `armor` или `any`, как сказано выше. Ранения такие вещи не изнашивают.

### Как выглядит надетое

С API 0.4.20 надетое в слоты модов видно на игроке, и его видят другие игроки с клиентом mc-rust. Ванильные клиенты ничего этого не видят.

- Предмет с `[items.worn]` выглядит так, как там написано.
- Предмет с ассетом брони (`equippable` с `asset_id`, как у шлема или элитр) рисуется бронёй своего слота: шлем в любом слоте мода — на голове.
- Остальное не видно.

```toml
[[items]]
id = "backpack"
like = "minecraft:leather"
name = "Backpack"
[items.worn]
model = "backpack"                  # assets/gear/models/entity/backpack.mdl
# texture = "backpack_red"          # textures/entity/backpack_red.png; по умолчанию — имя модели

[[items]]
id = "speed_ring"
like = "minecraft:gold_nugget"
name = "Ring of Speed"
[items.worn]                        # без model — сам предмет, его модель как на земле
part = "left_arm"                   # head | body | right_arm | left_arm | right_leg | left_leg
at = [1, 10, -2.2]                  # в пикселях от опорной точки части; y вниз, z меньше нуля — вперёд, до 48
# rotation = [0, 90, 0]             # градусы вокруг x, y, z
scale = 0.35                        # до 4

[[player_layers]]                   # слой поверх модели игрока
id = "ears"
model = "ears"
part = "head"
# texture, at, rotation, scale — как у [items.worn]
```

- Модель с `part` висит целиком на этой части тела игрока, от её опорной точки. Без `part` части модели, названные как части игрока (`head`, `body`, `right_arm`, `left_arm`, `right_leg`, `left_leg`), двигаются с ними. Остальные стоят на месте.
- Опорные точки — как у модели игрока игры: голова и тело — на `y = 0` (у шеи), голова идёт вверх до `y = -8`, тело — вниз до `y = 12`. Руки — на `x = ±5`, `y = 2`, ноги — на `x = ±1.9`, `y = 12`. Перед смотрит в `-z`.
- Модель и картинка лежат как у мобов: `assets/<мод>/models/entity/*.mdl` и `assets/<мод>/textures/entity/<texture>.png`. Формат — в разделе [«Формат `.mdl`»](#формат-mdl). Сценарий модели (`anim`) работает у моделей без `part` со входами, что у мобов. Модель с `part` стоит так, как написана.
- Блеск чар у надетого рисуется.
- Слоев нет ни у кого, пока код не даст их игроку: `game::show_layer(uuid, "gear:ears", true)` даёт слой, `false` снимает. `game::player_layers(uuid)` перечисляет слои игрока. Слой может быть из любого мода, игроку их можно дать до 64.
- Слои сохраняются в файле игрока. Слой убранного мода ждёт там и вернётся вместе с модом.
- На клиенте эти функции ничего не делают.

Команды знают эти слоты по именам `worn.<мод>:<слот>.<номер>`, номера с 0: `/item replace entity @s worn.gear:hat.0 with gear:top_hat`. Слоты одного id — `worn.gear:ring.*`, все — `worn.*` (для `/execute if items`). `/clear` забирает и из них.

Пример — мод `gear` в `examples`. Рюкзак висит на спине, кольца — на руке. Цилиндр или любой шлем надевается в слот «Шляпа» с `acts_as = "head"`. Команда `/ears` даёт и снимает лисьи уши.

### `item-handler` — что предмет делает

Мод, который решает сам, собирается для мира `item-mod` или в SDK пишет трейт `Items`:

```rust
impl Items for Gear {
    /// Пустой жезл не поднять.
    fn item_used(&mut self, item: ItemUse) -> ItemReaction {
        match item.charge {
            0..10 => ItemReaction::Refuse,
            _ => ItemReaction::Pass,
        }
    }

    fn item_ended(&mut self, item: ItemUse, ending: Ending) {
        if ending == Ending::Released && item.ticks >= 10 {
            let owner = Owner::Entity(item.player.uuid.clone());
            items::add_charge(&owner, item.index, -10);
            self.shoot(&item);
        }
    }
}

mcr_mod::run!(Gear, items);
```

| WIT | SDK | Когда |
|---|---|---|
| `used(item)` | `item_used` | правый щелчок, в воздух или по блоку, который не ответил; после события `ItemUse`. `Pass` — движок продолжает: держит предмет, открывает инвентарь или делает то же, что `like`; `Done` — щелчок потрачен, рука взмахнула; `Refuse` — ничего не происходит |
| `held(item)` | `item_held` | каждые `tick` тиков удержания; `false` прерывает |
| `ended(item, ending)` | `item_ended` | удержание кончилось: `Released` — отпустил, `Finished` — прошло всё `hold`, `Interrupted` — прервано |
| `hit(strike)` | `item_hit` | игрок бьёт предметом живое, до `EntityDamage`. Ответ — урон до брони, 0 и меньше — удара нет |
| `tick(items)` | `tick_items` | каждые `tick` тиков из `[items.carried]`: все такие предметы всех живых игроков одним вызовом, до 1024 за раз |
| `pressed(press)` | `item_pressed` | кнопка меню предмета |

Зовут только мод, который объявил предмет. Сколько предмет держат, сколько в нём заряда и в каком он слоте, приходит сразу, без отдельных вопросов. `hit` спрашивают о каждом ударе, и о том, который не пройдёт, потому что жертву только что били.

Что не работает:

- Чары брони и проклятие несвязываемости действуют только в слотах экипировки модов с `acts_as`; в остальных — только чары для любого слота (0.4.57).
- Звука надевания в этих слотах нет: мод играет его сам по `EquipmentChanged`, как `gear`.
- Предмет с инвентарём открывают из руки; правый щелчок по нему в меню его не открывает.

Пример — `examples/gear`.

## Эффекты, зелья и атрибуты в `mod.toml`

С API 0.4.17 мод добавляет свои эффекты, зелья и атрибуты. Это настоящие записи реестров: их знают `/effect`, `/attribute`, `/give`, подсказки команд, компоненты предметов, чары, таблицы лута и сохранения. Время, уровни, частицы, значок на экране и в инвентаре, изменения атрибутов, лечение и урон ведёт движок, без вызовов мода. Как и с блоками через `like`, на сервер с такими записями заходит только наш клиент, а изменения в них действуют после перезапуска сервера.

```toml
[[attributes]]
id = "cold_guard"                   # alchemy:cold_guard
name = "Cold Guard"                 # или перевод attribute.name.alchemy.cold_guard
default = 0.0
min = 0.0
max = 1.0
# synced = false                    # клиенту значение не нужно; по умолчанию он его знает
# sentiment = "positive"            # цвет строки в подсказке: positive | neutral | negative

[[effects]]
id = "chill"                        # значок — assets/alchemy/textures/mob_effect/chill.png, 18×18
name = "Chill"                      # или перевод effect.alchemy.chill
category = "harmful"                # beneficial | harmful | neutral
color = "#8fd0ff"                   # цвет частиц и зелья
particle = "minecraft:snowflake"    # вместо цветных завитков; частица игры без параметров или своя (0.4.18)
sound = "minecraft:entity.player.hurt_freeze"  # слышно, когда эффект получил игрок
immune = ["#minecraft:freeze_immune_entity_types"]  # на кого не действует: типы и #теги
modifiers = [
    { attribute = "minecraft:movement_speed", amount = -0.15, operation = "add_multiplied_total" },
]
# instant = true                    # действует один раз и сразу, как исцеление
# code = true                       # о нём слышит код, см. ниже
[effects.act]
every = 40                          # раз в сколько тиков
damage = 1
damage_type = "chill"               # по умолчанию minecraft:magic
# spares = true                     # урон оставляет половину сердца, как яд
# heal = 1, food = 1, saturation = 0.5, exhaustion = 0.1   # голод — только у игроков
# levels = "faster"                 # что дают уровни: faster — вдвое чаще, stronger — во столько же раз сильнее, same — ничего
[effects.screen]                    # с 0.4.56: что видит игрок под эффектом
alpha = 0.25                        # насколько густо, до 1; по умолчанию 0,3
# color = "#c0e8ff"                 # по умолчанию color эффекта, а у картинки — белый
# picture = true                    # картинка assets/alchemy/textures/effect_screen/chill.png во весь экран вместо цвета
# shader = true                     # с 0.4.71: шейдер assets/alchemy/shaders/effect_screen/chill.wgsl меняет картинку мира; alpha тогда по умолчанию 1

[[potions]]
id = "chill"
name = "Chill"                      # «Potion of Chill», «Splash Potion of Chill» и так далее
effects = [{ id = "chill", duration = 600 }]    # тики; по умолчанию 3 минуты
brew = [{ from = "minecraft:awkward", with = "frost_powder" }]

[[potions]]
id = "strong_chill"
name = "Chill"
key = "chill"                       # называется так же, как простое
effects = [{ id = "chill", duration = 300, amplifier = 1 }]
brew = [{ from = "chill", with = "minecraft:glowstone_dust" }]
```

**Экран** (`[effects.screen]`, 0.4.56): пока у игрока эффект, клиент закрашивает мир цветом `color` с непрозрачностью `alpha` или растягивает на весь экран картинку `picture`, умноженную на `color`. Слой лежит над остальными слоями игры (тыква, иней, портал) и под интерфейсом. В последнюю секунду эффекта он бледнеет до нуля; у эффекта без конца не бледнеет. Несколько таких эффектов рисуются все, по порядку id. Видит его только сам игрок, и только на нашем клиенте. У мгновенного эффекта `screen` нет.

**Шейдер экрана** (`shader = true`, 0.4.71) вместо цвета или картинки берёт файл `assets/<мод>/shaders/effect_screen/<id эффекта>.wgsl` и прогоняет через него весь кадр мира. `picture` и `shader` вместе нельзя. В файле одна функция на WGSL:

```wgsl
// assets/<мод>/shaders/effect_screen/<id>.wgsl: мир бледнеет и чуть колышется
fn effect(uv: vec2<f32>, scene: vec4<f32>) -> vec4<f32> {
    let grey = dot(scene.rgb, vec3<f32>(0.299, 0.587, 0.114));
    let pale = mix(scene.rgb, vec3<f32>(grey), 0.6) * mix(vec3<f32>(1.0), screen.color.rgb, 0.5);
    let wave = sin(uv.y * 40.0 + screen.time * 3.0) * 0.004;
    let moved = scene_at(uv + vec2<f32>(wave, 0.0));
    return vec4<f32>(mix(pale, moved.rgb, 0.3), 1.0);
}
```

Движок вызывает `effect` для каждого пикселя. `uv` — место на экране, от (0, 0) в левом верхнем углу до (1, 1) в правом нижнем. `scene` — цвет мира в этом месте. Движок даёт функции:

- `scene_at(uv)` — цвет мира в любом другом месте;
- `screen.color` — `color` эффекта, `vec4` с альфой 1;
- `screen.size` — размер кадра в пикселях;
- `screen.time` — секунды с первого кадра с шейдерами модов, по кругу через час;
- `screen.strength` — `alpha` с угасанием в последнюю секунду.

Цвета — как в кадре, без перевода в линейные, как у постэффектов игры. Результат ложится на мир с долей `screen.strength`, умноженной на альфу того, что вернула `effect`. Так альфа 0 оставляет мир как есть, и виньетке не нужно смешивать самой. Имена `Screen`, `screen`, `scene_at` и всё, что начинается с `mcr_` или `Mcr`, заняты движком. Свои `@group`/`@binding` объявлять нельзя.

Шейдер идёт по кадру мира до интерфейса: над ним рисуются слои игры (тыква, иней, портал), цвета и картинки других эффектов и сам интерфейс. Несколько шейдеров идут по порядку id эффектов, и каждый видит то, что нарисовал предыдущий. Шейдер с ошибкой клиент один раз пишет в лог со строкой файла и пропускает, игра идёт дальше. Шейдер читается из ресурсов мода, когда эффект впервые появляется на экране, и читается заново после перезагрузки ресурсов (F3+T, смена пакетов). Ванильный клиент шейдер не видит.

Id без пространства имён — свои. `amount` у `modifiers` — для уровня I, каждый следующий уровень прибавляет столько же; `operation` — `add_value` (по умолчанию), `add_multiplied_base` или `add_multiplied_total`. У мгновенного эффекта нет `every` и `modifiers`, а `levels` по умолчанию `stronger`. Ошибка в `mod.toml` (нет такой частицы без параметров, нет атрибута) называется в логе сервера, остальное работает.

**Зелье** — сразу четыре предмета: обычное, взрывное и туманное зелье и стрела, все есть в творческом инвентаре. Переводы — `item.minecraft.potion.effect.<key>`, `item.minecraft.splash_potion.effect.<key>`, `item.minecraft.lingering_potion.effect.<key>` и `item.minecraft.tipped_arrow.effect.<key>`, где `key` — по умолчанию id без пространства имён. Без перевода имя собирается из `name` по-английски.

**Варка.** `brew` перечисляет, из какого зелья (`from`) и с каким предметом или `#тегом` (`with`) оно варится, сразу для всех трёх бутылок. Порох и драконье дыхание превращают любое зелье мода во взрывное и туманное без записей. Всё это обычные рецепты `data/<мод>/recipe/brewing/<зелье>/{potion,splash_potion,lingering_potion,to_splash,to_lingering}.json` (у второго и следующих `brew` — `potion_2` и так далее): файл с тем же именем в `data/` мода или пака их заменяет. Рецепт со сложным условием пишут таким файлом и сами, тип `minecraft:brewing`.

**Атрибут** есть у каждого живого существа. Движок хранит число, складывает модификаторы предметов, эффектов, чар и команд и показывает их в подсказках, а что число значит, решает код: `entities::attribute(uuid, "alchemy:cold_guard")`. Предмет меняет его обычным компонентом:

```toml
[items.components]
attribute_modifiers = [
    { type = "alchemy:cold_guard", id = "alchemy:ember_charm", amount = 0.5, operation = "add_value", slot = "offhand" },
]
```

**Свой тип урона** — файл `data/<мод>/damage_type/<имя>.json`, как в дата-паке, кода для него не нужно:

```json
{ "message_id": "alchemy.chill", "scaling": "never", "exhaustion": 0.0, "effects": "freezing" }
```

Что это за урон, говорят теги в `data/minecraft/tags/damage_type/`: `bypasses_armor`, `is_freezing`, `no_knockback` и остальные теги игры. Сообщение о смерти — перевод `death.attack.<message_id>`, а `death.attack.<message_id>.player` — когда жертва перед этим с кем-то дралась. Тип работает в `[effects.act]`, в `entities::damage`, в `/damage` и в компоненте `damage_type` предметов; моды видят его id в `cause` событий `EntityDamage` и `EntityDeath`.

### `effect-handler` — что ещё делает эффект

Код нужен для того, чего нет в списке выше. Он слышит об эффектах с `code = true`, а после `effects::watch` в `start` — и об эффектах игры и других модов:

```rust
impl Effects for Alchemy {
    fn on_effects(&mut self, moments: Vec<EffectMoment>) {
        for moment in moments {
            match moment.stage {
                EffectStage::Started => remember(&moment.entity),
                EffectStage::Acted => {}
                EffectStage::Ended => bring_back(&moment.entity),
            }
        }
    }
}

mcr_mod::run!(Alchemy, effects);
```

| Стадия | Когда |
|---|---|
| `Started` | эффект получен, или прежний стал сильнее либо дольше |
| `Acted` | эффект подействовал: мгновенный — сразу, остальные — раз в `every`. Только для своих эффектов |
| `Ended` | время вышло или эффект сняли (молоко, `/effect clear`) |

Всё, что случилось за тик во всех измерениях, приходит в начале следующего одним вызовом, до 1024 записей за раз; в тики, когда ничего не случилось, вызова нет. `moment.entity` — кто под эффектом, каким он стал сейчас; `duration` −1 — без конца. О тех, кто умер или покинул мир, не сообщается: для смерти есть событие `EntityDeath`. Снять эффект — `entities::remove_effect`. Запретить его одному существу на время (0.4.56) — `effects::ward(uuid, effect, ticks)`: существо теряет эффект сейчас и не получает его ни от кого, пока запрет не кончится, как будто у него `immune`. `ticks` −1 — без конца, 0 снимает запрет. Мгновенные эффекты игры (исцеление, вред) запрет не останавливает, как и неуязвимость в игре. С 0.4.57 запреты сохраняются с миром: у игрока — в его файле (`mcr_wards`), у других существ — в их данных (`mcr:wards`), с концом по времени мира, и после загрузки действуют дальше; запрет без конца остаётся навсегда. Запрет эффекта, которого после загрузки нет (мод убрали), пропадает. Запрет для всех существ одного типа — по-прежнему `immune`. `effects::of_entity(uuid)` перечисляет эффекты существа с уровнем, временем и флагами, выдаёт их `entities::add_effect`.

Что не работает:

- Если мод убрать, его эффекты и изменения его атрибутов пропадут из сохранения, когда существо сохранится снова.
- У зелья и стрелы вид обычный, цвета эффекта: свою картинку даёт ресурс-пак.

Пример — `examples/alchemy`.

## Снаряды и частицы в `mod.toml`

С API 0.4.18 мод описывает всё, что летит: сгусток из посоха, гранату, свою стрелу, плевок моба. Полёт, столкновения, урон, взрыв, эффекты и след ведёт движок, без вызовов мода, поэтому сотня снарядов стоит столько же, сколько сотня снежков. Снаряд — запись реестра `minecraft:entity_type`: его знают `/summon`, селекторы, теги и сохранения. Частицы — записи `minecraft:particle_type`. На сервер с такими записями заходит только наш клиент, а изменения в них действуют после перезапуска сервера.

```toml
[[projectiles]]
id = "ember"                        # arsenal:ember
name = "Ember"                      # или перевод entity.arsenal.ember: имя в сообщениях о смерти
size = [0.4, 0.4]                   # ширина и высота в блоках
speed = 1.6                         # блоков в тик
gravity = 0                         # летит прямо
inertia = 1                         # и не замедляется
lifetime = 60                       # тиков, потом исчезает
damage = 5
damage_type = "minecraft:indirect_magic"
fire = 4                            # секунд горит тот, в кого попал
glows = true
sound = "minecraft:entity.blaze.shoot"
trail = { particle = "ember", count = 3, spread = 0.05 }
hit_particles = { particle = "ember", count = 24, spread = 0.1, speed = 0.12 }
items = [{ item = "ember_staff", cost = "durability" }]

[[projectiles]]
id = "grenade"
name = "Grenade"
fuse = 50                           # взорвётся через 2,5 секунды
bounces = 6                         # а до этого прыгает
explosion = { power = 2, blocks = false }
items = [{ item = "grenade" }]

[[projectiles]]
id = "frost_arrow"
name = "Frost Arrow"
like = "minecraft:arrow"            # втыкается, её поднимают, ею стреляют луки
effects = [{ id = "frostbite", duration = 100 }]
radius = 2.5
ammo = ["frost_arrow"]              # предмет, которым заряжают лук
```

Id без пространства имён — свои. `like` бывает двух видов. `minecraft:snowball`, он же по умолчанию, исчезает, когда попал. `minecraft:arrow` втыкается в блоки, её урон умножается на скорость, с которой она попала, и с ней работают луки, арбалеты и их чары.

**Полёт:**

| Поле | Что задаёт | По умолчанию |
|---|---|---|
| `size` | ширина и высота | как у `like` |
| `speed` | скорость вылета, блоков в тик | 1,5, у стрелы 3 |
| `spread` | насколько летит мимо прицела: 1 — как снежок, 0 — точно | 1 |
| `gravity` | насколько быстрее падает с каждым тиком; меньше нуля — взлетает | 0,03, у стрелы 0,05 |
| `inertia`, `water_inertia` | какая часть скорости остаётся за тик в воздухе и в воде | 0,99 и 0,8, у стрелы 0,6 |
| `lifetime` | через сколько тиков исчезает | 1200 |
| `fuse` | через сколько тиков срабатывает сам, как при попадании. До этого блоки его не останавливают: он отскакивает, пока есть `bounces`, потом ложится | нет |
| `bounces`, `bounciness` | сколько раз отскакивает от блоков и какую часть скорости сохраняет | 0 и 0,5 |
| `pierces` | сквозь сколько существ пролетает | 0 |
| `homing` | наводится на цель (0.4.54): `turn` — на сколько градусов за тик может повернуть (6), `range` — в скольких блоках ищет цель (16, от 1 до 64), `targets` — кого: `monsters` (по умолчанию), `players` или `living` | нет |

У стрелы нет `fuse`, `bounces` и `homing`.

**Наведение.** Снаряд с `homing` каждый тик поворачивает к середине своей цели не больше чем на `turn` градусов, а скорость сохраняет. Цель он выбирает сам: ближайшую из `targets` в пределах `range`, которую видно (стены закрывают), кроме того, кто выстрелил. Найденную цель держит, пока она жива и не дальше двух `range`, потом ищет новую. Снаряд, которым стреляет моб (цель `shoot`), летит за тем, в кого моб стрелял, а код назначает цель сам: `projectiles::home_on(projectile, Some(target))`, или `None` — искать заново. Такую цель снаряд держит, даже если она не из `targets`. `gravity` действует и на наводящийся снаряд, поэтому обычно ему ставят 0.

**Попадание:**

| Поле | Что задаёт |
|---|---|
| `damage`, `damage_type` | урон в половинах сердца и его тип; без них снежок не ранит, а у стрелы 2 и `minecraft:arrow` |
| `knockback` | толчок; у удара бегущего игрока 0,5 |
| `fire` | сколько секунд горит тот, в кого попал |
| `effects` | эффекты игры и модов: `id`, `duration` (100 тиков), `amplifier` (0) |
| `radius` | до скольких блоков вокруг всё это достаётся и остальным, чем дальше, тем слабее; стены закрывают. Бросившему достаётся тоже |
| `explosion` | взрыв: `power` (у динамита 4, у крипера 3), `fire = true` — с огнём, `blocks = false` — блоки целы. Взрыв снаряда, который выпустил моб, подчиняется правилу `mob_griefing` |
| `hit_sound`, `hit_particles` | что слышно и видно; без `hit_particles` снежок рассыпается на крошки своего предмета |

У `hit_particles` есть `particle`, `count` (10), `spread` — разброс места в блоках, `speed` — с какой скоростью разлетаются. У `trail` то же, но `count` — 1, и ещё `every` — раз в сколько тиков: частицы ложатся вдоль пройденного за тик пути. Частица здесь — своя или игры, с 0.4.55 и с параметрами, как в `/particle`: `"minecraft:dust{color:[1.0,0.5,0.0],scale:2.0}"`, `"arsenal:ember{color:[0.4,0.8,1.0]}"`.

**Чем стреляют:**

- `items` — предметы, которые пускают снаряд правым щелчком. `cost` — чем за это платят: `item` (сам предмет, по умолчанию), `durability` (прочность, сколько — в `wear`) или `nothing`. `count` и `fan` — сколько снарядов вылетает сразу и через сколько градусов, `speed` и `spread` — вместо чисел снаряда. Паузу между выстрелами задаёт компонент предмета `use_cooldown`, прочность — `max_damage`, `damage` и `max_stack_size = 1`. `sound` слышно при выстреле; без него он беззвучен.
- `ammo` — предметы, которыми, как стрелами, стреляют луки, арбалеты и раздатчики. Только для `like = "minecraft:arrow"`. Из лука такая стрела летит во столько раз быстрее обычной, во сколько `speed` больше 3.
- Раздатчик бросает и предметы из `items` с `cost = "item"`, по одному снаряду.
- Моб мода стреляет целью `shoot`, см. «Мобы в `mod.toml`».
- Код — вызовом `projectiles::shoot`, см. ниже.

**Вид.** Клиент берёт первое, что есть:

1. модель `<id>` из `assets/<мод>/models/entity/*.mdl` с текстурой `textures/entity/<id>.png`, а рядом `<id>_eyes.png` — слой, который светится. Модель делается как у моба: низ на `y = 24`, перед смотрит в `-z`. Снаряд поворачивает её передом туда, куда летит, вокруг середины своей `size`. Сценарий модели читает `age` и `flying` (1 — летит, 0 — воткнулся или лежит). Формат — в разделе [«Формат `.mdl`»](#формат-mdl);
2. предмет из `item`;
3. у стрелы — стрела игры со своей картинкой `textures/entity/<id>.png`, 32×32, с той же развёрткой, или с обычной;
4. у остальных — предмет, которым его бросили. Снаряду посоха нужны модель или `item`: иначе полетит сам посох.

`scale` меняет размер модели и предмета, на стрелу из третьего пункта он не действует. `glows` — снаряд не темнеет в темноте.

### `projectiles` — выстрел из кода

```rust
// От глаз существа туда, куда оно смотрит; скорость и разброс — из mod.toml.
projectiles::shoot_from(&player.uuid, "arsenal:ember", None, None)?;

// Из любого места в любую сторону.
projectiles::shoot(&Shot {
    projectile: "arsenal:splinter".into(),
    dimension: "minecraft:overworld".into(),
    position: Vec3::new(0.5, 80.0, 0.5),
    direction: Vec3::new(0.0, 1.0, 0.0),
    speed: Some(0.8),
    spread: None,
    shooter: Some(player.uuid.clone()),     // кто виноват в уроне
})?;
```

Оба возвращают сущность снаряда. Без SDK эти вызовы есть в мире `projectile-mod`, он же слышит `happenings`. Так пускают только снаряды модов; снаряды игры призывает `entities::spawn`.

О попаданиях код узнаёт из `happenings`, и только если попросил:

```rust
let filter = Filter { entities: vec!["arsenal:grenade".into()], blocks: vec![], items: vec![] };
happenings::watch_filtered(HappeningKind::ProjectileHit, &filter);
```

`ProjectileHit` приходит при попадании в существо (`target`) и в блок (`block`), в том числе при каждом отскоке. Когда сработал `fuse`, нет ни того ни другого.

### Частицы

```toml
[[particles]]
id = "ember"                        # картинки: assets/arsenal/textures/particle/ember_0.png, ember_1.png…
lifetime = [12, 24]                 # тиков, от и до; можно одно число
size = [0.12, 0.22]                 # ширина в блоках
end_size = 0                        # к концу сжимается в точку
gravity = -0.05                     # поднимается
friction = 0.9
colors = ["#fff0a0", "#ff9020", "#a02808"]  # от начала к концу жизни
glows = true
frames = "random"
```

Создаёт, двигает и рисует частицы клиент. Свои id работают везде, где и частицы игры без параметров: в `trail` и `hit_particles` снарядов, в `particle` эффектов (там она появляется без скорости, движение задают `scatter` и `gravity`), в `world::spawn_particles` и в `/particle`.

**Параметры** (0.4.55, с 0.4.61 — ещё шесть). Все необязательные: `color` — `[r, g, b]` от 0 до 1, на который умножается её цвет (`colors`, а без них — белый или цвет частицы из `like`), и `scale` — во сколько раз она больше, как у `minecraft:dust` (от 0,01 до 4): `/particle arsenal:ember{color:[0.3,0.6,1.0],scale:1.5} ~ ~1 ~`. Так одна запись даёт частицы любого цвета. С 0.4.61 параметры меняют и то, что задано в `[[particles]]`, для одной частицы: `lifetime` — тиков жизни (1–6000), `gravity` (от -16 до 16), `friction` (0–1), `alpha` — непрозрачность, на которую умножается своя (0–1), `spin` — градусов поворота за тик (от -360 до 360) и `to_color` — `[r, g, b]`, к которому цвет из `color` переходит к концу жизни: `/particle arsenal:ember{color:[1,1,0],to_color:[1,0,0],lifetime:40,gravity:-0.1f} ~ ~1 ~`. Других ключей нет, лишний или вне пределов — ошибка. Параметры работают в `/particle`, в `world::spawn_particles`, в `trail` и `hit_particles`; в `particle` эффектов частица идёт без них. Ванильный клиент частиц модов вообще не видит.

| Поле | Что задаёт | По умолчанию |
|---|---|---|
| `like` | частица игры, на которую похожа во всём, чего не меняют другие поля | летит, куда послали |
| `lifetime` | сколько тиков живёт | `[10, 20]` |
| `size`, `end_size` | ширина в блоках; во сколько раз она другая в конце | 0,2; не меняется |
| `gravity` | 1 — падает как крошки блока, меньше нуля — поднимается | 0 |
| `friction` | какая часть скорости остаётся за тик | 0,98 |
| `collides` | блоки её останавливают | нет |
| `scatter` | добавочная скорость в случайную сторону, блоков в тик | 0 |
| `colors` | до 16 цветов, на которые умножается картинка, от начала к концу жизни | белый |
| `alpha` | непрозрачность так же, от 0 до 1: `[0, 1, 1, 0]` | 1 |
| `spin`, `turned` | на сколько градусов поворачивается за тик, в любую сторону; `true` — появляется под случайным углом | не вращается |
| `glows` | не темнеет в темноте | нет |
| `frames` | какую картинку показать: `age` — все по очереди за жизнь, `random` — одну любую, `loop` — по кругу, каждую `frame_time` тиков | `age` |
| `facing` | `camera` — лицом к смотрящему, `upright` — так же, но стоит прямо, `flat` — лежит | `camera` |
| `far` | видна дальше 32 блоков и при любой настройке частиц | нет |

Последний столбец — для частицы без `like`. С ним то, чего мод не назвал, остаётся как у частицы игры.

**Картинки** клиент ищет по порядку: список в `assets/<мод>/particles/<id>.json`, как у самой игры (`{"textures": ["arsenal:ember_0"]}`), файл `textures/particle/<id>.png`, файлы `<id>_0.png`, `<id>_1.png` и дальше подряд, картинки частицы из `like`. Если нет ничего, частица не видна. Серая картинка с `colors` даёт любой цвет.

Что не работает:

- Сколько раз снаряд отскочил, кого пробил и сколько горел `fuse`, после перезапуска забыто.
- Удочки, трезубца и других снарядов с особым поведением в `like` нет.
- `particle` у `[[effects]]` берёт частицу без параметров.

Пример — `examples/arsenal`.

## Машины в `mod.toml`

С API 0.4.2 блок мода (`like`, не `base`) может быть машиной: у него есть слоты, числа, ходы и меню. Всё это ведёт движок: сохраняет с чанком, двигает предметы воронками, показывает меню, отвечает компаратору и `/data`. Код мода решает только, что машина делает в свой ход.

```toml
[mod]
api = "^0.4.2"

[[recipe_types]]                    # рецепты с "type": "factory:crushing"
id = "crushing"

[[machines]]
id = "crusher"                      # блок с тем же id; другие — blocks = ["crusher", "big_crusher"]
values = ["progress", "total", "energy"]  # числа i32, до 64
tick = 1                            # ход каждые столько тиков; 0 — только когда меняются слоты или мод разбудит
recipes = ["crushing"]              # с 0.4.6: типы рецептов, которые она делает; каталог показывает их на её блоке

[[machines.slots]]
kind = "input"                      # input | output | shown | config | storage (по умолчанию)
x = 56                              # где предмет в меню
y = 35
accepts = ["#minecraft:coals"]      # id и теги; без него — любые предметы
sides = ["up", "side"]              # откуда достают воронки: up, down, side, сторона света, а с 0.4.13 front, back, left, right
# limit = 1                         # сколько предметов влезает
# grid = [3, 3]                     # сетка: столбцы и строки
# bucket = "amount"                 # с 0.4.24: ведро здесь выливается в бак этого числа или наполняется из него
# out = 1                           # номер слота с 0, куда ведро уходит потом, а с 0.4.31 — заряженный или разряженный предмет
# charges = "energy"                # с 0.4.31: число порта заряжает предмет с [items.charge] в этом слоте; с 0.4.50 порт жидкости наполняет предмет с [items.fluid]
# drains = "energy"                 # с 0.4.31: заряд предмета уходит в число порта; с 0.4.50 и жидкость предмета
# rate = 50                         # с 0.4.31: сколько заряда за тик; без него — rate порта

[machines.menu]                     # без него клик меню не открывает
# texture = "factory:textures/gui/crusher.png"  # картинка 256×256; без неё движок рисует панель сам
# width = 176, height = 166, title = [8, 6], inventory = [8, 84]
# alone = true                      # с 0.4.16: без инвентаря игрока

[[machines.menu.bars]]              # полоса: value из max
value = "energy"
max = 10000                         # число или имя числа машины
toward = "up"                       # right (по умолчанию) | left | up | down
x = 10
y = 18
width = 12
height = 50
color = "#d03030"                   # или sprite = [176, 0]: угол полной полосы на картинке
tooltip = "{energy} / 10000"        # под курсором; {имя} — число машины, {имя~} — см. ниже

[[machines.menu.texts]]
text = "{energy} / 10000"
x = 104
y = 48
# centered = true                   # x — середина строки, а не начало (0.4.16)

[[machines.menu.buttons]]
id = "clear"                        # приходит моду
text = "gui.factory.reset"          # ключ перевода или сам текст
x = 128
y = 60
width = 40
height = 16
```

С 0.4.16 кнопка может переключать число сама и быть картинкой, а в меню бывают картинки:

```toml
[[machines.menu.buttons]]
id = "sides"
x = -17                             # меньше нуля — слева от панели
y = 4
width = 16
height = 16
value = "sides"                     # щелчок ставит следующий шаг, другая кнопка мыши — прошлый
steps = 2                           # 0, 1 и снова 0
tooltips = ["gui.factory.together", "gui.factory.apart"]  # одна на все шаги или по одной на шаг
icon = { texture = "factory:textures/gui/icons.png", at = [[0, 0], [16, 0]], frame = [0, 32], frame_over = [18, 32] }

[[machines.menu.pictures]]
texture = "factory:textures/gui/side.png"  # или sprite = "factory:frame"
x = 178
y = 0
width = 28
height = 86
from = [0, 0]                       # угол на картинке
size = [128, 128]                   # её размер; по умолчанию 256×256
# value = "mode", is = 1            # видна, только пока число такое
```

Большие и дробные числа (0.4.16) пишутся как `{energy~}`: в числе машины лежат биты `f32` (`f32::to_bits`), а показывается оно с двумя знаками после точки и приставкой: `"{energy~}AE"` даёт `500 AE` или `1.25 MAE`.

Число переключает движок; машина просыпается, и мод слышит о нажатии, как о любом другом. Рамка `frame` на пиксель шире картинки с каждой стороны и на 4 пикселя выше. Подсказка бывает из нескольких строк (`\n`), и каждая строка — текст или ключ перевода.

**Условия, страницы и числа в меню** (0.4.16). Только у машин: меню предметов этого не знают.

```toml
[[machines.slots]]                  # слоты 0..17
kind = "config"
grid = [9, 2]
x = 8
y = 29
amounts = true                      # картинка говорит и сколько: предметов до стака и limit
max_fluid = 4000                    # жидкости до стольких mB; без него жидкость задать нельзя

[[machines.slots]]                  # слоты 18..26
kind = "config"
grid = [9, 1]
x = 8
y = 65
when = { slots = [27, 5], item = "factory:big_card", least = 1 }
frame = { texture = "factory:textures/gui/icons.png", at = [192, 192] }  # 18×18 под слотом; бледная, пока слота нет

[[machines.slots]]                  # слоты 27..31
grid = [1, 5]
x = 180
y = 8
limit = 1
most = { "factory:big_card" = 5, "factory:fuzzy_card" = 1 }  # сколько одинаковых влезает в эту сетку; нужен limit = 1

[machines.menu]
toolbar = { x = 3, y = 1, sprite = "factory:column" }  # столбик кнопок: его правый верхний угол и фон

[[machines.menu.buttons]]
id = "fuzzy"
value = "fuzzy"
steps = 5
toolbar = true                      # стоит в столбике; x и y не нужны
width = 16
height = 16
when = { slots = [27, 5], item = "factory:fuzzy_card" }
icon = { texture = "factory:textures/gui/icons.png", at = [[0, 0]] }

[[machines.menu.buttons]]
id = "open_priority"
opens = "priority"                  # открывает страницу; "main" — само окно
x = 152
y = -5
width = 20
height = 20
icon = { texture = "factory:textures/gui/icons.png", at = [[16, 0]], tab = [160, 192] }  # закладка размером с кнопку, значок 16×16

[[machines.menu.pages]]
id = "priority"
name = "gui.factory.priority"       # заголовок
texture = "factory:textures/gui/priority.png"
height = 125                        # width = 176, title = [8, 6]
# inventory = [8, 43]               # без него инвентаря игрока на странице нет
# picked = [23, 53]                 # где нарисовать слот, о котором страница (picks)

[[machines.menu.numbers]]
value = "priority"
min = -1000                         # без них — любые i32
max = 1000
x = 60
y = 55
width = 61
plus = [20, 30]                     # левый верхний угол ряда кнопок «+» и ряда «−»
minus = [20, 72]
# steps = [1, 10, 100, 1000], shift_steps = [1, 16, 32, 64]  # до 4; вторые — с Shift или Ctrl
# sprite = "factory:button"         # и factory:button_highlighted под курсором
done = "main"                       # куда ведёт Enter
page = "priority"

[[machines.menu.places]]            # жидкость порта размером со слот, с количеством
value = "water"
x = 8
y = 20

[[machines.menu.recipes]]           # с 0.4.52: щелчок здесь показывает рецепты в каталоге
at = [80, 39, 24, 8]                # x, y, ширина, высота в окне; обычно стрелка или полоса хода
# types = ["crushing"]              # типы рецептов, свои или с пространством имён; без него — `recipes` машины
```

- `when` есть у слотов, кнопок, текстов и картинок. `{ value = "mode", from = 1, to = 2 }` — пока число в этих пределах (оба конца входят, любой можно опустить). `{ slots = [первый, сколько], item = "...", least = 2 }` — пока в этих слотах столько таких предметов; без `item` считаются любые, а `most` говорит, сколько их может быть (`least = 0, most = 0` — пока нет ни одного). Слоты нумеруются подряд, сетки — по строкам. Скрытый слот не берёт и не отдаёт ничего ни из меню, ни воронке; картинку из скрытого слота `config` первый же щелчок в меню стирает. Скрытую кнопку сервер не нажимает.
- `page` есть у слотов, полос, текстов, кнопок, картинок, чисел и мест: часть видна только на этой странице. Страниц до 16. Меню при этом одно, предмет на курсоре остаётся, и сервер о страницах не знает.
- Слоты `config` игрок заполняет так: левая кнопка ставит то, что в руке, пустая рука стирает (с 0.4.60 предмет можно и перетащить из списка каталога — см. `menus::set_picture`); правая с ведром ставит его жидкость, а по занятому слоту — убавляет или стирает. С `amounts` левая кнопка ставит весь стак и прибавляет такой же. Вещи в руке не тратятся. Мышью можно провести по нескольким слотам, а Shift+щелчок по своей вещи, которую не берёт ни один слот машины, ставит её в первый пустой. В меню с такими слотами Shift+щелчок не переносит вещи между рюкзаком и панелью.
- Поле числа принимает ввод с клавиатуры, кнопки и колесо мыши. Число уходит серверу сразу, как только подходит под `min` и `max`; сервер обрезает его сам. Поле без `value` задаёт количество в слоте `config` с `amounts`, который выбрала кнопка: `opens = "amount"`, `picks = 3`.
- Места `recipes` (0.4.52) сами ничего не рисуют и щелчков у меню не отнимают: движок говорит клиентским модам, где они (`gui::recipe_areas`), а каталог, который идёт с игрой, показывает над ними подсказку «Показать рецепты» и по щелчку открывает рецепты этих типов, как стрелка печи в JEI. Без каталога место ничего не делает. На других страницах окна (`page`) мест нет. У меню предмета `types` обязателен.
- Кнопка без `value` и `opens` у машины движка делает то, что движок знает под её `id`: у `storage_bus` это `clear` (стереть фильтр) и `partition` (заполнить тем, что лежит перед шиной).

**Машины движка** (0.4.16). `runs = "inscriber"` в `[[machines]]` значит, что ходы машины, её кнопки, щелчки по блоку и правила слотов для воронок и труб ведёт сам движок, а мод описывает только блок, меню и вид. Код мода о такой машине ничего не слышит, WASM не вызывается. Это машины сетей ME из Applied Energistics 2, и каждая ждёт свои числа в `values` (именно в этом порядке) и своё количество слотов; с другими она не заработает, а в журнале будет сказано, чего не хватает:

| `runs` | `values` | слоты |
|---|---|---|
| `inscriber` | `energy`, `fe`, `room`, `progress`, `press`, `separate`, `export`, `capacity` | верхняя и нижняя пластины, вещь, результат, 4 карты |
| `charger` | `energy`, `fe`, `room`, `working` | 1 |
| `growth_accelerator`, `controller`, `energy_acceptor` | `energy`, `fe`, `room` | — |
| `crank` | `rotation`, `charge`, `hits` | — |
| `vibration_chamber` | `burns`, `burnt`, `speed` | топливо, 3 карты |
| `energy_cell`, `dense_energy_cell` | `energy` | — |
| `creative_energy_cell` | — | — |
| `cable_bus` | — | — |
| `drive` | `priority` | 10 ячеек хранения |
| `terminal` | `sort_by`, `view`, `direction`, `types` | 5 ячеек просмотра |
| `crafting_terminal` | те же | сетка 3×3, результат (`kind = "shown"`), 5 ячеек просмотра |
| `import_bus` | `redstone`, `fuzzy`, `pulse`, `types` | 63 `config`, 5 карт |
| `export_bus` | `redstone`, `fuzzy`, `pulse`, `craft_only`, `order`, `next` | 63 `config`, 5 карт |
| `storage_bus` | `priority`, `access`, `fuzzy`, `show_all`, `take_all` | 63 `config`, 5 карт |
| `interface` | `priority`, `fuzzy`, затем для каждого из 9 слотов `fluid_0`, `amount_0`, `room_0` | 9 `config`, 9 для вещей, карта |
| `level_emitter` | `amount`, `low`, `fuzzy`, `craft` | `config`, карта |
| `energy_level_emitter` | `amount`, `low` | — |
| `annihilation_plane` | `dust` | — |
| `formation_plane` | `priority`, `fuzzy`, `drops` | 63 `config`, 5 карт |
| `storage_monitor`, `conversion_monitor` | — | `config` |
| `item_tunnel`, `light_tunnel` | — | — |
| `energy_tunnel` | `came`, `room`, `leaves` | — |
| `fluid_tunnel` | `came`, `room`, `leaves`, `fluid`, `gives` | — |
| `me_chest` | `energy`, `fe`, `room`, `priority`, `amount`, `fluid`, `tank`, `sort_by`, `view`, `direction`, `types` | ячейка хранения, вход для воронок и труб |
| `io_port` | `redstone`, `fullness`, `fills` | 6 входов, 6 выходов, 3 карты |
| `cell_workbench` | `keep`, `fuzzy`, `cards`, `partition`, `clear` | ячейка, 63 `config`, 8 карт |
| `condenser` | `power`, `spill`, `capacity`, `mode`, `needed`, `amount`, `fluid` | вход, компонент хранения, результат |
| `pattern_provider` | `priority`, `blocking`, `lock`, `hidden`, `locked`, `next`, `shows` | 9 шаблонов, 9 для того, что машины вернули |
| `molecular_assembler` | `progress`, `speed` | сетка 3×3, результат, шаблон, 5 карт, 1 `shown` |
| `crafting_unit` | `serves` | — |
| `crafting_monitor` | `serves` | 1 `shown` |
| `pattern_encoding_terminal` | `sort_by`, `view`, `direction`, `types`, `mode`, `substitute`, `no_fluids` | 81 `config` для ингредиентов, 27 `config` для результатов, чистый шаблон, готовый шаблон, 1 `shown`, 5 ячеек просмотра |
| `pattern_access_terminal` | `shown` | — |
| `quantum_ring` | — | — |
| `quantum_link` | — | сингулярность |
| `wireless_access_point` | `range`, `range_tenths`, `draw`, `draw_tenths` | усилители, терминал для привязки, привязанный терминал |
| `crystal_resonance_generator` | — | — |
| `spatial_pylon` | — | — |
| `spatial_io_port` | `signal`, `stored`, `max`, `needed`, `efficiency`, `x`, `y`, `z` | вход и выход для пространственной ячейки |
| `spatial_anchor` | `draw`, `chunks`, `loaded`, `loading_worlds`, `spanned`, `worlds` | — |
| `pipe_side` (0.4.26) | `priority`, `deny`, `pulls`, `redstone` | 9 `config` — фильтр; без блока, см. «Стороны труб» |

`energy` — запас в AE, `fe` — пришедшая снаружи энергия, которую машина ещё не взяла, `room` — сколько её ещё влезет: порт энергии пишется как `value = "fe"`, `max = "room"`, `flow = "in"`. Рецепты — файлы типов `ae2:inscriber`, `ae2:charger`, `ae2:transform` (вещи, которые вместе лежат в воде, а с `"circumstance": {"type": "explosion"}` — которые задел взрыв) и `ae2:storage_cell_disassembly` (на что разбирается пустая ячейка) в формате мода-оригинала. Файлы типов `ae2:storage_cell_upgrade`, `ae2:add_item_upgrade` и `ae2:remove_item_upgrade` включают в сетке крафта замену компонента ячейки, установку и снятие карт, а файл типа `ae2:facade` — фасады: четыре `ae2:cable_anchor` вокруг блока дают четыре `ae2:facade`. Рабочий пример — `mod.toml` мода Applied Energistics 2, который приходит с игрой: он внутри `mods/ae2.mcrmod`, а это обычный zip.

`cable_bus` — блок кабелей ME (`bus = true` в `[[blocks]]`): один кабель и до шести частей, по одной на сторону. Своего предмета у блока нет. Его ставят предметы мода с именами кабелей и частей оригинала:

- кабели — `<цвет>_<вид>`, например `red_smart_dense_cable`. Вид — `glass_cable`, `covered_cable`, `smart_cable`, `covered_dense_cable` или `smart_dense_cable`, цвет — один из 16 цветов красителей игры или `fluix`, который соединяется со всеми;
- шины, датчики и плоскости — `import_bus`, `export_bus`, `storage_bus`, `toggle_bus`, `inverted_toggle_bus`, `level_emitter`, `energy_level_emitter`, `annihilation_plane`, `formation_plane`;
- экраны — `terminal`, `crafting_terminal`, `pattern_encoding_terminal`, `pattern_access_terminal`, `storage_monitor`, `conversion_monitor`, `monitor`, `semi_dark_monitor`, `dark_monitor`;
- туннели — `me_p2p_tunnel`, `redstone_p2p_tunnel`, `item_p2p_tunnel`, `fluid_p2p_tunnel`, `fe_p2p_tunnel`, `light_p2p_tunnel`;
- остальное — `cable_interface`, `cable_pattern_provider`, `cable_energy_acceptor`, `quartz_fiber`, `cable_anchor`.

Модели частей движок ищет в `models/part/` того же мода. В данных блока кабель лежит под ключом `cable`, части — под именами сторон: `/setblock ~ ~ ~ ae2:cable_bus{cable:{id:"ae2:fluix_smart_cable"},north:{id:"ae2:terminal"}}`.

**Фасады.** Предмет `ae2:facade` показывает блок, предмет которого назван в его `custom_data`: `/give @s ae2:facade[custom_data={"ae2:facade_item":"minecraft:stone"}]`. Имя такому предмету пишет рецепт. Фасадами бывают полные кубы без блок-сущности и блоки из тега `#ae2:whitelisted/facades`. В данных шины фасады — состояния блоков под ключами `facadeDown`, `facadeUp`, `facadeNorth`, `facadeSouth`, `facadeWest`, `facadeEast`. В руке и слотах предмет рисует тип модели `mcr:facade` (с 0.4.16): `{"type": "mcr:facade", "base": "ae2:item/facade_base", "stilt": "ae2:part/cable_anchor_short"}` — две модели, которые видны всегда, и пластина с видом блока; положение в руке и слоте берётся из `base`.

**Части-машины.** `part = "terminal"` в `[[machines]]` вместо `blocks` значит, что машина — это часть на стороне кабеля, поставленная предметом мода с таким именем. `runs` ей обязателен. Щелчок по части открывает её меню, а её числа и слоты лежат в данных блока под именем стороны (`Values`, `Items`). Название меню — имя, данное предмету на наковальне, иначе имя предмета.

`drive` — накопитель ME. Блоку с ячейками на передней стороне нужен `bays = "drive"`: по ячейкам и их огонькам клиент достраивает модель сам. Пока ячейка стоит в накопителе, её содержимое знает сеть; в предмет оно записывается, когда ячейку вынимают, ломают блок или сохраняют мир. Терминалы показывают содержимое сети: его движок шлёт своему клиенту по каналу `mcr:me`, каждый вид вещей один раз, а дальше только изменившиеся числа.

**Окно терминала** (0.4.16). Список вещей сети, поиск и полосу прокрутки рисует клиент, а меню говорит, где они:

```toml
[machines.menu]
texture = "ae2:textures/guis/crafting.png"  # обязательна; на ней нарисованы три ряда вещей
width = 195
height = 251

[machines.menu.terminal]            # только у машин с runs
title = "gui.ae2.Terminal"          # ключ перевода или текст; без него — название меню
at = [8, 18]                        # первая вещь первого ряда
columns = 9                         # столбцов, от 1 до 32; по умолчанию 9
# rows = 3                          # рядов не больше стольких, от 2 до 64
scroll = [175, 18]                  # полоса прокрутки
search = [80, 4, 89, 12]            # поле поиска: место, ширина, высота
style = [-15, 91]                   # кнопка высоты окна; можно без неё
status = [171, -5]                  # кнопка хода создания; можно без неё
clear = [ [81, 92], [91, 92] ]      # убрать сетку в сеть и убрать её игроку; можно без них
```

Рядов на экране столько, сколько позволяют высота окна и выбранный игроком вид: средний ряд картинки повторяется, а слоты, кнопки, тексты и картинки меню, которые на ней ниже третьего ряда, сдвигаются. То, что стоит сбоку от окна, остаётся на месте. Машине нужны числа `sort_by` (0 — по имени, 1 — по количеству, 2 — по моду), `view` (0 — всё, 1 — что лежит в сети, 2 — что можно создать), `direction` (0 — по возрастанию, 1 — по убыванию) и `types` (0 — всё, 1 — предметы, 2 — жидкости); их переключают обычные кнопки с `value` и `steps`. Поле поиска, ползунок и значки берутся из картинок мода `ae2`.

В поиске должны найтись все слова через пробел, `|` разделяет варианты. `@` ищет по моду, `#` — по тегам, `*` — по id, `$` — по подсказке, остальное — по имени.

**Окно сети** (0.4.16). Меню контроллера (`runs = "controller"`) показывает, как дела у всей сети: энергию, каналы и машины с их числом и расходом. Его рисует клиент, а движок шлёт данные по каналу `mcr:me`: сразу при открытии и дальше раз в 16 тиков, пока окно открыто.

```toml
[machines.menu]
texture = "ae2:textures/guis/networkstatus.png"
width = 195
height = 157

[machines.menu.status]
at = [14, 41]                       # первая машина
columns = 5                         # по умолчанию 5
rows = 4                            # видно рядов; по умолчанию 4
scroll = [175, 39, 78]              # полоса прокрутки: место и высота
# запас, каналы, доход, расход, расход на каналы
lines = [ [13, 16], [13, 26], [13, 123], [13, 133], [13, 143] ]
```

Слотов игрока в таком окне нет.

**Сетевой инструмент** — предмет мода `network_tool` с девятью слотами карт в `[items.inventory]`. Щелчок им по блоку сети открывает окно сети (меню контроллера со `status`), по другому блоку и в воздухе — его слоты. Пока он лежит в инвентаре, его карты видны справа от окна любой машины, у которой есть слоты с картами в `accepts`, и от терминала: объявлять для этого ничего не нужно.

**Кварцевые ножи** — предметы `certus_quartz_cutting_knife` и `nether_quartz_cutting_knife` с двумя слотами: слиток и результат (`kind = "output"`). `name` в `[items.inventory.menu]` — место и размер поля для имени: `name = [21, 25, 90, 12]`. Поле понимают только ножи; в меню машин его нет. Рецепты `ae2:quartz_cutting` (`ingredients`, `result`) режут в сетке крафта: вещь из `#ae2:knife` остаётся и изнашивается на единицу.

**Аппликатор цвета** — предмет мода `color_applicator` с `charge`. Он берёт шарики краски, снежки, красители игры и всё из тегов `#c:dyes/<цвет>`; карты к нему подходят как к ячейке. Цвет трёх полос его модели — `minecraft:custom_model_data` с номерами 0, 1, 2. **Пятна краски** ведёт машина с `runs = "paint"`: её блоку нужно свойство `light_level` от 0 до 2, рисует их клиент.

**Пушка материи, заряженный посох, манипулятор энтропии** — предметы мода `matter_cannon`, `charged_staff` и `entropy_manipulator` с `charge`. Снаряды пушки — рецепты `ae2:matter_cannon`: `ammo` — предмет или тег, `weight` — вес. Рецепты `ae2:entropy`: `mode` — `heat` или `cool`; `input` — `block` (`id` и, если нужно, `properties` со значением или списком) и/или `fluid` (`minecraft:water`, `flowing_water`, `lava`, `flowing_lava`); `output` — `block`, `fluid` или ничего, и `drops`.

**Метеоритный компас** — предмет мода `meteorite_compass`. Он показывает на ближайший блок `ae2:mysterious_cube`. Стрелку в `items/<id>.json` рисует узел `{"type": "mcr:needle", "model": "<модель>"}` (0.4.16): модель поворачивается вокруг середины по вертикали, а за стрелкой всегда стоит этот компас, другой цели ей не задать.

`me_chest` — ME-сундук: одна ячейка для сети, а со своим запасом энергии он работает и без неё. Блоку нужен `bays = "chest"`. Щелчок по верху открывает терминал этой ячейки, по другим сторонам — меню со слотом. Терминал описан в `[machines.terminal]`, таблице того же вида, что `[machines.menu]`; его меню получает id машины с `_terminal` на конце, а из чисел в нём есть только `sort_by`, `view`, `direction` и `types`. Предметы из второго слота и жидкость из бака (`fluid`, `amount`, предел `tank`) сундук сам перекладывает в ячейку.

`io_port` за ход переносит 256 предметов (или столько же восьмых долей ведра) между ячейками во входах и сетью; каждая карта скорости удваивает это число. `fills`: 0 — из ячеек в сеть, 1 — из сети в ячейки. `fullness` говорит, когда ячейка переходит в выход: 0 — когда пуста, 1 — когда переносить больше нечего, 2 — когда полна. `redstone` действует с картой редстоуна.

`cell_workbench` настраивает ячейку в первом слоте: слоты `config` — её список, слоты карт — её карты, `fuzzy` — нечёткий поиск. И список, и карты лежат в самом предмете. `cards` — сколько карт берёт ячейка. С `keep = 1` список остаётся в верстаке, когда ячейку вынули, и переходит к следующей. `partition` и `clear` — кнопки: машина видит в них 1, записывает в список содержимое ячейки или очищает его и ставит 0.

`condenser` уничтожает всё, что в него попало, и копит `power`, но не больше `capacity`: это 8 на байт компонента хранения. `mode`: 0 — только уничтожать, 1 — шарики материи (256), 2 — сингулярности (256 000); цена лежит в `needed`.

`spatial_pylon` стоит рядами от двух блоков; ряды одной сети охватывают область, и блоки показывают это свойствами `form` (`none`, `x_start`, `x_middle`, `x_end` и так же для `y` и `z`) и `state` (`off`, `powered`, `online`). `spatial_io_port` по сигналу редстоуна меняет область местами с участком ячейки (`spatial_storage_cell_2`, `_16`, `_128`) в измерении `ae2:spatial_storage`; `stored`, `max`, `needed` и `efficiency` показывают через `{имя~}`. Блоки из тега `ae2:blacklisted/spatial` не переезжают. `spatial_anchor` держит загруженными чанки, где стоит его сеть: `chunks` — сколько держит сам, `loaded` и `loading_worlds` — сколько чанков и измерений держат якоря сети, `spanned` и `worlds` — сколько занимает сеть, `draw` — расход, тоже для `{draw~}`. У порта и якоря свойство `powered` говорит, что они работают.

Портативные ячейки — предметы мода с именами оригинала (`portable_item_cell_1k` … `portable_fluid_cell_256k`), зарядом и `terminal = true`. Содержимое лежит в предмете: его читают и записывают при каждом действии, поэтому выброшенная или переложенная ячейка ничего не теряет, а меню закрывается.

`quantum_link` и восемь `quantum_ring` вокруг него в одной плоскости — квантовый мост. Блоку кольца нужны свойства `formed` (`none`, `edge` и углы по именам двух сторон: `down_north` … `south_east`) и `powered`, камере — `formed` (`none`, `x`, `y`, `z`) и `powered`; их ставит движок. Связывают два моста предметы `ae2:quantum_entangled_singularity` с одним номером (`ae2:entangled` в `custom_data`), а номер получает пара, сделанная рецептом `ae2:transform`.

`crystal_resonance_generator` даёт сети 20 AE за тик и присоединяется к ней стороной, противоположной `facing`. Из нескольких генераторов одной сети (и сетей, которые делят энергию через кварцевое волокно) работает один.

`wireless_access_point` присоединяется к сети стороной, противоположной `facing`, и показывает в свойстве `state`, работает ли (`off`, `on`, `has_channel`). Дальность с `n` усилителями (`ae2:wireless_booster`) — 16 + n^1,5 блока, расход — 8 + n^(1 + n/64) AE за тик; числа машины — те же величины для текста меню, целая часть и десятые. Терминал, положенный во второй слот, выходит из третьего привязанным.

Беспроводные терминалы — предметы `wireless_terminal` и `wireless_crafting_terminal` с `charge = { max = 1600000 }` и `terminal = true`. Слоты первого — 2 карты энергии, второго — 2 карты, сетка 3×3 и её итог (`kind = "shown"`).

Шины ввода, вывода и хранения (`import_bus`, `export_bus`, `storage_bus`) работают с тем, что стоит перед ними: слоты любых контейнеров и машин (по правилам их сторон, как у воронки), жидкости в портах машин и котлы. Числа-настройки — номера вариантов оригинала в его порядке: `redstone` — не смотреть, без сигнала, при сигнале, по импульсу; `fuzzy` — без учёта износа, 99, 75, 50 и 25 %; `types` — всё, предметы, жидкости; `order` — по порядку, по кругу, случайно; `access` — читать и писать, только читать, только писать. `pulse` и `next` ведёт сама шина. Карты — предметы мода `speed_card`, `capacity_card`, `redstone_card`, `fuzzy_card`, `inverter_card`, `void_card`, `crafting_card`. Без карт вместимости действуют первые 18 слотов `config`, каждая карта добавляет 9.

Автокрафт. `pattern_provider` — поставщик шаблонов, блок или часть; блок со свойством `push_direction` отдаёт ингредиенты в одну сторону, без направления — во все. Числа: `blocking` — 1 ждёт, пока машина израсходует прошлое; `lock` — не запираться, до импульса, при сигнале, без сигнала, до результата; `hidden` — 1 не показывает его в терминале доступа. `locked`, `next` и `shows` ведёт сам поставщик; `shows` — для окна: 0 — замка нет, 1 — открыт, 2–5 — заперт, по видам `lock`. `molecular_assembler` — молекулярный сборщик; свойство блока `powered` движок ставит сам. `crafting_unit` и `crafting_monitor` — блоки процессора: сплошной параллелепипед из них, в котором есть хотя бы одно хранилище, становится одним устройством сети. Ёмкость движок узнаёт по имени блока (`4k_crafting_storage` — 4096 байт), сопроцессор — это `ae2:crafting_accelerator`. Свойства `formed` и `powered` движок ставит тем блокам, у которых они есть. `serves` — чьи заказы берёт процессор: любые, игроков, машин. Один блок процессора превращает в другой рецепт типа `ae2:crafting_unit_transform`: `upgrade_item` — предмет в руке, `upgraded_block` — что получится.

У терминала кодирования `mode` — верстак, обработка, кузнечный стол, камнерез; `substitute` — 1 разрешает замены; `no_fluids` — 1 запрещает брать жидкость вместо ведра с ней. `shown` терминала доступа — видимые поставщики, видимые с местом, все. Готовый шаблон — предмет `crafting_pattern`, `processing_pattern`, `smithing_table_pattern` или `stonecutting_pattern`, а то, что в нём записано, лежит в `minecraft:custom_data` под ключом `ae2:pattern`:

```
{in: [{slot: 1, item: {id: "minecraft:oak_planks"}, amount: 1L}, {slot: 4, item: {id: "minecraft:oak_planks"}, amount: 1L}],
 out: [{slot: 0, item: {id: "minecraft:stick"}, amount: 4L}],
 recipe: "minecraft:stick", substitute: 0b, fluids: 0b}
```

Вместо `item` бывает `fluid: "minecraft:water"`, тогда `amount` — в тысячных ведра. У обработки `recipe` пуст, ингредиентов до 81, результатов до 27. У остальных сетка 3×3: кузнечный стол занимает слоты 3, 4 и 5, камнерез — 4. Заказы, планы, состояние процессоров и списки поставщиков идут по тому же каналу `mcr:me`.

Окна заказа и хода создания, панель терминала кодирования, ряды терминала доступа и окно процессора рисует клиент картинками мода `ae2`, по `runs` машины. От меню им нужно немного. У `crafting_unit` и `crafting_monitor` — картинка окна и кнопка `serves`. У `pattern_access_terminal` — картинка и кнопка `shown`. У `pattern_encoding_terminal` — `[machines.menu.terminal]` и поля `[[machines.menu.numbers]]` для `mode`, `substitute`, `no_fluids` и одно без `value`, для количества в слоте: через них клиент меняет эти числа, а сами поля можно убрать за край окна. Места слотов терминала кодирования, кроме шаблонов и ячеек просмотра, клиент ставит сам.

`interface` бывает блоком и частью кабеля. Слоты вещей держат то, что записано в слотах `config` над ними; жидкость слота лежит в тройке его чисел: какая, сколько и сколько влезет. Порты на эти числа пишет мод (`flow = "both"`, `bucket = false`, `wakes = true`). Датчики (`level_emitter`, `energy_level_emitter`) дают сигнал 15, пока в сети не меньше `amount` вещей или AE, а с `low = 1` — пока меньше. Туннели P2P передают вещи между частями одной частоты. Через туннели энергии и жидкостей трубы модов работают портами: `came` принимает (`max = "room"`), `leaves` отдаёт. Туннели ME и редстоуна машинами не бывают, для них хватает предметов `me_p2p_tunnel` и `redstone_p2p_tunnel`. Частоты раздаёт предмет `ae2:memory_card`, а вид туннеля меняет щелчок предметом из тега `ae2:p2p_attunements/<предмет туннеля>`.

Слоты и порты частей открыты только с той стороны, куда смотрит часть: воронка, труба или провод мода встаёт перед ней. Порт жидкости с `kind`, у которого количество 0, а жидкость названа, принимает только её.

В слот `input` воронка только кладёт, из `output` только берёт, и положить в `output` может только сам мод. Слоты `shown` и `config` (0.4.16) бывают только у машин с `runs`, и настоящих вещей в них нет: взять оттуда или положить туда нельзя, ничего не выпадает. `shown` показывает, что выйдет, и не сохраняется; `config` хранит, что машине искать, и заполняет его игрок. `front`, `back`, `left` и `right` (с 0.4.13) поворачиваются вместе с `facing` блока: перед там, куда он смотрит, лево — слева от того, кто стоит перед ним и смотрит на него. У блока, который смотрит вверх или вниз, лево — запад; без `facing` он считается смотрящим на север. `around` (с 0.4.16) — все стороны, кроме передней, как бы блок ни стоял. Остальные стороны не поворачиваются. В `accepts` слота можно написать `fuel` (с 0.4.16): всё, что горит в печи. Название меню — имя блока, а если у машины есть `name`, то перевод `container.<мод>.<id>` или `name`.

**Крышка и заряд** (0.4.16). Движок может сам вести ещё два числа машины:

```toml
[[machines]]
id = "strongbox"
values = ["open", "energy"]
charge = "energy"                   # это число остаётся в предмете сломанного блока как его заряд и возвращается, когда блок поставят
[machines.lid]
value = "open"                      # 1, пока меню открыто хотя бы у одного игрока (не наблюдателя), иначе 0
open = "minecraft:block.chest.open"    # звуки первого, кто открыл, и последнего, кто закрыл; можно без них
close = "minecraft:block.chest.close"
```

**Звук и частицы работы** (0.4.40). Пока названное число машины не 0, её блок сам звучит и дымит: гул повторяется, пока машина работает, и стихает, когда она встала. Коду мода остаётся только держать число, например ход работы или 1, пока она что-то делает.

```toml
[machines.working]
value = "progress"                  # машина работает, пока это число не 0
sound = "factory:crusher_hum"       # звук работы; играет сразу и потом каждые every тиков
every = 40                          # по умолчанию 20, от 1 до 1200; ставьте длину звука
volume = 0.6                        # от 0 до 4, по умолчанию 1
pitch = 1.0                         # от 0.5 до 2, по умолчанию 1
start = "minecraft:block.beacon.activate"    # один раз, когда машина начала работать; можно без него
stop = "minecraft:block.beacon.deactivate"   # один раз, когда остановилась
[[machines.working.particles]]      # до 8
particle = "minecraft:smoke"        # как в /particle, с параметрами в фигурных скобках, если они есть
at = [0, 0.5, 0]                    # от середины блока: вправо (для того, кто стоит перед машиной), вверх, к нему; от -1 до 1; по умолчанию середина верха
spread = [0.2, 0, 0.2]              # разброс по осям и скорость, как в /particle; от 0 до 4
speed = 0.0
count = 2                           # частиц за раз, от 1 до 64, по умолчанию 1
every = 4                           # тиков между выбросами, по умолчанию 4
```

- Звуки — полные id, как в `/playsound`, категория «Блоки». Нужен хотя бы один звук или частицы.
- Звуки и частицы шлёт сервер обычными пакетами игры, как `/playsound` и `/particle`: их слышат и видят все клиенты, и ванильный тоже. Звук слышен на 16 блоков (громче 1 — дальше), частицы видны на 32.
- Работают только машины, чьи чанки тикают. Машина, которая уже работала, когда загрузился её чанк, начинает без звука `start`.
- Число машина проверяет каждый тик; если код мода выставил его в свой ход, звук начинается со следующего тика.
- Перед машины — её `facing`, как у рисунка машины из нескольких блоков: машина без `facing` или смотрящая вверх или вниз считается смотрящей на север. Выбросы разных машин разнесены по тикам, чтобы стоящие рядом не дымили разом.
- Частица, которой игра не знает, в игре пропускается и пишется в журнал сервера.

**Сигнал редстоуна** (0.4.41). Машина сама даёт сигнал по своему числу через выбранные стороны, как рычаг или датчик дневного света: «полон ли бак», «идёт ли работа», уровень, который выбрал игрок.

```toml
[machines.signal]
value = "level"                     # число машины; без max оно и есть сигнал, от 0 до 15
# max = "capacity"                  # с ним сигнал — насколько число полно, как у компаратора: 0 — пусто, 1 — хоть что-то, 15 — полно; число машины или просто число
sides = ["back"]                    # стороны, как у портов: up, down, north… front, back, left, right, around; по умолчанию все
strong = false                      # true — сигнал идёт и сквозь соседний блок, как у повторителя; иначе только в то, что стоит рядом
```

**Что читает компаратор** (0.4.41). Без этого компаратор за машиной читает, насколько полны её слоты, как у сундука. С `[machines.comparator]` он читает число машины: энергию из ёмкости, жидкость из бака.

```toml
[machines.comparator]
value = "energy"
max = "capacity"                    # число машины или просто число; без него само число, от 0 до 15
```

- Сигнал и уровень для компаратора сервер пересчитывает раз в тик, после хода сетей энергии и жидкостей, и тревожит соседей, только когда они изменились. Код мода в этом не участвует: ему хватает держать число.
- Провод поворачивается к тем сторонам машины, которые дают сигнал, даже когда сигнал 0. Сигнал машины не включает её саму: что машине приходит, считает `redstone`.
- Стороны считаются от `facing` блока; у машины без `facing` перед смотрит на север.
- `signal`, `comparator` и `probe` бывают только у машин со своими блоками, без `runs` и `part`. Ванильный клиент видит обычный редстоун вокруг: сигнал считает сервер.

**Сведения при взгляде** (0.4.41). Пока игрок смотрит на машину, наш клиент показывает под верхом экрана её название и строки мода, как Jade или The One Probe: числа подставлены, под строкой может идти полоса.

```toml
[[machines.probe]]                  # до 8 строк
text = "Энергия: {energy} / {capacity} FE"    # текст или ключ перевода; {имя} — число машины, у числа жидкости — её название; {имя~} — большое число из битов f32, как в меню
bar = { value = "energy", max = "capacity", color = "#ff4040" }   # полоса под строкой; max — число машины или просто число; цвет по умолчанию красный
[[machines.probe]]
text = "factory.probe.busy"
when = "busy"                       # строка видна, только пока это число не 0
```

- Клиент говорит серверу по своему каналу `mcr:probe`, на какую машину смотрит; сервер шлёт числа этой машины (все: какие нужны строке-ключу перевода, видно только клиенту), только пока игрок в 16 блоках от неё, не чаще раза в 2 тика и только когда они изменились. Ванильный клиент ничего не просит и ничего не получает.
- Строки не видны, пока открыт экран, и прячутся с интерфейсом по F1.

Для `charge` у мода должен быть предмет с id блока и `[items.charge]`. Число пишется в те предметы таблицы лута, чей id равен id блока. Вместе с `paces` число крышки открывает её в модели плавно. Скалк слышит крышку, как сундук. После загрузки чанка крышка закрыта.

**Содержимое в предмете** (0.4.24). С `keep = true` сломанная машина уносит всё своё в предмете, как шалкеровый ящик: слоты, числа (и жидкость в баках, и заряд), данные мода и имя. Это компонент `minecraft:block_entity_data` того предмета таблицы лута, чей id равен id блока; поставленный блок получает всё обратно. Пустая машина, у которой все числа 0 (кроме крышки) и нет данных, роняет обычный предмет, который складывается с новыми. В творческом режиме машина, в которой что-то есть, тоже оставляет свой предмет, как ящик; пустая — ничего. Если предмета блока среди лута нет (сломали не тем инструментом), слоты высыпаются, как раньше. `/loot … mine` даёт такой же предмет, а машина остаётся как была. С `part` (части на кабелях) `keep` не бывает.

**Гаечный ключ** (0.4.42). Предмет из тега `c:tools/wrench` (гаечный ключ любого мода) правой кнопкой поворачивает блок машины на четверть оборота по часовой стрелке вокруг грани, по которой щёлкнули. Блок с `turns = "player"` поворачивается только вокруг вертикали, по какой бы грани ни щёлкнули; блок, который так стоять не может или вовсе не поворачивается, оставляет щелчок себе, и меню открывается, как без ключа. Настройки граней (`[machines.faces]`) отсчитываются от лица и поворачиваются вместе с ним. С Shift ключ забирает машину сразу в инвентарь: это лут блока, сломанного ключом, а если таблица лута с ключом ничего не даёт (ей нужна кирка), — предмет блока. С `keep = true` всё, что было в машине, уходит в этот предмет, без него слоты тоже попадают в инвентарь. Что не влезло, падает под ноги. Ключ не действует у наблюдателя, у игрока в приключении без `can_break` на этот блок и когда мод отменяет ломание (событие `EventKind::BlockBreak`). `wrench = false` у `[[machines]]` выключает и то и другое: щелчок ключом достаётся блоку, как щелчок любым предметом. Машины движка (`runs`) ключ не трогает, кроме своих (AE2).

**Карта настроек** (0.4.43). Предмет из тега `mcr:settings_cards` (мод кладёт свой в `data/mcr/tags/item/settings_cards.json`) переносит настройки с машины на машины того же id. Щелчок с Shift по машине записывает в карту режимы её граней (`[machines.faces]`), режим редстоуна (`redstone`) и числа, названные в `settings`:

```toml
[[machines]]
id = "crusher"
values = ["energy", "f_front", "f_back", "f_left", "f_right", "f_up", "f_down", "mode", "limit"]
redstone = "mode"
settings = ["limit"]                # ещё и это число; энергию и ход работы карта не трогает
```

Щелчок без Shift по машине с тем же id ставит эти числа ей; по машине другого id карта только говорит, что настройки не её. Число, которого у машины уже нет, и режим грани, которого нет среди `modes`, пропускаются. Щелчок с Shift в воздух стирает карту. Карта хранит числа по именам в `custom_data` под ключом `mcr:settings`, а в подсказке пишет строку «Настройки: <машина>»; ванильный клиент видит её по-английски. Мод видит новые числа в следующем ходе машины. Машины, у которых нечего переносить (ни граней, ни `redstone`, ни `settings`), и машины движка (`runs`) щелчок картой не получают: он идёт дальше, как щелчок любым предметом. Слоты карта не переносит.

**Улучшения** (0.4.44). Предметы в слотах машины могут сами менять её числа, как улучшения скорости и энергии Mekanism или аугменты Thermal. Каждое `[[machines.upgrades]]` делает одно число:

```toml
[[machines]]
id = "crusher"
values = ["energy", "progress", "time", "use", "room"]
[[machines.slots]]                  # 0: руда
kind = "input"
[[machines.slots]]                  # 1 и 2: улучшения
grid = [2, 1]
limit = 8
accepts = ["factory:speed_upgrade", "#factory:upgrades"]
[[machines.ports]]
value = "energy"
carries = "energy"
flow = "in"
max = "room"                        # ёмкость растёт с улучшениями
[[machines.upgrades]]
value = "time"                      # тиков на одну руду
base = 200
slots = [1, 2]                      # считаются только эти слоты; без slots — все
times = { "factory:speed_upgrade" = 0.75 }
least = 10
[[machines.upgrades]]
value = "use"                       # энергии за тик
base = 20
slots = [1, 2]
times = { "factory:speed_upgrade" = 1.33, "factory:energy_upgrade" = 0.8 }
[[machines.upgrades]]
value = "room"
base = 10000
plus = { "#factory:upgrades" = 5000 }
```

Число считается так: `base`, плюс `plus` каждого предмета, умноженный на их число, и всё это умножено на `times` каждого предмета в степени их числа; потом округлено и зажато между `least` и `most` (по умолчанию 0 и наибольшее число). Ключи `plus` и `times` — id предметов и `#теги`; число предметов — сумма по стакам в названных слотах. Движок пересчитывает числа, когда меняется что-нибудь в слотах машины, и при загрузке, до хода машин в этом тике; так что порт с `max` или `rate`, равным такому числу, сразу держит и пропускает больше. Время, расход и всё остальное, что считает код мода (или `[machines.process]`, 0.4.46), он берёт из этих чисел вместо постоянных; сам код писать в них не должен: при следующем изменении слотов движок их перепишет. Одно число делает одно правило. У машин движка (`runs`) улучшений нет. Сколько улучшений влезает, решают слоты: `limit`, `accepts`, `most`. Пример — дробилка в `factory`: до четырёх улучшений скорости в её четвёртом слоте делают числа `speed` (тысячные времени рецепта) и `use` (энергия за тик), а её код читает их вместо постоянных.

**Машина по рецептам без кода** (0.4.46). Дробилка, печь или смеситель, которые только берут ингредиенты, тратят энергию и отдают результат, обходятся без кода: `[machines.process]` говорит движку, какой тип рецептов машина делает и где у неё что.

```toml
[[recipe_types]]
id = "crushing"

[[machines]]
id = "crusher"
tick = 0
values = ["energy", "progress", "time", "use"]
[[machines.slots]]                  # 0: что дробить
kind = "input"
[[machines.slots]]                  # 1 и 2: что получилось
kind = "output"
grid = [2, 1]
[[machines.ports]]
value = "energy"
carries = "energy"
flow = "in"
max = 10000
[machines.process]
recipes = "crushing"                # тип рецептов; без него — первый из `recipes` машины
inputs = [0]                        # слоты ингредиентов
outputs = [1, 2]                    # слоты результатов
progress = "progress"               # число, которое считает тики работы
time = "time"                       # тиков на рецепт: число или число машины; по умолчанию 200
energy = "energy"                   # число энергетического порта, из которого идёт энергия
use = "use"                         # энергии за тик: число или число машины
# drains = ["water"]                # числа баков, из которых берутся жидкие ингредиенты
# fills = ["mud"]                   # числа баков, в которые идут жидкие результаты
```

Каждый тик движок ищет рецепт этого типа, которому хватает того, что лежит во входных слотах и в баках `drains`, — так же, как `recipes.find_with_fluids` (вид файлов — в «`recipes` — рецепты»). Если для всех результатов есть место (предметы — в слотах `outputs` с учётом `limit`, каждая жидкость — целиком в одном баке `fills`) и в порту `energy` есть `use`, он тратит `use` и прибавляет к `progress` единицу. Когда `progress` дошёл до `time`, ингредиенты забираются, результаты кладутся, а `progress` снова 0. Другой рецепт (во вход положили иное) начинается с нуля. Без рецепта или без места `progress` сбрасывается, и машина спит, пока не изменятся её слоты; без энергии она держит `progress` и ждёт, пока энергия придёт. С `time` и `use` из чисел машины работают улучшения (0.4.44): улучшение скорости уменьшает `time`, и машине не нужен код. Предметы движок не двигает дальше: выталкивают их грани (0.4.27), воронки и трубы. Если у блока есть свойство `lit` (0.4.49), движок держит его `true`, пока машина работает, и `false`, когда ей нечего делать или не хватает энергии. Машина с `process` не может быть машиной движка (`runs`) или частью другой (`part`); ходов её мод не получает, а событие `placed` и остальные — как обычно.

**Генератор без кода** (0.4.49). `[machines.generator]` жжёт топливо из слотов и кладёт энергию в свой порт, пока там есть место, как угольные генераторы и динамо технических модов:

```toml
[[machines]]
id = "burner"
tick = 0
values = ["energy", "burning", "total"]
[[machines.slots]]                  # 0: топливо
kind = "input"
accepts = ["#minecraft:coals"]
[[machines.ports]]
value = "energy"
carries = "energy"
flow = "out"
max = 10000
[machines.generator]
energy = "energy"                   # число порта энергии, в который идёт энергия
fuel = [0]                          # слоты топлива; берётся первый, где что-то горит
burning = "burning"                 # число: сколько тиков ещё горит
# total = "total"                   # число: сколько горело последнее топливо целиком — для полосы
# makes = 40                        # энергии за тик горения: число или число машины; по умолчанию 40
# recipes = "burning"               # тип рецептов: что горит и сколько; без него — что горит в печи, столько же
```

Пока `burning` больше 0 и в порту есть место, генератор каждый тик кладёт `makes` (не больше, чем влезает) и уменьшает `burning` на 1. Когда топливо догорело, а место есть, он берёт один предмет из первого слота `fuel`, в котором лежит горючее, и `burning` становится временем его горения; от ведра лавы остаётся ведро. Полный генератор не жжёт: топливо ждёт, а он смотрит раз в секунду, не освободилось ли место. Без топлива он спит, пока не изменятся слоты. С `recipes` горит только то, для чего у мода есть рецепт этого типа, и столько тиков, сколько в его поле `ticks` (или `time`): `{"type": "works:burning", "ingredient": "minecraft:blaze_rod", "ticks": 2400}`. Блок со свойством `lit` горит, пока горит топливо. `makes` из числа машины работает с улучшениями (0.4.44). Генератор не бывает машиной движка, частью или машиной с `process` или `drawer`.

**Ящики** (0.4.47). Машина с `[machines.drawer]` держит тысячи одного предмета, как ящики Storage Drawers или корзины Mekanism, и тоже без кода; с 0.4.51 — по предмету в каждом из двух или четырёх отделений:

```toml
[[blocks]]
id = "drawer"
like = "minecraft:stone"
name = "Drawer"
turns = "player"                    # перед смотрит на поставившего
[[machines]]
id = "drawer"
tick = 0
values = ["count", "room"]
[[machines.slots]]                  # 0: сюда кладут воронки и трубы
kind = "input"
[[machines.slots]]                  # 1: отсюда берут
kind = "output"
[[machines.slots]]                  # 2: улучшения ёмкости
accepts = ["works:capacity_upgrade"]
[machines.drawer]
count = "count"                     # сколько лежит, кроме выходного слота
stacks = "room"                     # сколько стаков влезает вместе с выходным слотом; число или число машины, по умолчанию 32
input = 0                           # без него воронки и трубы не кладут
output = 1                          # без него не берут
# show = false                      # не показывать предмет и число на передней стороне
# lock = "locked"                   # с 0.4.51: число; пока оно не 0, пустое отделение помнит свой предмет и не берёт другого
# void = "void"                     # с 0.4.51: число; пока оно не 0, что не влезает, пропадает
[[machines.upgrades]]
value = "room"
base = 32
plus = { "works:capacity_upgrade" = 32 }
```

Ящик из четырёх отделений (0.4.51): `count`, `input` и `output` — списки, по числу и слоту на отделение.

```toml
[machines.drawer]
count = ["a", "b", "c", "d"]        # 2 — одно над другим, 4 — два на два: левое верхнее, правое верхнее, левое нижнее, правое нижнее
stacks = 8                          # на каждое отделение
input = [0, 1, 2, 3]                # если есть, то у каждого
lock = "locked"
void = "void"
```

Щелчок правой кнопкой по передней стороне (по `facing` блока; у блока без `facing` — по любой) кладёт в ящик то, что в руке, если это его предмет; пустой ящик берёт любой. Второй щелчок в течение полсекунды кладёт и весь такой предмет из инвентаря, даже с пустой рукой. Удар по передней стороне достаёт стак, с Shift — один предмет; в творческом режиме удар по передней стороне блок не ломает. Ломается ящик ударами с других сторон, и тогда из него выпадает всё, что в нём было; с `keep` (0.4.24) или гаечным ключом (0.4.42) он уходит в предмет со всем содержимым. Движок держит выходной слот полным, а то, что пришло во входной, переносит в `count`, пока есть место; чужой предмет остаётся во входном слоте. Пустое отделение забывает свой предмет, а с `lock`, пока его число не 0, помнит и берёт только его (замок включают кнопка меню, улучшение или код, как любое число). С `void`, пока его число не 0, лишнее того же предмета из входного слота и из руки пропадает, а не остаётся: так улучшение пустоты не даёт ферме забить трубу. Щелчок и удар попадают в то отделение, куда смотрит игрок. Какие это предметы, со всеми компонентами, хранится в данных блока под ключом `mcr:drawer` — списком, по записи на отделение (пустая запись — нет предмета); старый вид, одна запись, читается как первое отделение. На передней стороне видно предмет и число (`1234`, `12.3k`, `2.5M`) каждого отделения: это `item_display` и `text_display` игры с тегами `mcr_drawer`, `mcr_drawer_at:<x>,<y>,<z>` и, кроме первого отделения, `mcr_drawer_part:<номер>`; они хранятся в мире, как любые сущности, и уходят вместе с ящиком. Ходов ящика мод не получает. Ящик не бывает машиной движка (`runs`), частью (`part`) или машиной с `process` или `generator`.

**Чанки без игроков** (0.4.48). `loads_chunks` у `[[machines]]` делает машину загрузчиком чанков, как Chunk Loader из Mekanism или ChickenChunks: пока блок стоит, чанки вокруг его чанка загружены и тикают без игроков, как от `world::force_chunk`, и после перезапуска тоже.

```toml
[[machines]]
id = "anchor"
tick = 0
loads_chunks = 1                    # 0 — свой чанк, 1 — 3×3 чанка вокруг, 2 — 5×5
```

Чанки отпускаются, когда блок сломан или заменён. Их держит не мод, а сама машина: `forced_chunks` мода их не показывает, а в `data/mcr/forced_chunks.dat` они записаны от имени `<мод>#<x>,<y>,<z>`; если мод убрали с сервера, при чтении мира они отпускаются. Кода не нужно; чтобы включать загрузку числом или редстоуном, нужен `world::force_chunk` из кода. У частей кабеля (`part`) `loads_chunks` нет.

**Стороны и редстоун** (0.4.27). Игрок сам решает, что делает каждая грань блока: куда руда входит, откуда выходит готовое, где закрыто. Режимы описывает мод, а хранятся они в шести числах машины, которые меню переключает обычными кнопками.

```toml
[[machines]]
id = "crusher"
values = ["progress", "energy", "front", "back", "left", "right", "up", "down", "redstone"]
redstone = "redstone"               # 0 — работает всегда, 1 — с сигналом, 2 — без сигнала, 3 — никогда
[machines.faces]
values = ["front", "back", "left", "right", "up", "down"]  # числа граней, именно в этом порядке
start = [0, 1, 1, 1, 1, 2]          # режимы новой машины; без него у всех граней первый
# every = 8                         # раз в столько тиков выталкивают грани с eject
# rate = 8                          # и столько предметов за раз, до 64
[[machines.faces.modes]]            # 0: закрыто
[[machines.faces.modes]]            # 1
slots = [0]                         # слоты, считая с 0, сетки по слоту
ports = ["energy"]                  # порты по их value
flow = "in"                         # in | out | both; по умолчанию как разрешают слоты и порты
[[machines.faces.modes]]            # 2
slots = [1]
flow = "out"
eject = true                        # сам толкает предметы из этих слотов в блок перед гранью, а порты — всё, что в них есть
[[machines.menu.buttons]]
id = "face_up"
value = "up"                        # щелчок — следующий режим, другая кнопка мыши — прошлый
steps = 3
x = -17
y = 4
width = 16
height = 16
tooltips = ["gui.factory.closed", "gui.factory.input", "gui.factory.output"]
```

- Число грани — номер её режима в `modes`. Перед, зад, лево и право поворачиваются с `facing` блока, как у `sides`; у блока, который смотрит вверх или вниз, верх — север, а низ — юг.
- Слот или порт, который назван хотя бы в одном режиме, открыт только через грани в таком режиме, а его `sides` не действует. Остальные слоты и порты работают по своим `sides`.
- `flow` действует на всю грань: через `in` ничего не выходит, через `out` ничего не входит. Воронки, трубы и соседние машины видят грани сразу; сети меняются со следующего тика.
- `eject` толкает только из слотов своего режима и не берёт из слотов `input`.
- Порт `out` толкать не нужно: сети и соседние машины забирают из него сами. Порт `both` (батарея, бак) без `eject` отдаёт только тем, кто тратит (`in`), а с `eject` в режиме грани (0.4.35) отдаёт всё, что в нём есть, через эту грань, как машина, которая делает: соседней машине, в том числе другой батарее или баку, или в трубу. Через такую грань он ничего не берёт. Толкает каждый тик, сколько пускают `rate` порта и труба, пока редстоун разрешает машине работать; `every` и `rate` граней касаются только предметов. Две машины, которые толкают друг в друга одним числом, ничего друг другу не передают.
- Машина, которой редстоун не даёт работать, не получает ходов и не выталкивает, а порты и слоты у неё работают. Сигнал — тот, что приходит к блоку от соседей; машину будит его смена или смена её чисел.
- Код мода видит эти числа среди остальных. Если он отвечает на ход числами (`values` в ответе), пусть отдаёт и их, как получил.
- `faces` и `redstone` бывают только у машин мода, без `runs`. Пример — дробилка в `factory`.

**Машины из нескольких блоков** (0.4.29). `[machines.structure]` говорит, что должно стоять вокруг блока машины, чтобы она работала: печь из кирпича, бак из корпуса, реактор. Есть два вида: точный рисунок, который поворачивается с машиной, и коробка любого размера в заданных пределах.

```toml
[[machines]]
id = "oven"
values = ["formed", "heat"]
[machines.structure]
pattern = [                         # слои снизу вверх
  ["bbb", "bbb", "bbb"],            # ряды — от задней стены к передней, блоки — слева направо,
  ["bbb", "b b", "b@b"],            # если смотреть на машину спереди
  ["bbb", "bhb", "bbb"],
]
key = { b = "minecraft:bricks", h = "oven_hatch" }  # один символ — id блока, #тег или их список; `@` — сама машина, пробел — воздух, `.` — что угодно
hatches = "oven_hatch"              # блоки, которые для труб, воронок и игроков — сама машина
formed = "formed"                   # число: 1, пока всё стоит, иначе 0
# every = 20                        # раз в столько тиков проверять; по умолчанию 20

[[machines]]
id = "vat"
values = ["formed", "sx", "sy", "sz", "amount", "fluid", "stones", "room"]
[machines.structure]
walls = ["casing", "valve", "minecraft:glass"]  # грани коробки
frame = "casing"                    # рёбра и углы; без него — как walls
inside = "minecraft:air"            # что внутри; без него — воздух (любой)
min = [3, 3]                        # наружный размер: поперёк (x и z), потом в высоту; от 3
max = [7, 7]                        # до 32, по умолчанию 32
hatches = "valve"
formed = "formed"
size = ["sx", "sy", "sz"]           # три числа: наружный размер по x, y и z
count = { stones = "minecraft:stone" }  # числа: сколько внутри таких блоков; inside должен их пускать
volume = { room = 16000 }           # числа: столько на каждый блок внутри коробки (0.4.37)
```

- Перед машины — её `facing`. Рисунок задан для машины, которая смотрит на того, кто перед ней стоит; машина без `facing` или та, что смотрит вверх или вниз, считается смотрящей на север.
- Блок машины в коробке стоит посреди одной из граней, не на ребре. Коробку движок находит сам: идёт от машины вдоль стены в обе стороны, пока стоят `walls` или `frame`, и вглубь, пока стоит `inside`. Две коробки, которые касаются друг друга на линиях, идущих от машины, сливаются в одну и не проходят проверку.
- Свои блоки называются без имени мода, чужие и игры — с ним, теги — через `#`. `minecraft:air` — любой воздух.
- Проверка идёт сразу, когда машина появилась или загрузился её чанк, и потом раз в `every` тиков, пока чанк тикает. Пока загружены не все её блоки, остаётся прошлый ответ.
- Пока машина не цела, у неё нет ходов, а трубы, провода, воронки и соседние машины ничего ей не дают и не берут из неё, даже через её собственный блок. Игрок по-прежнему открывает её меню и наливает в неё ведром. Когда она становится целой или меняются `size`, `count` и `volume`, её будят.
- `hatches` бывают только у целой машины. Воронка, труба или сосед у такого блока видят машину: все её слоты и порты, будто грани открыты. Щелчок по нему открывает меню машины; оно закрывается, когда игрок уходит и от этого люка, и от самой машины, или когда люк перестаёт быть люком машины.
- Подсказка: пока игрок смотрит на блок машины с рисунком и ещё три секунды после, наш клиент показывает, чего не хватает. На пустом месте рисунка крутится маленький блок, который должен там стоять (первый из списка, у которого есть предмет; тег — первым таким блоком тега), чужой блок обведён нужным, повёрнутым к игроку, а где должен быть воздух — барьер. Клиент сверяет рисунок с блоками, которые видит, раз в полсекунды; места в незагруженных чанках не показываются. Целой машину по-прежнему считает сервер, и ванильный клиент подсказки не видит. У коробки (с 0.4.40) клиент угадывает её по тому, что уже стоит: внутрь от машины — туда, где может начинаться `inside`, сначала за её спиной, — и вдоль стен от машины, пока стоят `walls` или `frame`. Меньше наименьшей коробки (`min`) подсказка не бывает, а пока задней стены нет, глубина — наименьшая.
- Числа `formed`, `size`, `count` и `volume` пишет движок; код мода читает их среди остальных и, отвечая на ход числами, пусть отдаёт их как получил.
- `structure` не бывает у машин с `runs` и `part`.
- Бак или батарея размером с коробку (0.4.37): `volume = { room = 16000 }` пишет в число `room` число блоков внутри коробки (с тем, что там стоит), умноженное на 16000, а порт берёт его как предел: `max = "room"`. Коробка 5×5×5 даёт 27 блоков внутри, то есть 432 000. Число — от 1 до 2147483647 на блок, произведение больше 2147483647 обрезается. У разобранной машины число равно 0: в порт ничего не входит, но то, что в нём было, остаётся и выходит, а порт с меньшим пределом, чем в нём лежит, только отдаёт. `volume` бывает только у коробок.

**Одна модель на всю машину** (0.4.36). С `whole = true` в `[machines.look]` целая машина рисуется только своим видом: клиенты не рисуют ни одного её блока, ни блок самой машины, а соседние блоки показывают к ним свои грани. Пока машина не цела, вида нет, а блоки видны как обычно.

```toml
[machines.look]
model = "oven"                      # модель на всю машину
whole = true
```

- Прячутся блоки рисунка (кроме пробелов и `.`) и стены и рёбра коробки; то, что внутри коробки, видно.
- Вид рисунка стоит у блока машины и поворачивается с её `facing`, как обычный вид. Вид коробки стоит у её нижнего северо-западного угла и смотрит на север: середина этого блока — `x = 0`, `z = 0`, а его пол — `y = 24`. Размер коробки сценарий берёт из чисел `size`, если назвать их в `values` вида, и растягивает части каналами `sx`, `sy`, `sz`.
- Блоки остаются в мире: в них упираются, их выделяют и ломают, а сломанный блок разбирает машину при следующей проверке (`every`). Ванильный клиент видит обычные блоки.
- Вид такой машины виден с любой стороны, пока её коробка попадает в кадр, и ближе 64 блоков от её блока.
- `whole` бывает только у машин со `structure`. Сторона коробки или рисунка — до 32 блоков.

Пример — чан в `works`.

### Как машина выглядит

Блок машины рисуется по своим `blockstates`, как любой другой. С API 0.4.5 к нему можно добавить `[machines.look]`: модель, которая двигается по числам машины, и предметы из её слотов. Кода для этого не нужно, всё рисует клиент.

```toml
[machines.look]                     # относится к последней [[machines]] выше
model = "crusher"                   # модель из assets/<мод>/models/entity/*.mdl; без неё — только предметы
# texture = "crusher"               # textures/entity/crusher.png; по умолчанию — имя модели
values = ["progress", "total"]      # числа машины, которые читает сценарий модели

[[machines.look.items]]             # предмет слота, до 32
slot = 0                            # номер слота с сетками по порядку, как container.0 в /item
at = [0.5, 1.02, 0.5]               # середина предмета в блоках от нижнего северо-западного угла; по умолчанию — середина блока
rotation = [90, 0, 0]               # градусы вокруг x, y и z
scale = 0.4                         # по умолчанию 0.5

[[machines.look.items]]
slot = 1
at = [0.5, 2.1, 0.5]
spin = 3                            # градусов за тик вокруг y
bob = true                          # плавает вверх и вниз
# part = "plate"                    # едет на части модели; at тогда — от её опорной точки, y вверх
```

С 0.4.16 вид показывает ещё модели блоков и жидкости, а вещи и модели бывают видны не всегда:

```toml
[machines.look]
model = "mill"
values = ["angle"]
rounds = { angle = 18 }             # после 17 снова 0: число идёт дальше по кругу, а не назад и не скачком
# paces = { open = 10 }             # число идёт к новому значению по 10 тиков на единицу, вверх и вниз одинаково

[[machines.look.models]]            # модель models/block/wheel.json мода, до 32
model = "block/wheel"
part = "axle"                       # едет на части, как предмет; at, rotation и scale (по умолчанию 1) — как у предметов

[[machines.look.items]]
slot = 0
display = "ground"                  # как лежит на земле; "shelf" — как на полке, по умолчанию "fixed" — как в рамке
sway = [0.02, 125]                  # ходит вверх и вниз на столько блоков, раз в столько тиков
when = { value = "press", from = 1, to = 8 }  # видно, пока число машины от 1 до 8; можно задать один конец
empty = [1, 2]                      # и пока пусто в этих слотах, которые вид тоже показывает

[[machines.look.fluids]]            # жидкость порта
value = "amount"                    # число порта с carries = "fluid"; сколько влезает и какая жидкость, берётся из порта
box = [1, 1, 1, 15, 15, 15]         # что занимает полный бак, в пикселях, как shape; наполняется снизу
```

- Формат моделей — в разделе [«Формат `.mdl`»](#формат-mdl). Низ блока — на `y = 24`, верх — на `y = 8`, середина — на `x = 0`, `z = 0`, перед смотрит в `-z`. Картинка `<texture>_eyes.png` рядом с текстурой светится в темноте. Модели без единой коробки (`box`), которая только двигает предметы и модели блоков, картинка не нужна.
- Модель и предметы поворачиваются со свойством блока `facing`: всё в `mod.toml` и `.mdl` задаётся для `facing=north`. Вид блока с `turns = "full"` или `"click"` и любого блока со свойством `spin` поворачивается за ним весь, во все стороны (с 0.4.16). Остальные блоки без `facing` и те, что смотрят вверх или вниз, рисуются как смотрящие на север.
- Сценарий `anim` читает числа из `values` под их именами, свойства блока (`lit` — 0 или 1, `level` — само число; слова, как у `facing`, не читаются) и `age` — время мира в тиках, у соседних машин со сдвигом. Если у числа и свойства одно имя, берётся число. Число `age` в `values` не примут. Остальные имена свободны: `invisible` или `scale` у машины ничего не значат, пока их не прочтёт сценарий.
- Числа клиент рисует плавно: от прошлого значения к новому за время между двумя последними изменениями, но не дольше секунды. Если число росло и вдруг уменьшилось (работа началась заново), оно меняется сразу; то, что убывает раз за разом, убывает плавно.
- Числа из `when` и `fluids` называть в `values` не нужно: там только то, что читает сценарий. `when` смотрит на число, каким оно нарисовано сейчас, округлённое до целого.
- Предметы рисуются как в рамке (если `display` не говорит другого): плоский предмет при `scale = 1` занимает блок, блок — половину. Компоненты и блеск чар видны, количество — нет: сервер его не сообщает.
- Сервер шлёт только то, что названо в `look`: другие числа и слоты и данные мода (`set-data`) остаются у него. Сообщение приходит после чанка и затем при изменениях, не чаще раза в 2 тика на машину, тем, у кого есть этот чанк. Предмет, который занимает больше 16 КиБ, приходит без компонентов.
- Вид рисуется ближе 64 блоков. Свет — самый яркий у блока и его соседей. Жидкость в виде не течёт: от её картинки берётся первый кадр.

Мод с машинами собирается для мира `machine-mod` вместо `game-mod` и, кроме `handler`, экспортирует `machine-handler`:

```rust
wit_bindgen::generate!({ path: "wit", world: "machine-mod" });

impl exports::mcr::api::machine_handler::Guest for Factory {
    fn tick(machines: Vec<Ticking>) -> Vec<Update> {
        (0..).zip(&machines).map(|(index, turn)| {
            let energy = turn.machine.values[2] + turn.elapsed as i32;
            Update { index, values: vec![0, 0, energy], slots: vec![], state: String::new(), next: None }
        }).collect()
    }

    fn on_machine(event: MachineEvent) -> bool { false }
}
```

- **`tick`** получает все машины мода, чей ход настал, одним вызовом: до 1024, все из одного измерения. У каждой — место, вид, состояние блока, числа, занятые слоты, сигнал редстоуна и `elapsed`, сколько тиков прошло с прошлого хода. Ответ — что изменить: числа, слоты, свойства блока (`lit=true`) и `next`, через сколько тиков следующий ход. `next = 0` усыпляет машину, пока не изменятся её слоты, кто-нибудь не вызовет `set_value` или `wake` или чанк не загрузится заново. С 0.4.13 её будят и другой сигнал редстоуна, и то, что пришло через порт. Спящая машина ничего не стоит: усыпляйте тех, кому нечего делать.
- Если в том же вызове другая машина добавила этой энергии через `set_value`, оба изменения складываются. Слоты из ответа заменяют то, что в них лежит.
- **`on_machine`** сообщает о машине: `Placed` (игрок, команда или мод поставили), `Removed` (блока больше нет), `Used` (клик; `true` — меню не открывать), `Pressed` (кнопка меню). `Used` спрашивают сразу, остальные приходят в начале хода машин.
- Если моду не хватило топлива на тик, ходы и события ждут следующего тика, а `elapsed` растёт.
- Машины работают там же, где тикают печи: в загруженных чанках рядом с игроками.
- Новая версия мода может менять машину: числа сохраняются по именам, слоты — по номерам, а содержимое слотов, которых больше нет, выпадает у блока. Смена `id` машины числа и данные мода теряет, предметы остаются.
- Свойство или значение в ответе `tick`, которого у блока нет, не применяется; в журнал сервера идёт предупреждение.

Что не работает:

- Сломанная машина роняет содержимое, но её предмет не хранит ни слотов, ни чисел, кроме одного — `charge`.
- Машина, которую поставила генерация мира без блок-сущности, начинает работать, только когда её коснутся: клик, воронка, вызов мода. До этого не виден и её `look`.
- Пока игра остановлена `/tick freeze`, изменения `look` клиентам не уходят. Своей тени на земле у него нет, а вне блока модель ни с чем не сталкивается: коробку задаёт `shape` блока.
- Клиент не предсказывает, что слот не примет предмет: он кладётся и сразу возвращается.

Пример — `examples/factory`: генератор жжёт уголь и раздаёт энергию, дробилка превращает руду в пыль по рецептам `factory:crushing`, а пресс на ней двигается вместе с работой.

## Сети: энергия, жидкости, предметы

С API 0.4.13 (`api = "^0.4.13"`) машины обмениваются энергией и жидкостями, а трубы и провода соединяют их на расстоянии. Мод описывает это в `mod.toml`; считает и двигает движок, и код мода для этого не вызывается. Машины и трубы разных модов работают вместе, если несут одно и то же.

### Порты машин

Порт — вход или выход для числа из `values`. Само количество так и остаётся числом машины: мод читает и меняет его в свой ход.

```toml
[[machines]]
id = "boiler"
values = ["energy", "amount", "fluid"]

[[machines.ports]]
value = "energy"                    # какое число
carries = "energy"                  # energy | fluid | своё с namespace: "magic:mana"
flow = "in"                         # in — машина тратит, out — делает, both — хранит
max = 1000                          # сколько влезает: число или имя числа машины
# rate = 30                         # сколько проходит за тик в каждую сторону; без него — сколько есть
# sides = ["back", "down"]          # с каких сторон, слова те же, что у слотов; без него — со всех
# wakes = false                     # будит ли спящую машину; по умолчанию да, кроме both

[[machines.ports]]
value = "amount"                    # в тысячных долях ведра
carries = "fluid"
fluids = ["minecraft:water", "minecraft:lava"]  # какие жидкости; без него — любые
kind = "fluid"                      # число, в котором стоит номер жидкости; не нужно, если она в fluids одна
flow = "both"
max = 16000
# bucket = false                    # не наполнять и не опустошать ведром из руки
```

- Каждый тик сначала получают те, кто тратит (`in`): из тех, кто делает (`out`), а чего не хватило — из хранилищ (`both`). Излишек `out` идёт в хранилища. Из хранилища в хранилище ничего не течёт. Если на всех не хватает, делится поровну.
- Машины, которые касаются друг друга портами, обходятся без труб. Хранилище хранилищу без трубы тоже ничего не отдаёт, пока его грань не толкает (`eject` в «Стороны и редстоун»).
- У одного числа может быть один порт `in` и один `out`, например с разных сторон, или один порт `both`.
- Спящую машину будит то, что пришло через её порт, а ту, что спала полной, — освободившееся место.
- Номер жидкости 0 — пусто; последняя капля обнуляет его сама. Номера зависят от набора модов: их даёт `networks::fluids()`. В мире движок хранит id жидкости, а если её мода больше нет, порт остаётся пустым.
- Полоса меню, у которой `value` — количество жидкости и нет ни `color`, ни `sprite`, заполняется картинкой этой жидкости. `{fluid}` в тексте, если `fluid` — число из `kind`, становится её названием.
- Ведро в слоте с `bucket` (0.4.24) делает то же без кода: полное выливается в порт этого числа, пустое наполняется из него, по одному ведру на слот каждый тик. Ведро уходит в слот `out`, если в нём есть место, а без `out` остаётся в своём, если лежит там одно. Чего порт не берёт или не даёт, ждёт в слоте. `bucket` бывает только у слотов, где лежат вещи, и только у числа порта с `carries = "fluid"`.
- Предмет с `[items.charge]` в слоте с `charges` (0.4.31) заряжается из порта этого числа, а в слоте с `drains` отдаёт ему свой заряд, без кода: батарейки в генераторе и инструменты в зарядке, батарейка, которая питает машину. За тик переходит не больше `rate` слота, а без него — не больше `rate` порта; порт отдаёт не больше, чем в нём есть, и берёт не больше `max`. Заряжается только предмет, который лежит в слоте один. Полный (или пустой после `drains`) предмет уходит в слот `out`, если тот пуст, а без `out` остаётся на месте. У слота бывает только одно из `bucket`, `charges` и `drains`. Мод видит слоты и числа уже после этого шага, а спящую машину он будит.
- С портом жидкости (0.4.50) те же `charges` и `drains` наполняют предмет с `[items.fluid]` из бака и выливают его в бак: ячейки в слотах бака, канистра в машине. Пустой предмет берёт жидкость, которая в баке, если она есть в его `fluids`; полный — только такую же. В бак уходит, сколько в нём есть места для этой жидкости. Остальное — как с зарядом: `rate`, один предмет в слоте, `out`.
- Ведро в руке наполняет порт, в который можно налить, и забирает из того, из которого можно взять, по 1000. До этого мод получает `Used` и может ответить `true`.
- Предмет с `[items.fluid]` в руке (0.4.53) делает с теми же портами то же, что ведро, но не по 1000: выливает всё, что влезает в порт, а если вылить нечего — набирает из порта, сколько влезает в него самого. Порт с `bucket = false` его тоже не замечает.
- Бутылки (0.4.28) работают так же — в руке, в слоте с `bucket` и в раздатчике. Бутылка — треть ведра, 333, как в игре, где три бутылки наполняют котёл, как одно ведро. Бутылка воды выливается в порт и получается из пустой стеклянной бутылки; жидкость мода — через свой предмет `bottle`. Зелья, кроме воды, не выливаются.
- Раздатчик (0.4.28), который смотрит на машину с портом, где нет `bucket = false`, выливает в неё ведро или бутылку и наполняет пустые из неё, как рука. Что получилось, остаётся в раздатчике, а если места нет — вылетает из него. Перед другим блоком раздатчик ведёт себя как в игре.

### Жидкости

```toml
[[fluids]]
id = "steam"
name = "Steam"                      # перевод — fluid.<мод>.steam
# texture = "steam"                 # textures/block/steam.png мода; по умолчанию вода игры
# color = "#e0e0e0"                 # цвет поверх картинки
# bucket = "steam_bucket"           # предмет, который служит её ведром
# bottle = "steam_bottle"           # с 0.4.28: её бутылка, треть ведра; пустая — стеклянная бутылка
# flows = "water"                   # течёт в мире, как вода или лава (0.4.19)
```

Вода и лава есть всегда. Жидкость без `flows` живёт только в баках и трубах. С `flows = "water"` или `"lava"` (0.4.19) у неё есть блок в мире с тем же id (`steam`, переводится как `block.<мод>.steam`): источник и течение с уровнями, как у той жидкости, — она так же растекается и падает, в ней так же плавают, и мобы ведут себя в ней так же. С водой и лавой она не смешивается: не превращает их в камень и не набирает их источников, а они — её. В блок с водой (`waterlogged`) она не заходит, в Незере не выкипает. Ведро из `bucket` (предмет с `like = "minecraft:water_bucket"` или `lava_bucket`) наливает её и набирает обратно, раздатчик тоже. Клиент рисует её картинкой `texture` (по умолчанию водой игры): неподвижную — `textures/block/<texture>.png`, текущую — `<texture>_flow.png`, если она есть (`steam_still` → `steam_flow`), с цветом `color`. Id блока не должен совпадать с `[[blocks]]` мода. Чем и как виден экран, когда голова в ней, — как у воды или лавы.

### Трубы и провода

```toml
[[blocks]]
id = "cable"
like = "minecraft:stone"
name = "Cable"

[[pipes]]
id = "cable"                        # блок с тем же id; другие — blocks = ["cable", "red_cable"]
carries = "energy"                  # energy | fluid | items | своё
rate = 200                          # сколько проходит через одно соединение с машиной за тик
width = 4                           # толщина в пикселях, чётная от 2 до 14; по умолчанию 6
# joins = false                     # соединяться только с такими же; по умолчанию — со всеми, кто несёт то же

[[pipes]]
id = "extractor"
carries = "items"
pulls = true                        # забирает из всего, чего касается, и ничего туда не кладёт
rate = 8                            # предметов за раз, до 64; по умолчанию 1
interval = 2                        # раз в столько тиков; по умолчанию 8
```

- Блок трубы сам получает свойства `down`, `up`, `north`, `south`, `west`, `east` (`true` — с этой стороны что-то присоединено) и форму по `width`. Движок ставит их сам.
- Вид делается из картинки `textures/block/<id>.png`: видна её середина, как на блоке, обрезанном до трубы. Мод может дать свой `blockstates`.
- Через трубы всё проходит за тот же тик, как бы длинны они ни были. В самих трубах ничего не лежит, поэтому со сломанной трубой ничего не пропадает.
- Длина сети почти ничего не стоит, стоят машины на ней: 8000 проводов между 160 машинами — около 16 мкс за тик, 2160 машин в одной сети — около 0,2 мс.
- Предметы идут из слота сразу в слот по правилам воронок: `accepts`, стороны, `input` и `output`. Трубы с `pulls` забирают из сундуков, печей и машин, обычные — только из слотов `output` машин модов. Кладут обычные: сначала в машины, потом в остальное, по очереди. За раз идёт меньшее из `rate` двух концов. Источник, из которого нечего взять, проверяется всё реже, но не реже раза в 40 тиков (или в `interval`, если он больше).
- Сеть работает там, где тикают печи: концы в других чанках ждут. Труба на краю загруженных чанков остаётся с виду соединённой.
- Котёл игры (0.4.28) соединяется с трубами для жидкостей, как маленький бак. Свою воду или лаву он отдаёт машинам, которые её тратят (`in`), а если им некуда — хранилищам (`both`). Берёт он только то, что осталось у машин `out` после хода сети, поэтому с хранилищем одно и то же туда-сюда не ходит. Вода идёт слоем, третью ведра (два слоя по 333 и последний 334), лава — целым ведром, потому что котёл с лавой бывает только полным. Котёл двигает слой не чаще, чем трубы у него пропускают 333. Порошковый снег остаётся в котле.

**Цветные трубы** (0.4.45). Как цветные кабели AE2 и Mekanism: трубы разных цветов идут рядом и не соединяются.

```toml
[[blocks]]
id = "red_cable"
like = "minecraft:stone"
name = "Red Cable"                  # вид — textures/block/red_cable.png, как у любой трубы

[[pipes]]
id = "cable"
carries = "energy"
colors = { red = "red_cable", blue = "blue_cable" }   # блоки трубы в цветах красителей
```

- Блоки из `colors` — тоже блоки этой трубы, в `blocks` их можно не писать. Цвета — шестнадцать цветов красителей игры: `white`, `orange`, `magenta`, `light_blue`, `yellow`, `lime`, `pink`, `gray`, `light_gray`, `cyan`, `purple`, `blue`, `brown`, `green`, `red`, `black`. У одного блока один цвет.
- Две трубы разных цветов не соединяются, даже с `joins`; труба без цвета соединяется с трубой любого цвета, а одного цвета — как раньше: своего вида всегда, чужого — если у обеих `joins` не `false`.
- Краситель правой кнопкой по трубе, у которой есть блок его цвета, перекрашивает её: блок меняется на блок этого цвета, а стороны, закрытые ключом, и их настройки остаются. Краситель — `minecraft:<цвет>_dye` или любой предмет тега `c:dyes/<цвет>`; в выживании он тратится. Труба того же цвета и труба без блока такого цвета щелчок не берут. Цвет не смывается: только другой краситель или новая труба.
- Вид каждого цветного блока мод рисует сам, своей картинкой. Пример — красный и синий кабель в `works`.

**Что видно в трубах** (0.4.38). С `shows = true` игроки с нашим клиентом видят предметы, которые идут по трубе, и жидкость в ней.

```toml
[[pipes]]
id = "tube"
carries = "items"
shows = true                        # видно, как идут предметы
pace = 4                            # тиков на одну трубу; по умолчанию 5, от 1 до 200

[[pipes]]
id = "pipe"
carries = "fluid"
shows = true                        # видно жидкость в трубах
```

- Предмет всё так же переходит из слота в слот за один тик. Сервер говорит клиентам, откуда и куда он ушёл, а клиент находит кратчайший путь по соединённым трубам (до 4096 труб) и проводит по нему модель предмета: по `pace` тиков на трубу, от грани, где предмет вошёл, до грани, где вышел. Когда его видно в трубах, он уже лежит на месте.
- Предмет показывается, если `shows` есть у трубы, где он вошёл, или у той, где вышел. По трубам без `shows` он идёт невидимо.
- Трубы жидкостей с `shows` залиты жидкостью, которой за тик прошло больше всего. Чем больше прошло относительно `rate` трубы, тем выше уровень (восьмыми, хоть сколько-то — уже одна восьмая). В отростке вниз жидкость видна до верха, в отростке вверх — только у полной трубы. Через 10 тиков после того, как жидкость перестала идти, трубы пустеют. Пока она идёт, сервер повторяет вид раз в 2 секунды, а клиент, не слыша его 3 секунды, опустошает трубы сам.
- Видно на 64 блока. Ванильный клиент ничего этого не получает. У труб энергии и своих чисел модов `shows` нет, `pace` бывает только у труб предметов с `shows`.

**Стороны труб** (0.4.26). Предмет из тега `c:tools/wrench` (гаечный ключ любого мода) правой кнопкой настраивает ту сторону трубы, по которой щёлкнули: конец отростка или грань середины.

- С Shift ключ закрывает сторону или открывает её снова. Закрытая сторона ни с чем не соединяется, отросток с неё пропадает. Между двумя трубами хватит закрыть сторону одной из них. Так закрываются стороны любых труб: энергии, жидкостей и предметов.
- Без Shift у трубы с `side` открывается меню этой стороны: у труб для предметов с 0.4.26, у труб энергии, жидкостей и своих чисел модов с 0.4.34. Без `side` ключ и без Shift закрывает и открывает.

```toml
[[pipes]]
id = "tube"
carries = "items"
side = "tube_side"                  # машина сторон этой трубы

[[machines]]
id = "tube_side"
runs = "pipe_side"                  # ведёт движок; блока, портов и кода у неё нет
values = ["priority", "deny", "pulls", "redstone"]
[[machines.slots]]
kind = "config"
grid = [9, 1]                       # фильтр: 9 слотов
[machines.menu]                     # числа, кнопки и картинки как у любой машины
```

- Фильтр: пустой пропускает всё; иначе только то, что в нём лежит, а с `deny = 1` — всё, кроме этого. Сравнивается предмет, без компонентов. Фильтр стороны, из которой берут, решает, что можно взять, а стороны, куда кладут, — что можно положить.
- `priority`: стороны с большим числом получают первыми, пока не заполнятся; при равном — как без настроек, по очереди и машины первыми.
- `pulls = 1`: сторона забирает из того, чего касается, и ничего туда не кладёт, как труба с `pulls`.
- `redstone`: 0 — работает всегда, 1 — только с сигналом редстоуна у трубы, 2 — только без сигнала.
- У труб энергии, жидкостей и своих чисел модов (0.4.34) те же числа значат: `priority` — машины за сторонами с большим числом получают первыми, пока не наполнятся, при равном делят поровну; `pulls = 1` — сторона только забирает из машины и ничего ей не отдаёт; `redstone` — как у предметов. Фильтр есть у труб для жидкостей: ведро или бутылка с жидкостью пропускает только её, а с `deny = 1` — всё, кроме неё; у энергии фильтр ничего не значит. Машина, до которой доходят несколько настроенных сторон, получает и отдаёт через любую из них, которая работает.
- Машина стороны появляется при первом открытии меню и пропадает вместе с трубой. Закрытые стороны и настроенные стороны сохраняются в чанке; несохранённой остаётся только сторона, у которой фильтр пуст и все числа 0.

### Что видит код

`networks::fluids()` — все жидкости с номерами, `networks::at(&block)` — сети трубы, машины или сундука: что несут, сколько в них труб и концов и сколько прошло за последний тик. Количества меняют, как и раньше, ответом `tick` и `machines::set_value`.

Что не работает:

- Котёл с порошковым снегом трубы не трогают; зелья, кроме воды, в баки не выливаются.
- Содержимое баков остаётся в предмете сломанной машины только с `keep`; без него у батареи остаётся число, названное в `charge`.

Пример — `examples/works`: генератор, кабель, насос, который поднимает воду или лаву под собой и останавливается от редстоуна, бак без единой строки кода, трубы для жидкостей и предметов, гаечный ключ и стороны труб, кабелей и труб для жидкостей с фильтром, очередью и редстоуном, бак, чьи грани толкают жидкость в соседний блок.

## Мобы в `mod.toml`

С API 0.4.3 (`api = "^0.4.3"`) мод объявляет свои виды мобов. Это записи реестра `minecraft:entity_type`: их знают `/summon`, селекторы, теги, лут и спавн, а зайти на сервер с ними может только клиент mc-rust.

```toml
[[entities]]
id = "snail"                        # snails:snail
like = "minecraft:pig"              # тело, поведение, лут и вид свиньи, если не сказано иное
name = "Snail"                      # имя, если нет перевода entity.snails.snail
size = [0.6, 0.6]                   # ширина и высота взрослого в блоках
attributes = { max_health = 8, movement_speed = 0.12 }
sounds = { ambient = "none", hurt = "entity.slime.hurt_small" }
drops = "minecraft:slime_ball"
food = ["minecraft:brown_mushroom"]
goals = [
    { do = "float" },
    { do = "tempt", speed = 1.2 },
    { do = "wander" },
]
tick = 10                           # код мода получает этих мобов раз в 10 тиков

[[entities.spawns]]
biomes = ["#minecraft:is_forest", "minecraft:swamp"]
weight = 10
count = [1, 3]
```

**`like` — моб игры, на которого похож вид**, любой, кроме дракона Края, а с 0.4.23 и лодка или вагонетка (см. «Транспорт»), с 0.4.68 — взаимодействие игры (см. «Вещи»). Всё, что не переопределено, работает как у него: моб, похожий на волка, приручается, похожий на зомби — горит на солнце.

| Поле | Что задаёт |
|---|---|
| `size`, `eye_height` | коробка и высота глаз; без `eye_height` глаза на 85 % высоты из `size`. Детёныш уменьшается в той же пропорции, что у `like` |
| `attributes` | базовые значения атрибутов |
| `category` | группа спавна и её лимит: `monster`, `creature`, `ambient`, `axolotls`, `underground_water_creature`, `water_creature`, `water_ambient`, `misc` |
| `fire_immune`, `fall_damage_immune`, `breathes_underwater`, `burns_in_daylight` | что ему вредит |
| `allowed_in_peaceful` | `false` — исчезает на мирной сложности |
| `persistent` | `true` — не исчезает вдали от игроков, `false` — исчезает |
| `experience` | опыт за убийство игроком |
| `sounds` | `ambient`, `hurt`, `death`, `step`: id звука игры или мода, `none` — тишина |
| `drops` | предмет, который выпадает, или `none`. Таблица `data/<мод>/loot_table/entities/<id>.json` важнее |
| `food` | чем его приманивают, разводят и растят; похожего на лошадь — ещё лечат и приручают |
| `egg`, `egg_name` | `egg = false` — без предмета `<id>_spawn_egg`; имя яйца, до 64 знаков, как и `name` |
| `spawns`, `spawn_like` | где появляется сам; чьи правила света и опоры при этом действуют (по умолчанию `like`) |
| `goals`, `tick` | см. ниже |
| `behaviors` | поведения кода в мозге моба (0.4.69); см. ниже |
| `inherit_tags` | `false` — не вступать в теги `like` |
| `steered` | `true` — на него садится любой игрок, и первый правит им без седла, приручения, сбруи и удочки (0.4.25); см. «Транспорт» |

Id без пространства имён: в `drops` и `food` это предмет мода, в остальных полях — запись игры.

**Поведение без кода.** `goals` заменяет цели `like`; первая в списке важнее. Без `goals` моб ведёт себя как `like`, с пустым списком всё решает код мода.

| `do` | Что делает | Поля |
|---|---|---|
| `float` | держит голову над водой | |
| `panic` | убегает от боли и огня | `speed` (1.25) |
| `melee` | подходит к цели и бьёт | `speed` |
| `shoot` | подходит к цели на `distance` (10) и, пока видит её, стреляет снарядом мода `projectile` раз в `interval` (40) тиков (0.4.18) | `projectile`, `speed`, `interval`, `distance` |
| `tempt` | идёт за игроком с едой из `food` | `speed` (1.1) |
| `breed` | разводится | `speed` |
| `follow_parent` | детёныш держится взрослых | `speed` (1.1) |
| `avoid` | убегает от игроков или от вида `of` (только вид игры) | `of`, `distance` (6), `speed` |
| `wander` | гуляет | `speed` |
| `look_at_player`, `look_around` | смотрит на игроков; по сторонам | `distance` (6) у первой |
| `hurt_by` | нападает на обидчика; с `together = true` — вместе со своими | `together` |
| `hunt` | выбирает целью игроков или вид `of`, в том числе вид мода | `of` |
| `code` | ничего сам: идёт, пока мод хочет его через `mobs::want_goal`, а двигает моба тем временем код (0.4.63) | `id`, `controls` |

**Цели кода** (0.4.63). `{ do = "code", id = "dig", controls = ["move", "look"] }` стоит в списке, как любая цель: пока она идёт, цели ниже неё, которым нужно то же (`move`, `look`, `jump`, `target`; по умолчанию `move` и `look`), стоят, а цели выше могут её прервать, и тогда она ждёт, пока они кончатся. Идёт она, пока мод хочет: `mobs::want_goal(uuid, "dig", true)`, а остановить — `false`. Двигает моба в это время сам код (`walk_to`, `look_at`, `jump`). `id` — от 1 до 32 знаков a-z, 0-9 и `_`. Так переносятся свои цели модов Forge и Fabric: условие `canUse` считает код, а цель знает своё место среди целей игры. Мобы с «мозгом» игры (житель, пиглин, лягушка, коза, аксолотль) целей не имеют: если у такого вида нет `goals`, `want_goal` берёт любое имя, и пока мод хочет хоть одно, мозг делает только своё основное (плавает, смотрит, открывает двери, паникует), а куда шёл, забывает. `running_goals` у такого моба — имена, которые мод хочет. Желания мода сохраняются с мобом.

**Поведения кода в мозге** (0.4.69). Моб, похожий на моба с мозгом, может получить свои поведения внутри него, как поведения, которые моды Forge и Fabric добавляют в занятия жителя или пиглина:

```toml
[[entities]]
id = "herder"
like = "minecraft:villager"
behaviors = [{ id = "herd", activity = "work", priority = 5 }]
```

`activity` — занятие мозга, в котором идёт поведение: `core`, `idle`, `panic`, `work`, `rest`, `meet`, `play`, `fight`, `avoid`, `admire_item`, `celebrate`, `ride`, `pre_raid`, `raid`, `hide`, `swim`, `lay_spawn`, `long_jump`, `tongue`, `play_dead`; `priority` — место среди поведений мозга, от 0 до 100, меньше раньше, 10 без него. `id` — как у целей кода, до 16 поведений. Поведение начинается, когда это занятие у моба идёт (`core` идёт всегда) и мод хочет его: `mobs::want_goal(uuid, "herd", true)`. Кончается, когда мод больше не хочет или занятие сменилось. Мозг при этом не останавливается: остальные поведения того же занятия идут рядом, как в игре, поэтому моб может уйти туда, куда его ведёт поведение игры. Двигает моба в это время код (`walk_to`, `look_at`). `running_goals` даёт поведения, которые идут сейчас; имена, которых нет в `behaviors`, по-прежнему держат мозг на основном. Новый мозг (житель сменил профессию) получает поведения заново. У моба без мозга игры они не идут; `behaviors` у транспорта и вещей — ошибка в логе сервера.

`hurt_by` и `hunt` только выбирают цель, бьёт её `melee` или `shoot`. Снаряд для `shoot` описан в «Снаряды и частицы в `mod.toml`»; чем легче сложность, тем хуже моб целится. `speed` — множитель к обычной скорости, по умолчанию 1.

**Появление.** `weight` сравнивается с весами остальных в биоме (корова — 8, зомби — 95), `count` — размер группы. То же делает `add_spawns` из `biome_modifier`. На новой земле сразу появляются те, чей `spawn_like` (или `like`) — одно из животных, которых игра селит при генерации; остальные — только во время игры.

**Яйцо** — обычный предмет мода. Вид: `textures/item/<id>_spawn_egg.png` или модель, без них — яйцо `like`.

**Цели и поведения для мобов игры** (0.4.70). `[[game_mobs]]` добавляет цели и поведения кода мобам самой игры, как моды Forge и Fabric добавляют цели ванильным мобам, когда те входят в мир. Свои цели и мозг моба остаются:

```toml
[[game_mobs]]
mobs = ["minecraft:zombie", "minecraft:husk"]
goals = [{ do = "code", id = "dig", priority = 2 }, { do = "avoid", of = "minecraft:wolf", priority = 1 }]

[[game_mobs]]
mobs = ["minecraft:villager"]
behaviors = [{ id = "trade_more", activity = "work" }]
```

`mobs` — от 1 до 64 мобов игры (без пространства имён — `minecraft:`); не моб игры — ошибка в логе сервера, остальные мобы записи работают. `goals` — до 16 целей тех же видов, что в `goals` у `[[entities]]`, но у каждой есть `priority` от 0 до 100: место среди целей игры (у зомби, например, атака — 3, прогулка — 7; меньше — раньше). Без `priority` мод не загрузится; у целей `[[entities]]` его быть не может, там место — порядок в списке. Цели встают к мобу перед его первым шагом целей после появления или загрузки и не сохраняются: загруженный моб получает их заново. `mobs::want_goal` на моба, который ещё не шагал, добавляет их сразу. Цели идут только у мобов без мозга; у мобов с мозгом (житель, пиглин, коза и другие) — `behaviors`, как у `[[entities]]` выше: поведения кода встают в его занятия. Имена, которые мод хочет и которых нет ни в `goals`, ни в `behaviors`, держат мозг на основном, как раньше. Несколько записей и несколько модов для одного моба складываются. Записи `[[game_mobs]]` — часть содержимого мода: чтобы они сменились, сервер перезапускают.

**Убрать цель моба игры** (0.4.72). `remove` — до 32 имён собственных целей моба или поведений его мозга, которые больше не запускаются. Так моды Forge и Fabric убирают цель из `goalSelector` или `targetSelector`. Заменить цель — убрать её и добавить свою в `goals` на то же место:

```toml
[[game_mobs]]
mobs = ["minecraft:creeper"]
remove = ["avoid_entity"]                                             # не боится кошек и оцелотов

[[game_mobs]]
mobs = ["minecraft:zombie", "minecraft:husk"]
remove = ["nearest_attackable_target"]                                # сами никого не ищут
goals = [{ do = "code", id = "hunt_cows", priority = 2 }]             # а кого ловить, решает код

[[game_mobs]]
mobs = ["minecraft:goat"]
remove = ["count_down_cooldown_ticks"]                                # поведение основного занятия мозга
```

Имена — те же, что у классов целей игры, без `Goal` и в `snake_case`: `MeleeAttackGoal` — `melee_attack`, `NearestAttackableTargetGoal` — `nearest_attackable_target`, `AvoidEntityGoal` — `avoid_entity`. У мозга имена есть у каждого поведения его занятий; у составных — `run_one` и `gate`, их можно убрать только целиком. Какие имена есть у моба, говорит `mobs::goals`. Имя, которого у моба нет, ничего не делает. Убирается каждая цель с этим именем, в обоих списках моба. Цель не исчезает из списка, а просто никогда не начинается; уже начатая останавливается. Это действует и на цели, которые моб добавляет себе позже (скелет, взявший меч, получает атаку вблизи), и на мозг, который собирается заново (житель с новой профессией). Мобов модов `remove` не касается: их цели задают сами моды. Записи только с `remove`, без `goals` и `behaviors`, можно.

У одного моба цель убирает код (0.4.73): `mobs::remove_goal(uuid, "avoid_entity", true)`, а `false` возвращает её. Так переносится `removeGoal` в `EntityJoinLevelEvent` с условием для одного моба. Это работает у любого моба, и у моба мода тоже. Убранное сохраняется с мобом, поэтому после загрузки повторять вызов не нужно. Начатая цель останавливается на следующем шаге моба. `false` вызов даёт, когда моба нет, у него нет целей или имя не из `a-z 0-9 _`.

### Транспорт

С API 0.4.23 `like` у `[[entities]]` может быть лодкой или плотом, с сундуком и без (`minecraft:oak_boat`, `minecraft:bamboo_chest_raft`), или вагонеткой, которую ставит предмет: `minecraft:minecart`, `chest_minecart`, `furnace_minecart`, `hopper_minecart`, `tnt_minecart`. Такой вид плавает и катится как `like`: с его коробкой, местами, сундуком, управлением и уроном. Поля мобов (`size`, `eye_height`, `attributes`, `goals`, `food`, `spawns`, `drops`) у него — ошибка в логе сервера.

```toml
[[entities]]
id = "painted_boat"                 # vehicles:painted_boat
like = "minecraft:oak_boat"
name = "Painted Boat"
```

Вместо яйца у транспорта предмет с тем же id (`vehicles:painted_boat`). Он ставит этот вид так же, как предмет `like` ставит свой: лодку на воду, вагонетку на рельсы, и из раздатчика тоже. Сломанный транспорт отдаёт его, его же даёт средняя кнопка. Имя предмета — `egg_name`, без него `name`; `egg = false` — без предмета. Предмет можно объявить и самому в `[[items]]` с тем же id, тогда движок свой не добавляет.

Вид — `textures/entity/<id>.png` с развёрткой текстуры `like` (у лодки 128×64, у вагонетки 64×32) или своя модель `.mdl`, как у мобов; предмет — `textures/item/<id>.png`, без неё он выглядит как предмет `like`. Пример — `examples/vehicles`.

**Свой привод** (0.4.64). Транспорт, похожий на лодку или плот, с таблицей `drive` едет не на вёслах, а по её числам: это машина, корабль или самолёт. Корпус, места, сундук, предмет и поломка остаются от `like`. Правит им игрок спереди: вперёд и назад — газ и тормоз (задний ход, если он есть), влево и вправо — поворот. Считает движение клиент того, кто правит, а сервер — пока им никто не правит, по одним и тем же правилам.

```toml
[[entities]]
id = "biplane"                      # vehicles:biplane
like = "minecraft:oak_boat"
name = "Biplane"
drive = { on = "air", speed = 24, climb = 8 }
```

| Поле | Что задаёт | `ground` | `water` | `air` |
|---|---|---|---|---|
| `on` | `ground` — колёса: заезжает на ступеньку, поворачивает тем быстрее, чем быстрее едет (назад — в другую сторону), падает с обрыва; `water` — плавает, как лодка, на суше стоит; `air` — набрав скорость `lift`, держит высоту и поднимается или опускается туда, куда смотрит водитель, по земле катится, в воде глохнет. Обязательное | | | |
| `speed` | наибольшая скорость, блоков в секунду (0,5–60) | 12 | 10 | 24 |
| `reverse` | задний ход, блоков в секунду, не больше `speed` | 4 | 2 | 0 |
| `acceleration`, `braking` | сколько скорости в секунду набирает под газом и теряет на тормозе | 12, 24 | 8, 12 | 12, 12 |
| `turn` | градусов в секунду на полном повороте (1–720) | 80 | 60 | 60 |
| `drag` | какая часть скорости остаётся через секунду без газа (0–1) | 0,49 | 0,6 | 0,9 |
| `grip` | какая часть бокового заноса гасится за тик: 1 — не заносит, 0 — как по льду; на льду колёса держат хуже | 0,8 | 0,3 | 0,5 |
| `step` | на какую ступеньку заезжает, блоков (0–2) | 1 | 0 | 0,5 |
| `gravity` | сколько скорости вниз набирает за секунду падения (0–100) | 32 | — | 32 |
| `lift` | `air`: скорость, на которой он держит высоту; медленнее проседает | | | половина `speed` |
| `climb` | `air`: наибольшая скорость вверх и вниз от взгляда водителя (0–30) | | | 10 |
| `lean` | 0.4.69: `false` — клиент не наклоняет транспорт по ходу | `true` | `true` | `true` |

Без водителя машина катится и останавливается, корабль дрейфует, а самолёт планирует вниз, как будто смотрит на 15° под горизонт. Вне своей среды транспорт не слушается: машина в воде тонет, корабль на суше стоит, а летящая по воздуху машина падает. Сервер не выкидывает игрока за полёт на транспорте с `on = "air"`. Числа ниже нуля или выше пределов — ошибка в `mod.toml`; `drive` у моба или вагонетки — ошибка в логе сервера. С 0.4.69 наш клиент наклоняет такой транспорт по ходу сам, только в картинке: коробка и сиденья не поворачиваются. Самолёт задирает нос, когда набирает высоту, и опускает, когда снижается (до 40°), и ложится на крыло в повороте (до 45°, тем сильнее, чем быстрее он поворачивает и летит); машина идёт носом по склону (до 30°, задним ходом в гору нос опускается) и в повороте немного кренится наружу (до 6°); корабль немного кренится в поворот (до 10°). Наклон считается по тому, как транспорт сдвинулся и повернулся за тик, и подходит к нужному плавно. `lean = false` в `drive` его выключает: тогда наклоняет модель сам мод своими переменными `.mdl` из кода. Пример — `toy_car` в `examples/vehicles`.

**Ездовые мобы** (0.4.25). Моб, похожий на лошадь, осла, мула, скелета-лошадь, лошадь-зомби, верблюда, свинью, страйдера, счастливого гаста или наутилуса, с `steered = true` возит игроков сразу: щелчок без еды в руке сажает, а первый игрок правит им без седла, приручения, сбруи, морковки или гриба на удочке. Двигается он как `like`: свинья и страйдер идут туда, куда смотрит игрок, лошадь бежит и прыгает со шкалой прыжка, верблюд делает рывок, гаст летает, а наутилус плавает. Скорость, прыжок и здоровье задают `attributes`: `movement_speed`, `jump_strength`, `max_health`, у летающих `flying_speed`. Такой моб считается приручённым, поэтому не сбрасывает седока и не исчезает вдали. Еда в руке сначала кормит его, приседающий игрок не садится, детёныш не возит. Ламы так не умеют: ими игроки не правят и в игре, поэтому `steered` у похожего на ламу — ошибка в логе сервера.

```toml
[[entities]]
id = "wind_up_horse"                # vehicles:wind_up_horse
like = "minecraft:horse"
name = "Wind-Up Horse"
steered = true
attributes = { max_health = 30, movement_speed = 0.3, jump_strength = 0.8 }
```

### Вещи

С API 0.4.68 `like = "minecraft:interaction"` объявляет вещь: сущность, которая не моб, не снаряд и не транспорт, — голограмму, турель, рамку, метку. Она стоит, где её поставили яйцом или `/summon`, сама не двигается, урона не получает и ничего не роняет; убирает её `/kill`. `size` — её коробка, ширина и высота: в неё попадают щелчки. Поля мобов (`eye_height`, `attributes`, `goals`, `food`, `spawns`, `drops`, `steered`, `drive`) у неё — ошибка в логе сервера.

```toml
[[entities]]
id = "shell"                        # snails:shell
like = "minecraft:interaction"
name = "Empty Shell"
size = [0.5, 0.5]
tick = 5
```

Код получает вещи через `mob-handler`, как мобов: `appeared`, `tick` раз в `tick` тиков, `interact` на правый щелчок и `hurt` на левый — удар силой 1 с причиной `minecraft:player_attack` и игроком в `attacker`. Ответ `hurt` ничего не меняет: здоровья у вещи нет, и `died` её не бывает. В `mob` у вещи `health` и `max-health` — 0, `walking` — `false`, цели нет. Из `mobs` с вещами работает то, что моба не двигает: `get`, `loaded`, `nearest-player`, `can-see`, `set-variable`, `variable`, `play`, `get-data`, `set-data`; ходьба, взгляд, прыжок, цели и удары отвечают `false`. Поворачивается вещь (турель к цели) моделью: код ставит переменную, сценарий `.mdl` крутит часть. Данные и переменные мода сохраняются вместе с ней.

Видна вещь только своей моделью `models/entity/<id>.mdl` с текстурой `textures/entity/<id>.png`; без модели её не видно, как и взаимодействие игры. Яйцо `<id>_spawn_egg` — как у мобов, без своей текстуры оно выглядит яйцом свиньи. Пример — пустая раковина `shell` в `examples/snails`: она поворачивается отверстием к ближайшему игроку, считает правые щелчки и качается от левых.

### `mob-handler` — поведение из кода

Мод, который сам управляет своими мобами, собирается для мира `mob-mod`: это `game-mod`, вызовы `mobs` и обработчик `mob-handler`. Если у мода есть и машины, берите мир `machine-and-mob-mod`: в нём оба обработчика.

```rust
wit_bindgen::generate!({ path: "wit", world: "mob-mod" });

use exports::mcr::api::mob_handler::{Arrival, Click, Death, Guest as MobGuest, Hit, Mob, Reaction};
use mcr::api::mobs;

impl MobGuest for Snails {
    fn appeared(_: Vec<Arrival>) {}
    fn tick(snails: Vec<Mob>) {
        for snail in &snails {
            if let Some(player) = mobs::nearest_player(&snail.uuid, 8.0, true) {
                mobs::walk_to_entity(&snail.uuid, &player.uuid, 1.5);
            }
        }
    }
    fn hurt(hit: Hit) -> f32 {
        mobs::play(&hit.mob.uuid, "hide");
        hit.amount / 2.0
    }
    fn interact(_: Click) -> Reaction { Reaction::Pass }
    fn died(_: Death) {}
}
```

| Функция | Когда |
|---|---|
| `appeared(mobs)` | мобы появились или загрузились, до первого `tick` с ними. `fresh` — мод видит моба впервые; после загрузки чанка, перезапуска или портала — `false` |
| `tick(mobs)` | раз в `tick` тиков из `mod.toml`: все загруженные мобы вида одним вызовом; `0` — никогда |
| `hurt(hit) -> f32` | перед любым уроном, после события `EntityDamage`. Ответ — урон до брони, 0 и меньше — удара нет |
| `interact(click)` | правый клик, после `EntityInteract`. `Done` — клик потрачен, `Pass` — моб делает то же, что `like` |
| `died(death)` | моб умер, но ещё на месте |

Обработчик зовут только у мода, который объявил вид. Топливо, лимиты и отключение при сбое — как у остальных вызовов; если мод отключён, его мобы живут по своим `goals`, кроме тех, кому он их выключил. Что мод сделал со своими мобами сам, к нему не возвращается.

### Как моб выглядит

Клиент получает файлы из `assets/<мод>/` от сервера:

- `textures/entity/<id>.png` — текстура на теле `like`, с той же развёрткой. Рядом могут лежать `<id>_baby.png` для детёныша и `<id>_eyes.png` — слой, который светится в темноте.
- `models/entity/*.mdl` — свои модели. Берётся модель с именем `<id>` (`/` в id пишется точкой), для детёныша — `<id>_baby`, а без неё он рисуется вдвое меньше взрослого.

`.mdl` — текстовый формат моделей самого движка, весь он описан в разделе [«Формат `.mdl`»](#формат-mdl):

```text
model snail 64 32                  # имя и размер текстуры
part foot at 0 24 0                # 16 единиц — блок, y вниз, земля на 24, перед смотрит в -z
  box 0 0  -2 -2 -6  4 2 12        # место на текстуре, угол, размер
part head at 0 22 -5
  box 0 14  -2 -3 -3  4 4 3
anim
  head.ry = yaw * 0.5
  when hide
    play tuck at hide
  end
end

motion tuck 8 at 20                # 8 кадров, 20 в секунду
  head shift: 0 0 | 8 y-1 z6
end
```

Сценарий `anim` читает входы клиента (`walk`, `speed`, `yaw`, `pitch`, `age` и другие) и то, что задал код: переменная из `set_variable` — само число, анимация из `play` — секунды с её начала и 0, когда она не идёт. Повтор и конец решает сценарий. Имена у каждого мода свои, а модели, сценарии и движения игры можно копировать и вызывать.

Моб со своей моделью рисуется одним слоем, без брони и накладок `like`; предметы в руках видны, если у модели есть части `right_arm` и `left_arm`. Тень — по ширине из `size`. Само изображение `size` не меняет: оно того размера, какого нарисована модель; атрибут `scale` меняет и картинку, и коробку моба.

### Формат `.mdl`

Целые файлы — `snail.mdl` в примере `snails` и `crusher.mdl` в `factory`. В строке одна запись, `#` начинает комментарий. 16 единиц — блок, `y` смотрит вниз, перед — в `-z`, ноги стоят на `y = 24`. Имена — из `a-z`, `0-9`, `_` и `.`. Углы — в радианах, но понятны и `30deg`, `pi/2`, `-3pi/4`.

**Модель:**

| Запись | Что делает |
|---|---|
| `model <имя> <ширина> <высота>` | новая модель и размер её текстуры |
| `model <имя> = <модель> [tex <ширина> <высота>] [deform <g>]` | копия другой модели; чего не названо, то остаётся от неё, вместе со сценарием |
| `part <путь> [at <x> <y> <z>] [rot <rx> <ry> <rz>] [scale <s>]` | часть. Путь идёт от корня через `/` (`head/left_eye`), родитель описан раньше. `at` — место оси относительно родителя; поворот — сначала по X, потом по Y и Z. Та же часть ещё раз — новые коробки и положение, её дочерние части остаются |
| `box <u> <v> <x> <y> <z> <ширина> <высота> <глубина>` | коробка последней части: место развёртки на текстуре (целые числа), меньший угол, размер |
| `copy <путь>` | добавляет последней части коробки другой |
| `root [at …] [rot …] [scale …]` | положение всей модели |
| `clear <путь>`, `clear_tree <путь>` | убирает коробки части; вместе с дочерними |
| `keep <имена>`, `keep_tree <имена>` | оставляет коробки только этим частям; им и дочерним |
| `scale_mesh <f>`, `scale_root <f>` | меняет размер всей модели: ноги остаются на земле; вокруг начала координат |
| `baby_mesh <0 или 1> <y> <z> <делитель головы> <делитель тела> <y тела> <части головы>` | пропорции детёныша у частей верхнего уровня: голова сдвигается на `y` и `z`, а с `1` ещё и умножается на 1,5 / делитель; остальные части сдвигаются на `y тела` и делятся на свой делитель |

После чисел `box` можно написать `mirror` (отразить развёртку), `grow <a>` (раздуть коробку, не меняя развёртки), `g` (раздуть ещё на `deform` модели), `faces <буквы>` (только эти грани: `d`, `u`, `n`, `s`, `w`, `e` — низ, верх и стороны света), `texscale <su> <sv>` (для этой коробки размер текстуры умножается на эти числа). У `scale`, `grow` и `deform` вместо одного числа бывает три, по осям.

**Сценарий** стоит в модели между `anim` и `end` и заменяет сценарий скопированной модели. Каждый кадр он начинает с исходного положения частей.

| Запись | Что делает |
|---|---|
| `<часть>.<канал> = <выражение>`, а ещё `+=`, `-=`, `*=` | меняет часть. Каналы: `x`, `y`, `z` — место оси, `rx`, `ry`, `rz` — поворот, `sx`, `sy`, `sz` — размер, `visible` — видна ли (0 — нет). Часть называют последним именем или целым путём |
| `let <имя> = <выражение>` | своя переменная |
| `when <выражение>` … `else` … `end` | условие: «да» — всё, кроме нуля; `else` не обязателен |
| `use <имя>` | выполняет общий сценарий; он описан вне моделей между `script <имя>` и `end` |
| `inherit` | выполняет сценарий скопированной модели |
| `play <движение> at <секунды>` | движение на этой секунде; секунды — выражение |
| `play <движение> loop [<скорость>]` | движение идёт с появления моба |
| `play <движение> walk <скорость> <размах>` | движение в такт шагам, тем слабее, чем медленнее идёт моб |
| `play <движение> static` | начало движения |

В выражениях есть `+ - * / %`, сравнения, `&&`, `||`, `!`, скобки, `pi`, чтение `<часть>.<канал>` и функции `sin`, `cos`, `tan`, `abs`, `min`, `max`, `sqrt`, `floor`, `pow`, `clamp(x, от, до)`, `lerp(t, a, b)`, `rotlerp(t, a, b)` (по короткой дуге), `triangle(x, период)` (волна от -1 до 1), `if(условие, a, b)`, `rad(градусы)`. `sin` и `cos` берут значения из таблицы, как игра; точные — `exact_sin` и `exact_cos`.

Остальные имена — входы. Клиент даёт мобу `walk` (пройденный путь), `speed` (от 0 до 1), `age` (тики с долями), `yaw` и `pitch` (поворот головы относительно тела), `baby`, `in_water` и `riding`; остальное задаёт код мода. Вход, которого никто не задал, равен 0.

**Движение** описано вне моделей:

```text
motion <имя> <кадров> at <кадров в секунду> [loop]
  <часть> turn: <кадр> <значения> | <кадр> <значения> | …
end
```

`turn` — поворот в градусах, `shift` — сдвиг в единицах модели, здесь `y` смотрит вверх, `size` — во сколько раз меняется размер. Значение называет ось (`x22.5 z-7.5`), число без оси ставит все три, неназванные оси стоят в покое. Кадры идут по порядку. Между ними всё меняется равномерно; `~` после номера кадра (`8~`) делает подход к нему плавным, `~` после `turn`, `shift` или `size` — всю строку, а `=` после номера возвращает этому кадру равномерный подход. Значения прибавляются к положению части. С `loop` движение повторяется, без него останавливается на последнем кадре.

Свои имена важнее имён игры. Модели игры называются по мобам (`pig`, `cow`, `wolf`, детёныш — `pig_baby`), среди общих сценариев есть `look`, `quadruped` и `humanoid`, среди движений — `frog.croak` и `frog.walk`. Модель с ошибкой пропускается, а клиент пишет в лог файл, строку и причину.

### Сохранение и пределы

Мобы сохраняются со своим id, переменными, данными и выключенными целями; идущая анимация не сохраняется. Если убрать мод, мир откроется без его мобов, а в сохранении они останутся: с модом вернутся.

Новая версия мода действует и на мобов, которые уже есть в мире: размер, звуки, цели и атрибуты берутся из нового `mod.toml`, кроме атрибутов, изменённых у отдельного моба. Если сменить `id` вида, прежние мобы останутся только в сохранении. Выключенные `set_goals` цели сами не включаются, даже если мод больше не запускается: такой моб стоит на месте. Если новая версия больше не ведёт мобов сама, включите им цели в `appeared`.

Что не работает:

- Виды, похожие не на мобов: лодки, вагонетки, предметы, стойки для брони. Снаряды описывают отдельно, в `[[projectiles]]`.
- С `goals` или после `set_goals(false)` не выполняется и собственный шаг `like` (например, особые умения); пути, взгляд и прыжки работают.
- Детёныши от черепах, лягушек и нюхачей и превращения (зомби в утопленника) дают моба игры.
- `persistent` мобы всё равно считаются в лимите спавна.
- Громкость в настройках, дальность слежения, сон рядом с монстрами и меню верхового моба определяет `like`, а не `category`.
- Если `hurt` отказал в ударе не от игрока, отбрасывание от него остаётся.

Пример — `examples/snails`.

## Моды-данные

Если в папке мода есть `data/`, сервер загружает её как дата-пак поверх данных игры, в порядке загрузки модов. Правила как у дата-паков игры:

- файл более позднего пака заменяет такой же файл более раннего (мод может заменить рецепт игры, положив `data/minecraft/recipe/stick.json`);
- теги объединяются по всем пакам, а `"replace": true` отбрасывает то, что было ниже;
- в теге функций отсутствующий обязательный элемент ломает весь тег (ошибка в логе), а `{"id": "...", "required": false}` просто пропускается.

**Общие теги `c:`** Fabric и NeoForge — `#c:ingots/iron`, `#c:ores`, `#c:tools/wrench`, `#c:buckets/water` и остальные — уже есть: они лежат самым нижним паком, под паками модов. Рецепт мода на `#c:ingots/iron` крафтится железом без своего файла тега. Мод дополняет такой тег своим файлом `data/c/tags/...` (свои слитки — в `c:ingots/<металл>` и `c:ingots`), а `"replace": true` его заменяет. Состав каждого тега — объединение Fabric API и NeoForge для 26.3: что есть у одного из них, есть и здесь. Теги появляются, когда загружен хоть один мод с `data/` или с блоками, предметами, мобами; владелец сервера выключает их строкой `common-tags = false` в разделе `[mods]` файла `mcr-server.toml`.

Что подхватывается сейчас:

| Папка | Как используется |
|---|---|
| `recipe/` | верстак, печи, камнерез (вместе с тегами предметов из паков); рецепты типов из `[[recipe_types]]` — для `recipes.find` |
| `loot_table/` | лут блоков и мобов |
| `loot_modifiers/` (0.4.17) | добавки к чужому луту, см. ниже |
| `damage_type/` | свои типы урона, см. «Эффекты, зелья и атрибуты в `mod.toml`» |
| `function/*.mcfunction` | команда `/function`; теги `#minecraft:load` (один раз, на первом тике) и `#minecraft:tick` (каждый тик) выполняются с уровнем прав 2 без вывода, как в игре; пока игра остановлена `/tick freeze`, оба ждут |
| `tags/function/` | теги функций |
| `tags/item/`, `tags/block/` и теги других реестров | селекторы и предикаты команд, рецепты, механики предметов, фильтры и `registries` модов |
| `advancement/` | достижения: критерии, награды и объявления на сервере (`progress`), рецепты открываются наградами |
| `structure/*.nbt`, `worldgen/structure`, `structure_set`, `template_pool`, `processor_list` | свои структуры, см. ниже |
| `worldgen/` и другие реестры игры | заменяют или дополняют файлы игры до запуска сервера; изменённые записи реестров, которые знает клиент (биомы), уходят всем игрокам, и ванильным тоже |
| `dimension/`, `dimension_type/` (0.4.16) | новые измерения, см. ниже |
| `neoforge/biome_modifier/`, `forge/biome_modifier/` | `add_features` и `remove_features`: добавляют и убирают генерацию в существующих биомах (id, список, `#тег` или все), не заменяя файл биома; `add_spawns` и `remove_spawns`: то же со спавном мобов |

То же относится к дата-пакам мира. Теги блоков из паков видят и симуляция, и мобы. Всё, кроме рецептов, лута, функций и их тегов, читается один раз при запуске: если отключить пак командой `/datapack`, его биомы и теги останутся до перезапуска. Другие виды `biome_modifier` не работают, сервер пишет о них в лог. Наложения `overlays` из `pack.mcmeta` работают: папки, подходящие формату данных 26.3, ложатся поверх `data/`. Фильтр `filter` оттуда пока не поддерживается. Мод может состоять только из данных: тогда `entry` в манифесте не нужен (см. `examples/recipes-datapack`).

**Добавки к чужому луту** (0.4.17) меняют то, что дала любая таблица, не заменяя её файла, поэтому моды друг другу не мешают. Вид тот же, что в NeoForge. Список — `data/neoforge/loot_modifiers/global_loot_modifiers.json` (годится и `data/forge/`):

```json
{ "entries": ["alchemy:stray"] }
```

Сама добавка — `data/alchemy/loot_modifiers/stray.json`:

```json
{
  "type": "neoforge:add_table",
  "conditions": [{ "type": "neoforge:loot_table_id", "loot_table_id": "minecraft:entities/stray" }],
  "table": "alchemy:frost"
}
```

| Тип | Что делает |
|---|---|
| `neoforge:add_table` | добавляет к луту всё, что даст таблица `table` |
| `mcr:change_loot` | `items` — какие стаки менять (предикат предмета, без него — все); `modifier` — функция лута над ними (`{"type": "set_count", "count": 2}`) или `"remove": true` — убрать их; `table` — что добавить, id или сама таблица. «Вместо говядины — баранина» — это `items`, `remove` и `table` вместе |

`conditions` — условия таблиц лута игры и `neoforge:loot_table_id`; без условий добавка действует на каждую таблицу. Добавки идут по порядку списка, и следующая видит сделанное предыдущей; на таблицы, которые вложены в другие или добавлены добавкой, они отдельно не действуют. Списки разных модов складываются, `"replace": true` отбрасывает то, что было ниже. Каталог показывает такие источники предметов. Типов с кодом других модов нет: сервер пишет о них в лог и пропускает.

**Свои структуры** создаются из тех же файлов, что в дата-паке игры: шаблоны `.nbt`, пулы, процессоры, набор с размещением. Подходят и шаблоны, сохранённые старыми версиями игры: их блоки и предметы обновляются при запуске. Почему структура не появится (нет тега биомов, неизвестный тип), сказано в логе сервера, а `/locate structure <id>` и `/place structure <id>` помогают проверить. Не работают:

- блоки, которых нет ни в игре, ни в модах сервера: на их месте воздух;
- типы структур, размещений и процессоров, написанные на Java для другой игры. Типы игры (`jigsaw` и остальные; `random_spread`, `concentric_rings`, `dimension_origin`) есть все, а свою структуру или свой процессор мод пишет кодом, как сказано ниже. Процессор незнакомого типа с пространством имён (`othermod:moss`) пропускается, без него — структура не грузится, как в игре;
- `size` больше 20 и `max_distance_from_center` больше 128, как и в игре.

Структуры стоят и в своих измерениях модов (см. «Своё измерение»): в `flat` — те наборы, что пускает `structure_overrides` (без него — все), в `noise` — все, по биомам, как в обычном мире. Биом плоского измерения один, и структура встаёт там, только если он есть в её `biomes`; рельеф под структурами плоского мира не подгоняется (`terrain_adaptation` там ничего не делает).

Новые структуры появляются только в новых чанках. На дальнем рельефе видны наборы `random_spread` со `spacing` не меньше 8.

**Структуры и процессоры кодом** (0.4.67). Мир строится на потоках генерации, которые не могут звать мод. Поэтому генератор только отмечает в каждом чанке, что там должен построить мод, а сервер зовёт мод, когда чанк загрузится, и ставит блоки, которые тот вернул. Чанки, которые появились, пока мод не работал, остаются без его структур. Код мода — это `structure-handler`, в SDK — `impl Structures` и `run!(MyMod, structures)`.

Своя структура — файл `worldgen/structure/<имя>.json` с типом `mcr:code`, и набор (`structure_set`) с размещением, как у любой структуры:

```json
{
  "type": "mcr:code",
  "builder": "skylands:shrine",
  "biomes": "#skylands:has_shrine",
  "step": "surface_structures",
  "size": [7, 6, 7],
  "height": 100,
  "floor": "minecraft:smooth_quartz",
  "pillars": "minecraft:glowstone",
  "roof": "minecraft:cherry_slab[type=bottom]"
}
```

- `builder` — `<мод>:<имя>`: мод с таким id строит её, а имя он видит, чтобы различать свои структуры.
- `size` — ширина (x), высота и глубина (z) коробки, по горизонтали не больше 128.
- `height` — `"surface"` (по умолчанию: верх земли или воды в середине коробки), `"ocean_floor"` (дно под водой) или число — высота низа коробки; `offset` прибавляется к ней.
- `turns` — `false` запрещает поворот; по умолчанию коробка повёрнута на случайную четверть.
- `biomes`, `step`, `spawn_overrides` и `terrain_adaptation` — как у структур игры. Остальные поля мод читает сам: ему приходит весь файл. Святилище `skylands` так берёт блоки пола, столбов и крыши.

Коробка стоит в углу чанка, с которого начинается структура. Сервер зовёт `build` для каждого чанка, в который она заходит. Мод возвращает блоки в координатах коробки до поворота, от 0 до `size - 1`, текстом, как для `world.set-block` (`minecraft:chest[facing=south]{LootTable:"..."}` или блок мода). Сервер сам поворачивает их вместе с их `facing`, `axis` и другими свойствами и ставит только те, что попали в этот чанк. Соседей блоки не трогают, как при генерации. `seed` одинаков во всех чанках одной структуры и разный у разных: всё случайное надо брать из него, иначе части не сойдутся. Пример — святилища `examples/skylands`.

Свой процессор — запись `{"processor_type": "mcr:code", "processor": "<мод>:<имя>", ...}` в списке процессоров шаблона. Процессоры игры из того же списка срабатывают при генерации, и шаблон ставится как обычно. Затем, когда чанк загрузится, мод получает в `process` блоки шаблона в этом чанке: место в мире, состояние шаблона до поворота и то, что стояло в мире раньше. На каждый блок он отвечает: другой блок (до поворота), то же состояние (оставить) или `none` (вернуть то, что было в мире). Поэтому свои процессоры работают после всех процессоров игры списка, где бы ни стояли в нём; несколько своих идут по порядку, и следующий видит ответы предыдущего. У блока, который мод заменил, данные шаблона (сундук с добычей) пропадают.

**Своё измерение** (0.4.16) — файл `data/<мод>/dimension/<имя>.json` в формате игры:

```json
{
  "type": "factory:cellar",
  "generator": {
    "type": "minecraft:flat",
    "settings": { "biome": "factory:cellar", "layers": [{ "block": "minecraft:stone", "height": 64 }] }
  }
}
```

Работают три генератора игры, и чанки они делают так же, как в игре, и свой генератор кода:

- `minecraft:flat` — слои блоков в одном биоме, как плоский мир: `features` и `lakes` включают украшения биома и озёра лавы, `structure_overrides` — структуры (наборы структур по id или тегу).
- `minecraft:debug` — сетка всех состояний блоков, как отладочный мир.
- `minecraft:noise` (0.4.19) — генератор самой игры: рельеф по настройкам шума (`settings` — id из `worldgen/noise_settings`, игры или своего пака, или сами настройки), биомы по `biome_source` (`fixed`, `checkerboard`, `multi_noise`, `the_end`), с пещерами, украшениями и структурами своих биомов:

```json
{
  "type": "skylands:skylands",
  "generator": {
    "type": "minecraft:noise",
    "settings": "minecraft:floating_islands",
    "biome_source": { "type": "minecraft:fixed", "biome": "minecraft:cherry_grove" }
  }
}
```

- `mcr:code` (0.4.69, нашего, в игре его нет) — блоки каждого чанка делает код мода. В файле — `generator` (`<мод>:<имя>`: какой мод отвечает и что он строит), `blocks` — все блоки, которые код будет ставить (от 1 до 4096, текстом `"minecraft:oak_slab[type=top]"` или объектом игры `{"Name": ..., "Properties": {...}}`), и, как у `minecraft:flat`, `biome` (один на всё измерение, без него или незнакомый — `minecraft:plains`), `features` (украшения биома: деревья, трава, руды, а у биомов игры и озёра лавы) и `structure_overrides`; `lakes` плоского мира здесь не читается. `sea_level` — уровень моря, 63 без него: ниже него пещеры заливает вода, а ниже −54 — лава, как в мире без водоносных слоёв. С 0.4.70 есть ещё три поля:
  - `biome_source` — источник биомов вместо одного `biome`, любой из игры (`minecraft:fixed`, `minecraft:checkerboard`, `minecraft:multi_noise` со списком или `preset`, `minecraft:the_end`) или свой, `mcr:code` (ниже). Украшения тогда у каждого биома свои.
  - `climate` — id настроек шума (`minecraft:overworld`, `minecraft:nether` или свои из пака), климат которых читают `minecraft:multi_noise` и `minecraft:the_end`. Без него климат везде нулевой, и `multi_noise` везде выбирает одно и то же.
  - `carvers` — `true`: пещеры и каньоны биомов (`carvers` в их файлах) режут землю кода по тем же правилам, что в обычном мире. Без него пещер нет.

  Остальные поля мод читает сам: ему приходит весь объект генератора.

```json
{
  "type": "skylands:skylands",
  "generator": {
    "type": "mcr:code",
    "generator": "skylands:terraces",
    "blocks": ["minecraft:bedrock", "minecraft:stone", "minecraft:dirt", "minecraft:grass_block[snowy=false]", "minecraft:water"],
    "biome_source": {
      "type": "mcr:code",
      "generator": "skylands:heights",
      "biomes": ["minecraft:river", "minecraft:plains", "skylands:hollows"],
      "step": 4, "lakes": 62, "high": 80
    },
    "features": true,
    "carvers": true,
    "sea_level": 0,
    "lakes": 62,
    "step": 4
  }
}
```

  Мод экспортирует `generator-handler` (мир `generator-mod`, на SDK — `run!(MyMod, generators)` и трейт `Generators`). Сервер зовёт `fill` для каждого нового чанка: в запросе `generator`, весь объект генератора текстом (`settings`), измерение, зерно мира, чанк, нижний `y` и высота измерения. Ответ — 256 столбцов, сначала по `x`, потом по `z` (`z * 16 + x`); столбец — ряды снизу вверх, каждый ряд — `место << 16 | сколько`, где место — номер блока в `blocks` (0 — первый). Номер дальше списка — воздух (в SDK — `Column::AIR`), выше измерения ничего не ставится, недостающий столбец — воздух. В SDK столбец собирает `Column`: `Column::new().put(0, 1).put(1, 60).skip(3).runs()`.

  Мир делается на своих потоках, поэтому код идёт не в том экземпляре мода, что живёт в игре: у каждого потока генерации свой экземпляр, без `init`, и значения мода (`self`) там нет — в SDK `fill` статическая функция. Любой вызов игры (`world`, `storage`, лог) там останавливает вызов. Всё случайное — из зерна и места чанка: один и тот же запрос должен давать тот же чанк, ведь его могут попросить снова (структуры смотрят на рельеф вокруг себя). На вызов — то же топливо и память, что у других вызовов. Если мод упал, не ответил или его нет, чанк остаётся воздухом, а сервер один раз пишет об этом в лог; упавший экземпляр следующий чанк начинает заново. Деревья, трава и структуры встают на землю, которую сделал код, как на плоском мире. Пример — измерение `skylands:terraces` в `examples/skylands`: туда можно попасть командой `/execute in skylands:terraces run tp @s ~ 120 ~`. Его `sea_level` — 0, чтобы пещеры не заливало водой; свои озёра код наливает до `lakes`.

  **Биомы кода** (0.4.70) — источник биомов `{"type": "mcr:code", "generator": "<мод>:<имя>", "biomes": [...]}`: места биомов выбирает код мода. Его можно поставить в `biome_source` и генератора `mcr:code`, и генератора `minecraft:noise`. `biomes` — от 1 до 256 id биомов игры или пака; биом, которого нет, — ошибка измерения. Мод экспортирует `biome-handler` (мир `biome-mod`, вместе с генератором — `generator-and-biome-mod`; на SDK — `run!(MyMod, biomes)` и трейт `Biomes`). Сервер зовёт `biomes` для чанка: в запросе (`biome-request`) `generator` и весь объект источника текстом (`settings`), измерение, зерно мира, чанк, нижний `y` и высота. Ответ — по одному номеру в `biomes` на клетку 4 × 4 × 4 блока: сначала 4 по `x`, потом 4 по `z`, потом слои по `y` снизу вверх (`height / 4` слоёв). Номер дальше списка и клетки, которых в ответе нет, — первый биом; если мод упал или его нет, всё измерение — первый биом, а сервер один раз пишет об этом в лог. Код идёт так же, как `fill`: на потоках генерации, без `init` и значения мода, тот же запрос должен давать те же биомы. По биомам кода выбираются украшения, пещеры, структуры (их `biomes`), мобы, которые появляются сами, и `/locate biome`; клиент получает их с чанками, как любые биомы.

  **Пещеры кода** (0.4.74) — вырезатель `{"type": "mcr:code", "carver": "<мод>:<имя>", "probability": 0.03}` в `data/<мод>/worldgen/carver/<имя>.json`: какие блоки вырезать, решает код мода. Биомы, свои или игры, называют его в `carvers`, как пещеры игры, и он работает в любом измерении, где режут пещеры: в верхнем мире и измерениях `minecraft:noise`, в измерениях `mcr:code` с `"carvers": true`. `carver` — какой мод отвечает и что он режет; `probability` (от 0 до 1) — обязательно; `y` и остальных полей игры у него нет, свои поля мод читает сам. Стартует он, как вырезатели игры: каждый чанк в восьми чанках от того, что режется, если его биом (клетка угла чанка на `y` 0) называет вырезатель, начинает его с вероятностью `probability`. Мод экспортирует `carver-handler` (мир `carver-mod`, с генератором и биомами — `generator-biome-and-carver-mod`; на SDK — `run!(MyMod, carvers)` и трейт `Carvers`). Сервер зовёт `carve` один раз на чанк и вырезатель, если тот стартовал хоть где-то рядом: в запросе (`carve-request`) `carver`, весь файл вырезателя текстом (`settings`), измерение, зерно мира, чанк, нижний `y`, который можно резать, и сколько блоков вверх от него (самый нижний блок измерения и семь верхних не режутся никогда), и `starts` — все старты рядом, сам чанк среди них, если и он стартовал. У старта чанк и `seed` — число, которым игра засевает свой `WorldgenRandom` (`LegacyRandomSource`) на этом старте: `setLargeFeatureSeed` зерна мира плюс места вырезателя в списке `carvers` биома; первый `nextFloat` от него и решил, что старт есть. Ответ — 256 столбцов, сначала по `x`, потом по `z` (`z * 16 + x`); столбец — ряды снизу вверх, `вырезать << 16 | сколько`: ряд с `вырезать` не 0 вырезается, с 0 остаётся. Недостающий столбец и всё выше последнего ряда остаётся. В SDK ответ собирает `Cuts`: `Cuts::new(&request)`, `cut(x, y, z)` (`x` и `z` от 0 до 15 в чанке, `y` настоящий), `runs()`. Вырезанное становится тем же, чем пещеры игры: воздухом, водой или лавой водоносных слоёв и моря измерения, трава над пещерой — как у игры; блоки, которых пещеры не режут (коренная порода и подобные), остаются. Код идёт так же, как `fill`: на потоках генерации, без `init` и значения мода, тот же запрос должен давать те же блоки. Если мод упал или его нет, вырезатель ничего не режет, а сервер один раз пишет об этом в лог. Пример — галереи `skylands:galleries` в `examples/skylands`: на высоких террасах, в своём биоме `skylands:hollows`, через середину каждого стартового чанка идут две прямые галереи, вдоль `x` и вдоль `z`.

Тип измерения (`dimension_type/<имя>.json`) и биомы — обычные файлы того же пака. Из типа берутся высота (`min_y`, `height`, `logical_height`), `has_skylight`, `has_ceiling`, `coordinate_scale`, пределы света для монстров, `default_clock`, `has_ender_dragon_fight` (свой бой с драконом, как в Крае: арена, полоса босса, возрождение кристаллами) и атрибуты: небо, туман и облака (`minecraft:visual/sky_color`, `fog_color`, `cloud_color`, `cloud_height`), игровые атрибуты окружения (`minecraft:gameplay/*`: выкипает ли вода, быстрая ли лава, `piglins_zombify`, `bed_rule`, `respawn_anchor_works`, `can_start_raid`, `sky_light_level` и другие) и таймлайны из `timelines` (свои файлы `timeline/<имя>.json` и теги `tags/timeline`), которые идут по часам мира. Биомы пака могут менять атрибуты, которые зависят от места. Измерение, в файле которого ошибка, пропускается с предупреждением в логе. Команды (`/execute in skylands:skylands`, `/tp`) и `world::dimensions()` знают его сразу, а создаётся оно, когда туда кто-то попал или мод держит там чанк. Граница мира и `/forceload` в нём не сохраняются, дальнего рельефа нет.

**Порталы** (0.4.19) — рамка из блоков, которая, если её зажечь, заполняется блоком портала мода и переносит в другое измерение:

```toml
[[blocks]]
id = "skylands_portal"
like = "minecraft:nether_portal"   # блок, которым заполняется рамка

[[portals]]
block = "skylands_portal"
frame = ["minecraft:glowstone"]    # 1–16 блоков, из которых можно строить рамку
light = "minecraft:feather"        # чем зажигать, или "fire" — как портал в Незер
to = "skylands"                    # куда ведёт
# from = "minecraft:the_nether"    # откуда; по умолчанию верхний мир
```

Всё остальное — как у портала в Незер: проём от 2 × 3 до 21 × 21 без углов, ожидание 4 секунды (в творческом — сразу), точка на той стороне по `coordinate_scale` обоих измерений, поиск портала того же мода в 128 блоках, а если его нет — новая рамка из первого блока `frame` с уступом. Из `to` портал ведёт в `from`, из любого другого измерения — в `to`. Ведро, которым зажигают, становится пустым, инструмент теряет прочность, остальное тратится. Если сломать рамку, портал гаснет. Мобы, предметы и транспорт проходят тоже.

## Песочница и лимиты

- Нет файлов, сети, переменных окружения и аргументов: WASI выдаётся пустым. Всё общение с миром — через API.
- Один вызов мода может выполнить не больше 200 млн инструкций (топливо wasmtime), память экземпляра — не больше 64 МиБ.
- За один тик мод может потратить до 1 млрд инструкций; дальше его вызовы в этом тике пропускаются (события проходят без него, команды отвечают «занят»), в лог пишется предупреждение.
- Хранилище — до 16 МиБ на мод, ключ — до 256 байт; не больше 10 000 ожидающих задач. Мод 0.4 может обратиться к игре не больше 100 000 раз за вызов, каждое обращение считается за 1000 инструкций в бюджете тика; у модов до 0.4 — не больше 10 000 изменений за вызов.
- Данные мода у одной сущности — до 64 КиБ; переменных и анимаций у моба — до 32. Файл `.mdl` — до 256 КиБ, строка в нём — до 512 байт, в модели до 4096 коробок, у мода до 256 моделей.
- Слои `scene` — 64 на мод, вместе до 262 144 чисел. Картинки `textures` — до 512×512, до 256 штук и 1 048 576 пикселей на мод. Карта `view::land_map` — до 65 536 столбцов. В подсказку мод добавляет до 32 строк.
- `overlays` — до 64 слоёв шкал, 16 рядов подсказки и 16 строк F3 на мод; шагов у значка и условий — до 16.
- `lenses` — до 8 линз на мод; все линзы вместе приближают не больше чем в 500 раз.
- `maps` — до 8 карт в окнах и 4096 меток на мод, у метки до 16 мест; вокруг миникарты до 8 строк и 8 колец рамки.
- Слой `gui` — до 65 536 чисел и 1 МиБ текста, полей ввода — до 32. Раскладка `menus::arrange` — до 128 слотов.
- Ловушка (паника в Rust, `unreachable`), исчерпание топлива или нарушение лимита отключает мод до перезапуска сервера или `/mods reload`, а на клиенте — до нового входа в мир или выхода из списка «Моды»: в логе `mod <id> disabled: <причина>`, в `/mods` — красная строка. Перед этим SDK пишет в лог слова самой паники: `panicked at src/lib.rs:36:49: …`. Игра продолжает работать.
- Строки, которые мод передаёт в команды (предметы, блоки, сущности), проверяются: пробелы и переводы строк запрещены, игроки задаются только UUID.

## Версии API

- Пакет WIT версионируется по semver: `mcr:api@0.4.0`. В манифесте `api = "^0.4"` значит «работает с 0.4.x». Подходит любое требование, совпадающее с одной из версий, которые движок поддерживает (сейчас 0.1.0, 0.2.0, 0.3.0 и 0.4.75). 0.4.1 добавила `like` в `mod.toml`, 0.4.2 — `[[machines]]`, `[[recipe_types]]`, интерфейсы `machines` и `recipes` и мир `machine-mod`, 0.4.3 — `[[entities]]`, интерфейсы `mobs` и `mob-handler` и миры `mob-mod` и `machine-and-mob-mod`, 0.4.5 — `[machines.look]`, `[[settings]]`, интерфейсы `settings`, `view`, `textures` и `scene`, обработчики `settings-handler` и `tooltip-handler` и чтение мира на клиенте, 0.4.6 — интерфейсы `catalog`, `gui`, `menus` и `files`, обработчик `gui-handler`, мир `client-mod` и `recipes` у `[[machines]]`, 0.4.7 — `details` и `views` в `catalog` и файлы `assets/<namespace>/catalog`, 0.4.8 — `use`, `charge`, `inventory` и `carried` у `[[items]]`, `[[equipment_slots]]`, интерфейсы `items` и `happenings`, обработчики `item-handler` и `happening-handler` и миры `item-mod` и `happening-mod`, 0.4.9 — обработчик `slot-handler` и мир `slot-mod`, 0.4.10 — интерфейсы `food` и `overlays`, 0.4.11 — интерфейс `schematics`, обработчики `schematic-handler` и `input-handler` и мир `schematic-mod`, 0.4.12 — интерфейс `lenses`, 0.4.13 — порты машин, `[[fluids]]`, `[[pipes]]`, стороны по `facing` и интерфейс `networks`, 0.4.14 — интерфейс `maps`, обработчик `map-handler`, мир `map-mod`, операция 16 у `gui::draw` и `gui::open_chat`, 0.4.15 — вид карт с картинками, точки с лучами маяка, автокарта и другие функции `maps`, операция 17 у `gui::draw`, 0.4.16 — `turns`, `checker`, `joins`, `buds`, `push` и `light_signal` у `[[blocks]]`, `intrinsic` у `[[items]]`, `bar` и `stacks` у заряда, `lid` и `charge` у `[[machines]]`, картинки и кнопки-переключатели в меню машин, модели блоков, жидкости и условия в `[machines.look]`, машины движка (`runs`), кабели с частями (`bus`, `part`), терминал в меню машин и предметов (`terminal`), свой предел заряда у стака, слоты `shown` и `config`, меню без инвентаря (`alone`), числа `{имя~}` и измерения модов, 0.4.17 — `[[effects]]`, `[[potions]]`, `[[attributes]]`, интерфейс `effects`, обработчик `effect-handler`, мир `effect-mod` и `loot_modifiers`, 0.4.18 — `[[projectiles]]`, `[[particles]]`, цель `shoot` у `[[entities]]`, интерфейс `projectiles`, мир `projectile-mod` и свои частицы у `[[effects]]`, 0.4.19 — `[[portals]]`, `flows` у `[[fluids]]`, генератор `minecraft:noise` в измерениях модов и `world::force_chunk`, 0.4.20 — `[items.worn]`, `[[player_layers]]`, `acts_as` у `[[equipment_slots]]` и `game::show_layer` с `game::player_layers`, 0.4.21 — `overlays::set_bars`, `overlays::set_amount`, шкалы `armor` и `air` у слоёв и новые числа и условия `overlays`, 0.4.22 — `seat` у `[[blocks]]`, интерфейс `riding` и мир `riding-mod`, 0.4.23 — лодки и вагонетки в `like` у `[[entities]]`, 0.4.24 — `keep` у `[[machines]]` и `bucket` с `out` у их слотов, 0.4.25 — `steered` у `[[entities]]`, 0.4.26 — стороны труб (`runs = "pipe_side"`), 0.4.27 — `[machines.faces]` и `redstone` у `[[machines]]`, 0.4.28 — `bottle` у `[[fluids]]`, бутылки, котлы и раздатчики у машин, 0.4.29 — `[machines.structure]`, 0.4.30 — жидкости в рецептах, `recipes::find_with_fluids` и `catalog::recipe_fluids`, 0.4.31 — `charges`, `drains` и `rate` у слотов машин, 0.4.32 — `machines::place`, `machines::use-on` и `machines::dig`, 0.4.33 — `machines::strike`, `machines::pick-up` и `machines::pick-up-experience`, 0.4.34 — `side` у труб энергии и жидкостей, 0.4.35 — `eject` у портов в режимах граней, 0.4.36 — `whole` у `[machines.look]`, 0.4.37 — `volume` у `[machines.structure]`, 0.4.38 — `shows` и `pace` у `[[pipes]]`, 0.4.39 — мир `login-mod`, обработчик `login-handler`, интерфейсы `logins` и `database`, 0.4.40 — `[machines.working]`, 0.4.41 — `[machines.signal]`, `[machines.comparator]` и `[[machines.probe]]`, 0.4.42 — гаечный ключ (`c:tools/wrench`) и `wrench` у `[[machines]]`, 0.4.43 — карта настроек (`mcr:settings_cards`) и `settings` у `[[machines]]`, 0.4.44 — `[[machines.upgrades]]`, 0.4.45 — `colors` у `[[pipes]]`, 0.4.46 — `[machines.process]`, 0.4.47 — `[machines.drawer]`, 0.4.48 — `loads_chunks` у `[[machines]]`, 0.4.49 — `[machines.generator]` и свойство `lit` у машин с `process`, 0.4.50 — `[items.fluid]`, `items::fluid`, `items::set_fluid` и порты жидкости у `charges` и `drains` слотов, 0.4.51 — отделения, `lock` и `void` у `[machines.drawer]`, 0.4.52 — `[[machines.menu.recipes]]` и `gui::recipe_areas`, 0.4.53 — предмет с `[items.fluid]` в руке как ведро в мире и у машин, 0.4.54 — `homing` у `[[projectiles]]` и `projectiles::home_on`, 0.4.55 — параметры `color` и `scale` у своих частиц и частицы с параметрами в `trail` и `hit_particles`, 0.4.56 — `[effects.screen]` и `effects::ward`, 0.4.57 — клавиша меню «Экипировка», чары для любого слота в слотах экипировки без `acts_as` и запреты `effects::ward` в сохранении, 0.4.58 — `overlays::set_placed_bars` и слои на шкале `experience`, 0.4.59 — предметы и блоки `scene` сквозь стены, 0.4.60 — `menus::picture_slots` и `menus::set_picture`, 0.4.61 — `lifetime`, `gravity`, `friction`, `alpha`, `spin` и `to_color` в параметрах своих частиц, 0.4.62 — флаг 2 у областей `gui::draw`, `gui::drop_targets`, `gui::drop_stack` и `menus::opened_at`, 0.4.63 — цель `code` у `[[entities]]`, `mobs::want_goal` и `mobs::running_goals`, 0.4.64 — `drive` у транспорта, 0.4.66 — `catalog::colors`, свой вид типов и рецептов в каталогах (`catalog::set_kind_look`, `catalog::set_recipe_look` и соседние), 0.4.67 — структуры и процессоры `mcr:code`, обработчик `structure-handler` и мир `structure-mod`, 0.4.68 — вещи: `like = "minecraft:interaction"` у `[[entities]]`, 0.4.69 — генератор измерений `mcr:code`, обработчик `generator-handler` и мир `generator-mod`, наклон транспорта с `drive` и `lean`, шкалы `locator` и `jump` у слоёв, `behaviors` у `[[entities]]`, 0.4.70 — `biome_source`, `climate` и `carvers` у генератора `mcr:code`, источник биомов `mcr:code`, обработчик `biome-handler`, миры `biome-mod` и `generator-and-biome-mod`, `[[game_mobs]]`, 0.4.71 — `shader` у `[effects.screen]`, 0.4.72 — `remove` у `[[game_mobs]]` и `mobs::goals`, 0.4.73 — `mobs::remove_goal`, 0.4.74 — вырезатель `mcr:code`, обработчик `carver-handler` и миры `carver-mod` и `generator-biome-and-carver-mod`, 0.4.75 — `food::change_value` и `food::value_for`. Пакет WIT остался `mcr:api@0.4.0`, поэтому моды, собранные для 0.4, работают без переходника; мод, которому нужно новое, пишет версию, где оно появилось: `api = "^0.4.17"`. Версий 0.4.4 и 0.4.65 не было.
- Движок узнаёт версию по экспорту компонента (`mcr:api/handler@0.4.0`, `@0.3.0`, `@0.2.0` или `@0.1.0`). Моды API 0.3 и 0.2 (`wit/v0.3/api.wit`, `v0.2/api.wit`) получают события своей версии и не видят новых; их `set-block`, `spawn-entity` и данные блоков относятся к верхнему миру. Моды API 0.1 (`wit/v0.1/api.wit`) работают через адаптер: получают `server-tick`, `block-broken` и свои команды (`register-command` даёт команду с хвостом аргументов `args`), их хранилище — то же хранилище движка.
- Новые функции добавляются в младших версиях и в исправлениях (0.4.2, 0.4.3, 0.4.5, 0.4.6, 0.4.7, 0.4.8, 0.4.9, 0.4.10, 0.4.11, 0.4.12, 0.4.13, 0.4.14, 0.4.15, 0.4.16, 0.4.17, 0.4.18, 0.4.19); ломающие изменения меняют версию пакета, а старая версия продолжает работать через адаптер.

## Клиентские моды

Клиент загружает моды с `environment = "client"` или `"both"` из своей папки `mods`, пишет их список в лог и запускает компоненты вместе с игровой сессией. Им приходит `Tick` (тики клиента, если мод подписан), `hud::set_text` показывает строку на экране, а в API 0.3 — ещё слой HUD (`hud::draw`), привязки клавиш (`keys::register`, событие `key-pressed`), экраны (`screens::open`, событие `screen-action`), строки чата (`chat-received`, можно скрыть), `connected` и `disconnected` и канал к серверной половине мода (`channel::to-server`, событие `channel-message`). С API 0.4.5 мод клиента ещё читает мир, рисует в нём и дополняет подсказки предметов, с 0.4.6 рисует поверх меню и раскладывает в них предметы, с 0.4.10 добавляет значки на шкалы здоровья и голода, с 0.4.11 получает клавиши и мышь в мире и работает со схемами построек, с 0.4.12 приближает мир, а с 0.4.14 показывает карты; об этом ниже. Клавишу мода игрок может назначить и на кнопку мыши: `key-pressed` придёт и от неё.

Кнопка «Моды» на титульном экране и в настройках (туда можно попасть и из мира) открывает список модов: имя, версия, описание, путь к конфигу, «Настройки...» у модов с `[[settings]]` и включение или выключение (`config/mcr-mods.toml`). Из мира это действует сразу после выхода из списка, см. «Перезагрузка во время игры». Моды, которые не загрузились, стоят первыми, с причиной. Мод, чей код не запустился, отличить в списке нельзя: причина в логе.

Моды с `environment = "server"` тоже в списке, с пометкой «серверный»: встроенный сервер одиночной игры берёт их из той же папки `mods`. Выключенный мод для него как неустановленный: мод, которому он нужен, не загрузится, а его блоки и предметы ведут себя так, будто папку мода убрали. На чужом сервере эти моды не работают, там свой набор.

Моды, которые поставляются с игрой, лежат рядом с exe в `bundled-mods`, и при запуске с окном клиент кладёт их в `mods` — дальше это обычные моды. Что положено, записано в `config/mcr-shipped-mods.toml`. Новая версия игры обновляет их файлы; если игрок изменил хоть один из них или мод с таким id у него свой, всё остаётся как есть. Мод из тысяч мелких файлов приходит одним файлом (`packed/<id>.mcrmod` там же). Applied Energistics 2 приходит выключенным: с ним меняется сама игра, а ванильные клиенты не войдут в открытый мир. Включается он на экране модов. Удалённый мод сам не возвращается: чтобы вернуть, скопируйте его папку из `bundled-mods` или удалите его раздел из `mcr-shipped-mods.toml`. «Атлас» заменён модом JourneyMap: клиент убирает его, а точки и то, был ли он выключен, передаёт новому моду. Если файлы «Атласа» изменены игроком, он остаётся, и JourneyMap рядом не появляется, пока его не удалят.

Скомпилированный код модов клиент хранит в `config/.compiled-mods`, поэтому со второго запуска мод стартует быстро; папку можно удалить.

Ресурсы (`assets/`) включённых модов клиент читает при запуске, поэтому текстуры и переводы клиентского мода видны и без сервера, даже на титульном экране. Они лежат под ресурсами модов сервера и под паками игрока, вместе до 64 МиБ. После включения или выключения мода с `assets/` ресурсы перечитываются при выходе из списка.

### Моды с сервера

Наш сервер предлагает клиенту моды из своей папки, которые работают на клиенте: с кодом и `environment = "both"` или `"client"`, клиентские с одними `assets/` и зависимости тех и других. Автору мода ничего делать не нужно. Владелец сервера выключает это строкой `offer-mods=false` в `server.properties`; подробности — в `SERVER.md`, который приходит с игрой, раздел «Моды для игроков».

- Мод, который у игрока уже есть (тот же id и версия или тот же файл в `mods`), не нужен. Об остальных клиент спрашивает: имя, версия, размер и хосты из `permissions.network`; ответы — «Скачать и войти», «Войти без модов», «Отмена».
- Согласие запоминается по SHA-256 файла (`server-mods/approved.txt` в папке игры): об этом файле больше не спросят ни на каком сервере, о новой версии — спросят. «Войти без модов» не запоминается.
- Файл должен совпасть с предложением: размер, SHA-256, а в `mod.toml` — id, версия, имя и хосты. Иначе мод не запускается, и об этом пишется в чат.
- Моды лежат распакованными в `server-mods/<SHA-256>` и работают только на этом сервере, вместе с модами игрока. Если id тот же, а версия другая, работает мод сервера, а мод игрока ждёт выхода; ждут и моды игрока, которым новая версия не подходит. Моды, которыми 30 дней не пользовались, удаляются.
- Конфиг и файлы такого мода — в `server-mods/config/server-<адрес>`, у каждого сервера свои: настроек мода игрока с тем же id он не видит.
- Во время игры на сервере экран «Моды» показывает и его моды, с пометкой «с сервера» в заголовке. Их можно выключить и настроить; выключенные записываются в `settings.toml` папки конфигов этого сервера и не запускаются со следующего входа на него, как и моды, которым они нужны. Мод игрока с тем же id и тогда ждёт выхода.
- Мир одиночной игры, открытый для сети («Открыть для сети»), с этого момента предлагает моды из `mods` своего игрока тем, кто к нему входит, по тем же правилам. Моды, которые игрок выключил на экране «Моды», и то, чему они нужны, не предлагаются.

Мод `both` предлагается, даже если его код на клиенте ничего не делает; если клиенту он не нужен, ставьте `environment = "server"`.

### Что клиент знает о мире

Запросы `game`, `world`, `entities`, `inventory` и `registries` на клиенте отвечают тем, что он получил от сервера. Изменить мир они не могут: это делает серверная половина мода, просят её по каналу.

- Мир — только измерение игрока и загруженные вокруг него чанки. `block_data` — то, что сервер прислал о блок-сущности: содержимого сундуков там нет, и `inventory` контейнеров на клиенте не видит.
- Сущности — те, что сейчас отслеживаются, `game::players()` — сам игрок и игроки среди них. У других игроков нет сытости, уровня, прав и выбранного слота (приходят 20, 0, 0 и 0), а режим — только «наблюдатель» или «выживание».
- Слоты — свой инвентарь целиком, с компонентами; у остальных — руки и броня, только id и количество.
- Теги и реестры предметов, блоков и других встроенных видов берутся из данных игры клиента, вместе с модами сервера (`like`); биомы и другие реестры, которые сервер присылает при входе, — от него.
- `world::play_sound` и `spawn_particles` слышит и видит только этот игрок. Из параметров частиц действуют `color`, `from_color`, `to_color`, `scale`, `power`, `roll`, `delay` и `block_state`.

### `view` — что видит игрок

| Функция | Что делает |
|---|---|
| `own_player()` | сам игрок; `None`, пока мира нет |
| `get_camera()` | место, поворот и поле зрения камеры, первое ли лицо |
| `looked_at()` | блок или сущность под прицелом, докуда достаёт рука |
| `land_map(x, z, width, depth, below)` | карта сверху: для каждого столбца цвет верхнего блока, как на картах игры, его высота и глубина воды или лавы над дном. С `below` поиск начинается под этой высотой — так рисуют карту пещеры |

### `textures` — свои картинки

`put(name, width, height, &pixels)` создаёт или заменяет картинку, `update` меняет её часть, `remove` убирает. Пиксели — `0xAARRGGBB`, строками сверху. Картинка `map` мода `scout` зовётся `scout:map`; она важнее файла с таким именем и пропадает, когда игрок выходит из мира. Меняйте содержимое, а не размер: место от картинок разного размера используется снова только для таких же.

### `scene` — рисование в мире

`draw(layer, dimension, origin, &ops, text)` заменяет один из 64 слоёв мода. Нарисованное остаётся, пока мод не нарисует в этом слое другое (пустой список очищает его) или игрок не выйдет из мира, поэтому вызывать `draw` каждый тик не нужно.

`ops` — операции подряд: номер и его числа. Место — три числа, биты `f32` в блоках от `origin` (возьмите `origin` рядом); размеры — тоже `f32`. Строки лежат в `text`, в операции — номер первого байта и длина. Цвета — `0xAARRGGBB`. Готовый построитель таких списков — `Drawing` в SDK.

| № | Что | Числа | Флаги |
|---|---|---|---|
| 1 | линия | начало, конец, цвет, толщина в пикселях, флаги | 1 |
| 2 | рёбра коробки | нижний угол, верхний угол, цвет, толщина, флаги | 1 |
| 3 | коробка | нижний угол, верхний угол, цвет, флаги | 1, 2 |
| 4 | четырёхугольник, виден с двух сторон | четыре угла от левого верхнего против часовой стрелки, `u v` левого верхнего, `u v` правого нижнего, цвет, флаги, текстура | 1, 2 |
| 5 | картинка лицом к камере | середина, ширина, высота, цвет, флаги, текстура | 1, 2, 4 |
| 6 | надпись лицом к камере | середина, масштаб (1 — как имя над игроком), цвет, цвет фона, флаги, текст | 1, 2, 4 |
| 7 | предмет | середина, размер, поворот в градусах, флаги, id | 1 (0.4.59), 2, 8 |
| 8 | блок | нижний угол, размер, флаги, состояние | 1 (0.4.59), 2 |

Флаги складываются: 1 — видно и сквозь всё, что впереди; 2 — освещено как место, где стоит, иначе полная яркость; 4 — дальше 8 блоков не уменьшается; 8 — медленно вращается. Предмет или блок с флагом 1 (с 0.4.59; раньше флаг у них ничего не делал) рисуется поверх всего мира после воды и облаков, всегда во всю яркость и без затенения граней, и видны только его стороны, повёрнутые к камере. Так подсвечивают руды сканером или машины сквозь стены, как в Mekanism и IC2. Текстура — id без `textures/` и `.png` (`minecraft:block/stone`) или картинка из `textures`; с пустой строкой остаётся один цвет.

```rust
// Рамка вокруг блока под прицелом, видна сквозь стены.
if let Some(Target::Block(hit)) = looked_at() {
    let origin = Vec3 { x: hit.pos.x.into(), y: hit.pos.y.into(), z: hit.pos.z.into() };
    let mut d = Drawing::new();
    d.edges([0.0; 3], [1.0; 3], 0xFF00_FFFF, 2.0, flags::THROUGH);
    d.show(0, &player.dimension, origin)?;
}
```

Чего нет: блок не в форме коробки (ступени, забор) с флагом 1 может показать одну свою сторону сквозь другую; очень прозрачный цвет с флагом 1 рисуется чуть плотнее (не меньше 26 из 255); из текстур игры моды могут назвать не больше 2048 разных за сеанс.

### `tooltip-handler` — подсказки предметов

Необязательный экспорт (мир `tooltip-mod`). `tooltip_lines(of)` получает стак с компонентами, зажат ли Shift и включены ли подробные подсказки, и возвращает строки, которые встанут под строками игры. Клиент спрашивает мод после кадра, в котором подсказка появилась, помнит ответ, пока она видна, и спрашивает снова, когда изменились стак или Shift, а иначе раз в секунду. Предметы в чате строк модов не получают.

### `overlays` — шкалы, подсказки еды и F3

С API 0.4.10 мод добавляет значки на шкалы здоровья и голода, ряды значков в подсказки еды и строки на экран F3. С 0.4.21 — ещё на шкалы брони и воздуха, свои шкалы и свои числа. Он описывает их один раз, в `init` или когда изменились настройки; числа подставляет и рисует сам клиент. Каждый вызов заменяет всё, что мод задал им раньше, пустой список убирает. Список с незнакомым именем или числом вне границ не принимается целиком, причина — в ошибке. На сервере все вызовы, кроме `set_amount`, ничего не делают.

| Функция | Что задаёт |
|---|---|
| `set_bar_layers(&layers)` | до 64 слоёв на шкалах `health`, `food`, `armor`, `air`, `experience` (0.4.58) и своих (`<мод>:<id>`), в порядке рисования |
| `set_bars(&bars)` | до 16 своих шкал над шкалами игры (0.4.21) |
| `set_placed_bars(&bars)` | до 16 своих шкал в любом месте экрана (0.4.58) |
| `set_amount(uuid, id, value)` | своё число игрока (0.4.21) |
| `set_tooltip_rows(&rows)` | до 16 рядов под строками подсказки, сверху вниз; только у еды, которая даёт сытость |
| `set_debug_lines(&lines)` | до 16 строк F3; игрок включает их в F3+F6, где они зовутся `<мод>:<id>` |

Слой шкалы — это `Icons` (значки 9×9 на местах значков игры, по два очка на значок) от числа `start` до числа `end` или `Strip` — картинка, которая открывается от начала шкалы по мере роста `end`. `steps` у значков говорят, как выглядит заполненный до `up_to`: берётся первый шаг, которого хватает. Картинка — спрайт интерфейса (`minecraft:hud/food_full`) или, с `part`, место в файле текстуры (`appleskin:textures/icons.png`). `behind` рисует под значками игры, `shakes` — дрожит вместе с ними, `pulse` — плавно мигает раз в 32 тика, пока в руке есть еда.

Числа слоёв и строк F3:

- `health`, `max-health`, `food`, `saturation`, `exhaustion`. Здоровье округлено вверх, как на шкале;
- `health-after`, `food-after`, `saturation-after` — то же после еды в основной руке или, если там нет того, что сейчас можно съесть, во второй. Без еды они равны обычным. `health-after` считает, сколько здоровья вернётся само, пока хватает еды, и эффект регенерации от неё;
- с 0.4.21: `armor`; `air` — 20, когда воздуха полно, по два очка на пузырь, как у здоровья и голода; `level` и `experience` (доля уровня, от 0 до 1); число, написанное прямо (`20`, `0.5`); свои числа модов (`thirst:water`), 0, пока мод его не дал.

Условия слоёв (`when`, должны выполняться все; `!` спереди — наоборот): `hardcore`, `peaceful`, `main-hand-food` и `off-hand-food` (считается еда из этой руки), `harmful-food`, `well-fed` (сытость от 18), `effect:<id>` (эффекты игры), с 0.4.21 — `underwater` (глаза под водой) и своё число мода (`thirst:on`), которое выполняется, когда оно больше 0. У рядов подсказки числа `nutrition` и `saturation`, условия `shift`, `harmful-food` и `negative`. Если значков больше `most`, рисуется один и число рядом. В тексте строки F3 `{food}` — число, `{exhaustion:2}` — с двумя знаками после точки, `{thirst:water:1}` — своё число мода с одним знаком.

```rust
use mcr_mod::api::overlays::{self, BarLayer, Icons, Picture, Shape, Step};

// Сытость, которую вернёт еда в руке, мигает на шкале голода.
let icon = |up_to: f32, name: &str| Step {
    up_to,
    picture: Picture { id: format!("minecraft:hud/{name}"), part: None, color: 0xFFFF_FFFF },
};
overlays::set_bar_layers(&[BarLayer {
    bar: "food".into(),
    behind: false,
    start: Some("food".into()),
    end: "food-after".into(),
    shape: Shape::Icons(Icons { back: None, steps: vec![icon(0.5, "food_half"), icon(1.0, "food_full")] }),
    when: vec!["!harmful-food".into()],
    opacity: 0.65,
    pulse: true,
    shakes: true,
}])?;
```

Сколько это стоит. Мод между изменениями настроек не вызывается. Каждый кадр клиент сравнивает десяток чисел игрока с прошлыми и рисует по спрайту на значок; слои собираются заново, только когда что-то из этого изменилось, а что даёт еда, читается, когда в руке другой стак. Ряды подсказки считаются, пока подсказка еды на экране. Если ни один мод ничего не показывает, этой работы нет и серверу ничего не уходит.

Насыщение между пакетами здоровья, истощение и правило о восстановлении приходят по каналам мода AppleSkin: `appleskin:saturation`, `appleskin:exhaustion`, `appleskin:natural_regeneration`. Клиент просит их (`minecraft:register`) один раз за вход, если моды что-то показывают. Наш сервер шлёт их только тем, кто попросил, и только изменения: истощение — от 0,01, не чаще раза в тик. Клиентам Minecraft с AppleSkin он отвечает так же. На сервере без них истощение — 0, насыщение — то, что было в последнем пакете здоровья.

Строки модов на F3 идут после групп игры, каждая своей группой. Полный пример — AppleSkin, его исходники показывает `read_example`.

#### Свои шкалы и числа

Своя шкала (`Bar { id, side, when }`, API 0.4.21) — ряд из десяти мест над шкалами игры: `BarSide::Left` — над здоровьем и бронёй, `BarSide::Right` — над голодом и воздухом (или здоровьем того, на ком игрок едет). Как `leftHeight` и `rightHeight` в NeoForge: ряды модов идут вверх в порядке модов и шкал, и каждый занимает место, только пока выполняются его условия `when`. Сам ряд пуст: на нём рисуют слои `set_bar_layers` с `bar` = `<мод>:<id>`, свои или чужие. Свои ряды не дрожат. `id` — `<id>` или `<этот мод>:<id>` из `a-z 0-9 _ - /`; слои шкалы, которую никто не объявил, не рисуются.

Шкала в любом месте экрана (`PlacedBar { id, anchor, x, y, from_right, when }`, 0.4.58) — такой же ряд 81×9 пикселей, но не над шкалами игры, а у края или угла экрана: `anchor` — `TopLeft`, `Top`, `TopRight`, `Left`, `Center`, `Right`, `BottomLeft`, `Bottom`, `BottomRight`. Ряд прилегает к якорю (у `TopLeft` его левый верхний угол — угол экрана, у `Bottom` середина его нижней стороны — середина нижнего края) и сдвигается на `x` и `y` пикселей интерфейса вправо и вниз. С `from_right` значки идут справа и полоса растёт справа, как у голода. Такие ряды не теснят ни друг друга, ни ряды над шкалами игры; их, как и те, нет в творческом режиме, в режиме наблюдателя и со скрытым интерфейсом (F1). `id` у `set_bars` и `set_placed_bars` одного мода разные; каждый вызов заменяет только свои ряды.

Шкала `experience` (0.4.58) — полоса опыта, 182×5 пикселей, пока она видна. На её месте бывают полоса-локатор и полоса прыжка верхового животного (и рывка верблюда или наутилуса): с 0.4.69 у них свои шкалы `locator` и `jump` с теми же местами. Слои `behind` у локатора рисуются под его полосой, остальные — над метками игроков. Значки на ней — 20 мест 9×9 слева направо, серединой на полосе; полоса `Strip` растёт слева, серединой своей высоты на полосе опыта. Так рисуют ману или радиацию поверх опыта; если шкала должна быть видна всегда, берите `set_placed_bars`.

Числа для своих шкал даёт `set_amount(uuid, id, value)`. Его зовут обе половины мода:

- на сервере — для любого игрока. Наш сервер в конце тика шлёт клиенту игрока все его числа по каналу `mcr:amounts`, если что-то изменилось, и только нашим клиентам: клиент Minecraft его не получает. Числа не сохраняются и пропадают, когда игрок выходит; что нужно хранить, мод хранит сам (`storage`). До 64 чисел на мод у игрока;
- на клиенте — только для своего игрока (`view::own_player()`); такое число важнее присланного сервером.

`id` — как у шкалы; значение — конечное число. Число, которого никто не дал, равно 0, поэтому условие `<мод>:on`, которое ставит сервер, прячет шкалу на сервере без мода.

```rust
use mcr_mod::api::overlays::{self, Bar, BarSide};

// Сервер: жажда игрока.
overlays::set_amount(&uuid, "water", 13.5)?;

// Клиент: ряд над голодом, пока сервер считает жажду, и капли на нём.
overlays::set_bars(&[Bar { id: "water".into(), side: BarSide::Right, when: vec!["thirst:on".into()] }])?;
overlays::set_bar_layers(&[BarLayer { bar: "thirst:water".into(), end: "thirst:water".into(), ..drops }])?;
```

Полный пример — мод `examples/thirst`: сервер считает воду каждого игрока, тратит её в выживании, возвращает за зелья, молоко и супы и хранит в `storage`; клиент рисует ряд капель над голодом и строку на F3.

### Интерфейс над меню

С API 0.4.6 мод клиента рисует поверх инвентаря, сундуков и других меню, открывает своё окно и работает со слотами. Для этого он собирается для мира `client-mod`: в нём есть интерфейсы `catalog`, `gui`, `menus` и `files` и обработчик `gui-handler`. На сервере эти вызовы ничего не делают.

Нарисованное остаётся, пока мод не нарисует другое, а наведение, подсказки предметов и смену предметов в группе показывает сам клиент. Поэтому мод вызывается, только когда что-то случилось, а не каждый кадр. Что так можно сделать, видно по моду «Каталог», который идёт с игрой.

#### `gui-handler` — что происходит

`on_gui(event)` получает события; `true` в ответ на кнопку мыши, колесо или клавишу значит, что меню игры их не увидит.

| Событие | Когда |
|---|---|
| `CatalogReady` | каталог готов или стал другим: новый мир, другой язык |
| `Layout(layout)` | меню открылось, закрылось или сдвинулось, изменился размер экрана или язык; приходит и без меню |
| `Contents` | изменились слоты или стак на курсоре, не чаще раза в тик |
| `MouseDown`, `MouseUp`, `Drag` | кнопка мыши; `MouseUp` и `Drag` — только если мод забрал нажатие себе |
| `Scroll` | колесо |
| `Key` | клавиша: её имя, привязки этого мода, набирает ли игрок текст в поле мода |
| `Typed` | изменился текст поля |
| `WindowClosed` | окно мода закрыто |

С мышью и клавишами приходит `pointer`: где курсор, над какой он областью мода или слотом меню, какой там предмет и зажаты ли Shift, Ctrl и Alt. Клавиши и мышь приходят, только пока открыто меню или окно мода; клавиши в мире — событие `key-pressed`. Нажатие, которое открыло окно, в это окно уже не приходит, и повторы удерживаемой клавиши, открывшей или закрывшей его, тоже: одна и та же клавиша может открывать окно и закрывать. На какой клавише привязка стоит у игрока, говорит `keys::bound` (API 0.4.15).

#### `gui` — рисование

`draw(layer, &ops, text)` заменяет один из трёх слоёв мода: `hud` (виден и без меню, щёлкнуть по нему нельзя), `menu` (над открытым меню) и `window` (своё окно, `open_window()` и `close_window()`). `ops` — операции подряд: номер и его числа, как в `scene`; строки лежат в `text`. Все операции с их числами описаны у `gui.draw` в [MOD_API.md](MOD_API.md): заливка, градиент, рамка, текст, спрайт, предмет, группа предметов, обрезка, область, подсказка, кнопка, поле ввода, полоса хода и часть текстуры.

Области, предметы и кнопки получают номер (`area`), который возвращается в `pointer`. Поля ввода ведёт клиент: курсор, выделение, копирование и вставка работают сами, мод узнаёт новый текст из `Typed`. Ещё есть ширина текста (`text_width`), перенос по строкам (`wrap`), перевод ключа (`translate`, работает и в `init`), буфер обмена (`copy`, только запись) и звук кнопки. `recipe_areas()` (0.4.52) — места открытого меню машины, по которым показываются рецепты (`[[machines.menu.recipes]]`): прямоугольник на экране, как `layout.window`, и типы рецептов, как их называет `catalog::recipes`. Пустой список — таких мест нет; на других страницах окна их тоже нет. Рисует их и открывает рецепты мод.

Перетаскивание в окна других модов (0.4.62). Область (операция 10) с флагом 2 берёт стаки, которые тащат из каталога. `drop_targets()` — такие области других модов на слое, по которому сейчас можно щёлкнуть, обрезанные по видимому: каталог подсвечивает их, пока тащит. `drop_stack(x, y, number)` бросает стак каталога в точку: мод, чья область с флагом 2 лежит там сверху, получает `MouseUp` с кнопкой 3, своей областью и стаком в `pointer`, когда этот вызов мода кончится. `false` — там никто стаки не берёт. Так переносят «призрачные» ингредиенты JEI в окна модов, которые рисуют их сами.

#### `catalog` — все предметы и рецепты

Каталог клиент собирает в фоне после входа в мир, если хоть один мод экспортирует `gui-handler`. Стаки пронумерованы с нуля: сначала те, что есть в творческом инвентаре, в его порядке, потом те, что встречаются только в рецептах. Большие ответы — несколько длинных строк и списков чисел, чтобы переход в мод был один.

- `lines(field)`, `names()`, `numbers()`, `mods()` — поля всех стаков сразу: название на языке игрока и по-английски, id, мод, теги, подсказка, вкладки;
- `find(field, text, comparison)` — какие стаки подходят, по биту на стак; сравнение ищет подстроку, начало слова или слово с одной опечаткой. Это быстрее поиска в моде;
- `get(number)`, `number_of(&stack)` — стак с компонентами по номеру и обратно;
- `recipes()` — таблица рецептов всех типов: верстак, печи, костёр, камнерез, кузнечный стол, варка, типы модов и то, для чего у игры нет файлов, — топливо, топливо варки, компостер, починка на наковальне и точило. Как её читать — в описании `recipe-table` в [MOD_API.md](MOD_API.md). С 0.4.7 в ней и источники предметов: `mcr:ores` (руда в земле), `mcr:digging` (из блоков), `mcr:hunting` (с мобов), `mcr:finding` (сундуки, рыбалка и прочие таблицы добычи), `mcr:trading` (жители) — и описания модов, `mcr:info`;
- `details()` (0.4.7) — чего нет в числах таблицы: названия типов, строка-пояснение к рецепту (чей это лут, высоты руды и биомы, текст описания), а для каждого результата — шанс, наименьшее и наибольшее количество и особые условия;
- `views()` (0.4.7) — где в меню машины мода слоты и полоса хода для её рецептов: так мод рисует рецепт похожим на меню и знает, в какие слоты раскладывать;
- `recipe_fluids()` (0.4.30) — какие входы и выходы рецептов — жидкости: номер рецепта, место среди входов и затем выходов, id и название на языке игрока. В таблице такое место — группа с ведром жидкости (или пустым ведром), а его количество — тысячные ведра;
- `colors()` (0.4.66) — два главных цвета картинки каждого стака в меню, по два числа на стак: цвет, которого больше всего, и следующий, `0xRRGGBB` плюс `0x1000000`; 0 — цвета нет (второго меньше пятой части картинки). Клиент рисует картинки на процессоре в своём потоке после `CatalogReady`; пока не нарисовал, список пуст.

Шансы посчитаны по файлам таблиц добычи без зачарований. Условия, которые по файлу не посчитать (место, состояние моба), только отмечены; если предмет выпадает двумя путями, показан тот, что требует меньше. У торговли — наименьшая цена из файла, без спроса и репутации. Пещеры, вода и воздух рядом с рудой в высотах не учтены.

Рецепты берутся из данных игры с модами и включёнными при запуске паками мира: наш сервер присылает их клиенту при входе, а вместе с ними изменённые таблицы добычи, предикаты, торговлю и размещение руд. Чего не видно: рецепты и таблицы добычи паков сверх 16 МиБ или 20 000 файлов; рецепты, изменённые `/reload` и `/datapack` после запуска; рецепты дата-паков чужого (не mc-rust) сервера. Рецепты, результат которых зависит от положенного (окраска, фейерверки, отделка брони, копии), показаны с теми предметами, которые они берут.

Тип рецептов мода показывается на машине, которая его называет: `recipes = ["crushing"]` в `[[machines]]`.

#### Свой вид рецептов в каталогах (0.4.66)

Мод рисует свой тип рецептов сам, как категории JEI: `catalog::set_kind_look(&look)`. Каталог (и любой другой мод, который показывает рецепты) берёт облик вместо своего рисунка.

- `kind` — тип, строка из `recipe_table.kinds`; `width` и `height` — размер одного рецепта, от 1×1 до 160×120.
- `ops` и `text` — что под предметами: операции `gui::draw` от левого верхнего угла рецепта. Без областей, кнопок, полей и карт, предметы и группы — только с областью 0, все обрезки закрыты, не больше 4096 чисел и 16 КиБ текста.
- `inputs` и `outputs` — левые верхние углы слотов 18×18 для входов и выходов по порядку рецепта. Слот и предмет в нём рисует каталог, с подсказками, щелчками и количеством; вход или выход без места не показывается.
- `progress` — спрайт, который заполняется за время рецепта (две секунды, если у рецепта времени нет), как операция 14.
- `labels` — тексты с подстановками `{seconds}`, `{ticks}`, `{amount}` (опыт плавки, шанс компостера — число `f32` таблицы) и `{note}` (строка из `details().notes`).
- `areas` — места с подсказкой при наведении; подстановки в подсказке те же.

`set_recipe_look(&look)` добавляет рисунок поверх одного рецепта типа с обликом: по id рецепта из `recipe_table.ids`, например расход энергии. Рецепты без своего файла (id `mcr`) облика не получают. `remove_kind_look(kind)` и `remove_recipe_look(recipe)` убирают облик мода. На мод — до 256 типов и 4096 рецептов. Облики живут, пока мод работает, и переживают смену мира; если облик одного типа дали два мода, действует тот, что дан позже. Из `init` и на сервере вызовы ничего не находят: давайте облик по событию `CatalogReady`.

Чтобы показывать чужие облики, мод-просмотрщик читает `kind_looks()` и `recipe_looks()` и перечитывает их, когда растёт `looks_version()`. Операции облика он кладёт в свой слой как есть, между операциями 18 (сдвиг) и 19 (начало текстов) `gui::draw`: `18 x y 19 <длина своего текста>`, операции облика, `18 -x -y 19 0`, а текст облика дописывает к своему.

Пример — дробление в `examples/factory`: панель, слоты руды и пыли, стрелка с временем рецепта и подсказка о расходе энергии.

#### Файлы для каталога

С 0.4.7 любой мод, и без кода, и пакет ресурсов дополняют каталог файлами `assets/<namespace>/catalog/<имя>.json`. Все поля необязательны:

```json
{
  "info": [
    { "items": ["factory:crusher"], "text": "catalog.factory.crusher" }
  ],
  "aliases": [
    { "items": ["factory:crusher"], "names": ["мацератор", "измельчитель"] }
  ],
  "hidden": ["factory:debug_tool"],
  "kinds": {
    "factory:crushing": { "name": "catalog.factory.crushing", "stations": ["factory:big_crusher"] }
  },
  "recipes": [
    {
      "kind": "factory:crushing",
      "inputs": ["minecraft:gravel", { "items": "#minecraft:coals", "count": 2 }],
      "outputs": [{ "items": "minecraft:flint", "chance": 0.25 }],
      "ticks": 100
    }
  ]
}
```

- `info` — описание предметов; список в `text` — страницы одна за другой;
- `aliases` — другие названия для поиска, они попадают в поле `english-name`;
- `hidden` — чего не показывать в списке предметов;
- `kinds` — название типа рецептов и ещё блоки, в которых их делают. Без названия тип называется как машина, которая его делает;
- `recipes` — рецепты только для показа: то, что мод делает кодом. `inputs` — предмет, список предметов, из которых подходит любой, объект с `items` и `count` или `null` для пустой ячейки; у `outputs` ещё `chance`. `width` — столбцов в сетке, `note` — пояснение.

Тексты — сам текст или ключ перевода из `lang`. Вместо предмета можно написать `#тег`. Файл с ошибкой или незнакомым полем пропускается целиком, причина в логе клиента. Файлы мода с `environment = "server"` клиент получает от сервера вместе с остальными его `assets`. Примеры — `factory` и `minerals`.

#### `menus` — слоты

- `slots()` — слоты открытого меню или инвентаря: номер, место на экране, предмет, количество, свой ли это слот; `carried()` — стак на курсоре; `looked_at()` — предмет блока или моба под прицелом;
- `click(slot, button, kind)` — щелчок по слоту, как у игрока;
- `arrange(&wishes, times, clicks)` — разложить предметы из инвентаря по слотам меню. `wish` называет слот, подходящие предметы и количество. Сервер mc-rust делает всё сразу или ничего: что лежало в слотах, возвращается в инвентарь, а если предметов или места не хватает, ничего не сдвигается, и мод узнаёт, чего нет (`Refusal`). Другим серверам клиент шлёт обычные щелчки, до 96, и только если мод поставил `clicks`: на некоторых серверах это против правил;
- `can_give()`, `give(number, count, carry)` — выдать предмет: в творческом режиме или с правом на `/give`;
- `picture_slots()` (0.4.60) — слоты открытого меню, которые держат только картинку вещи: слоты `config` машин (фильтры, то, что просят шина или шаблон). Номера в меню, как у `slots()`; скрытый сейчас слот тоже в списке, но не в `slots()`. Без меню список пуст;
- `opened_at()` (0.4.62) — блок, по которому щёлкнули перед тем, как пришло открытое меню (не позже секунды): измерение, место и id блока, у большого сундука — щёлкнутая половина. Нет его у своего инвентаря, верхового животного, меню, которое сервер открыл сам или командой, и без меню. По нему каталог помнит, что где лежит;
- `set_picture(slot, number, count)` (0.4.60) — сделать такой слот картинкой стака каталога, как щелчок с этим стаком в руке, но без него и в любом режиме игры: берётся предмет без компонентов, `count` — в слоте с `amounts` (больше, чем слот берёт, — сколько берёт), иначе один. Решает сервер, как со щелчками: слот, который этот предмет не берёт, остаётся как был. Такие слоты бывают только на серверах mc-rust. Так каталог перетаскивает предмет в фильтр, как «призрачные» ингредиенты JEI.

Сервер проверяет раскладку так же, как щелчки, и спрашивает моды: `InventoryClick` с `mode` `arrange` приходит для каждого слота, который изменится; отмена любого из них отменяет всю раскладку.

#### `files` — файлы мода

До 256 файлов по 1 МиБ в `config/<id>/` папки игры: `read`, `write`, `remove`, `list`. `current_world()` — имя мира или сервера, годное для имени файла.

#### `slot-handler` — мышь над слотами

Мир `slot-mod`, в SDK — трейт `Slots` и `run!(Мод, slots)`; с 0.4.9. Один вызов `on-slot` приносит жест и всё о слотах, ответ — щелчки:

```rust
impl Slots for Sweep {
    /// Shift и левая кнопка переносят всё, по чему провели мышью.
    fn on_slot(&mut self, event: SlotEvent, slots: Vec<MenuSlot>) -> SlotAnswer {
        let under = slots.iter().find(|s| Some(s.index) == event.slot);
        match under {
            Some(slot) if event.gesture == Gesture::Enter && event.shift && !slot.is_empty() => {
                SlotAnswer::clicks(vec![SlotClick::quick_move(slot.index)])
            }
            _ => SlotAnswer::pass(),
        }
    }
}
```

- Жесты: `press`, `release`, `scroll` (только над слотом) и `enter` — под зажатой мышью другой слот или уже никакого. Слоты, которые быстрая мышь перескочила, приходят тоже, по порядку. Ничего другого не вызывается: открытое меню не стоит моду ни одного вызова.
- О слоте известны номер в меню, место на экране, номер стопки (одинаковый у одинаковых предметов с одинаковыми компонентами, только в пределах вызова), количество, сколько влезает, и признаки: слот игрока, результат, примет ли стопку на мыши, примет ли стопку из-под мыши, отдаст ли свою, поменяет ли её щелчок. Всё это по правилам меню: в слот топлива печи камень не предложат.
- `taken` в ответе не пускает жест к игре: нажатие вместе с его отпусканием, колесо, а у `enter` — её собственное протягивание. Щелчки выполняются по порядку и сразу видны, как щелчки игрока, последнее слово за сервером. Больше 1024 за ответ нельзя.
- `more` просит вызвать ещё раз (`gesture` — `more`), когда щелчки выполнены: так мод узнаёт, что верстак сделал следующим. Не больше 64 раз на жест.
- Моды с `gui-handler` получают мышь раньше. Колесо над непустым мешочком выбирает предмет в нём и сюда не доходит. Первый мод, который взял жест или ответил щелчками, — последний, кого спросили.
- На творческом экране видны только слоты игрока. Пока клиент читает правила меню (первые мгновения в мире) и в меню, правил которых он не знает, обработчик не вызывается.

Полный пример — мод Mouse Tweaks, который идёт с игрой, его исходники показывает `read_example`. Он повторяет Mouse Tweaks 2.31 (лицензия BSD, текст в `LICENSE`), код написан заново. Отличия от оригинала: слоты между положениями мыши не пропускаются; там, где исход тот же, вместо ряда правых щелчков идёт один левый; стопка, остаток которой нельзя вернуть в слот, не разбирается; колесо над непустым мешочком остаётся игре; настройки — из `[[settings]]`, режима Debug нет.

### `input-handler` — клавиши и мышь в мире

С API 0.4.11 мод клиента получает клавиши, кнопки мыши и колесо, пока игрок играет, а меню и чат закрыты. Нужно это инструментам, которым мало одной клавиши: для неё проще `keys`. В SDK — трейт `Input` и `run!(Мод, input)`, без него — экспорт `input-handler`.

- `press` и `release` называют клавишу как в «Управлении»: `key.keyboard.m`, `key.mouse.left`. Удержание не повторяется. `wheel` — на сколько повернулось колесо, больше 0 — от игрока.
- `held` — всё, что зажато, в порядке нажатия.
- Ответ `true` забирает нажатие вместе с отпусканием или поворот колеса: ни игра, ни следующие моды его не увидят.
- Клавиша считается с нажатия в мире. Если открылся экран, мод сразу получает отпускание всего, что было зажато.

```rust
impl Input for Ruler {
    fn world_input(&mut self, input: WorldInput, held: Vec<String>) -> bool {
        let alt = held.iter().any(|k| k == "key.keyboard.left.alt");
        match input {
            WorldInput::Wheel(amount) if alt => {
                self.grow(amount > 0.0);
                true
            }
            _ => false,
        }
    }
}
```

### `schematics` — схемы построек

С API 0.4.11, на клиенте. Тяжёлое делает движок в своих потоках: читает и пишет файлы, рисует призрак, сравнивает его с миром, считает материалы, строит. Мод только говорит, что и где. На этом интерфейсе написан мод Litematica, который идёт с игрой.

| Функции | Что делают |
|---|---|
| `files`, `make-folder`, `rename-file`, `remove-file` | папка `schematics` в папке игры; за её пределы и к файлам других видов доступа нет |
| `load`, `save`, `capture`, `unload` | прочитать файл, записать его, сделать схему из коробок мира, забыть. Пишутся `.litematic`, `.schem` (Sponge) и `.nbt`, старые `.schematic` только читаются |
| `get-details`, `set-details`, `rename-region` | название, автор, размеры, регионы |
| `place`, `boxes` | все размещения мода разом (до 1024); заново считается только то, что изменилось |
| `set-look` | вид призрака: непрозрачность, цвета граней и рёбер, слои, что считать ошибкой, что главнее там, где схемы перекрываются |
| `cell-at`, `aimed-at` | что схема хочет в этом месте и что там есть; то же для блока под прицелом |
| `hold`, `place-aimed`, `guard` | взять блок в руку, поставить недостающий блок одним щелчком, не давать игроку ошибаться |
| `edit` | изменить саму схему: один блок, все такие же, все, кроме таких |
| `count` и `materials`, `compare` и `get-report`, `carried` | материалы, ошибки постройки, сколько предметов у игрока |
| `get-builder`, `paste`, `fill`, `move-areas` | строить в мире |
| `stop` | прервать работу или забыть её итог |

`load`, `capture`, `save`, `count`, `compare`, `paste`, `fill` и `move-areas` возвращают номер работы сразу, а как она идёт, говорит `schematic-handler` (в SDK — трейт `Schematics`, `run!(Мод, schematics)`): `progress` не чаще четырёх раз в секунду, потом `done` или `failed`. Номер, который вернули `load` и `capture`, — ещё и номер схемы; в `place` его можно назвать, не дожидаясь конца чтения. Одновременно у мода идёт не больше 16 работ.

Строить можно, если `get-builder` ответил `server` или `commands`. Первое — наш сервер и права на `/fill`: блоки ставятся точно, с содержимым и сущностями, соседи на них не откликаются. Второе — чужой сервер: те же права, но команды `/setblock` и `/fill` с `strict`, без содержимого сундуков, без сущностей и без `move-areas`. Чанки, которые ещё не загружены, ждут, пока игрок подойдёт.

```rust
fn started(&mut self) -> Result<(), String> {
    let castle = schematics::load("castle.litematic")?;
    schematics::place(&[schematics::Placement {
        id: 1,
        schematic: castle,
        dimension: "minecraft:overworld".into(),
        origin: BlockPos { x: 0, y: 64, z: 0 },
        rotation: schematics::Turn::Clockwise,
        mirror: schematics::Flip::None,
        shown: true,
        regions: Vec::new(),
    }])
}
```

Готовый мир без SDK — `schematic-mod`: в нём `schematics` и оба обработчика.

### `lenses` — приближение

С API 0.4.12 мод приближает мир, как подзорная труба. Он описывает линзы один раз, в `init` или когда изменились настройки: `lenses::set_lenses(&lenses)`. Каждый вызов заменяет прошлый список, пустой убирает. Клиент сам слышит клавиши и колесо, каждый кадр ведёт поле зрения и всё, что с ним связано; мод при этом не вызывается. На сервере вызов ничего не делает.

| Поле `Lens` | Что значит |
|---|---|
| `key`, `toggle` | клавиша, которую мод зарегистрировал раньше: держать или нажать раз, чтобы включить, и ещё раз, чтобы выключить |
| `on` | включена и без клавиши: так линзу включает сам мод |
| `closer` | во сколько раз ближе, от 1 до 100 |
| `into`, `back` | время до 60 с и кривая (`Curve`) туда и обратно |
| `steps` | ступени: сколько их, во сколько раз ближе каждая, плавность, колесо, клавиши «ближе» и «дальше», помнить ли ступень до следующего раза |
| `hand` | рука приближается тоже |
| `mouse` | насколько мышь медленнее: 0 — прежняя, 1 — во столько же раз, во сколько ближе мир |
| `bob` | насколько слабее качание от шагов, от 0 до 1 |
| `glide` | плавная камера: 0 — нет, 1 — как у игры, больше — плавнее |
| `hide_hud` | без интерфейса, пока линза включена |
| `spyglass` | что делать с подзорной трубой: правило, круглый обзор, звуки; без него труба работает как обычно |

Числа вне границ берутся ближайшие допустимые; `NaN` и клавиша, которой мод не регистрировал, — ошибка, и тогда остаётся прошлый список. Линзы складываются: две по 4 раза приближают в 16. Если список изменился, пока линза включена, она плавно переходит к новым числам. Пока включена линза с колесом, хотбар его не получает. Экран или меню отпускают клавиши; линза с `toggle` остаётся включённой.

Правила трубы (`SpyglassRule`): `Apart` — труба и линза сами по себе, `Instead` — поднятая труба включает линзу вместо своего приближения, `Held` и `Carried` — то же, и клавиша действует, только когда труба в руке или в инвентаре.

```rust
use mcr_mod::api::lenses::{self, Curve, Lens, Travel};

keys::register("zoom", "key.keyboard.c", "Zoom")?;
lenses::set_lenses(&[Lens {
    key: Some("zoom".into()),
    toggle: false,
    on: false,
    closer: 4.0,
    into: Travel { seconds: 1.0, curve: Curve::ExpoOut },
    back: Travel { seconds: 0.5, curve: Curve::ExpoOut },
    steps: None,
    hand: true,
    mouse: 1.0,
    bob: 0.2,
    glide: 0.0,
    hide_hud: false,
    spyglass: None,
}])?;
```

Мод между изменениями настроек не вызывается, а расчёт линз занимает у клиента доли микросекунды за кадр. Поле зрения, которое линзы дают сейчас, возвращает `view::get_camera`. Полный пример с настройками и наборами — Zoomify, его исходники показывает `read_example`.

### `maps` — карты

С API 0.4.14 мод показывает карты местности, которую видел игрок. Он описывает их один раз, в `init` или когда что-то изменилось. Клиент в своём потоке снимает чанки, когда они приходят и меняются, хранит снятое в файлах для каждого мира, красит и рисует карты каждый кадр вместе с мобами и метками. На сервере вызовы ничего не делают.

| Вызов | Что делает |
|---|---|
| `set_survey` | что снимать: поверхность, пещеры, на сколько чанков вокруг, закрывают ли землю трава и посевы. `None` — ничего; снятое остаётся |
| `set_look` | рельеф, прозрачность воды, темнота пещер, шаг линий высот. Уже снятое перекрашивается |
| `set_minimap` | миникарта: вид, угол и отступы, размер, круглая ли, поворачивается ли, масштаб, рамка, стороны света, строки вокруг |
| `set_words` | слова для строк: фазы луны, погода, буквы сторон света |
| `set_markers`, `set_signs` | метки с местом в каждом измерении и то, как они видны в мире: значок, текст, луч |
| `set_sheet`, `sheet_state_of` | карта для окна и то, куда её увёл игрок |
| `mapped`, `land_at` | какие измерения сняты; высота, глубина воды и биом в столбце |
| `save_picture`, `forget` | вся карта измерения в PNG в папку `screenshots`; стереть карты |

С API 0.4.15 ещё:

| Вызов | Что делает |
|---|---|
| `set_survey_details`, `set_shading` | картография JourneyMap: дно под водой, смешение цветов биомов, свет луны и ламп, склоны, цвета высот |
| `set_minimap_style`, `set_sheet_style` | вид с картинками: рамка, компас, прицел, сетка и фильтр для каждого вида карты, мобы точками или лицами. Размеры — в пикселях экрана |
| `set_waypoints`, `set_sign_style` | вместо `set_markers`: свой цвет подписи и луча, метка на полосе-локаторе; лучи как у маяка, подписи над значками |
| `set_phases`, `flash` | слова для частей дня; картинка или текст посреди миникарты на время |
| `auto_map`, `stop_auto_map`, `auto_mapped` | снять измерение своего мира по его файлам |
| `forget_region`, `heights_of`, `in_cave` | стереть область 512×512; нижний и верхний блок измерения; под крышей ли игрок |
| `pointed_at`, `minimap_place` | блок под мышью на карте окна; где миникарта на экране, в пикселях `gui.layout` |

Виды (`Kind`): день, ночь, день и ночь по солнцу, высоты, биомы, слой пещер с данным номером секции, слой, в котором стоит игрок, и `Automatic` — пещера под крышей и в измерениях с потолком, иначе по солнцу. Пещеры снимаются не дальше 8 чанков от игрока и только в его слое; с `set_survey_details` радиус задаёт мод, до 64 чанков.

Строки (`Info`) — текст с подстановками: `{x}`, `{biome}`, `{time}`, `{fps}` и другие, полный список в [MOD_API.md](MOD_API.md). Числа подставляет клиент.

Карту в окне рисует операция 16 у `gui::draw` с номером из `set_sheet`. Левой кнопкой игрок двигает её, колесом приближает, мод при этом не нужен. Кнопки, области и поля ввода закрывают её от мыши, где бы в списке они ни стояли. Щелчок, двойной щелчок, перемещение (не чаще раза в тик) и конец `save_picture` приходят в `map-handler`: в SDK это трейт `Maps` и `run!(MyMod, gui, maps)`.

```rust
maps::set_survey(Some(Survey { surface: true, caves: true, radius: 16, plants: false, crops: true }));
maps::set_markers(&[Marker {
    id: 1,
    name: "Home".into(),
    spots: vec![Spot { dimension: "minecraft:overworld".into(), position: Vec3 { x: 0.5, y: 64.0, z: 0.5 } }],
    color: 0xFFFF5050,
    picture: None,
    in_world: true,
    beam: true,
    at_edge: true,
}])?;

impl Maps for MyMod {
    fn map_event(&mut self, event: MapEvent) {
        if let MapEvent::Click(click) = event {
            info!("{} {}: marker {:?}", click.x, click.z, click.marker);
        }
    }
}
```

Если карты показывают несколько модов, снимается всё, что просит хоть один, а вид местности (`set_look`) берётся у первого. Файлы карт общие для всех модов и лежат в `maps` папки игры. Отправить сообщение или команду за игрока мод не может: `gui::open_chat("/tp @s 0 64 0")` закрывает окно мода и открывает чат с этой строкой, а отправляет её игрок. На этом интерфейсе написан мод JourneyMap, который идёт с игрой.

### Несколько обработчиков

В SDK обработчики перечисляют в `run!`: `run!(Scout, settings, tooltips)`. Без него готовые миры дают по одному обработчику, а мод, которому нужны несколько, пишет свой мир прямо в `generate!`:

```rust
wit_bindgen::generate!({
    path: "wit/api.wit",
    inline: "
        package mcr:scout;
        world scout {
            include mcr:api/game-mod@0.4.0;
            export mcr:api/settings-handler@0.4.0;
            export mcr:api/tooltip-handler@0.4.0;
        }
    ",
    world: "mcr:scout/scout",
    generate_all,
});
```

Движок ищет каждый обработчик отдельно, так что набор может быть любым.

### Проверка без окна

Здесь описан один снимок по заданным шагам. Игру, которая остаётся открытой и в которой можно играть шаг за шагом, открывает `start_game` из `cargo mcr mcp` ([PORTING.md](PORTING.md), «Открытая игра»).

`mcr-client --join <адрес> --snapshot <png> --client-mods <папка>` запускает моды клиента из папки, даёт им три секунды и снимает кадр; `assets/` этих модов тоже загружаются, а конфиги берутся из `config` рядом с папкой. Мигающие слои `overlays` на снимке видны в самый яркий миг. `--screen inventory:<x>,<y>` открывает инвентарь и ставит курсор на эту точку интерфейса, чтобы увидеть подсказку; в меню, открытом через `--use`, курсор ставит `--screen cursor:<x>,<y>`, а в терминале ME, открытом так же, — `--screen terminal[:<x>,<y>[:<поиск>]]`, который заодно пишет в поле поиска; `--screen craft` открывает над ним заказ первой вещи, которую сеть умеет создать, `--screen craft:<количество>` — план такого заказа, `--screen jobs` — ход создания; `--screen equipment[:<x>,<y>]` открывает слоты экипировки модов. `--mod-key <мод>:<клавиша>` нажимает клавишу, которую мод зарегистрировал (`scout:map`); параметр можно повторить.

`--accept-server-mods` отвечает серверу «Скачать и войти»: его моды скачиваются в `server-mods` папки игры (`--game-dir`) и запускаются так же, с `--client-mods` или без него. Без этого флага клиент без окна входит без модов сервера. С `--dev-mods` моды, чьи файлы изменились за это время, загружаются заново, строки об этом попадают в вывод и в чат.

`--mod-input "<шаги>"` потом играет за мышь и клавиатуру над открытым меню. Шаги разделены `;`: `move:x,y` (точка интерфейса), `click[:кнопка]`, `press`, `release`, `scroll:n`, `hold:[ctrl+][shift+][alt]` (что зажато, пока работает мышь; пустой отпускает), `key:[ctrl+][shift+][alt+]имя`, `type:текст`, `wait:тики`. Для модов с `input-handler` и для линз есть шаги в самом мире: `down:имя` и `up:имя` (`m`, `left.control`, `mouse.left`), `wheel:n`, `look:рыскание,наклон`. То, чего моды не взяли, достаётся слотам меню, как у настоящей мыши. В вывод клиент пишет, за сколько моды запустились, сколько строился каталог, какой вызов был самым долгим и сколько моды рисовались, а со схемами — за сколько готов призрак и какой кадр был самым долгим. Карты рисуются после каждого шага, поэтому щелчки по ним работают; к снимку они уже сняты и нарисованы, но ждёт их клиент не дольше 10 секунд. Время до этого и самый долгий кадр карт тоже в выводе. С `--bench <секунд>` замер кадров идёт после модов, вместе с призраком. `--lang <код>` и `--gui-scale <n>` задают язык и масштаб интерфейса на снимке:

```powershell
mcr-client --join localhost --name Tester --snapshot catalog.png --client-mods bundled --screen inventory --lang ru_ru --gui-scale 3 --mod-input "key:ctrl+f;type:железо"
```
