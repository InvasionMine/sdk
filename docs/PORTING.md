# Перенос модов с Minecraft

Как сделать из мода Minecraft мод для tachyon: что проверить сначала, чем заменить код оригинала, как проверить результат. Порядок один и для человека, и для ИИ-помощника. Он собран из сделанных портов: Mouse Tweaks, AppleSkin, Litematica, Zoomify, JourneyMap, Applied Energistics 2.

Мод Minecraft здесь не запускается: Java, миксинов и классов игры нет. Порт — новый мод, который делает то же самое через API. Подробности API — в [MODS.md](MODS.md), справочник функций — в [MOD_API.md](MOD_API.md), чего пока нет — в [MODDING.md](MODDING.md), раздел «Дальше».

## Что понадобится

- Игра из лаунчера. Запустите её один раз и войдите в любой мир: при этом готовятся данные, нужные для проверки.
- `cargo-tachyon.exe` из набора разработчика. Исходники Tachyon не нужны: документы, примеры, SDK и описание API лежат внутри программы.
- Rust с [rustup.rs](https://rustup.rs) и цель сборки: `rustup target add wasm32-wasip2`. Моду без кода Rust не нужен.
- Сам мод: jar, а лучше ещё и исходники той же версии.

`cargo-tachyon tool setup` говорит, чего не хватает.

## Помощник с ИИ

`cargo-tachyon mcp` — сервер MCP для Claude Code, Cursor, Codex и других программ, которые понимают этот протокол. В Claude Code:

```powershell
claude mcp add tachyon -- C:\tachyon\cargo-tachyon.exe mcp
```

Программам с файлом настроек нужна та же команда:

```json
{ "mcpServers": { "tachyon": { "command": "C:\\tachyon\\cargo-tachyon.exe", "args": ["mcp"] } } }
```

Дальше помощнику достаточно сказать: «Перенеси этот мод на tachyon: C:\mods\lamps.jar». То же делает готовый запрос `port`.

| Инструмент | Что делает |
|---|---|
| `setup` | что установлено для сборки и проверки |
| `inspect_mod` | разбирает мод: авторы, лицензия, что добавляет, с чем работает и чем это заменить, какие методы меняют миксины |
| `read_original`, `search_original` | показывают код и файлы мода изнутри: класс или метод в виде, похожем на Java, и поиск по всему моду |
| `read_models` | переводит модели, которые мод строит кодом Java, в `.mdl` движка: список моделей или файлы одного класса |
| `search_game`, `read_game` | ищут в данных игры 26.3 блоки, предметы, теги, рецепты, звуки, команды, картинки и рассказывают о каждом |
| `search_docs`, `read_docs` | поиск и чтение этих документов |
| `read_example` | исходники работающих модов, три из них — порты |
| `new_mod` | новый мод из шаблона |
| `import_files` | переносит `assets/` и `data/` с учётом лицензии, а модели из кода Java — файлами `.mdl` |
| `build_mod` | собирает, пакует и пробует запустить код без игры |
| `start_game` | собирает мод и открывает с ним настоящую игру без видимого окна; она остаётся открытой |
| `play` | играет в ней: ходит, щёлкает, печатает, смотрит; возвращает снимок и всё, что написано на экране |
| `mod_stats` | сколько в открытой игре стоит каждый мод и как моды падали: причина, функции, строки кода |
| `mod_trace` | все вызовы в один мод за несколько секунд: что ему сказали, что он ответил, сколько это заняло |
| `read_log` | конец журнала сервера или клиента открытой игры, по желанию только строки с нужным словом |
| `swap_mod` | собирает мод заново и подменяет его в открытой игре |
| `stop_game` | закрывает её |
| `test_mod` | запускает мод в игре один раз и возвращает снимок и логи |
| `job` | задачи в фоне: что уже сделано, ответ, остановка |
| `update_sdk` | обновляет копию SDK в моде |

Без помощника работает то же самое: `cargo-tachyon inspect lamps.jar` разбирает мод, `cargo-tachyon tool <инструмент> '<JSON>'` запускает любой инструмент.

Сборку и запуск игры можно отправить в фон параметром `background`: инструмент сразу отвечает номером, а `job` ждёт результат или останавливает задачу. Программам, которые это понимают, сервер сообщает ход работы сам и прекращает её, если запрос отменён.

Сервер работает на вашем компьютере и сам в сеть не выходит. `cargo` при первой сборке мода скачивает библиотеки.

## Права

Это первый шаг, а не последний. Что можно взять, решают лицензия и авторы мода:

| Лицензия | Код | Картинки, звуки, тексты, название |
|---|---|---|
| MIT, BSD, Apache, Unlicense, CC0 | можно переносить | можно; авторы и текст лицензии остаются в моде |
| LGPL, GPL, MPL | перевод с Java на Rust — производная работа: исходники порта открываются под той же лицензией. Или код пишется заново по поведению | на тех же условиях |
| CC BY-NC, CC BY-ND, своя лицензия | прочитать и при сомнении спросить | то же |
| All Rights Reserved или лицензии нет | только с письменного разрешения | только с письменного разрешения |

- Поведение, правила и числа мода не охраняются. Мод, который делает то же самое со своим кодом, картинками и названием, можно написать всегда.
- **Смотрите на страницу проекта, а не только в jar.** Текст внутри файла может быть лицензией чужой библиотеки, а сам файл мог поправить кто угодно. У JourneyMap в jar лежит `license.txt`, где названы LGPL, Apache и MIT, но это лицензии библиотек, а сам мод — All Rights Reserved.
- У кода и картинок лицензии часто разные. У Applied Energistics 2 их четыре.
- Автор не может разрешить чужое: файлы в `assets/minecraft` часто сделаны из текстур Mojang. Их не переносят.
- Просите разрешение прямо: перенести код на Rust, взять текстуры и переводы, раздавать результат, называть его так же. Сохраните ответ. JourneyMap и AE2 перенесены именно так, и их разрешения даны только Tachyon, на другие проекты они не распространяются.
- Кто что сделал, пишется в `CREDITS.md` мода и в `authors` в `mod.toml`.

Код самой игры переносить нельзя никогда, читать для понимания поведения можно.

С нашей стороны условие одно. SDK, описание API, заготовка нового мода и примеры из `examples` — под лицензией MIT: их можно брать в свой мод, а лицензию самого мода выбираете вы. SDK, описание API, примеры и эти руководства лежат и в открытом репозитории <https://gitlab.com/invasion-mc/sdk>. Файлы `sdk/LICENSE` и `wit/LICENSE` оставьте на месте. `read_example` показывает ещё три порта, `mousetweaks`, `appleskin` и `zoomify`. Под MIT они не попадают: он называет условия каждого.

## Порядок работы

1. **Разобрать оригинал** (`inspect_mod`): лицензия, стороны, что добавляет, миксины.
2. **Записать, что замечает игрок.** Клавиши, числа, тайминги, меню, настройки и их значения по умолчанию, звуки, подсказки. По этому списку порт потом проверяется. Берётся он из описания мода, его настроек, файла переводов и кода (см. «Код оригинала»).
3. **Найти замену каждой части** в таблице ниже. Чего в API нет, записать отдельно и сразу сказать об этом: см. «Если в API чего-то нет».
4. **Создать мод** (`new_mod`) и перенести файлы, которые можно (`import_files`): с ними приходят и модели, построенные кодом Java.
5. **Описать всё, что описывается**, в `mod.toml` и файлах. Код писать последним и только для решений.
6. **Собирать и смотреть после каждого шага** (`build_mod`, `start_game` и `swap_mod`), а не в конце.
7. **Пройти список из шага 2** и записать отличия от оригинала в README мода.

### Код оригинала

`read_original` показывает мод и без исходников: список пакетов, класс, один метод с его лямбдами или текстовый файл. Это не исходник, а пересказ байт-кода: имена, которые компилятор выбросил, выглядят как `arg0` и `var3`, комментариев нет. Числа, условия и порядок действий в нём точные. `search_original` находит строки по словам: кто вызывает метод, где стоит число, где упомянут id.

Вверху каждого ответа сказано, что лицензия разрешает делать с кодом. Прочитать код, чтобы понять поведение, и перевести его на Rust — разные вещи.

### Id и числа игры

Не пишите id блоков, предметов, тегов и звуков по памяти: между версиями они меняются. `search_game` ищет по части id или английского названия, `read_game` показывает состояния и числа блока, компоненты предмета, его теги и рецепты, JSON рецепта, таблицы лута или биома и все формы команды. Данные берутся из вашей игры. Картинки оттуда можно смотреть, но нельзя класть в мод.

Не переводите классы по одному. Иерархии блоков, предметов и экранов, пакеты, регистрация, библиотеки настроек в порте обычно исчезают: их работу делает движок. AppleSkin и Zoomify — это несколько описаний при запуске.

## Чем заменить

| В оригинале | Здесь | Где читать |
|---|---|---|
| `Item`, `Block` | `[[items]]` и `[[blocks]]` с `like` — предметом или блоком игры, чьё поведение берётся | MODS «Блоки и предметы в `mod.toml`» |
| предмет с зарядом, инвентарём, удержанием | `charge`, `inventory`, `use`, `carried` и `item-handler` | MODS «Предметы, которые что-то делают» |
| `BlockEntity`, меню со слотами | `[[machines]]`; ход всех машин — один вызов `machine-handler` | MODS «Машины в `mod.toml`» |
| `ISpecialArmor`: броня берёт долю удара и платит за неё зарядом | `[items.charge.absorbs]` (API 0.4.226): `share` — `AbsorbRatio`, `cost` — заряд за единицу урона, `overdraw` — во сколько раз `AbsorbMax` больше того, на что хватает заряда. `getArmorDisplay` — `shown_armor` у `[[items]]` (API 0.4.226). | MODS «Броня, которая платит зарядом» |
| `setCreativeTab` вкладки другого мода | `[[tab_items]]` (API 0.4.226) | MODS «Предметы во вкладке другого мода» |
| Полоска заряда цвета прочности (`setMaxDamage(27)` и `getRGBDurabilityForDisplay` электропредметов IC2) | API 0.4.226: `color = "wear"` в `[items.charge]` |
| Заряд у чужой вещи, ванильной брони (`IBackupElectricItemManager` IC2) | API 0.4.226: ключ `tachyon_charge_max` в `custom_data` стопки |
| Полоска заряда видна только при неполном заряде | API 0.4.206. В `[items.charge]` задайте `hide_full = true`. Клиент сам сравнивает заряд с ёмкостью стопки. Для собственной строки о заряде добавьте `line = false`. |
| Инструмент без заряда копает как рука, а меч без заряда бьёт как рука (`ElectricItem.manager.canUse` в `getDestroySpeed` и `getAttributeModifiers` у IndustrialCraft 2) | API 0.4.226. В `[items.charge]` задайте `works_from` — наименьший заряд, с которым предмет работает. |
| Зарядом одного предмета питается экипировка | API 0.4.204. Вызовите `items::distribute_charge(player, source, &targets, limit)` с номерами слотов. Список до 64, повторы пропускаются. Для пары действуют пределы `extract` и `receive` из `[items.charge]`. Через `portable = false` отключите приём от других предметов, через `filled` задайте замену при полном заряде. | `items` |
| Сохранение заряда при улучшении | API 0.4.204. `tachyon:crafting_shaped_charged` использует поля обычного фигурного рецепта, суммирует заряд по одной вещи из каждой ячейки и ограничивает ёмкостью результата. | Рецепт |
| Рецепт переносит цвет брони или другие данные ингредиента (`ColourCarryingRecipe`) | `"tachyon:carry": ["minecraft:dyed_color"]` в обычном рецепте (API 0.4.226) | MODS «Компоненты ингредиента в результате» |
| Инструмент, который крафт изнашивает: `hasContainerItem` / `getContainerItem` с уроном | API 0.4.226. `craft_wear` у `[[items]]`; `"tachyon:consumes": true` у рецепта, который забирает и его. | Рецепт |
| Рецепт кодом, который возвращает ту же вещь с другим NBT: пополнение (`GradualRecipe` в IC2), крепление ранца к броне | API 0.4.226. `tachyon:crafting_refill` и `tachyon:crafting_attach`. | MODS «Рецепт, который чинит или дополняет вещь» |
| Ускоренное сгорание топлива | API 0.4.204. В `[machines.generator]` укажите число печных тактов в `burn_step`. `warmup = true` тратит первый ход на загрузку. | Генератор |
| Измельчитель мобов | API 0.4.204. `machines::strike_in(&block, min, max, &weapon, damage)` бьёт случайную цель в пределах `reach` без пересылки списка мобов. Игроки и стойки исключены. | Машины |
| Перенос времени, полки и снаряды | API 0.4.204. `world::add_day_time(dim, ticks)` меняет часы измерения. `world::bookshelves(dim, pos)` считает доступные полки. При попадании `projectiles::carried_by` ещё читает стопку удаляемого снаряда. | Мир и снаряды |
| Магнит в инвентаре, особая стрела | API 0.4.205. В обработчике переносимых вещей вызовите `lying::attract(&player.uuid, 8, 4, &[])`. Радиусы предметов и опыта задаются отдельно. Для снаряда с боеприпасом укажите модель его id в `models/entity/*.mdl`. Модель смотрит вдоль −Z, клиент поворачивает её по полёту, `shake` передаёт оставшиеся тики дрожания. | Предметы и снаряды |
| Большой склад при печи или верстаке | В `[[machines]]` задайте `tick_slots = [234, 235]` для двух рабочих слотов после 234 ячеек склада (API 0.4.204). Номера сохраняются. Полный снимок для разгрузки партии даёт `machines::get`. | MODS «Слоты в ходе машины» |
| `BlockEntityRenderer` | `[machines.look]` и модель `.mdl` | MODS «Как машина выглядит» |
| модель моба или машины, построенная кодом Java: `createBodyLayer` (`MeshDefinition`, `CubeListBuilder`, `PartPose`, `LayerDefinition`), `ModelRenderer` и `ModelBox` 1.7.10–1.12, `AdvancedModelBox` Citadel (Alex's Mobs) | `.mdl`, который делают `import_files` и `read_models`: части, коробки, развёртка, повороты, размер текстуры, а с ними и движения (`setupAnim`, `setRotationAngles`, аниматоры и `ModelAnimator` Citadel, `AnimationDefinition`) — сценарий `anim` и `motion` | «Модели из кода Java» ниже, MODS «Формат `.mdl`» |
| модели Wavefront: `AdvancedModelLoader.loadModel`, `IModelCustom` и `renderPart` (1.7.10), `OBJLoader`, `"loader": "neoforge:obj"`, `"forge:obj"` | `"tachyon:obj"` в модели блока и предмета; части, которые двигаются или рисуются поодиночке, — `mesh <файл> group <имя>` в `.mdl` (API 0.4.166); текстуры вместо `.mtl` называет модель | MODS «Блоки и предметы в `mod.toml`», «Формат `.mdl`» |
| `TheEndPortalRenderer`, `RenderType.endPortal`, `TileEntityEndPortal` и свои копии его слоёв (дыры и зеркала Thaumcraft) | текстура `tachyon:end_portal` или `tachyon:end_gateway` (API 0.4.166) | MODS «Блоки и предметы в `mod.toml`» |
| картинки на стенах вокруг блока (`BakedModel` или `BlockEntityRenderer` с `ModelData`: `PaintSplotchesBakedModel` AE2, ярлыки, граффити) | `[machines.stickers]` и `machines::set_stickers` (API 0.4.158) | MODS «Наклейки» |
| `BlockEntityRenderer`, который пишет на стороне блока (`Font.drawInBatch` в повёрнутой `PoseStack`) или кладёт на неё плоский предмет (`ItemDisplayContext.GUI`): табло, ящик с наклейкой | `scene`, операции 9 и 10 (API 0.4.138), в SDK — `Drawing::flat_label`, `flat_item` | MODS «`scene` — рисование в мире» |
| часть на кабеле, которая показывает вещь и сколько её: мониторы хранилища и обмена AE2 (`AbstractMonitorPart`, `renderDynamic`, `onUseWithoutItem`, `onClicked`) | `machines::set_part_screen`, `uses` и `hits` в `[machines.on_bus]` (API 0.4.155), удар — `block-hit-handler` | MODS «Части модов с кодом» |
| фасады AE2 на кабеле (`FacadeItem`, `IFacadePart`, `FacadeContainer`): плита с видом блока на стороне шины | `machines::set_facade`, `facade_at` (API 0.4.141) у своей шины мода; снимать их и ронять предметы — коду мода. С API 0.4.174: место фасада до установки (`facade_of`, `machines::preview_parts`), прозрачные фасады с инструментом в руке (`through_facades`, `frame`), удар ключом по фасаду (`facade_hits`) | MODS «Своя шина мода» |
| части на кабеле AE2 (`IPart`, `IPartItem`), их модели `IPartModel` с вариантами «выключено», «включено», «есть канал», цвет по `AEColor` и `tintindex`, `BakedModel` с подменой текстур | машина с `part` и `[machines.on_bus]`; слои `[[machines.on_bus.layers]]` выбирают модель, а с API 0.4.136 и цвет граней (`tints`) и текстуру (`textures`) по числам вида, которые ставит код (`machines::set_part_looks`) | MODS «Части модов с кодом» |
| звук работающей машины (`TickableSoundInstance` у блок-сущности, гул по кругу, пока машина активна), дым и искры в `animateTick` | `[machines.working]`: звук каждые `every` тиков, звуки начала и конца, частицы, пока число машины не 0 | MODS «Звук и частицы работы» |
| `Block.animateTick`, `BlockEntityRenderer` ради искр, частицы части на кабеле (`IPart.animateTick` AE2) | `[[blocks.sparks]]` и `[[machines.on_bus.sparks]]` (API 0.4.174): состояние, место, разброс, скорость | MODS «Искры вокруг игрока» |
| частицы, которые `TileEntity.updateEntity` 1.7.10 делает на клиенте каждый тик с шансом по расстоянию до камеры, только со стороны камеры и крупнее вдали (`TilePortalBlock` Draconic Evolution) | `odds`, `toward_camera`, `widen` у `[[blocks.sparks]]` (API 0.4.218) | MODS «Искры вокруг игрока» |
| `isSignalSource`, `getSignal`, `getDirectSignal`, `canConnectRedstone` машины (уровень заряда, «работает» на выход) | `[machines.signal]`: сигнал по числу машины или по его доле от `max`, стороны как у портов, `strong`; с API 0.4.140 и у частей на шине (`IPart.isProvidingWeakPower` в AE2) | MODS «Сигнал редстоуна» |
| `hasAnalogOutputSignal`, `getAnalogOutputSignal` по энергии или баку (`ItemHandlerHelper.calcRedstoneFromInventory` — это уже по умолчанию) | `[machines.comparator]`: число машины из `max` | MODS «Что читает компаратор» |
| провайдеры Jade (`IBlockComponentProvider`, `IServerDataProvider`) и The One Probe (`IProbeInfoProvider`): энергия, жидкость, ход работы у прицела | `[[machines.probe]]`: строки с `{числами}`, полосы, `when`; данные шлёт сервер, пока игрок смотрит | MODS «Сведения при взгляде» |
| блок, который уносит содержимое в предмете (`copy_components` в луте, `BlockItem` с данными, «keeps inventory»); слот, где ведро наполняет бак | `keep = true` у `[[machines]]`; `bucket` и `out` у слота | MODS «Крышка и заряд», «Порты машин» |
| энергия, жидкости, трубы; предметы и жидкость, видные в прозрачных трубах | `[[machines.ports]]`, `[[fluids]]`, `[[pipes]]`; `shows` и `pace` у трубы | MODS «Сети: энергия, жидкости, предметы» |
| бак с несколькими жидкостями (`FluidTank` плавильни Tinkers', общий объём на несколько жидкостей) | порты одного `pool` в `[[machines.ports]]`: у каждого своя жидкость, место общее (API 0.4.103) | MODS «Порты машин» |
| `FakePlayer`: машина ставит блоки, применяет предметы к блокам, ломает их инструментом | `machines::place`, `machines::use_on`, `machines::dig` с предметом из слота машины | MODS «`machines` — машины» |
| `FakePlayerFactory.get` с профилем хозяина и `Level.mayInteract`; `Block.setPlacedBy`, `setOwner(player)` у блок-сущности | `keeps_owner = true`, `machines::owner_of`, `world::may_change` (API 0.4.174) | MODS «Машины в `mod.toml`», «Чья машина» |
| `FakePlayer`: машина бьёт мобов оружием, мобы умирают «от игрока»; пылесос предметов и опыта | `machines::strike`, `machines::pick_up`, `machines::pick_up_experience` | MODS «`machines` — машины» |
| `FakePlayer.attack` с неполной силой удара (`attackStrengthTicker`, `resetAttackStrengthTicker`): машина бьёт чаще, чем оружие готово | `machines::strike_charged(&blow, charge)` (API 0.4.184): урон и прибавка чар по силе, как у игрока | MODS «`machines` — машины» |
| `FakePlayer` у моба: голем, который поливает, сеет, удобряет, копает киркой, доит и стрижёт (`FakePlayerFactory.get` с предметом моба в руке, `ItemStack.useOn`, `Mob.interact`) | `world::use_item`, `world::dig_with`, `entities::use_item` (API 0.4.166): предмет даёт и забирает сам мод | MODS, таблицы `world` и `entities` |
| слот зарядки или батарейки в машине: предмет с `IEnergyStorage` или `ENERGY` capability заряжается от машины или питает её | `charges` или `drains` у слота с `rate` и `out`; предмет — `[items.charge]` | MODS «Порты машин» |
| настройка сторон машины игроком, авто-выталкивание, режим редстоуна в меню машины | `[machines.faces]` и `redstone` у `[[machines]]`, кнопки меню с `value` | MODS «Стороны и редстоун» |
| цветные кабели AE2 (`AEColor`, `ColoredPart`), покраска труб Mekanism (`IColorable`): трубы разных цветов не соединяются, краситель перекрашивает | `colors` у `[[pipes]]`: блок трубы на каждый цвет; краситель или `c:dyes/<цвет>` в руке | MODS «Цветные трубы» |
| машина, которая только перерабатывает по рецептам своего типа: дробилки, печи, смесители (`ProcessingMachine`, `TileEntityElectricMachine` Mekanism, машины Thermal, `AbstractFurnaceBlockEntity`) | `[machines.process]`: тип рецептов, слоты, баки, `progress`, `time` и `use`; кода не нужно | MODS «Машина по рецептам без кода» |
| ящики Storage Drawers, корзины Mekanism (`BinBlockEntity`), бочки на тысячи одного предмета | `[machines.drawer]` (API 0.4.216): отделения 1, 2 или 4, ёмкость `stacks` и `times`, щелчки, воронки, трубы и вид переда делает движок, кода не нужно; так перенесён сам Storage Drawers, он идёт с игрой | MODS «Ящики» |
| загрузчики чанков (Chunk Loader Mekanism, ChickenChunks, `ForgeChunkManager`/`TicketController` у блоков) | `loads_chunks` у `[[machines]]`; включать и выключать из кода — `world::force_chunk` | MODS «Чанки без игроков» |
| угольные генераторы, динамо Thermal, генераторы на топливе (`getBurnDuration`/`AbstractFurnaceBlockEntity.getFuel`) | `[machines.generator]`: слоты `fuel`, число `burning`, энергия `makes` за тик; время — как у печи или из рецептов типа мода | MODS «Генератор без кода» |
| переносные баки и ячейки жидкостей (`IFluidHandlerItem`, `FluidUtil` у предметов), наполнение в слотах бака | `[items.fluid]`; слоты с `charges`/`drains` порта жидкости; из кода — `items::fluid`, `items::set_fluid` | MODS «Предметы, которые что-то делают» |
| `FluidUtil.interactWithFluidHandler`, `FluidUtil.tryPickUpFluid`/`tryPlaceFluid`: бак в руке по жидкости в мире, котлу или машине | ничего: предмет с `[items.fluid]` в руке работает как ведро | MODS «Предметы, которые что-то делают» |
| ящики 2×2, сжимающие ящики и контроллер Storage Drawers, его улучшения и ключи | `parts`, `compact`, числа `lock`, `void`, `vend`, `unlimited`, `counts`, `conceal`, `suspend`, `priority`, `bars`, `light`, `balance`, `signal` у `[machines.drawer]`; `[machines.drawer_control]`; числа меняет код мода по улучшениям в слотах | MODS «Ящики», «Контроллер ящиков» |
| области щелчка рецептов JEI/REI/EMI (`IGuiHandlerRegistration.addRecipeClickArea`) | `[[machines.menu.recipes]]` с `at` и `types` | MODS «Машины в `mod.toml`» |
| перенос рецепта JEI в станцию, чьи слоты меняются (`IRecipeTransferInfo.getRecipeSlots` Tinker Station по выбранному инструменту) | каталог кладёт в видимые сейчас слоты `input`; свои места — `menus::set_recipe_slots`, их видит `menus::recipe_slots` (API 0.4.180) | MODS «`menus` — слоты» |
| слоты улучшений Mekanism (`IUpgradeTile`, скорость и энергия), аугменты Thermal, улучшения ёмкости | `[[machines.upgrades]]`: число машины от предметов в слотах (`base`, `plus`, `times`), порт с `max = "<число>"`; время и расход код берёт из чисел | MODS «Улучшения» |
| карта конфигурации Mekanism, чертёж (Redprint) Thermal, карта памяти: перенос сторон, редстоуна и настроек с машины на машину | предмет в `tachyon:settings_cards`; `settings` у `[[machines]]`, кода не нужно | MODS «Карта настроек» |
| `IItemExtension.doesSneakBypassUse`: с Shift и этим предметом в руке блок всё равно работает | тег предметов `tachyon:sneak_uses_blocks` (API 0.4.165) | MODS «Предмет, который не мешает блокам» |
| гаечный ключ на машине: поворот (`IWrenchable`, `rotate` блока) и разборка с Shift в инвентарь с содержимым (Mekanism, Thermal, IC2) | ключ — любой предмет в `c:tools/wrench`, кода не нужно; `turns` у блока, `keep` у `[[machines]]`, `wrench = false` выключает | MODS «Гаечный ключ» |
| гаечный ключ, закрытые стороны труб, фильтры и приоритеты труб для предметов, энергии и жидкостей | ключ — любой предмет в `c:tools/wrench`; `side` у `[[pipes]]` и машина `runs = "pipe_side"` | MODS «Трубы и провода» |
| `FlowingFluid`, `LiquidBlock`, `BucketItem` | `[[fluids]]` с `flows` и `bucket`, ведро — предмет с `like = "minecraft:water_bucket"` | MODS «Жидкости» |
| `BlockFluidFinite` и жидкости с отрицательной плотностью (`setDensity`, `setGaseous`) Forge: лужа, которой столько, сколько налили, газ под потолком | `finite` и `rises` у `[[fluids]]` (API 0.4.153) | MODS «Жидкости» |
| `BlockFluidClassic` Forge: источники только те, что налили | `sources = false` у `[[fluids]]` (API 0.4.226) | MODS «Жидкости» |
| бутылка жидкости, наполнение бака из бутылки и раздатчиком, котёл на трубе | `bottle` у `[[fluids]]`; бутылки, раздатчики и котлы работают без кода | MODS «Порты машин», «Трубы и провода» |
| рецепт с жидкостями (`FluidIngredient`, `SizedFluidIngredient`, `FluidStack` в результате) | `{"fluid": …, "amount": …}` в `ingredients` и `results` файла рецепта; `recipes::find_with_fluids` с баками машины | MODS «`recipes` — рецепты» |
| жидкость с данными (`FluidStack` с NBT: зелье в `PotionFluidType` Tinkers', `EmptyFluidWithNBTTransfer`, вёдра и бутылки зелий, результат плавки с `nbt`) | номер жидкости с данными: `networks::number_of`, `data_of`, `tank_numbers_at`, `pour_number_at`, `draw_number_at`; `components` у `[[fluids]]` для вёдер и бутылок (`bottle = "minecraft:potion"`); `components` у жидкости в файле рецепта; `items::fluid_number` (API 0.4.180); в мире — ведро с компонентами выливает источник с данными, `world::fluid_number_at`, `put_source_number`, `take_source_number`; `FluidUtil.getFluidContained`, `tryFillContainer` — `items::vessel_fluid`, `filled_vessel`; жидкость с данными строкой — `id{данные}` в терминалах, картинках `config` и рецептах каталога; вода и лава с данными в котлах (API 0.4.182) | MODS «Жидкости» |
| многоблочная машина: контроллер, рисунок из блоков (`BlockPattern`), бак или реактор из корпуса, люки и клапаны | `[machines.structure]`: `pattern` с `key` или коробка `walls`, `frame`, `inside`, без крыши — `roof = false` (API 0.4.100; плавильня Tinkers'); `hatches`, `formed`, `size`, `count`; бак размером с коробку — `volume` и `max = "<число>"` у порта; одна модель на всю машину — `whole = true` в `[machines.look]` | MODS «Машины в `mod.toml`», «Машины из нескольких блоков», «Одна модель на всю машину» |
| многоблочная машина, форму которой знает только её код (реактор IndustrialCraft 2: камеры на гранях, порты в корпусе) | `[machines.structure]` с `code = true` и `machines::set_hatches` (API 0.4.226) | MODS «Машины в `mod.toml`» |
| кинетика Create: `IRotate` (`hasShaftTowards`, `getRotationAxis`), `KineticBlockEntity`, `RotationPropagator`, `KineticNetwork`; валы (`ShaftBlock`), шестерни (`ICogWheel`, `CogWheelBlock`), коробка передач (`GearboxBlock`) | `[machines.rotation]` (API 0.4.185): `shafts`, `cog`; скорость, нагрузка и сила сети — в числа машины (`speed`, `stress`, `limit`), с дробью — `machines::rotation_of` | MODS «Вращение: валы и шестерни» |
| источник и нагрузка Create: `GeneratingKineticBlockEntity` (`getGeneratedSpeed`, `calculateAddedStressCapacity`), `calculateStressApplied`, `BlockStressValues` (`setImpact`, `setCapacity`, `GeneratedRpm`) | `makes`, `capacity`, `impact` у `[machines.rotation]`: число или число машины, которое меняет код (водяное колесо по течению, мотор по сигналу) | там же |
| реверс, муфта, цепной редуктор Create (`SplitShaftBlockEntity`, `GearshiftBlockEntity`, `ClutchBlockEntity`, `getRotationSpeedModifier`) | `ratio` и `cut` у `[machines.rotation]`: проценты задней половины и разъединение | там же |
| машина Create, которая работает от вращения: жернов (`MillstoneBlockEntity`, `getProcessingSpeed`) | `turns` у `[machines.process]` | там же |
| `KineticBlockEntityRenderer`, `KineticBlockEntityVisual` (`getAngleForBe`, `rotationOffset`, `kineticRotationTransform`) | сценарий `[machines.look]` с входом `spin`: `axle.rz = spin` | там же |
| `MultiblockCuboid` Tinkers' Construct: свой тег пола (`hasFloor`), углы и рёбра, где что угодно (`hasFrame = false`), высота до 64, перепроверка по `notifyChange`, баки с топливом и другие блоки в стенах (`SmelteryComponentBlockEntity`) | `floor`, `frame = "."`, `max = [.., 64]`, перепроверка целой коробки сразу при смене её блока, `track`; из кода — `machines::structure_of` (границы, внутренность, люки, найденные блоки) (API 0.4.179) | MODS «Машины из нескольких блоков» |
| слив, жёлоб и труба плавильни (`DrainBlockEntity`, `ChuteBlockEntity`, `DuctBlockEntity` с фильтром) | роды люков `[[machines.structure.hatches]]`: `ports`, `slots`, `filter` (слот машины самого люка), `menu = false`; ведро щелчком по люку (API 0.4.179) | MODS «Машины из нескольких блоков» |
| `SmelteryTank`: жидкости списком, наружу `fluids.get(0)`, без дыр | порты одного `pool` с `layers = true` (API 0.4.179) | MODS «Порты машин» |
| `IFluidHandler.fill`, который решает по рецепту (`CastingFluidHandler` литейного стола) | `asks = true` у порта и `fluid-offer-handler` (трейт `FluidOffers`) (API 0.4.179); данные предложенной жидкости (зелье) — `networks::offered_numbers()` внутри обработчика (API 0.4.183) | MODS «Порты машин», «Жидкости» |
| `FluidType.Properties`: `lightLevel`, `temperature`, `viscosity`, `density`; `fluid_texture` Mantle (`still`, `flowing`, `camera`, `fog`); `FluidTooltipHandler` и `fluid_tooltips` (слитки, самородки, блоки) | `light`, `temperature`, `viscosity`, `density`, `flowing`, `fog`, `camera`, `camera_opacity`, `units` у `[[fluids]]`; из кода — `networks::traits` (API 0.4.179) | MODS «Жидкости» |
| `FluidType.Properties`: `motionScale`, `canPushEntity`, `canSwim`, `canDrown`, `canExtinguish`, `fallDistanceModifier`, `supportsBoating`; лава, которая жжёт (`LavaFluid`) | `push`, `swim`, `drown`, `extinguish`, `fall`, `boats` и `burn` у `[[fluids]]` с `flows` (API 0.4.184) | MODS «Жидкости», «Что жидкость делает с теми, кто в ней» |
| газ, который никто не чувствует, и вязкая жижа старых модов (`BlockFluidFinite` со своим `Material`, `entity.motionX *= 1.0F - getQuantaPercentage(world, x, y, z)` в `onEntityCollidedWithBlock`) | `feels = "air"` и `slows` у `[[fluids]]` (API 0.4.193) | MODS «Жидкости», «Что жидкость делает с теми, кто в ней» |
| `updateTick` своей жидкости: газ рассеивается, слизь высыхает или растёт | `random_ticks = true` у `[[fluids]]` и `block-handler` (API 0.4.193), трейт `Blocks` | MODS «Жидкости», «Случайные тики жидкости» |
| свет бака по его жидкости (`getLightEmission` с `FluidType.getLightLevel`) | `light_of` у `[[machines]]` (API 0.4.179) | MODS «Как машина выглядит» |
| `HeatingStructureBlockEntityRenderer`, `SmelteryTankRenderer`: жидкости слоями во всю внутренность, вещи плавки по клеткам | `[machines.look.inside]` с `pool` и `slots` (API 0.4.179) | MODS «Как машина выглядит» |
| датчик, прокси-бак, окошко слива с жидкостью (`tconstruct:fluid_texture`) | код читает `networks::tanks_at` соседа или `structure_of` и пишет в свои числа; бокс `[[machines.look.fluids]]` с `kind` и `max` без порта (API 0.4.179) | MODS «Как машина выглядит» |
| модели с `"loader": "mantle:connected"` библиотеки Mantle (соединённое стекло и панели Tinkers' Construct); `colors` загрузчиков `mantle:connected`, `mantle:colored_block`, `mantle:retextured` | те же файлы как есть: вид `cornerless_full` с картинками `<текстура>/<стороны>`, `"predicate": "pane"`; `colors` — цвет и `luminosity` элементов (API 0.4.179) | MODS «Блоки и предметы в `mod.toml`», «Соединённые текстуры» |
| `"loader": "mantle:retextured"` с `retextured` библиотеки Mantle, `RetexturedBlockEntity`, `RetexturedBlockItem`, `RetexturedHelper`, рецепт `mantle:crafting_shaped_retextured` (столы Tinkers' Construct из любых досок) | тот же `"loader": "mantle:retextured"` и `"retextured"` в модели блока; `retextured = true` у `[[machines]]`, блок — в `custom_data.texture` предмета; из кода — `machines::texture_of`, `set_texture`; рецепт `tachyon:crafting_shaped_retextured` с `texture` и `match_all` (API 0.4.179); сам блок машины в мире берёт картинку с API 0.4.180; маскировка с картинкой каждой стороны, как `getIcon(side)` 1.7.10, — `"tachyon:sides": true` в модели (API 0.4.222) | MODS «Как машина выглядит» |
| своё измерение, `ChunkGenerator`, `DimensionType` | файлы `dimension/` и `dimension_type/` в `data/`, генератор `minecraft:noise`, `minecraft:flat` или `minecraft:debug`; свой `ChunkGenerator` (`fillFromNoise`, `buildSurface`) — генератор `tachyon:code` и `generator-handler` (0.4.69): блоки чанка считает код, украшения и структуры — как у плоского мира, биомы — из `biome_source`, пещеры — `carvers` (0.4.70) | MODS «Своё измерение» |
| свой биом в обычном мире или Незере: `BiomeManager.addBiome` (Forge), `NetherBiomes.addNetherBiome` (Fabric), `Region` и `SurfaceRuleManager` TerraBlender | `[[world_biomes]]` (API 0.4.150): какие биомы игры уступают место, в какой доле областей и какого размера; поверхность — как у биомов без своих правил, трава и земля | MODS «Свои биомы в мирах игры» |
| свой `BiomeSource` (`getNoiseBiome`, TerraBlender и подобные) | источник биомов `tachyon:code` и `biome-handler` (0.4.70): код выбирает биом каждой клетки 4 × 4 × 4 чанка из списка `biomes` | MODS «Своё измерение» |
| свой `WorldCarver` (`carve`, `isStartChunk`) и его `ConfiguredWorldCarver` | вырезатель `tachyon:code` в `worldgen/carver` и `carver-handler` (0.4.74): старты и `probability` — как у игры, а `carve` получает все старты рядом с чанком с их `seed` (засев `WorldgenRandom` игры) и отвечает, какие блоки чанка вырезать — то, что мод ставил в `CarvingMask`; `Cuts` в SDK. `replaceable` — в файле вырезателя (0.4.99; без него режется то же, что у пещер игры), `y` нет: высоты код выбирает сам | MODS «Своё измерение» |
| свой `Feature` (`place(FeaturePlaceContext)`), `IWorldGenerator` и `GameRegistry.registerWorldGenerator` (1.7.10), `WorldGenerator.generate` | фича `tachyon:code` в `worldgen/feature` и `feature-handler` (API 0.4.193), трейт `Features`: код видит мир вокруг места и отвечает блоками; где и как часто — `placement` в `placed_feature`, в каких биомах — `neoforge/biome_modifier/`. Вместо `FeaturePlaceContext.random()` — `random` запроса | MODS «Своё измерение», «Фичи кодом» |
| блок портала, `PortalShape`, телепорт в измерение | `[[portals]]`: рамка, чем зажечь, куда ведёт; размеры проёма `min` и `max` и углы `corners` (API 0.4.100); лежачий проём в полу `lying` и проём, полный блока, `inside` (API 0.4.105) — пруд-портал Сумеречного леса | MODS «Моды-данные», «Порталы» |
| `ForgeChunkManager`, `TicketController`, `ChunkTicketType`, якоря чанков | `world::force_chunk`; с `forceNaturalSpawning` — ещё `world::spawn_in_chunk` (API 0.4.174) | MODS «`world` — блоки и места» |
| сосед через сторону: `WorldlyContainer.getSlotsForFace`, `canPlaceItemThroughFace`, `canTakeItemThroughFace`, `HopperBlockEntity.addItem`; `IItemHandler` (`insertItem` и `extractItem` с `simulate`) у NeoForge и `ItemStorage.SIDED` с `Transaction` у Fabric; счётчик изменений хранилища | `inventory::slots_at`, `insert_at`, `take_at` с `simulate`, `inventory::changes` (API 0.4.111) | MODS «`inventory` — слоты» |
| жидкости соседа через сторону: `IFluidHandler` (`fill` и `drain` с `FluidAction.SIMULATE`) у NeoForge, `FluidStorage.SIDED` с `Transaction` у Fabric, `CauldronFluidContent` | `networks::tanks_at`, `pour_at`, `draw_at` с `simulate` (API 0.4.112) | MODS «Что видит код» в «Сети: энергия, жидкости, предметы» |
| энергия соседа через сторону: `IEnergyReceiver`, `IEnergyProvider` (CoFH, RF), `IEnergyStorage` (`receiveEnergy` и `extractEnergy` с `simulate`) у NeoForge, `EnergyStorage.SIDED` у Fabric; беспроводные передатчики | `networks::stores_at`, `feed_at`, `drain_at` с `simulate` (API 0.4.176) | MODS «Что видит код» в «Сети: энергия, жидкости, предметы» |
| поля блок-сущности и состояние блока вне тика: `setChanged()` без `scheduleTick`, `level.setBlock(pos, state.setValue(LIT, true), 3)` из сети или по событию | `machines::put_values`, `put_slots`, `set_states` (API 0.4.113) | MODS «`machines` — машины» |
| кто смотрит в меню: `player.containerMenu`, `AbstractContainerMenu.removed(Player)`, `ContainerOpenersCounter`, `player.closeContainer()`; `PlayerContainerEvent.Open` и `Close` у NeoForge, `ScreenHandler.onClosed` у Fabric | `machines::menu_of`, `viewers`, `close_menu`, обработчик `menu-handler` (API 0.4.114) | MODS «`machines` — машины», «Кто смотрит в меню» |
| слот игрока, который нельзя тронуть, пока открыто меню (`Slot.mayPickup` с `false`, `lockPlayerInventorySlot` AE2: инструмент, чья панель стоит рядом с окном машины) | `machines::hold_slots` (API 0.4.171) | MODS «`machines` — машины» |
| результат верстака в меню: `ResultSlot`, `AbstractContainerMenu.slotsChanged` и `quickMoveStack`, `CraftingMenu.slotChangedCraftingGrid` | слот `kind = "shown"`, обработчик `menu-slot-handler`: `changed`, `take_shown` (API 0.4.115) | MODS «Ход посреди клика» |
| слот, который не берёт вещь по своему правилу: `Slot.mayPlace`, `isItemValid`, `AppEngSlot` | `accepts`, `most`, `when` у `[[machines.slots]]`; что берёт слот от этого игрока, пока меню открыто, — `machines::limit_slots` (API 0.4.194); если правило знает только код — `machines::rule_slots` (API 0.4.195) и `machines::refuse_click` в `slots_changed` (API 0.4.174) | MODS «Ход посреди клика» |
| фильтры с количеством и жидкостью: `GenericStack` и `ConfigInventory` AE2, слоты-призраки (`FakeSlot`) с количеством | слоты `config` с `amounts`, `max_items`, `max_fluid`; `machines::picture_at`, `set_pictures` (API 0.4.116) | MODS «Условия, страницы и числа в меню» |
| терминал хранилища: список всех вещей сети с поиском, сортировкой и прокруткой (`MEStorageScreen` и `Repo` AE2, `GridScreen` и `GridView` Refined Storage, `StorageControllerScreen` и прочие) | `[machines.menu.terminal]` у своей машины, `terminals::set_rows`, `set_status`, обработчик `terminal-handler` (API 0.4.155): список рисует клиент, мод шлёт только изменившееся; вид и слова — `[terminals]` | MODS «Список из кода мода» |
| настройки списка, закреплённый ряд и сообщение о готовом заказе (`TerminalSettingsScreen`, `PinnedKeys`, `PendingCraftingJobs` и `FinishedJobToast` AE2), причина тёмного терминала (`ILinkStatus`), поиск, общий с JEI, REI или EMI | кнопка с `does = "settings"`, `terminals::tell_job`, `terminals::set_reason`; у мода с каталогом вещей — `gui::share_search` (API 0.4.170) | MODS «Список из кода мода», «Окно терминала» |
| галочка со словами в меню (`AECheckbox`, `Checkbox`), кнопка, которая с Shift делает другое, страницы в меню предмета | `next`, `label`, `overs` у кнопок, `opens` вместе с `value`, `pages` в `[items.inventory.menu]` (API 0.4.170) | MODS «Галочки, настройки списков и вещь внутри предмета» |
| предмет, который с Shift или в своём слоте рисуется другой вещью (шаблоны AE2, `IItemDecorator`, `ItemProperties` с `Screen.hasShiftDown()`) | `shows` у `[[items]]` и у слотов (API 0.4.170) | MODS «Галочки, настройки списков и вещь внутри предмета» |
| поле для числа в меню: `NumberEntryWidget` AE2, счётчики Mekanism и Refined Storage с «+1», «+10», суммы в поле, жидкость в вёдрах | `[[machines.menu.numbers]]` (API 0.4.167: суммы, `high` для 64 бит, `unit_of`, кнопка `sets`) |
| значок в пустом слоте (`Slot.getNoItemIcon`, `setBackground`), подсказка пустого слота, список подходящих улучшений, кнопка справки GuideME | `icon`, `tooltips`, `tells` у слотов и картинка `help` в `[terminals.pictures]` (API 0.4.167) |
| поле для текста в меню: `EditBox` и пакет с его текстом (`AnvilScreen`, `ServerboundRenameItemPacket`, `QuartzKnifeScreen` AE2, `AETextField`) | `name` у меню машины или предмета и `menu-text-handler` (API 0.4.158), трейт `MenuText` | MODS «Текст в меню» |
| `Item.overrideStackedOnOther`, `overrideOtherStackedOnMe` (мешки, рюкзаки и колчаны, которые набивают щелчком в инвентаре) | `stacking-handler` (API 0.4.157), трейт `Stacking` | MODS «Предмет на предмете» |
| терминал или рюкзак в руке с экраном-списком и сеткой крафта (`WirelessCraftingTermMenu` и `MEPortableCellMenu` AE2, беспроводная сетка Refined Storage) | `[items.inventory.menu.terminal]`, слоты `shown` у предмета и `menu-slot-handler` (API 0.4.157); в `viewing` — `slot` вместо блока | MODS «Список из кода мода», «Ход посреди клика» |
| блок с двумя экранами: по одной стороне список содержимого, по другой слоты (`MEChestBlockEntity.openGui` и `openCellInventoryMenu` AE2, два `MenuType` у одного блока) | `[machines.menu]` и `[machines.terminal]` у одной машины, второе открывает `terminals::open` (API 0.4.156), а щелчок по стороне слышит `block-interact` | MODS «Список из кода мода» |
| окно состояния сети (`NetworkStatusScreen` AE2) | `[machines.menu.status]` у машины мода, `machines::show_status` (API 0.4.117); у любого блока его открывает `machines::open_status` (API 0.4.158) | MODS «Окно сети» |
| ячейки в накопителе: `DriveBlockEntity`, `IChestOrDrive.getCellStatus` и модели ячеек AE2 | `bays` у блока, `machines::set_bays` (API 0.4.118) | MODS, таблица `machines` |
| свой сигнал по сторонам и чтение входа: `Block.getSignal`/`getDirectSignal` с `Direction`, `isSignalSource`, `Level.getSignal(pos, dir)`, `ToggleBus`/`LevelEmitter` AE2 | `machines::set_signals`, `signal_in` (API 0.4.119) | MODS «Сигнал редстоуна» |
| блок, который слышит соседей (`neighborChanged`), и блок-сущность, которая знает, загружен ли её чанк (`BlockEntity.onLoad`, `onChunkUnloaded`, `setRemoved`; `ServerChunkEvents.CHUNK_LOAD` и `CHUNK_UNLOAD` у Fabric) — для сети машин в памяти мода; слушатель перезагрузки (`AddReloadListenerEvent` у NeoForge, `ServerLifecycleEvents.END_DATA_PACK_RELOAD` у Fabric) | `neighbors = true` у `[[machines]]`, `machine-life-handler` (`loaded`, `unloaded`), `data-reload-handler` (API 0.4.110) | MODS «Машины в `mod.toml`», «Перезагрузка во время игры» |
| правила сторон и предметов у слотов, которые считает код: `WorldlyContainer.getSlotsForFace`, `canPlaceItemThroughFace`, `canTakeItemThroughFace`, свой `IItemHandler` на сторону с `isItemValid` и `extractItem` | `gates = true` у `[[machines]]` и `machines::set_gates`; слот только для игроков — `hoppers = false` (API 0.4.147); предел, который меняется на ходу (`IItemHandler.getSlotLimit`), — `machines::set_limits` (API 0.4.149) | MODS «Ворота слотов» |
| блок-сущность, чьё содержимое живёт в памяти, а пишется при сохранении (`saveAdditional`, `BlockEntity.setChanged`): ячейки AE2 (`StorageCell.persist`, `DriveBlockEntity.saveAdditional`), ящики и резервуары с большими числами | `settles = true` у `[[machines]]`, `machine-settle-handler`, `inventory::revision` (API 0.4.147) | MODS «Что мод держит в памяти» |
| сведения о предметах и блоках: `ItemStack.getMaxStackSize`, `getMaxDamage`, `FuelValues.burnDuration`, `Item.getCraftingRemainder`; `BlockState.getDestroySpeed`, `Block.getExplosionResistance`, `requiresCorrectToolForDrops`, `canBeReplaced`, `getLightEmission`, `hasBlockEntity`; `Level.getMinY` и `getHeight`; `Level.mayInteract` с `Player.mayBuild` перед тем, как менять блок за игрока | `items::info`, `world::block_info`, `world::bounds`, `world::may_build` (API 0.4.109) | MODS «`world` — блоки и места», «`items` — заряд, жидкость, инвентарь в предмете, удержание» |
| слоты Curios, Trinkets, Accessories, косметические слоты (Cosmetic Armor) | `[[equipment_slots]]`; слот как броня игры — `acts_as`; косметика вместо брони — `shows_as` (API 0.4.106); меню открывает своя клавиша, чары для любого слота действуют и без `acts_as` | MODS «Предметы, которые что-то делают» |
| меню со слотами, которые у игрока свои, без предмета и блока: `SimpleMenuProvider` с контейнером в данных игрока (`attachments`, capability), инвентарь способности Origins | `[[player_menus]]` и `machines::open_player_menu` (0.4.92); слоты читает и меняет `machines::player_menu_contents` и `set_player_menu_slot` | MODS «Свои меню игрока» |
| меню моба со слотами: `Container` и `AbstractContainerMenu` у `Mob` (голем, вьючное животное мода), `Mob.openCustomInventoryScreen`, `SimpleContainer` в `addAdditionalSaveData` | `[[entity_menus]]` и `entity_menus::open` (API 0.4.150); слоты и числа — `contents`, `set_slot`, `insert`, `value`, `set_value`; кнопки — `entity-menu-handler` | MODS «Меню у сущностей» |
| режимы и фильтры предмета с меню: кнопки рюкзака Sophisticated Backpacks, которые пишут в `ItemStack` NBT или компонент, слоты-фильтры в меню предмета | `values` у `[items.inventory]`, `items::value` и `items::set_value`, слоты `config` у предметов и машин с кодом (0.4.95) | MODS «Числа и фильтры предмета» |
| слот, который держит больше стопки: `Slot.getMaxStackSize` больше предела предмета, улучшения стопок Sophisticated Backpacks, большие сундуки | `stacks` у слотов машин, `[items.inventory]` и `[[player_menus]]` (0.4.93) | MODS «Больше стопки в слоте» |
| права плагинов: `player.hasPermission("x.y")`, узлы в `plugin.yml`, Vault и API LuckPerms | `permissions::declare` в `init` и `permissions::check`; узел любого мода — `permissions::has` (0.4.94); сам мод прав (группы, выдача) — `permissions::set_grants` и `permissions::set_level` (0.4.94), пример — плагин `perms` | MODS «`permissions` — права» |
| `Item.getArmorModel` (Forge), `IClientItemExtensions.getHumanoidArmorModel` (NeoForge), `ArmorRenderer` (Fabric): броня со своей моделью в обычных слотах | `[items.worn]` у предмета с `equippable` (API 0.4.150) | MODS «Как выглядит надетое» |
| `VillagerProfession`, `PoiType` и `PoiTypes`, `VillagerTradesEvent`, `TradeOfferHelper` (Fabric), `VillagerRegistry` старых версий | `[[professions]]` (API 0.4.153); сделки — там же или файлами `trade_set` и `villager_trade` | MODS «Профессии жителей» |
| `ICurioRenderer`, `TrinketRenderer`, `ArmorModel`, `RenderLayer` над игроком | `[items.worn]` с моделью `.mdl` или самим предметом на части тела; слои — `[[player_layers]]` и `game::show_layer`; анимации слоя из кода (`setupAnim` по своим числам) — `mobs::set_variable` и `mobs::play` с UUID игрока (API 0.4.108) | MODS «Как выглядит надетое» |
| свой тип рецептов | `[[recipe_types]]` и файлы в `data/` | MODS «`recipes` — рецепты» |
| плагин JEI, REI, EMI | рецепты машин видны сами, остальное — `assets/<мод>/catalog/*.json` (с API 0.4.179 и жидкости, компоненты) или из кода | MODS «Файлы для каталога» |
| категория JEI с рецептами из кода (`IRecipeCategory`, `registerRecipes`: литьё, сплавы, плавка мобов, сборка инструмента) | `catalog::set_recipes` (API 0.4.179): входы и выходы — стаки с компонентами, теги, жидкости, сущности, с шансами и пояснением; вид — `catalog::set_kind_look` | MODS «Рецепты из кода» |
| свои загрузчики данных: `SimpleJsonResourceReloadListener`, `MergingJsonDataLoader` Mantle, `AddReloadListenerEvent` | `pack-files` (API 0.4.179): `files`, `stacked`, `copies` любой папки дата-паков; читать на `server-started` и `data-reloaded` | MODS «`pack-files` — свои данные из дата-паков» |
| синхронизация данных с клиентом (`OnDatapackSyncEvent` и свои пакеты `Update…`) | `client_data` в `mod.toml` (API 0.4.179): клиентская половина читает те же папки `pack-files` и слышит `data-reloaded` | MODS «`pack-files` — свои данные из дата-паков» |
| рецепты на клиенте (`RecipesUpdatedEvent`, `ClientLevel.getRecipeManager()`) | `recipes::get`, `of_kind` и `find` на клиенте (API 0.4.179); `find_with_fluids`, `craft`, `smith`, `cuts`, `craft_by` и `needs_of` на клиенте (API 0.4.184): превью результата станции, книга рецептов машины | MODS «`recipes` — рецепты», «На клиенте» |
| загрузчики ресурсов клиента (`RegisterClientReloadListenersEvent`, `SimplePreparableReloadListener` над `assets`) | `resource-files` и `resource-reload-handler` (API 0.4.179) | MODS «Клиентские моды» |
| команды и генераторы, которые пишут паки во время игры (`GeneratePackHelper` Mantle, картинки из картинок) | `resource-files`: `read_picture`, `make_pack`; `pack-files`: `make_pack` (API 0.4.195) | MODS «Свои файлы ресурсов», «`pack-files`» |
| условия загрузки (`ICondition`, `forge:conditions`, `forge:conditional`, `CraftingHelper.register`, `mantle:tag_filled`, `<мод>:config`) | `neoforge:conditions` с условиями NeoForge, `tachyon:setting` по `[[settings]]` и `tachyon:tags_filled` (API 0.4.179); `import_files` переводит их сам | MODS «Условия загрузки» |
| свои типы аргументов команд (`ArgumentType` с id: материал, модификатор; `ResourceLocationArgument`, `NbtTagArgument`) и подсказки из данных (`SuggestionProvider` по реестру мода) | `commands::register_typed` с `Identifier` и `Snbt`, `commands::set_suggestions` (API 0.4.179) | MODS «Команды» |
| подсказки, которые код вычисляет по набранному (`SuggestionProvider` с кодом: модификаторы инструмента в руке, материалы детали) | `suggestion-handler` (мир `suggestion-mod`, трейт `Suggestions`) и `commands::ask_suggestions(path, true)` (API 0.4.180) | MODS «Команды» |
| `IGhostIngredientHandler` JEI: предмет из списка в слот-фильтр | слоты `config` у машины; каталог перетаскивает в них сам, свой список — `menus::picture_slots` и `menus::set_picture` | MODS «`menus` — слоты» |
| `IGhostIngredientHandler` JEI в окне, которое мод рисует сам | область `gui::draw` с флагом 2; стак приходит в `MouseUp` с кнопкой 3 | MODS «Интерфейс над меню» |
| моб | `[[entities]]` с `like`, цели данными, остальное — `mob-handler` | MODS «Мобы в `mod.toml`» |
| свой `Goal` в `registerGoals` (`canUse`, `tick`, `setFlags`) | `{ do = "code", id, controls }` в `goals`; `canUse` — `mobs::want_goal`, `tick` — `mob-handler` | MODS «Мобы в `mod.toml`» |
| `goalSelector.addGoal` ванильному мобу (`EntityJoinLevelEvent`, миксин в `registerGoals`) | `[[game_mobs]]` (0.4.70): `mobs` и `goals` с `priority` — места среди его целей | MODS «Цели и поведения для мобов игры» |
| `goalSelector.removeGoal`, `getAvailableGoals().removeIf(…)`, замена цели ванильного моба, миксин, который вычёркивает поведение из `Brain` | `remove` у `[[game_mobs]]` (0.4.72): имена целей и поведений, как у их классов (`AvoidEntityGoal` — `avoid_entity`); замена — `remove` и своя цель в `goals` на том же `priority`; имена моба — `mobs::goals`; у одного моба (`removeGoal` в `EntityJoinLevelEvent` с условием) — `mobs::remove_goal` (0.4.73), сохраняется с мобом | там же |
| своё поведение в `Brain` (`BehaviorControl`, `Activity`) жителя или пиглина | у моба мода — `behaviors = [{ id, activity, priority }]` (0.4.69): поведение идёт в своём занятии, пока `mobs::want_goal` его хочет, а мозг делает остальное; у моба игры — те же `behaviors` в `[[game_mobs]]` (0.4.70), а `mobs::want_goal` с другим именем держит мозг на основном, пока двигает моба код | там же |
| снаряд: `Projectile`, `ThrowableItemProjectile`, `AbstractArrow` | `[[projectiles]]`: полёт, попадание, вид и предметы; остальное — `happenings` с `ProjectileHit` | MODS «Снаряды и частицы в `mod.toml`» |
| самонаводящийся снаряд (`tick` с поворотом `setDeltaMovement` к цели) | `homing` у `[[projectiles]]`; цель из кода — `projectiles::home_on` | там же |
| снаряд, который катится, липнет к стене или гаснет в воде (`EntityDynamite`, `EntityStickyDynamite` IndustrialCraft 2) | `tumble`, `quenched`, `through_entities` у `[[projectiles]]`, `projectiles::set_fuse` (API 0.4.226) | там же |
| снаряд, чьи числа задаёт выстрел: `getDefaultGravity` по полю, `setPierceLevel`, `setBaseDamage`, тяжёлые и заряженные выстрелы | `projectiles::tune` (0.4.89): тяжесть, сопротивление, отскоки, пробивание, урон и время жизни одного снаряда; не сохраняется | MODS «`projectiles` — выстрел из кода» |
| `ParticleType`, `ParticleProvider` | `[[particles]]` и картинки в `textures/particle/` | там же, «Частицы» |
| `ParticleOptions` с цветом и размером, `DustParticleOptions`, `DustColorTransitionOptions`, свои поля частицы (`lifetime`, `gravity`, `alpha`) | параметры у своих частиц: `color`, `scale`, с 0.4.61 `lifetime`, `gravity`, `friction`, `alpha`, `spin`, `to_color`: `mod:spark{color:[1,0,0],to_color:[0,0,1],lifetime:30}`; крошка предмета, как у `ItemParticleOption`, — `item` (API 0.4.174) | там же, «Частицы» |
| молния между двумя точками: `LightningFX`, `LightningArcFX` AE2, `FXLightningBolt` Thaumcraft | `bolt` у `[[particles]]` и параметр `to` (API 0.4.174) | там же, «Частицы» |
| свой `EntityFX` 1.7.10, который разгоняется к цели (`AdvancedSeekerParticle` Draconic Evolution), кружит вокруг своего пути, оставляет шлейф из прошлых мест, раздувается в конце | `seek`, `shrink`, `burst`, `trail` у `[[particles]]` и параметры `seek`, `around`, `spiral` (API 0.4.218); таймер, который передавали частице и по которому она росла и взлетала, — параметры `clock`, `swell`, `rise` (API 0.4.222) | там же, «Частицы» |
| частица 1.7.10 (`EntityFX`): смешивание `GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA` без записи глубины, скольжение по полу после `moveEntity`, пружина к цели (`ParticleEnergy` Draconic Evolution) | `soft`, `slides` и `pull` у `[[particles]]` с параметром `to` (API 0.4.218) | там же, «Частицы» |
| `OpenGlHelper.setLightmapTextureCoords` и `GL_LIGHTING` вокруг части модели (светящиеся роторы, предмет на своём свете) | каналы `sky_light`, `block_light`, `shade` в `.mdl` и входы `sky_light`, `block_light` (API 0.4.222): уровень — координата / 16 | MODS «Формат `.mdl`», «Свет частей» |
| `TileEntitySpecialRenderer` с `getRenderBoundingBox` = `INFINITE_EXTENT_AABB` и текстурой с `GL_REPEAT`, которая бежит по лучу | `unbounded` у `[machines.look]`, каналы `tiles` и `scroll` в `.mdl` (API 0.4.218; `tiles` до 8192 с API 0.4.222) | MODS «Как машина выглядит», «Формат `.mdl`» |
| `ParticleHandler.spawnCustomParticle(particle, range)` модов 1.7.10: частица до `range` блоков от камеры и по настройке частиц | `reach` у `[[particles]]` (API 0.4.222); частицу, которую оригинал делал на клиенте в `updateEntity` плитки, делает клиентская половина мода (`world::spawn_particles` в `Event::Tick`), а сервер говорит ей по своему каналу, где | MODS «Частицы» |
| `EntityFX`, который у цели перестаёт лететь своим путём и втягивается в неё (`EnergyBeamParticle` Draconic Evolution), или останавливается в цели и вспыхивает (`ParticleEnergy`) | `settle` и `stop` у `[[particles]]` с параметром `to` (API 0.4.222) | MODS «Частицы» |
| `updateEntity` плитки, которая каждый тик с шансом по расстоянию до камеры пускает частицу со своей скоростью (`TilePortalBlock` и `PortalParticle` Draconic Evolution) | искры блока с `odds` (до 256 блоков с API 0.4.222), `swerve`, `faster` и `ticks` (API 0.4.222) | MODS «Искры вокруг игрока» |
| `MobEffect`, `Potion`, варка | `[[effects]]` и `[[potions]]` с `brew`, остальное — `effect-handler` | MODS «Эффекты, зелья и атрибуты в `mod.toml`» |
| `canBeAffected`, `MobEffectEvent.Applicable` (запрет эффекта одному существу) | `effects::ward`; для целого типа — `immune` | там же |
| оверлей эффекта на экране (`GuiLayer`, `RenderGuiOverlayEvent` под эффектом) | `[effects.screen]`: цвет или картинка во весь экран | там же |
| постэффект под эффектом (`PostChain`, `GameRenderer.loadEffect`, шейдер Satin или Veil, пока у игрока эффект) | `[effects.screen]` с `shader = true`: функция `effect` на WGSL получает цвет мира в точке и читает любые другие; GLSL переписать на WGSL | там же |
| свой `Attribute` | `[[attributes]]`, модификаторы — как у атрибутов игры | там же |
| свой `DamageType` | файл `damage_type/` и теги в `data/` | там же |
| общие теги `c:` (`ConventionalItemTags`, `Tags.Items`), их файлы в дата-паке мода | ничего: теги Fabric и NeoForge уже есть; в паке мода — только то, что мод в них добавляет | MODS «Моды-данные» |
| `LootTableEvents`, `GlobalLootModifier` | `loot_modifiers/` в `data/` | MODS «Моды-данные» |
| события Fabric и NeoForge | `events` с фильтром и `happenings` | MODS «События» |
| команды Brigadier | `Command` из SDK | MODS «Команды» |
| настройки, Cloth Config, YACL, Mod Menu | `[[settings]]`: экран и файл делает клиент | MODS «Настройки в `mod.toml`» |
| `KeyMapping` | `keys::register`, для комбинаций — `input-handler` | MODS «`input-handler` — клавиши и мышь в мире» |
| HUD | `hud::draw`, а значки шкал и строки F3 — `overlays` | MODS «`overlays` — шкалы, подсказки еды и F3» |
| ломание блока игроком из кода (`ServerPlayerGameMode.destroyBlock`, молоты 3×3) | `world::break_as` (0.4.79): выпавшее возвращается моду | MODS «`world` — блоки и места» |
| установка блока игроком из кода (`BlockItem.place`, `Level.setBlock` с `mayBuild` и `BlockEvent.EntityPlaceEvent`) | `world::place_as` (API 0.4.146); мешает ли кто-нибудь (`Level.isUnobstructed`) — `world::is_free` | MODS «`world` — блоки и места» |
| часть на кабеле с инвентарём, баком или энергией (`IPart.getCapability`, `IPartHost`, интерфейс и приёмник AE2) | `open = true` в `[machines.on_bus]` части, её `slots` и `ports` (API 0.4.151) | MODS «Части модов с кодом» |
| установка блока машиной (`FakePlayer` с `useOn`, `DirectionalPlaceContext`, `BlockItem.place` без игрока) | `world::place_item` (API 0.4.149); из слота машины — `machines::place` | MODS «`world` — блоки и места» |
| ведро без игрока (`BucketPickup.pickupBlock`, `LiquidBlockContainer.placeLiquid`, `DispensibleContainerItem.emptyContents`, `FluidUtil.tryPickUpFluid` и `tryPlaceFluid`) | `world::take_source`, `world::put_source` (API 0.4.149) | MODS «`world` — блоки и места» |
| блок, который собирает упавшее (`BlockBehaviour.entityInside`, `stepOn`, `ItemEntity.getItem` и `setItem`) | `machines::watch_items` даёт ход, `entities::take_item` берёт (API 0.4.149) | MODS, таблицы `machines` и `entities` |
| `BlockBehaviour.entityInside`, `stepOn`, `onEntityCollidedWithBlock` и `onEntityWalking` (1.7.10) для живых: порча, шипы, целебная вода | `touch = true` у блока или жидкости и `touch-handler` (API 0.4.168), трейт `Touches` | MODS «Блоки и предметы в `mod.toml`» |
| `DropExperienceBlock`, `spawnAfterBreak` с опытом, `getExpDrop` | `experience` у `[[blocks]]` (API 0.4.168); сколько даст чужой блок, который ломает машина, — `world::block_experience` (API 0.4.178) | MODS «Блоки и предметы в `mod.toml`», «`world` — блоки и места» |
| `SaplingBlock` со своим `TreeGrower`, `BlockSapling` и `WorldGenAbstractTree` (1.7.10) | `like = "minecraft:oak_sapling"` и `[blocks.grows]` (API 0.4.169); дерево — файл `worldgen/feature`, а дерево, чью форму считает код (`WorldGenAbstractTree.generate`), — `tachyon:code` и `tree-handler` (API 0.4.178), трейт `Trees` | MODS «Блоки и предметы в `mod.toml`», «Дерево из кода» |
| листва 1.7.10, которая стоит сколь угодно далеко от ствола, пока рядом ничего не срубили (`BlockLeaves.updateTick` и `breakBlock`, флаги 4 и 8 в metadata) | `decays = "touched"` у `[[blocks]]` с `like` листвы (API 0.4.193) | MODS «Блоки и предметы в `mod.toml`», «Листва, которая ждёт» |
| листва 1.8–1.12, которую бревно держит на четырёх шагах (`BlockLeaves.updateTick`, `CHECK_DECAY`) | `decays = { steps = 4, waits = "checked" }` (API 0.4.226) | MODS «Листва, которая ждёт» |
| `MangrovePropaguleBlock` со своим деревом, `FungusBlock` и `MushroomBlock` со своей фичей и почвой (`isValidBonemealTarget`), `MangroveLeavesBlock.performBonemeal` со своей пропагулой | `like` пропагулы, грибка или гриба и `[blocks.grows]` с `trees` и `on`; у листвы — `propagule` (API 0.4.179) | MODS «Пропагула, гриб и грибок мода» |
| `GrassBlock`, `SpreadingSnowyDirtBlock`, `NyliumBlock` со своей землёй (`randomTick`, `performBonemeal`: трава и нилий Tinkers' Construct) | `like` травы, мицелия или нилия и `[blocks.spreads]` (API 0.4.179) | MODS «Трава мода» |
| `WeatheringCopper`, `ChangeOverTimeBlock`, `HoneycombItem.WAXABLES` и `AxeItem` со своей медью (платформы Tinkers' Construct) | `[blocks.weathers]` с `next` и `waxed` (API 0.4.179) | MODS «Медь мода» |
| `SkullBlock`, `WallSkullBlock` и `SkullBlock.Type` своей головы, `EntityRenderersEvent.CreateSkullModels`, `SignBlock`, `WallSignBlock`, `CeilingHangingSignBlock`, `WallHangingSignBlock` и `WoodType` своего дерева | `like` головы или таблички игры (API 0.4.179): картинка `textures/entity/<id>.png`, окно таблички — `textures/gui/signs/<дерево>.png`; своя модель головы — `.mdl` с id напольного блока, на блоке, на стене и в предмете (`tachyon:head`), уши пиглина — по входу `animation` сценария (API 0.4.180) | MODS «Головы и таблички» |
| `SlimeBlock` с `isStickyBlock`/`canStickTo` (цветные слизни Tinkers' Construct) | `like = "minecraft:slime_block"` или `honey_block`: липнет к своему виду, не к чужому липкому (API 0.4.179) | MODS «Липкие блоки модов» |
| `BlockPathTypes.DAMAGE_OTHER` в `getBlockPathType` (шипы, острые блоки) | `dangerous = true` у `[[blocks]]` (API 0.4.179) | MODS «Блоки и предметы в `mod.toml`» |
| `BaseRailBlock.onMinecartPass` | `rail-handler` (мир `rail-mod`, трейт `Rails`, API 0.4.179) у блока с `like` рельса | MODS «Вагонетка на рельсе мода» |
| `Entity.isPushable`, `canBePushed` (1.7.10), который возвращает `false` | `pushable = false` у `[[entities]]` (API 0.4.169) | MODS «Мобы в `mod.toml`» |
| `Level.destroyBlockProgress`, `RenderGlobal.destroyBlockPartially` (1.7.10) | `world::set_cracks` (API 0.4.168) | MODS «`world` — блоки и места» |
| GeckoLib: `GeoEntityRenderer`, `DefaultedEntityGeoModel`, файлы `geo/*.geo.json` и `animations/*.animation.json` (GeckoLib 5 — `geckolib/models/`, `geckolib/animations/`) | файлы как есть: модель `geo/entity/<id>.geo.json` — модель моба `<id>`, ходьба и покой играют сами (API 0.4.183) | MODS «Модели GeckoLib» |
| GeckoLib: `AnimationController` со своим условием и `transitionLength`, `RawAnimation` (`thenPlay`, `thenLoop`, `thenPlayAndHold`, `thenPlayXTimes`, `thenWait`); `setCustomAnimations` (голова за игроком, `turnsHead`) | сценарий `.mdl`: `model <id> = <id>`, `controller <имя> fade <тики / 20>` с `play <id>.<a> then wait 0.5 then <id>.<b> loop` (`hold`, `once`, `times <n>`), строки после него (API 0.4.183) | MODS «Модели GeckoLib», «Формат `.mdl`» |
| GeckoLib: `AutoGlowingGeoLayer`, маска `<картинка>_glowmask.png`, `glowsections` в `.png.mcmeta` | файлы как есть: светящееся само уходит во второй слой на полном свету (API 0.4.183) | MODS «Модели GeckoLib» |
| GeckoLib: `GeoItemRenderer`, `DefaultedItemGeoModel`, предмет с `builtin/entity` | файлы как есть: `geo/item/<путь>.geo.json` и `models/item/<путь>.json` с `display` — предмет рисуется сам (особая модель `tachyon:geo`, API 0.4.185) | MODS «Модели GeckoLib» |
| GeckoLib: `GeoBlockRenderer`, `GeoBlockEntity` | вид машины `[machines.look]` с моделью `block.<путь>`, картинка `textures/block/<путь>.png` сама (API 0.4.185) | MODS «Модели GeckoLib» |
| GeckoLib: `GeoArmorRenderer`, кости `armorHead`, `armorBody`… | надетое `[items.worn]` с моделью `armor.<путь>`: кости идут за частями игрока, в слоте видны свои (API 0.4.185) | MODS «Модели GeckoLib» |
| GeckoLib: `setSoundKeyframeHandler`, `setParticleKeyframeHandler`, `setCustomInstructionKeyframeHandler`, `AutoPlayingSoundKeyframeHandler` | `animation-handler` на клиенте (`Animations::keyframe`, мир `animation-mod`); звук без обработчика играет сам (API 0.4.185) | MODS «Модели GeckoLib» |
| playerAnimator (`dev.kosmx.playerAnim`): `PlayerAnimationRegistry.getAnimation`, `ModifierLayer.replaceAnimationWithFade` с `KeyframeAnimationPlayer`, `PlayerAnimationAccess`, свои пакеты, чтобы анимацию видели другие (Better Combat, Emotecraft, Combat Roll) | файлы `player_animations/*.json` и `player_animation/*.json` как есть; `game::play_body_animation` со слоем, приоритетом, `fade`, `speed` (`SpeedModifier`), `mirrored` (`MirrorModifier`, левая рука) и `first_person` (`FirstPersonMode.THIRD_PERSON_MODEL` и `FirstPersonConfiguration`), `stop_body_animation` вместо замены на `null` с переходом. Анимацию запускает код сервера, и её видят все клиенты tachyon: свои пакеты не нужны (API 0.4.186). С API 0.4.189 `play_body_animation_with` и `BodyOptions`: `lean` вместо `AdjustmentModifier` (наклон частей вслед за взглядом от третьего и от первого лица), `off` вместо `setEnabled(false)` у осей (`head.pitch`, ноги на ходу), `on` вместо `fullyEnablePart(true)`, `speeds` вместо `TransmissionSpeedModifier`, `fade_ease` вместо `Ease` в `AbstractFadeModifier.standardFadeIn`. Удар Better Combat клиентская половина мода начинает у себя сразу (`play_body_animation_with` на клиенте, своего игрока) и говорит серверной по `channel`, а та играет его для всех; свой старт клиент второй раз не начинает. Сгиба (bendylib) нет | MODS «Анимации тела игрока» |
| PlayerAnimationLib (`com.zigythebird.playeranim`), преемница playerAnimator для 1.21 | её файлы в формате Bedrock читает тот же разбор, что и файлы playerAnimator; чем она играет их иначе, не сверялось (API 0.4.186) | MODS «Анимации тела игрока» |
| GeckoLib: `triggerAnim`, `stopTriggeredAnim`; `MolangParser.setVariable`, свои запросы Molang | `mobs::play` и `mobs::stop_playing` по имени анимации из файла с `_` вместо точек (`attack_bite`); `mobs::set_variable` — `variable.<имя>` и `query_<имя>` (API 0.4.183) | MODS «Модели GeckoLib» |
| `RenderType.entityTranslucent` у своего моба, `glColor4f` с прозрачностью вокруг `ModelBase.render` (1.7.10) | `opacity` в сценарии `.mdl` (API 0.4.168) | MODS «Формат `.mdl`» |
| `glColor4f` и `glBlendFunc` вокруг одной части модели (`ModelRenderer.render` в 1.7.10), `ModelPart.render` с цветом | каналы `red`, `green`, `blue`, `alpha` части в сценарии `.mdl` (API 0.4.173) | MODS «Формат `.mdl`» |
| моб в клетке блока: `TileEntityMobSpawnerRenderer`, `SpawnerRenderer`; предмет, который рисует моба (`IItemRenderer`, `BlockEntityWithoutLevelRenderer`) | `mob = true` у `[[machines.look.items]]`, модель предмета `tachyon:mob` (API 0.4.173) | MODS «Моб в блоке», «Моб вместо предмета» |
| `FluidCuboid`, `RenderItem`, `FaucetFluid`, `InventoryBlockEntityRenderer` библиотеки Mantle (`mantle/model/{block_fluids,item_lists,faucet_fluid}`) | `[[machines.look.fluids]]` и `[[machines.look.items]]`; файлы Mantle — для блока, который смотрит на юг, `mod.toml` — на север: точки поворачивают на 180° вокруг середины, бокс со сторонами получает `turn = 180`; `flipGas` — `hangs`, `ItemDisplayContext.NONE` — `display = "none"` (API 0.4.200) | MODS «Как машина выглядит» |
| `getMaxRenderDistanceSquared`, `BlockEntityRenderer.getViewDistance`, `shouldRenderOffScreen` | `distance` у `[machines.look]`, до 1024 (API 0.4.173, до API 0.4.222 — до 512): корень из `getMaxRenderDistanceSquared` | MODS, вид машин |
| `MovingSound`, `ITickableSound`, `AbstractTickableSoundInstance` (гул, который меняет громкость и высоту) | `world::set_sound_loop`, `stop_sound_loop` (API 0.4.173) | MODS «Длящийся звук» |
| `BlockState.getSoundType`, `SoundType.getPlaceSound` | `world::sounds_of` (API 0.4.146) | MODS «`world` — блоки и места» |
| свой `SoundType` (`new SoundType(…)`, `DeferredSoundType`, `Block.SoundType` в 1.7.10) | `[blocks.sounds]` (API 0.4.166) | MODS «Блоки и предметы в `mod.toml`» |
| смена биома на месте: `Chunk.setBiomeArray` (1.7.10), `LevelChunkSection.getBiomes().set`, `FillBiomeCommand.fill`, `ClientboundChunksBiomesPacket` | `world::set_biome` (API 0.4.166) | MODS «`world` — блоки и места» |
| `StateDefinition.getProperties`, `BlockState.cycle` | `world::block_properties` (API 0.4.146), текущие значения — `world::block_info` | MODS «`world` — блоки и места» |
| `BlockEvent.BreakEvent` с дропом, `HarvestDropsEvent`, `LootModifier` для блоков | `dig-handler` `drops` (0.4.79) | MODS «Как игроки копают» |
| `PlayerEvent.BreakSpeed`, `Block.getDestroyProgress` своего блока, миксин в `Player.getDestroySpeed` | `dig-speed-handler` (0.4.96); постоянная скорость — атрибут `minecraft:block_break_speed` и компонент `tool` | MODS «Скорость копания из кода» |
| `ItemStack.hurtAndBreak` из своего кода, `Item.damageItem` (Forge) | `items::wear` (API 0.4.158); сколько изнашивают вещи игрока блоки, меняет `dig-handler` `wear` (0.4.79) | MODS «`items` — заряд, жидкость, инвентарь в предмете, удержание», «Как игроки копают» |
| `Abilities.mayfly`, `flying`, `setFlyingSpeed` с `onUpdateAbilities` (кольца полёта, ранцы) | `game::set_flight` и `game::flight_of` (0.4.80), не сохраняется — давать снова при входе | MODS «`game` — игроки и сервер» |
| `Abilities.flying = true` из своего кода, запись в `motionY` и гашение `motionX`, `motionZ` в полёте (броня Draconic Evolution, ранцы Mekanism) | `game::set_flying`, `game::set_flight_ways` (API 0.4.172): подъём `climb`, остановка `halts`, полёт, который не кончает земля, `stays`; летает так только клиент Tachyon | MODS «`game` — игроки и сервер» |
| `LivingAttackEvent`, `LivingHurtEvent` (Forge), `LivingIncomingDamageEvent` (NeoForge), `ServerLivingEntityEvents.ALLOW_DAMAGE` (Fabric): щит брони | `Event::EntityDamage`: урон до брони, `Cancel` и `SetDamage` (игрок до удара — с API 0.4.176) | MODS «События» |
| `LivingEntity.jumpMovementFactor`, `flyingSpeed`, миксин в `Player.getFlyingSpeed`: скорость в прыжке | `game::set_air_speed` (API 0.4.176), только клиент Tachyon | MODS, функции `game` |
| `IJetpack`, `IBoostingJetpack`, `JetpackLogic` IndustrialCraft 2, запись в `motionY` и `moveRelative` в `onArmorTick` ранца | `game::set_jetpack` (API 0.4.226): полёт считает клиент Tachyon, топливо жжёт сервер, мод меняет ранец, только когда меняется броня или режим | MODS, функции `game` |
| Прибавка к `motionY` и умножение `motionX`, `motionZ` в `onArmorTick`, пока зажаты прыжок и клавиша мода (квантовые сапоги IndustrialCraft 2) | `game::set_jump_push` (API 0.4.226), только клиент Tachyon; цену прыжка берёт `motion-handler` (`jumped`) | MODS, функции `game` |
| `moveRelative` в `onArmorTick`, пока игрок бежит (квантовые поножи IndustrialCraft 2) | `game::set_sprint_push` (API 0.4.226), только клиент Tachyon; цену берёт ход предмета с `wakes = { sprinting = true }` | MODS, функции `game`, «Ход, когда он нужен» |
| `Item.onEntitySwing` со звуком, `IHitSoundOverride` IndustrialCraft 2, `PlaySoundEvent`, который меняет звук копания | `[items.sounds]` (API 0.4.226) | MODS «Свои звуки вещи в руке» |
| `setBlockState(pos, Blocks.WATER)` в 1.12.2 — вода, которая не течёт | `world::change_block_still` (API 0.4.226) | MODS «`world` — блоки и места» |
| `moveFlying(0, 1, bonus)` и `stepHeight` в `onArmorTick` брони (сапоги путника Thaumcraft): толчок вперёд, шаг в блок, `jumpMovementFactor` при ходьбе вперёд | `game::set_walk_push` (API 0.4.201), только клиент Tachyon; модификатор `movement_speed` здесь не годится — он меняет угол обзора и толкает во все стороны | MODS, функции `game` |
| Двойной прыжок: клавиша прыжка в воздухе на клиенте, `Player.jumpFromGround` и пакет серверу (Tinkers' `DoubleJumpHandler`, атрибут `jump_count`) | `game::set_air_jumps` (API 0.4.179): клиент Tachyon прыгает сам, клиенту игры сервер шлёт движение; звук и частицы — в `motion-handler` `jumped` | MODS, функции `game`, «`motion-handler`» |
| `LivingJumpEvent`, `InputEvent.Key` с клавишей прыжка, свой пакет «прыжок нажат» | `motion-handler` `jumped` (API 0.4.179): бит прыжка пакета `player_input`, на земле и в воздухе | MODS «`motion-handler`» |
| `LivingFallEvent` (Forge), `LivingFallEvent` (NeoForge): `setDamageMultiplier`, `setDistance`, отмена урона падения | `motion-handler` `landed` (API 0.4.179): множитель урона, только у игроков | MODS «`motion-handler`» |
| Отскок слизневых сапог: скорость вверх в `LivingFallEvent` и сохранение скорости вбок каждый тик (Tinkers' `SlimeBounceHandler`) | `game::set_bounce` (API 0.4.179), только клиент Tachyon; урон — `landed` | MODS, функции `game` |
| `MovementInputUpdateEvent` с замедлением при использовании предмета (Tinkers' `use_item_speed`) | `game::set_use_speed` (API 0.4.179), только клиент Tachyon | MODS, функции `game` |
| `RenderHighlightEvent.Block` и `RenderLevelStageEvent` ради рамок и трещин на соседних блоках (молот 3×3) | `aim-handler` (API 0.4.194) | MODS «`aim-handler` — блоки вокруг цели» |
| `RenderHandEvent` (`setCanceled`, пустая левая рука) | `view::show_hands` (API 0.4.194) | MODS «`view` — что видит игрок» |
| `LivingEntity.startAutoSpinAttack` | `entities::spin_attack` (API 0.4.194) | MODS «`entities` — сущности» |
| `Projectile.setOwner`, `getOwner` | `projectiles::set_shooter`, `shooter_of` (API 0.4.194) | MODS «`projectiles` — выстрел из кода» |
| свой рендер снаряда с жидкостью, свой `FishingHookRenderer` | `projectiles::set_look` (API 0.4.194) | MODS «`projectiles` — выстрел из кода» |
| счётчик тиков в `tick` снаряда, который сохраняется (`fuse`, `life`) | `scheduler::at_age` (API 0.4.194), сколько лежит в блоке — `projectiles::set_rest` | MODS «`scheduler` — отложенные задачи» |
| `WandererTradesEvent`, `VillagerTradesEvent` со своим `ItemListing` | файл `villager_trade` и тег, вещь и цену считает `tachyon:code` (API 0.4.194); несколько копий сделки в списке — `"tachyon:weight"` (API 0.4.197) | MODS «Профессии жителей» |
| `MobEffectLiquidBlock.entityInside` с `addEffect` | `effects` у `[[fluids]]` (API 0.4.194) | MODS «Жидкости» |
| `StickyBlock`, `isStickyBlock`, `canStickTo` | `sticks` у `[[blocks]]` (API 0.4.194) | MODS «Блоки и предметы в `mod.toml`» |
| `MobEffectEvent.Added` с `MobEffectInstance.setDuration`, атрибуты длительности эффектов (Tinkers' `good_effect_duration`, `bad_effect_duration`) | `lengthens` у `[[attributes]]` (API 0.4.179) в момент наложения; позже — `effects::set_duration` | MODS «Эффекты, зелья и атрибуты в `mod.toml`», «`effect-handler`» |
| `IClientMobEffectExtensions.isVisibleInInventory`, `isVisibleInGui` (скрытые эффекты-таймеры) | `icon = false` у `[[effects]]` (API 0.4.179) | MODS «Эффекты, зелья и атрибуты в `mod.toml`» |
| `MobEffect.getCurativeItems` с пустым списком (эффект, который не снимает молоко) | `milk = false` у `[[effects]]` (API 0.4.179) | MODS «Эффекты, зелья и атрибуты в `mod.toml`» |
| `EntityTeleportEvent` (эндермен, хорус, жемчуг, `/tp`), отменённый эффектом (Tinkers' Enderference) | `stops_teleports = true` у `[[effects]]` (API 0.4.179) | MODS «Эффекты, зелья и атрибуты в `mod.toml`» |
| `EntityTeleportEvent` и его виды (`EnderEntity`, `EnderPearl`, `ChorusFruit`, `TeleportCommand`, `SpreadPlayersCommand`): отмена, `setTargetX/Y/Z`; телепорты Tinkers' Construct (`TeleportHelper`, Enderference у цели) | обработчик `teleport-handler`, трейт `Teleports` (API 0.4.180): `Cancel`, `Target`; эндермен, шалкер и моб с хорусом ждут ответа до хода следующей сущности, а после отмены пробуют следующее место, как у Forge (API 0.4.182) | MODS «Снаряды и частицы в `mod.toml`», «Телепорт до того, как он случился» |
| `EntityTravelToDimensionEvent` Forge и NeoForge (отмена пути через портал), `ITeleporter` и `Entity.changeDimension` со своей целью, порталы Края и врата | обработчик `portal-handler`, трейт `Portals` (API 0.4.182): `Cancel`, `Target(PortalExit { dimension, to })`; портал Незера, портал Края в обе стороны, врата Края, порталы `[[portals]]` | MODS «Снаряды и частицы в `mod.toml`», «Путь через портал до того, как он случился» |
| `IForgeItem.makesPiglinsNeutral`, `isEnderMask` у одной стопки | ключи `tachyon_piglin_safe`, `tachyon_gaze_disguise` в `custom_data` (API 0.4.179); у всех стопок предмета — теги `piglin_safe_armor`, `gaze_disguise_equipment` | MODS «Как выглядит надетое» (абзац перед ним) |
| `RenderGuiOverlayEvent` с `Gui.renderSlot` и `MapRenderer` (вещи и мини-карта над хотбаром) | `gui::draw` на слое `hud`: операция 20 со `set_stacks`, операция 21 — карта по номеру (API 0.4.179) | MODS «Интерфейс над меню» |
| `Block.getSelectedBoundingBox`, `DrawSelectionEvent` (рамка выделения своя или никакой) | `outline` у `[[blocks]]` (API 0.4.177) | MODS «Блоки и предметы в `mod.toml`» |
| `GuiScreen.isCtrlKeyDown`, `Screen.hasControlDown` в подсказке, `Keyboard.isKeyDown` | `keys::held` (API 0.4.177), подсказка спрашивается снова при Ctrl и Alt | MODS «`tooltip-handler` — подсказки предметов» |
| `EntityLiving.getCanSpawnHere`, `Mob.checkSpawnRules` и `checkSpawnObstruction` у своего рассадника | `world::may_spawn` (API 0.4.177) | MODS «`world` — блоки и места» |
| `Slot.isItemValid` с проверкой чар, энергии или «всё, кроме» | `accepts` слота: `enchanted`, `!запись`, тег `tachyon:charged` (API 0.4.177) | MODS «Машины» |
| `SharedMonsterAttributes.maxHealth` больше 1024 (боссы модов) | `max_health` у `[[entities]]` до 1 000 000 (API 0.4.177) | MODS «Сущности» |
| `IItemRenderer`, который крутит моба в предмете | `"spin"` у модели `tachyon:mob` (API 0.4.177) | MODS «Моб вместо предмета» |
| `IItemRenderer`, который поворачивает предмет по времени: поднимает, пока его используют, качает, крутит часть (`glRotatef` по `getItemInUseDuration`, `ticksExisted`) | узел `tachyon:turn` (API 0.4.203) | MODS «Предмет из деталей» |
| `ThrownTrident` с предметом внутри, `ThrowableItemProjectile.setItem`, `AbstractArrow.getPickupItem` (брошенный инструмент, сюрикен, стрела со своими компонентами у Tinkers' Construct) | `projectiles::shoot_carrying`, `shoot_carrying_from` (API 0.4.179): снаряд несёт стак, он виден, подбирается или падает, `returns` — «Верность»; `carried_by` — что несёт | MODS «Снаряды и частицы в `mod.toml`» |
| `EntityRenderer` снаряда, который поворачивает предмет по полёту или кладёт плашмя и крутит (`ThrownToolRenderer`, `ThrownShurikenRenderer`) | `shows = "flight"` или `"flat"` и `spin` у `[[projectiles]]` (API 0.4.179) | там же |
| `ProjectileImpactEvent` (отмена, `setImpactResult`), хуки попадания модификаторов стрелы, щит, который отражает снаряд | обработчик `impact-handler`, трейт `Impacts` (API 0.4.179): `Through`, `Damage`, `Reflect` | там же |
| `ProjectileImpactEvent` любого снаряда (снежок, яйцо, жемчуг, зелье, огненный шар, заряд ветра, пуля шалкера, плевок, поплавок, фейерверк) и попадание в блок (`BlockHitResult`: место, сторона), `STOP_AT_CURRENT_NO_DAMAGE`; `ProjectileHitModifierHook.onProjectileHitBlock` Tinkers' Construct | обработчик `shot-handler`, трейт `Shots` (API 0.4.180): `Through`, `Damage`, `Reflect`, `Stop` | там же, «Любой снаряд до попадания» |
| `ThrownTrident` и брошенный инструмент после перезапуска: `item`, `DealtDamage`, «Верность» в сохранении | стак `shoot_carrying` с `pickup`, `bounces_off`, `returns` сохраняется со снарядом (API 0.4.180) | MODS «Снаряды и частицы в `mod.toml`» |
| Свой `FishingHook` удочки (`CombatFishingHook` Tinkers' Construct: скорость и разброс заброса, удача и приманка по статам, крюк-кошка, сбор предметов, урон зацепленному, `retrieve`, улов с модификаторами лута) | `projectiles::cast_bobber` (`speed`, `spread`, `luck`, `lure`, `clings`, `hooks`), `bobber_of`, `bobber`, `reel_in` (`pull`, `collect`, `keep_catch`), `land_catch`; попадания поплавка — `shot-handler` (API 0.4.191) | MODS «`projectiles` — выстрел из кода» |
| `DamageSource.getDirectEntity` в событии урона | поле `direct` у `DamageBlow` обработчика `damage-handler`, трейт `Blows` (API 0.4.179) | MODS «События» |
| `LivingKnockBackEvent.setStrength`, крит одного удара (`CriticalHitEvent`, свой `isCritical`) | `BlowAnswer::Change` обработчика `damage-handler` (API 0.4.179): урон, множитель отбрасывания, крит | там же |
| `Entity.invulnerableTime` (кинжалы), удар в обход неуязвимости (`hurtNoInvulnerableTime`, круг косы, взмах) | `entities::strike` с `through_cooldown`, `cooldown`, `knockback`; `entities::hurt_cooldown`, `set_hurt_cooldown` (API 0.4.179) | MODS «`entities` — сущности» |
| удар левой рукой (`OffhandAttack` Tinkers' Construct, `ForgeHooks.onPlayerAttackTarget` с предметом другой руки) | `entities::attack(player, target, Hand::OffHand)` (API 0.4.179) | там же |
| `ServerPlayerGameMode.destroyProgressStart`, `isDestroyingBlock`, трещины молота на соседних блоках (`ToolRenderEvents`) | `entities::digging` и обработчик `dig-progress-handler`, трейт `DigProgress` (API 0.4.179), трещины — `world::set_cracks` | там же |
| `Entity.setTicksFrozen` | `entities::set_frozen`, `frozen` (API 0.4.179) | там же |
| `Player.awardStat` | `game::award_stat` (API 0.4.179) | MODS, функции `game` |
| `LivingDropsEvent` | `loot-handler` `mob_drops` (API 0.4.179) | MODS «Моды-данные», лут кодом |
| свой `LootItemFunction`, `LootItemCondition`, `LootPoolEntryContainer`, `IGlobalLootModifier` с кодом (`tconstruct:add_tool_data`, `has_modifier`, `tool_part`, `modifier_hook`) | `loot-handler` (API 0.4.179): `tachyon:code` или тип своего пространства имён в таблице — таблицы мода читаются как есть | там же |
| `Block.getEnchantPowerBonus` | `enchanting_power` у `[[blocks]]` (API 0.4.176) | MODS «Блоки и предметы в `mod.toml`» |
| `LivingDeathEvent.setCanceled` у игрока (Forge, NeoForge), `ServerLivingEntityEvents.ALLOW_DEATH` (Fabric) | `Outcome::Cancel` на `Event::EntityDeath` и `entities::set_health` в нём же (API 0.4.172); смерть моба отменяет `hurt` в `mob-handler` или `EntityDamage` | MODS «События» |
| свой `EnderDragon`, `EntityDragon`, `IBossDisplayData` (страж хаоса Draconic Evolution) | `like = "minecraft:ender_dragon"` у `[[entities]]`, `mobs::head_for`, `mobs::set_dragon_ways` (API 0.4.172), шкала — `mobs::set_boss_bar` | MODS «Свой дракон» |
| моб из частей: `PartEntity` Forge и NeoForge (`isMultipartEntity`, `getParts`), `MultiPartEntityPart` и `IEntityMultiPart` (1.12), части, которые моб ставит в `aiStep` (`tickPart`, `setPos` с `yRot(-yBodyRot)`), `attackEntityFromPart`/`hurt(part, source, amount)` (Ice and Fire, L_Ender's Cataclysm, Alex's Mobs, Spore) | `[[entities.parts]]` (API 0.4.187): имя, размер, место от ног или глаз и `turn`; разная доля урона — `damage` части или код в `hurt` с `mobs::hit_part`; части, которые моб двигает сам, — `mobs::set_part` каждый тик; `interact` части — `interact` моба с `mobs::hit_part`. Сегменты, которые сами сущности, а не `PartEntity` (анаконда, костяной змей и червь пустоты Alex's Mobs), переносятся своими мобами мода | MODS «Мобы из частей» |
| большой сундук: контейнер на 200 с лишним слотов | `[[machines]]` с меню до 256 слотов (API 0.4.172; раньше до 128) | MODS «Сколько слотов» |
| `IWorldGenerator`, который строит одно большое место (остров хаоса Draconic Evolution) | структура `tachyon:code` шириной до 1024 блоков (API 0.4.172). Для старта в одном и том же месте каждой ячейки укажите у `minecraft:random_spread` тип `spread_type = "tachyon:fixed"` и `start_offset = [x, z]` в чанках (API 0.4.204). Обе координаты от нуля до `spacing - separation - 1` включительно. Случайное чанка, каким FML засевает `IWorldGenerator` (`x` и `z` — два `nextLong() >> 3` у `new Random(seed)`, затем `new Random((x * chunkX + z * chunkZ) ^ seed)`), считается из `world-seed` запроса структуры (API 0.4.222) или `seed` фичи — так части одного места совпадут с оригиналом и между собой | MODS «Структуры и процессоры кодом» |
| `LivingEntity.canGlide` / миксин в `ElytraItem.isFlyEnabled` (планирование без элитр), `startFallFlying`, `stopFallFlying`, элитры в слоте Curios | `game::set_glide`, `game::set_gliding`, `game::glide_of` (0.4.97), не сохраняется — давать снова при входе; элитры в слоте с `acts_as = "chest"` | MODS, функции `game` и «Слоты экипировки» |
| `LivingEntity.onClimbable` / миксин в `isClimbing` (лазание по стенам, как у арахнидов Origins и пауков) | `game::set_climb` со скоростью в блоках за тик, `game::climb_of` (0.4.98), не сохраняется — давать снова при входе; лазит, пока упирается в стену, присев — держится | MODS, функции `game` |
| `ServerBossEvent` моба с `startSeenByPlayer`/`stopSeenByPlayer`, `setProgress(getHealth() / getMaxHealth())` | `mobs::set_boss_bar` (0.4.86), `progress = None` — по здоровью | MODS «Шкала босса» |
| `CriterionTrigger` мода, `PlayerAdvancements.award`/`revoke`, `AdvancementProgress.isDone` | достижение с условием `minecraft:impossible` в дата-паке мода и `game::award_advancement`; проверка — `game::advancement_done` (0.4.85). С API 0.4.190 условие может назвать свой триггер мода (`"trigger": "tconstruct:block_container_opened"`) как есть: оно загружается, а выдаёт его код | MODS «`game` — игроки и сервер», «Предикаты предметов из кода» |
| `StructureManager.getStructureWithPieceAt`, `LocationPredicate` со структурой | `world::structures_at` (0.4.80) | MODS «`world` — блоки и места» |
| `FakePlayer.interactOn`, `Mob.interact` от имени машины (кормушка, доилка, `Deployer` на существе) | `machines::use_on_entity` (0.4.84) | MODS «`machines`» |
| Радиус карьера или шахтёра (`range`, `radius` машины) | `reach` у `[[machines]]` (0.4.84), до 64 блоков | MODS «Дальность машины» |
| `ItemEntityPickupEvent.Pre` (NeoForge), `EntityItemPickupEvent` (Forge), миксин в `ItemEntity.playerTouch` (улучшение подбора рюкзака) | `pickup-handler`, `take` (0.4.83): сколько из стопки мод берёт себе, и при полном инвентаре | MODS «Что игроки подбирают» |
| `getStateForPlacement` и `updateShape`, которые ставят свойства связи с соседями по сторонам и наискосок относительно `FACING` (`PunjiBlock` Tinkers' Construct: `north`, `east`, `northeast`, `northwest`) | `[blocks.links]` в `mod.toml` (API 0.4.180): `sides`, `with`, `by`; `FACING` к блоку, к которому их приставили, и поломка без него — `turns = "onto"` | MODS «Связи по сторонам и по диагоналям» |
| `BushBlock.mayPlaceOn`, `Block.canSurvive`, `updateShape` с проверкой опоры (рис в воде, цветы на своей почве, висячие растения) | `[blocks.stands]` в `mod.toml` (0.4.82): `on`, `hangs`, `water` | MODS «Где блок стоит» |
| `StructurePoolAddCallback` (Fabric), добавки в `StructureTemplatePool.rawTemplates` и `templates` через access transformer или миксин (дом в деревне) | `[[pool_elements]]` в `mod.toml` (0.4.81): `pool`, `element`, `weight`, `projection`, `processors` | MODS «Свои части в пулах игры» |
| `getCollisionShape` с `EntityCollisionContext`, `addCollisionBoxesToList` старых версий: барьер для мобов или для игроков | `stops` у `[[blocks]]` (API 0.4.150) | MODS «Блоки и предметы в `mod.toml`» |
| `NoteBlockEvent.Play`, миксин в `NoteBlock.triggerEvent` | `note-handler` (API 0.4.150), трейт `Notes` | MODS «Ноты» |
| `ViewportEvent.RenderFog`, `ComputeFogColor` (NeoForge), `EntityViewRenderEvent.FogDensity` (Forge): туман у одного игрока | `game::set_fog` (API 0.4.150) | MODS, функции `game` |
| `EntityViewRenderEvent.CameraSetup`, `ViewportEvent.ComputeCameraAngles`: тряска вида | `game::shake_camera` (API 0.4.173) | MODS, функции `game` |
| `Block.isRandomlyTicking`, `randomTick` | `random_ticks = true` в `[[blocks]]` и `block-handler` (0.4.78): тики одного игрового тика приходят одним вызовом в следующем | MODS «Случайный тик из кода» |
| `BlockState.randomTick` из кода (ускорить рост) | `world::random_tick` (0.4.78), на сервере, в загруженном чанке | MODS «`world` — блоки и места» |
| `TamableAnimal.tame`, `setOwner`, `AbstractHorse.tameWithName`, `getOwner` | `entities::tame` (владелец по UUID, игрок не нужен) и `entities::owner_of` (API 0.4.102) | MODS, функции `entities` |
| `FoodData.setFoodLevel`, `setSaturation`, `setExhaustion`, `LivingEntity.setHealth`, `setAirSupply` | `food::set_hunger`, `entities::set_health`, `entities::set_air` (0.4.77), на сервере; убивает не `set_health`, а `damage` или `kill` | MODS «`food` — еда и голод», «`entities` — сущности» |
| сколько даёт еда, по-разному игрокам или всем (Spice of Life, Diet; `FoodProperties` в событии еды, `FoodValuesEvent` AppleSkin) | `food::change_value` (0.4.75) на сервере, когда что-то меняется и когда игрок входит; что игрок доел или допил, мод слышит в `happenings` (`item-consumed`) и там же меняет числа для следующей еды. Наш клиент показывает изменённое в подсказках и шкалах сам | MODS «`food` — еда и голод» |
| ездовой моб без седла и приручения (`AbstractHorse` с `isSaddled`/`isTamed`, всегда `true`, `PlayerRideable`, `ItemSteerable`) | `steered = true` у `[[entities]]` с `like` лошади, верблюда, свиньи, страйдера, счастливого гаста или наутилуса; скорость и прыжок — `attributes` | MODS «Транспорт» |
| своя лодка, вагонетка (`Boat`, `AbstractMinecart`, `BoatItem`, `MinecartItem`) | `[[entities]]` с `like` лодки или вагонетки игры; предмет с тем же id движок делает сам | MODS «Транспорт» |
| машина, корабль, самолёт со своей физикой (`Entity` с `tick`, `travel` и `getControllingPassenger`) | `drive` у `[[entities]]` с `like` лодки: `on = "ground"`, `"water"` или `"air"` и числа; наклон по ходу (крен самолёта, нос машины по склону) клиент рисует сам с 0.4.69, `lean = false` оставляет его модели мода | MODS «Транспорт» |
| стул, скамья, сидячий блок (сущность-сиденье, `startRiding`) | `seat` у `[[blocks]]`; сажать на чужие блоки и куда угодно — `riding::sit` | MODS «Блоки и предметы в `mod.toml`», «`riding` — посадка и сиденья» |
| `startRiding`, `stopRiding`, `getVehicle`, `getPassengers` | `riding::ride`, `dismount`, `vehicle`, `passengers` | MODS «`riding` — посадка и сиденья» |
| своя шкала (`GuiLayer` с `leftHeight`/`rightHeight`, жажда, мана) и её число с сервера | `overlays::set_bars` и слои на ней; число — `overlays::set_amount` с сервера, без своего пакета | MODS «Свои шкалы и числа» |
| шкала в углу экрана или поверх полосы опыта (`GuiLayer` со своими координатами, `EXPERIENCE_BAR`), поверх полосы прыжка или локатора | `overlays::set_placed_bars`; слои с `bar = "experience"`, с 0.4.69 и `"jump"`, `"locator"` | MODS «Свои шкалы и числа» |
| всплывающее сообщение (`ToastManager.addToast`, свой `Toast`, `SystemToast`) | `overlays::show_toast` (API 0.4.120): с сервера — любому игроку, на клиенте — своему, в виде сообщения игры о рецептах; клиент Minecraft его не видит | MODS «`overlays` — шкалы, подсказки еды и F3» |
| компас на свою цель (`CompassItemPropertyFunction`, `ItemProperties.register` со своим углом, `LodestoneTracker`) | узел `tachyon:needle` с `"needle": "<мод>:<имя>"` в `items/<id>.json` и `view::set_needle` (API 0.4.120) на клиенте или `overlays::point_needle` (API 0.4.159) с сервера | MODS «`view` — что видит игрок» |
| `Block.attack`, `PlayerInteractEvent.LeftClickBlock` с отменой (удар по блоку, не копая его) | `block-hit-handler` (API 0.4.125), трейт `BlockHits` | MODS «Удар по блоку» |
| `PlayerInteractEvent.LeftClickBlock` для своего инструмента, `RightClickBlock` и `RightClickEmpty` с пустой рукой (нагрудник, который отвечает на щелчки) | `click-handler` (API 0.4.194), трейт `Clicks`; щелчок в воздух — `input-handler` клиента и `keys::game_key` | MODS «Левый щелчок предметом и щелчок пустой рукой» |
| `LootingLevelEvent` | `looting-handler` (API 0.4.194), трейт `Lootings` | MODS «Добыча за мобов» |
| `ServerPlayerGameMode.useItemOn`, `useItem`, `Player.interactOn` за игрока | `world::click_as`, `items::use_as`, `entities::interact_as` (API 0.4.194) | MODS «`world` — блоки и места» |
| `PistonStructureResolver`, `PistonMovingBlockEntity` без поршня | `world::push_row` (API 0.4.194) | MODS «`world` — блоки и места» |
| `AbstractContainerMenu.getCarried`, `setCarried`, `clickMenuButton` с вещью на курсоре (`FluidTransferHelper.interactWithStack`) | `machines::carried_stack`, `set_carried_stack` (API 0.4.194) по сообщению клиента о щелчке | MODS «`machines`» |
| `GuiGraphics` с картинкой жидкости (`GuiUtil.renderTiledFluid`), `titleLabelY` по размеру окна, `Player.getMainArm` на клиенте | операция 29 `gui::draw`, `menus::place_title`, `view::left_handed` (API 0.4.194) | MODS «`gui`» |
| `PotionUtils.getMobEffects`, `getColor` | `effects::of_potion` (API 0.4.194) | MODS «`effect-handler`» |
| `BaseFireBlock.getState`, `TntBlock.explode`, `WeatheringCopper.applyChangeOverTime`, `BlockState.canSurvive` | `world::fire_at`, `light_tnt`, `age_copper`, `can_stay` (API 0.4.194) | MODS «`world` — блоки и места» |
| `Item.useOn` (щелчок предметом по блоку) | `use-on-handler` (API 0.4.145), трейт `UseOn` | MODS «Предмет на блоке» |
| `Block.getCloneItemStack`, `IBlockExtension.getCloneItemStack` (что даёт средняя кнопка мыши) | `pick-handler` (API 0.4.124), трейт `Picks` | MODS «Что даёт выбор блока колесом мыши» |
| `IItemHandler`, `IItemHandlerModifiable` над своими данными (NeoForge), `Storage<ItemVariant>` (Fabric Transfer API) у блока | `inventory = true` и `inventory-handler` (API 0.4.134), трейт `Inventories` | MODS «Контейнер, который держит мод» |
| имя блока: `Nameable`, `BaseContainerBlockEntity.getCustomName`, `setCustomName` | имя от названного предмета и наковальни движок хранит сам, показывает заголовком меню и возвращает предмету; прочитать и сменить его — `machines::name_of` и `set_name` (API 0.4.152) |
| `DispenserBlock.registerBehavior`, `DispenseItemBehavior`, `OptionalDispenseItemBehavior` (что раздатчик делает с предметом мода) | `dispense-handler` (API 0.4.130), трейт `Dispensers` | MODS «Раздатчик» |
| пространственное хранение AE2 (`SpatialStoragePlot`, `TransitionInfo`, перенос участка с блок-сущностями и существами в своё измерение и обратно), Compact Machines | `world::swap` (API 0.4.142): две коробки одного размера, в любых измерениях, с тегом блоков, которые остаются; `world::swap_with` (API 0.4.154) — со стеной вокруг участка и блоком, который считается пустотой | MODS, функции `world` |
| `Level.explode`, `ServerLevel.explode` (взрыв с силой, огнём и `ExplosionInteraction`), `ExplosionDamageCalculator`, что выбирает свои блоки | `world::explode` (API 0.4.131), блоки — в `blocks`, без звука и частиц игры — `world::explode_quietly` (API 0.4.159) | MODS, функции `world` |
| `Explosion.BlockInteraction.DESTROY` модов до 1.21.2 (блоки роняют весь лут), `CustomExplosion` со своим уроном | `world::explode_with` с `whole_loot`, `hurt` и `quiet` (API 0.4.191) | MODS, функции `world` |
| `DifficultyInstance` в `finalizeSpawn` и `populateDefaultEquipmentSlots` (`getSpecialMultiplier`), `Mob.enchantSpawnedArmor` | `world::local_difficulty` и `items::enchant_by_provider` с `minecraft:mob_spawn_equipment` (API 0.4.191) | MODS, функции `world` и `items` |
| `Entity.causeFallDamage`, которое вместо урона подбрасывает моба (небесный слизень) | `[entities.bounce]` (API 0.4.191) | MODS «Мобы в `mod.toml`» |
| `BlockBehaviour.entityInside`, которое выталкивает вошедшего сбоку (застывшая слизь) | `[blocks.aside]` (API 0.4.191) | MODS «Блоки и предметы в `mod.toml`» |
| `Block.onEntityCollision` / `entityInside`, которое меняет скорость и `fallDistance` (леса, батут, липкий блок, подъёмник) | `[[blocks.motion]]` (API 0.4.226) | MODS, «Движение в блоке» |
| `Block.neighborChanged` / `updateShape` блока без машины | `neighbors = true` и `block-handler` (API 0.4.226); нет `onBlockAdded` — ещё `hears_itself = false` | MODS, «Блоки и предметы в `mod.toml`» |
| `Block.isSideSolid`, `getBlockFaceShape`, `canPlaceTorchOnTop` | `[blocks.holds]` (API 0.4.226) | MODS, «Что держит блок» |
| `ItemDoor.onItemUse` и `placeDoor` 1.12.2: дверь ставится только на пол, петля по соседям | `placed_on = ["up"]` и `hinge = "beside"` (API 0.4.226) | MODS, «Блоки и предметы в `mod.toml`» |
| `Block.canPlaceBlockAt` по правилу, которое знает только код | отказ в `block-place`, а чтобы блок не мелькал у игрока — `foreseen` (API 0.4.226) | MODS, «Блоки и предметы в `mod.toml`» |
| `BlockFluidClassic` с `onEntityCollidedWithBlock`, которое даёт эффект (`addPotionEffect` с проверкой `isPotionActive`) или поджигает (`setFire`) | `effects` с `once`, `up_to`, `undead`, `ambient` и `ignites` у `[[fluids]]` (API 0.4.226) | MODS «Эффекты жидкости» |
| `Blocks.FIRE.setFireInfo`, `getFlammability`, `getFireSpreadSpeed` | `fire = { catches, burns }` у `[[blocks]]` (API 0.4.226) | MODS, «Блоки и предметы в `mod.toml`» |
| голова, которую рисует `SkullModel` с картинкой самой игры (`SkullBlockRenderer.SKIN_BY_TYPE`) | `head_picture` у `[[blocks]]` (API 0.4.191) и своя модель головы `models/entity/<id>.mdl` | MODS «Блоки и предметы в `mod.toml`» |
| `IClientMobEffectExtensions.renderInventoryIcon` и `renderGuiIcon`, что рисуют свой значок по уровню | `icons` у `[[effects]]` (API 0.4.191) | MODS «Эффекты, зелья и атрибуты в `mod.toml`» |
| `TntBlock`, `PrimedTnt` со своим фитилём, силой или `explode` | `[blocks.tnt]` у блока с `like = "minecraft:tnt"`, а свой взрыв — `code = true` и `tnt-handler` (API 0.4.159), трейт `Tnt` | MODS «Свой динамит» |
| взрывчатка, которая остаётся машиной с меню (`TileEntityNuke` IndustrialCraft 2) | `[blocks.tnt]` с `code = true` у блока с любым `like` (API 0.4.226): зажигает его код мода | MODS «Свой динамит» |
| свой взрыв, который сам считает лучи и блоки (`ExplosionIC2`) | `world::cast_blast` (API 0.4.226): лучи пускает движок, а поглощение каждого вида блоков (`world::block_kinds`) даёт мод; по `samples` — свой урон и толчок существам, а все блоки разом — `world::blow_columns` (API 0.4.226): с выпадением, содержимым и зажжённым TNT | MODS «`world` — блоки и места» |
| окна автокрафта (`CraftConfirmMenu`, `CraftingStatusMenu`, `PatternAccessTermMenu` AE2, `AutocraftingPreviewScreen` и `AutocraftingMonitorScreen` Refined Storage) | `crafting_windows::tell` и `crafting-window-handler` (API 0.4.160), трейт `CraftingWindows`; `window` в `[machines.menu]` | MODS «Окна заказов» |
| заказ без терминала: `CraftAmountMenu.open` из блока или части (монитор превращения AE2) | `window = "order"` в `[player_menus.menu]` и `News::AskAmount` (API 0.4.174) | MODS «Окна заказов» |
| `ItemStack.getHoverName`, `getDisplayName` | `items::name_of` (API 0.4.160) | MODS, функции `items` |
| Превращение предмета от взрыва нужной силы, как у сердца дракона Draconic Evolution | API 0.4.204. В `Lying::things_blasted` сравните `lying::blast_damage(&thing.uuid)` с порогом урона, заберите предмет через `entities::take_item` и верните его UUID в списке пощажённых. Вне этого вызова урон равен нулю | MODS «`lying` — вещи, которые лежат в мире» |
| Послойная имплозия без лута и опыта | API 0.4.204. `world::clear_columns(dim, center, &columns)` принимает вертикальные отрезки `world::BlockColumn { bottom, top_y }` с обеими границами, до 32 768 позиций за вызов. Возвращает число убранных блоков. Пропускает неломаемые блоки, незагруженные позиции, спавн под защитой и места за границей мира. Сохраняет отмену через `Explosion` и `Blast`. Урон сущностям задаётся отдельно | MODS «`world`» |
| `ItemEntity.tick`, `ItemEntity.hurtServer`, `ExplosionEvent.Detonate` ради рецептов в воде и от взрыва (`TransformLogic` AE2) | `lying::watch` и `lying-handler` (API 0.4.159), трейт `Lying`; забирает вещи `entities::take_item` | MODS «`lying` — вещи, которые лежат в мире» |
| `Structure` метеорита с кратером (`MeteoriteStructure` AE2) | структура `"type": "tachyon:meteorite"` в дата-паке мода (API 0.4.159) | MODS «Структуры и процессоры кодом» |
| `RecipeManager` с `RecipeType.SMITHING` и `RecipeType.STONECUTTING`, `SmithingMenu`, `StonecutterMenu.getRecipes` (что сделают стол кузнеца и камнерез) | `recipes::smith`, `recipes::cuts` (API 0.4.135) | MODS, функции `recipes` |
| `CustomRecipe`, `CraftingRecipe` с `matches`, `assemble` и `getRemainingItems`, свой `RecipeSerializer` для особого рецепта сетки | `crafting-handler` (API 0.4.137): сетка без мира, ответ — рецепт, результат и что остаётся в клетках | MODS «Рецепты из кода» |
| ингредиенты Forge и NeoForge в рецептах игры: `forge:difference`, `intersection`, `compound`, `forge:nbt`, `forge:partial_nbt`, `neoforge:components` и те же `neoforge:` | файлы как есть: движок читает их сам, `forge:` — как `neoforge:` (API 0.4.190) | MODS «Ингредиенты Forge и NeoForge» |
| свой `Ingredient` с `IIngredientSerializer` (`CraftingHelper.register`; `NoContainerIngredient`, `MaterialIngredient`, `ToolHookIngredient` Tinkers') в рецептах игры | объект с `type` мода остаётся в файле, проверяет его `ingredient-handler` (API 0.4.190, трейт `Ingredients`): какие предметы он может взять — один раз, подходит ли стак — для каждого стака этих предметов | MODS «Ингредиенты из кода» |
| снятие рецептов: `mantle/remove_recipes` Mantle, `RecipesUpdatedEvent` с удалением, KubeJS `event.remove`, CraftTweaker `removeRecipe` | `recipes::remove(&ids)` на `ServerStarted` и в `data-reloaded`, предикат по результату считает мод (`recipes::get`, `of_kind`) (API 0.4.190) | MODS «Снятие рецептов» |
| свой `ItemPredicate` (`ItemPredicate.register`; `tconstruct:tool_stack`) в условиях триггеров достижений | тот же объект с `type` мода в файле достижения, проверяет его `item-predicate-handler` (API 0.4.190, трейт `ItemPredicates`) | MODS «Предикаты предметов из кода» |
| `ItemStack.onCraftedBy`, `CriteriaTriggers.RECIPE_CRAFTED` для того, что сделал код (терминалы, автокрафт) | `game::crafted_by` (API 0.4.135) | MODS, функции `game` |
| `Entity.igniteForTicks`, `igniteForSeconds`, `clearFire` | `entities::set_fire` (API 0.4.122), на сервере | MODS, функции `entities` |
| `LivingEntity.randomTeleport` по кругу попыток, как у плода хоруса | `entities::teleport_randomly` (API 0.4.190), на сервере | MODS, функции `entities` |
| `Slime.getParticleType` своего слизня | `particle` у `[[entities]]` (API 0.4.190) | MODS, «Мобы в `mod.toml`» |
| `BreakingItemParticle` со своим предметом | `[[particles]]` с `like = "minecraft:item_slime"` и `item` (API 0.4.190) | MODS, «Частицы» |
| `randomTick` блока, который не зовёт `super` | `random_ticks = true` и `like_ticks = false` (API 0.4.190), `block-handler`; `if (random.nextInt(n) == 0)` в его начале — `random_ticks_one_in = n` (API 0.4.226) | MODS, «Блоки и предметы в `mod.toml`» |
| `Entity.getBoundingBox` по UUID | `entities::boxes` (API 0.4.122), много сразу | MODS, функции `entities` |
| `Level.clip` с `ClipContext.Fluid.ANY` (луч до любой жидкости) | `world::raycast_fluids` (API 0.4.122) | MODS «`world` — блоки и места» |
| `Level.clip` с `ClipContext.Block.COLLIDER` (луч по формам столкновений); `Player.getEyePosition` и `getViewVector`, `Item.getPlayerPOVHitResult` | `world::raycast_solid`; откуда и куда смотрит игрок — `entities::sight_of` (API 0.4.158) | MODS «`world` — блоки и места», «`entities` — сущности» |
| `BlockState.isFaceSturdy`, `Block.canSupportCenter`, `FaceAttachedHorizontalDirectionalBlock.canAttach` | `world::is_sturdy` (API 0.4.158) | MODS «`world` — блоки и места» |
| `Player.drop(stack, false)`, `AbstractContainerMenu.clearContainer` | `game::throw_item` (API 0.4.158) | MODS «`game` — игроки и сервер» |
| `Block.getDrops` с `LootParams` инструмента и игрока, не ломая блок; `Level.destroyBlock(pos, false)` с высыпанием контейнера | `world::block_loot` и `world::remove_block` (API 0.4.122), на сервере | MODS «`world` — блоки и места» |
| `Level.gameEvent`, `GameEvent.Context` (вибрации, скалк) | `world::game_event` (API 0.4.122): источник — игрок по UUID | MODS «`world` — блоки и места» |
| рисование в мире | `scene` | MODS «`scene` — рисование в мире» |
| луч от руки к цели, рисунок, привязанный к сущности (`RenderLevelStageEvent`, `WorldRenderEvents`, `EntityRenderer` с `partialTick`), `RenderType` с аддитивным смешиванием (`GL_SRC_ALPHA, GL_ONE`), анимированная билборд-картинка | `scene`, операции 11–13 и флаг 16 (API 0.4.150); в SDK — `Drawing::beam`, `follow`, `moving_picture` | MODS «`scene` — рисование в мире» |
| рисунок на предмете в руке: `IItemRenderer`, `BlockEntityWithoutLevelRenderer`, `RenderHandEvent` со своей картинкой или текстом (сканер, таумометр) | `scene`, операция 14 (API 0.4.153); в SDK — `Drawing::on_item` | MODS «`scene` — рисование в мире» |
| сканер руд, подсветка блоков и предметов сквозь стены (рендер без теста глубины) | `scene`, операции 7 и 8 с флагом 1 | MODS «`scene` — рисование в мире» |
| экран, окно поверх меню | `gui` и `gui-handler`, простое окно — `screens` | MODS «Интерфейс над меню» |
| мышь над слотами | `slot-handler` | MODS «Интерфейс над меню» |
| ноша в руках: Carry On, поднятый `BlockEntity` с NBT, `Entity.save` и `EntityType.loadEntityRecursive` у игрока, `player.startRiding(other)` на руках, `RenderHandEvent` и `PlayerModel.setupAnim` ради рук вокруг ноши | `carrying` и `carry-handler` (API 0.4.225), трейт `Carries` | MODS «`carrying` — ноша в руках» |
| `Item.useOn`, `Block.useItemOn`, `interactLivingEntity` с `InteractionResult.SUCCESS` (рука машет, вторая рука не идёт) | событие `block-interact`, `entity-interact` или `item-use` с отменой и `game::use_up_click` (API 0.4.123) | MODS, функции `game` |
| меню, которое меняет вид, пока открыто (`AbstractContainerScreen` с `imageHeight` по размеру окна, `Slot` с изменяемыми `x`/`y`, `SlotDisabled`; ряды терминала растут с окном) | `menus::reshape` (API 0.4.121): сдвиг ниже строки, фон полосами, места слотов, другая картинка | MODS «`menus` — слоты» |
| свой список вещей с компонентами в своём окне (`GuiGraphics.renderItem`, `renderItemDecorations` с количеством `1.2k`, `renderTooltip` со стаком; терминал сети, сумка) | `gui::set_stacks` и операция 20 у `gui::draw` (API 0.4.121) | MODS «Интерфейс над меню» |
| предмет в виде блока, по одному на каждый: фасады AE2 и BuildCraft, накладки (`FacadeItem`, `CreativeModeTab.Output.accept` в цикле по `BuiltInRegistries.BLOCK`, `CustomRecipe` под них) | `[items.of_block]`, рецепт `tachyon:crafting_of_block`, узел модели `tachyon:facade` (API 0.4.163) | MODS «Предметы, которые что-то делают» |
| `BlockColors.register`, `BlockTintSource` с постоянным цветом или цветом биома | `tachyon:tints` в модели блока (API 0.4.163) | MODS «Блоки и предметы в `mod.toml`» |
| `BlockColors.register` с цветом из своей карты цветов по месту (`SlimeColorizer.getColorForPos` Tinkers' Construct), `ItemColors` с постоянным цветом | `{"palette": …, "offset": […]}` в `tachyon:tints` (API 0.4.179); у предмета — тинт `minecraft:constant` | MODS «Блоки и предметы в `mod.toml`» |
| подсказки предметов | `tooltip-handler` | MODS «`tooltip-handler` — подсказки предметов» |
| картинки вещей в подсказке: `Item.getTooltipImage` и `TooltipComponent`, `ClientTooltipComponent`, `RenderTooltipEvent.GatherComponents` у NeoForge, `TooltipComponentCallback` у Fabric (содержимое ячейки, части шаблона) | `tooltip-things-handler` (API 0.4.171), трейт `TooltipThings` | MODS «`tooltip-handler` — подсказки предметов» |
| приближение, карты, схемы построек | `lenses`, `maps`, `schematics` | разделы с этими именами в MODS |
| картина на карте игры: `MapItemSavedData.setColor`, `colors` с `setDirty`, новая карта через `MapItem.create` | `world::create_map`, `world::paint_map`, `world::map_colors` (0.4.90) | MODS «Картины на картах» |
| пакеты между сторонами | чаще не нужны; иначе `channel` | MOD_API `channel` |
| `SavedData`, вложения, capabilities | `storage`; то, что записал сам портированный мод, — `storage::saved_data` (API 0.4.162) | MODS «`storage` — данные мода» |
| `DataFixer`, `BlockEntityDataFixer`, чтение старых ключей в `BlockEntity.loadAdditional` | `save_version` в `[mod]` и `old-data-handler` (API 0.4.162), трейт `OldData` | MODS «Старые сохранения» |
| мир 1.7.10, в котором стоял оригинал: имена из `GameRegistry.registerBlock` и `registerItem` с metadata, `TileEntity.readFromNBT` | `[forge]` в `mod.toml` (API 0.4.178): старое имя и data value → ваш блок или предмет; то, что Forge сохранил о машине, приходит в `old-data-handler` под ключом `Forge`, если в `[forge]` написано `reads_machines = true` (API 0.4.181), а до тех пор ждёт в ней | MODS «Миры Minecraft 1.7.10 с модами Forge» |
| сущности старого мода в этом мире: имена из `EntityRegistry.registerModEntity`, `readEntityFromNBT` | `[forge.entities]` (API 0.4.193): старое имя → ваша сущность или сущность игры; что знал только мод, приходит в `old-entity-handler`, трейт `OldEntities` | MODS «Миры Minecraft 1.7.10 с модами Forge» |
| генерация, руды, спавн, структуры | `worldgen/`, `structure/` и `neoforge/biome_modifier/` в `data/` | MODS «Моды-данные» |
| удержание, которое даёт стопке модификатор: `Item.getUseDuration(ItemStack, LivingEntity)`, `getUseAnimation(ItemStack)` по данным стопки (щит, подзорная труба, питьё из бака, рогатка, бросок, щётка у одного инструмента) | ключи `tachyon_use_hold`, `tachyon_use_animation`, `tachyon_use_tick` в `custom_data` стопки (API 0.4.179); скорость шага — компонент `use_effects` стопки | MODS «Предметы, которые что-то делают», «Удержание по стопке» |
| ёмкость, что растёт с уровнем: `IFluidHandlerItem.getTankCapacity` по стопке, свой запас поверх прочности, `IEnergyStorage` и слоты `IItemHandler` предмета по его данным | `tachyon_fluid_capacity`, `tachyon_charge_max`, `tachyon_slots` в `custom_data` стопки (API 0.4.179; `tachyon_charge_max` — с 0.4.16) | MODS «Ёмкость по стопке» |
| `Item.isBarVisible`, `getBarWidth`, `getBarColor` по данным стопки | `tachyon_bar_width`, `tachyon_bar_color` в `custom_data` стопки (API 0.4.179) | MODS «Полоска прочности по стопке» |
| вещь, что ломается, не исчезая: `Item.damageItem` / `IForgeItem.damageItem`, который держит урон на последней единице, `isBroken` у инструмента | `breaks = false` у `[[items]]` (API 0.4.179); что ещё отключить у сломанной, решает код | MODS «Вещь, которая не ломается» |
| модель предмета из деталей и материалов: `IUnbakedGeometry`/`BakedModel` своего типа (`ToolModel`, `MaterialModel` Tinkers'), текстуры по материалу с запасными, светящиеся материалы | узел `tachyon:layer` в `items/<id>.json`, строки и числа `custom_model_data` стопки (API 0.4.179); вид материала из ресурс-пака (`MaterialRenderInfo`) — текстура `tachyon:look;…` (API 0.4.195) | MODS «Предмет из деталей» |
| жидкость на модели предмета: `DynamicFluidContainerModel`, бак в инструменте, бидон | узел `tachyon:fluid` и источник цвета `tachyon:fluid` (API 0.4.179) | MODS «Предмет из деталей» |
| свой снаряд на модели арбалета (`ItemProperties` и рендер `ChargedProjectiles` со стопкой стрелы) | узел `tachyon:charged` (API 0.4.179) | MODS «Предмет из деталей» |
| натяжение лука по данным стопки (`ItemProperties` «charge» с временем натяжения в стопке), полный или неполный бак | свойства `tachyon:draw` и `tachyon:fluid` для `range_dispatch` (API 0.4.190) | MODS «Предмет из деталей» |
| свой компас с 32 кадрами, инерцией стрелки и целью из `custom_data` (`CompassAngleState`, `RangeSelectItemModelProperty`); поиск биома по спирали в фоновом потоке, список биомов измерения, его свойства и безопасная высота телепортации | свойство `tachyon:compass` для `range_dispatch`; `world::start_biome_search`, `poll_biome_search`, `cancel_biome_search`, `biome_info`, `dimension_biomes`, `find_safe_y`; `registries::tags_of`, `mods::name`; для экрана и HUD поверх чата — операции `gui::draw` 32, 33 и `gui::set_hud_in_chat` (API 0.4.227) | MODS «Предмет из деталей», «`world` — блоки и места», «Интерфейс над меню» |
| родительские модели Forge (`forge:item/default`, `default-tool`, `bucket_drip`) | своих файлов в движке нет: мод кладёт в `assets/forge/models/item/` модель с родителем игры (`minecraft:item/generated`, `item/handheld`), как Tinkers' Construct | MODS «Предмет из деталей» |
| вид надетого по данным стопки (`IClientItemExtensions.getHumanoidArmorModel`, который выбирает модель по стопке, `SlimeskullArmorModel`) | `key` и `[items.worn.by.<значение>]` (API 0.4.179) | MODS «Как выглядит надетое» |
| броня слоями по материалам стопки (`MultilayerArmorModel` Tinkers', текстура брони по NBT) | ключ `tachyon:texture` у слоя ассета экипировки (API 0.4.190) | MODS «Как выглядит надетое», «Слои брони по стопке» |
| `BuildCreativeModeTabContentsEvent`, `CreativeModeTab.displayItems` со стопками с данными (каждая деталь в каждом материале) | запись `id[компоненты]` в `[[tabs]].items` или `items::set_tab` во время игры (API 0.4.179) | MODS «Стопки с данными во вкладке» |
| `forge:and`, `forge:or`, `forge:not`, `neoforge:any`/`and`/`or`/`not` в `biomes` модификатора биомов | те же записи в `neoforge/biome_modifier/` и `forge/biome_modifier/` (API 0.4.179) | MODS «Моды-данные» |
| `SpawnPlacementRegisterEvent` с `Operation.OR` или `REPLACE` (слизни на своих островах) | `spawn_on` и `spawn_on_only` у `[[entities]]` и `[[game_mobs]]` (API 0.4.179) | MODS «Свои блоки для появления» |
| свой `ItemFrame` (`FancyItemFrameEntity`: золотые, алмазные, прозрачные рамки) | `[[entities]]` с `like = "minecraft:item_frame"` и `[entities.frame]` (API 0.4.179) | MODS «Свои рамки» |
| `RenderLayer` с броней и головой на слизне (`SlimeArmorLayer`), текстура моба по его данным | надетое на голову у мобов модов с `like` слизня и у моделей с частью `head`; `<id>_<n>.png` по переменной `variant` (API 0.4.179) | MODS «Как моб выглядит» |
| `TrimMaterial` мода с палитрой (`palettes/trim/<материал>.png`), `TrimPattern` с `asset_id` мода | `data/<мод>/trim_material/` и `trim_pattern/` в дата-паке мода, картинки — в `assets/<мод>/textures/` (API 0.4.179) | MODS «Моды-данные» |
| книга GuideME | `[[guides]]`, страницы Markdown | MODS «Блоки и предметы в `mod.toml`» |
| книга Patchouli (`patchouli_books/`: `book.json`, категории, записи, шаблоны), `advancement` и `flag` записей, страницы аддонов в чужой книге и книги с `extend` | файлы книги как есть, без кода (API 0.4.186, аддоны и `extend` — API 0.4.188); от страниц, которые рисует код оригинала (`processor`, `patchouli:custom`, свои типы страниц), остаются слова, предметы и рецепты (API 0.4.188) | MODS «Книги Patchouli» |
| `patchouli:guide_book` с компонентом `patchouli:book` (в рецептах, луте, наградах; у 1.20.1 — `nbt`) | `patchouli:guide_book` с `minecraft:custom_data` `{"patchouli:book": "<книга>"}` (API 0.4.186) | MODS «Книги Patchouli» |
| книга Mantle (`assets/<мод>/book/<книга>/`: `index.json`, `appearance.json`, разделы, страницы, `language.lang`, папки языков, картинки и структуры) | файлы книги как есть, без кода (API 0.4.190) | MODS «Книги Mantle» |
| `BookLoader.registerBook` и предмет, который открывает книгу (`TinkerBookItem`, `LecternBookItem`) | предмет в `[[items]]` с тем же id, что у книги (API 0.4.190) | MODS «Книги Mantle» |
| `BookTransformer`, `SectionTransformer` и свои `PageContent` (страницы материалов, инструментов и модификаторов Tinkers' Construct) | `book-handler` (`run!(MyMod, books)`): страницы типов Mantle и `tachyon:elements` (API 0.4.190) | MODS «Книги Mantle» |
| миксин | сначала понять, что он даёт игроку, потом искать обработчик или описание | таблица отчёта `inspect_mod` |

## Скорость

Порт должен стоить не больше, чем код самого движка. Каждый вход в песочницу стоит времени, поэтому правило одно: **мод вызывается, когда что-то случилось, а не каждый тик и не каждый кадр.**

- Опишите один раз, что показать, и пусть рисует движок: `overlays`, `lenses`, `maps`, `scene`, `hud::draw` и `gui` хранят нарисованное до следующего изменения. Так сделаны AppleSkin, Zoomify и JourneyMap.
- Тиковый обработчик оригинала почти всегда чего-то ждёт. Найдите событие об этом или поставьте `scheduler`.
- Подписывайтесь с фильтром (`subscribe_filtered`): чужие блоки не дойдут до мода.
- Что оригинал считает в своём потоке (`CompletableFuture`, `ExecutorService`, `Util.backgroundExecutor`), считайте во втором экземпляре мода: `background::start` и `background-handler` (API 0.4.151). Снимок мира для него соберите заранее: игры там нет.
- Спящая машина не стоит ничего. Пусть `machine-handler` говорит, когда разбудить её снова.
- Берите данные одним вызовом: область блоков, все слоты сразу. Сто запросов по одному блоку — сто переходов.
- Пределы песочницы — в MODS «Песочница и лимиты». Если мод к ним близок, он делает работу движка: попросите её в API.

Сколько занял самый долгий вызов модов клиента, видно в выводе `test_mod`.

## Файлы разных версий

`import_files` приводит файлы к виду 26.3 сам:

- пространство имён меняется на id нового мода, если они разные (в id мода нет дефиса);
- папки дата-пака до 1.21 переименовываются: `recipes` → `recipe`, `loot_tables` → `loot_table`, `tags/items` → `tags/item` и так далее; рецепты, лут и достижения, которые до 1.13 лежали в `assets/`, переезжают в `data/`;
- из JSON уходят комментарии, лишние запятые и переводы строк внутри текстов: старые версии их прощали, 26.3 такие файлы не читает;
- записи тегов, которых нет в самой игре, становятся необязательными (`"required": false`). Иначе один ещё не перенесённый блок или биом чужого мода опустошил бы весь тег, например `minecraft:dirt`, и все теги, в которые тот входит;
- рецепты игры получают новый вид: `{"item": "a:b"}` → `"a:b"`, `{"tag": "c:d"}` → `"#c:d"`, результат — с `id`;
- структуры: папка `structures` → `structure`, новое пространство имён и внутри `.nbt`; типы структур из библиотек, у которых есть `start_pool` и `size`, становятся `minecraft:jigsaw`, а потерянные при этом поля названы в отчёте. Шаблоны старых версий обновит сам сервер;
- таблицы лута старых версий: `functions` и `conditions` с `function` и `condition`, условия и функции, которые с тех пор переименованы;
- глобальные добавки к луту Forge и NeoForge: «добавь предмет», «добавь таблицу» и «замени предмет», даже если их тип написан кодом мода, становятся `neoforge:add_table` или `tachyon:change_loot`. Что распознать не удалось, названо в отчёте;
- текстуры 1.12 переезжают из `textures/blocks` и `textures/items`, ссылки в моделях тоже;
- условия загрузки (API 0.4.179): `conditions` на верхнем уровне файла (рецепты Forge 1.20.1 и данные Mantle) и `forge:conditions` становятся `neoforge:conditions`; `forge:mod_loaded`, `item_exists`, `tag_empty`, `not`, `and`, `or`, `true`, `false` — теми же условиями `neoforge:`, `mantle:tag_filled` и `mantle:tag_combination_filled` — `tachyon:tags_filled`, а `<мод>:config` с `prop` — `tachyon:setting` по настройке нового мода (объявите её в `[[settings]]`). Рецепт `forge:conditional` движок читает сам, его условия переводятся так же. Условия других типов остаются как есть и названы в отчёте: файл с таким условием не загрузится, перепишите его;
- `.lang` становится `.json`, но ключи остаются старыми (`tile.lamp.name`): перепишите их в `block.<мод>.<id>` и `item.<мод>.<id>`.

Руками остаются рецепты своих типов и типов загрузчика (`forge:ore_dict`), `worldgen/configured_feature` (в 26.3 это `worldgen/feature` с другой записью, образец — пример `minerals`), условия и функции лута, написанные кодом мода, движения моделей мобов (модели из кода Java переводятся сами, см. ниже; модели и анимации GeckoLib переносятся файлами как есть), типы структур и процессоров из кода и всё, что оригинал строил кодом: многие моды создают рецепты и модели генератором, тогда в jar они есть, а в исходниках лежат отдельно, в `src/generated`.

Имена в jar зависят от версии. У 26.1 и новее, у NeoForge и у Forge с 1.17 классы игры читаются. В jar Fabric до 1.21.11 вместо них номера (`class_1792`), у Forge до 1.20.4 номерами заменены имена методов и полей (`m_41619_`). Обычные имена вернёт параметр `names` у `inspect_mod`, `read_original` и `search_original`: назовите версию игры, `["1.20.1"]`, если она с этим загрузчиком есть в лаунчере на вашем компьютере, или файлы с именами. Иначе возьмите сборку того же мода для NeoForge или исходники.

## Модели из кода Java

Модели мобов и машин, которые мод строит кодом, `import_files` переводит в `.mdl` сам и кладёт в `assets/<мод>/models/entity/<имя>.mdl`, вместе с тем, как они двигаются. `read_models` показывает то же без записи: без `class` — список моделей с замечаниями и числом строк сценария, с `class` — весь файл. Код оригинала при этом не читается как текст: инструмент выполняет метод, который строит модель, с настоящими числами — со сложениями, циклами, массивами и вызовами других методов мода — и записывает, что получилось. Модели, построенные в коде самой игры, не переводятся.

Переносится само:

- 1.17 и новее: каждый метод, который возвращает `LayerDefinition` (`createBodyLayer`, `getTexturedModelData` и другие), с `MeshDefinition`, `PartDefinition.addOrReplaceChild` и `getChild`, `CubeListBuilder` (`texOffs`, `mirror`, все виды `addBox`, видимые грани), `CubeDeformation`, `PartPose` (место, поворот, размер) и `LayerDefinition.create`; `MeshTransformer.scaling` и `BabyModelTransform` становятся `scale_mesh` и `baby_mesh`, поза корня из `MeshDefinition.transformed` — строкой `root`. Лямбды и ссылки на методы выполняются тоже: части, которые добавляет `Consumer`, переданный вспомогательному методу (так броня Quark), в модели есть. Имена Forge (`m_171599_`) и Fabric (`method_32117`) инструмент знает сам, `names` для моделей не нужен.
- 1.7.10–1.12: конструктор модели с `ModelRenderer` — `setRotationPoint`, `setTextureOffset`, `setTextureSize`, все виды `addBox`, `mirror`, `rotateAngleX`, `offsetX`, `addChild`, `showModel`, именованные коробки с `setTextureOffset("голова.челюсть", u, v)` модели, `cubeList.add(new ModelBox(...))` 1.12, вспомогательные методы вроде `setRotation(модель, x, y, z)` и части в массивах. Как в игре, `mirror` и `setTextureSize` действуют только на коробки, добавленные после них.
- `AdvancedModelBox` библиотеки Citadel (Alex's Mobs и другие моды Alexthe666) в 1.16–1.20.
- Модель, которая начинается с человечка игры (`HumanoidModel.createMesh`, `PlayerModel.createMesh`, `extends ModelBiped`), становится копией `humanoid` или `player`: `model <имя> = humanoid tex 64 32 deform 0.5`, а дальше только части мода.

Метод с аргументами строится с нулями: `createArmorLayer(CubeDeformation)` — без раздутия, но коробки, которые раздувает этот аргумент, помечены `g`, и второй слой брони — копия `model шлем_внешний = шлем deform 1`.

Имя модели — по классу: `CrabModel` → `crab`, `ModelTaintCrab` → `taint_crab`. Моб берёт модель с именем своего id, поэтому имя в строке `model` и имя файла поменяйте на id; имена движений (`crab.walk`) начинаются с имени модели — их поменяйте вместе с ним. Имена частей — из кода, в виде `.mdl`: `leftLeg` → `left_leg`; части старых моделей называются по полям, в которых лежат (`legs_0` для массива `legs`). Углы, в которых видны целые градусы, записаны в градусах: `rot -22.5deg 0 0`.

### Движения

Методы, которые игра зовёт перед каждым кадром, инструмент тоже выполняет, но вместо чисел у него выражения входов сценария, и что они делают с частями, становится сценарием `anim` (MODS «Формат `.mdl`»): `head.rx = pitch`, `leg.rx = 1.4 * cos(0.6662 * walk) * speed`. Выполняются `setupAnim` и `prepareMobModel` 1.17 и новее, `setRotationAngles` и `setLivingAnimations` 1.7.10–1.12 и `render` старых моделей, если части двигает он (обычно он сам зовёт `setRotationAngles`). Сценарий в начале каждого кадра ставит части в покой, поэтому `resetPose` и `resetToDefaultPose` в начале метода строк не дают.

Аргументы — входы, которые клиент даёт каждому мобу:

| В Java | В сценарии |
|---|---|
| `limbSwing`, `f` | `walk` |
| `limbSwingAmount`, `f1` | `speed` |
| `ageInTicks`, `f2` | `age`; `entity.tickCount` — `floor(age)` |
| `netHeadYaw`, `headPitch` (градусы) | `yaw`, `pitch` (радианы): `netHeadYaw * Mth.DEG_TO_RAD` и `f3 / 57.295776F` становятся просто `yaw` |
| `partialTick`, `Minecraft.getInstance().getFrameTime()` | `age - floor(age)` |
| `attackTime` и `swingProgress` модели, `entity.getAttackAnim(…)` | `swing` |
| `young`, `isChild`, `entity.isBaby()` | `baby` |
| `riding`, `entity.isPassenger()` | `riding` |
| `entity.isInWater()` | `in_water` |

`Mth.cos` и `MathHelper.sin` — `cos` и `sin` по таблице, как в игре; `Math.sin` и `Math.cos` — `exact_sin` и `exact_cos`; есть и `abs`, `sqrt`, `min`, `max`, `clamp`, `lerp`, `rotLerp`, `floor`, `atan2`, `pow`, `wrapDegrees`, `triangleWave`. Где код прибавляет к повороту, в сценарии `+=`: `body.rx += 10deg`.

Условие на входах — на том, что знает только игра, — инструмент проходит обоими путями, и выходит `when … else … end`. Что знает только моб, — входы, которые ставит код мода, `mobs::set_variable(uuid, "<вход>", …)`, теми же числами, что в оригинале:

- поле моба — вход его имени: `sitProgress` → `sit_progress`; `prevSitProgress` даёт тот же вход, поэтому `prevSitProgress + (sitProgress - prevSitProgress) * partialTick` становится `sit_progress`;
- метод моба выполняется, если он есть в jar и даёт выражение полей (`getSitProgress(partialTick)` → `sit_progress`), иначе это вход по его имени: `isSitting()` → `sitting`, `getHeadRollAngle(…)` → `head_roll_angle`; имена методов игры у Forge и Fabric (`m_21827_`, `method_6172`) инструмент знает для частых, остальные остаются входами такого имени;
- «да или нет» игры о том, что вокруг (`blockState.is(BlockTags.BEDS)`, `itemStack.isEmpty()`), — вход из класса и метода: `block_state_is`, `item_stack_empty`;
- поле модели, которое код ставит из того, чего инструмент не знает, — вход имени поля.

Замечание в начале файла называет каждый вход и откуда он взят: `sit_progress (EntityRaccoon.sitProgress)`.

Библиотеки и игра:

- Citadel (Alex's Mobs): `walk`, `swing`, `flap`, `bob`, `chainSwing`, `chainWave`, `chainFlap`, `faceTarget`, `moveBox`, `progressRotation`, `progressPosition` и их варианты `Prev`, `setRotateAngle`, `setMovementScale` — переводятся в выражения по их формулам. У `AdvancedModelBase` LLibrary те же имена, и они переводятся по тем же формулам (с LLibrary не сверено).
- Ключевые кадры `ModelAnimator` Citadel (удары, прыжки и другие анимации Alex's Mobs): каждая `animator.setAnimation(EntityTiger.ANIMATION_PAW_R)` со своими `startKeyframe(n)` … `endKeyframe()`, `setStaticKeyframe(n)`, `resetKeyframe(n)`, `animator.rotate` и `animator.move` (у модели `rotate(animator, …)` и `rotateMinus` — в градусах) становится движением `motion <модель>.paw_r <тики> at 20` после модели, а в сценарии на её месте — `when paw_r > 0` с `play <модель>.paw_r at paw_r`. Вход — имя статического поля `Animation` моба без `ANIMATION_`, маленькими буквами. Код мода запускает его `mobs::play(uuid, "paw_r")` там, где оригинал ставит мобу эту анимацию (`setAnimation` у сущности, `AnimationHandler.sendAnimationMessage`), и останавливает `mobs::stop_playing`, когда она кончается (через `getDuration()` её `Animation` тиков). Вход — секунды с начала, движение идёт в тиках: секунда — 20 кадров, как `getAnimationTick()` с долей тика. От кадра к кадру Citadel ведёт части по кривой `sin(t · π/2)`; в движении она нарисована шестью отрезками на кадр и отходит от них меньше чем на процент пути. После последнего кадра части стоят в покое, как у Citadel. В коде модели `entity.getAnimation() == EntityTiger.ANIMATION_LEAP` — условие `leap > 0`, а `== IAnimatedEntity.NO_ANIMATION` — `paw_r + paw_l + … <= 0` по всем анимациям из статических полей класса моба. Что сценарий читает у части после `play`, он берёт из положения, в которое её поставило движение.
- `super.setupAnim` и `super.setRotationAngles` человечка игры (`HumanoidModel`, `ModelBiped`) — строка `inherit` у копии `humanoid` и `use humanoid` у другой модели; `QuadrupedModel` — `use quadruped`. Части человечка, которые читает код мода (`this.bipedBody.rotateAngleX` брони), читаются из сценария: `chest.rx = body.rx`.
- Ключевые кадры 1.19 и новее: `AnimationDefinition` из статического поля становится движением `motion <модель>.<поле>` после модели (`turn`, `shift`, `size`, сглаженный ключ CATMULLROM — с `~`). `animate(состояние, движение, ageInTicks, скорость)` — `when <вход> > 0` с `play <движение> at <вход> * скорость`, где вход — поле `AnimationState` моба (`attackAnimationState` → `attack`): код мода запускает его `mobs::play(uuid, "attack")`. `animateWalk(движение, limbSwing, limbSwingAmount, k, s)` — `play <движение> walk k s`, `applyStatic` — `play <движение> static`, `KeyframeAnimations.animate` — `play <движение> at <мс / 1000>`.

Строка длиннее 512 байт движком не читается, поэтому длинное выражение разбито на `let w_1 = …` перед строкой.

Остаётся руками:

- свои системы кадров модов (Friends&Foes), движения, которые код считает через `Vec3`, словари и списки сущности; цикл на значении, которого инструмент не знает, проходится один раз, `switch` на нём берёт `default`;
- кадры `ModelAnimator` Citadel, которые двигают часть на число, которого инструмент не знает (из входа или поля моба), или длятся столько тиков: такое число — 0, у такой длины не переносится вся анимация, и замечание об этом говорит; часть, чьё последнее имя есть ещё у другой части, движение назвать не может (в `motion` нет путей): эта дорожка пропущена с замечанием;
- то, что код делает со всей моделью: поворот корня модели 1.17 и новее, `PoseStack.scale`, `GL11.glTranslatef`, `glRotatef` и `glScalef` в `render` и в рендерере; `skipDraw`; прозрачность и свечение;
- модели, построенные из того, чего в jar нет: чисел из настроек, классов другого мода или библиотеки (кроме Citadel), модели игры, от которой мод наследует (`extends ModelCow` и подобные: замечание называет её);
- модели 1.13–1.16 (`ModelRenderer` с `func_228300_a_`) и модели, собранные в лямбде при регистрации слоя.

Что инструмент не смог узнать, он говорит в замечаниях: в ответе и в строках `# Note:` в начале файла. Так он отмечает вызовы, которые не выполнял, условия и числа, которых не знает (такое число в модели равно 0, строка движения с ним пропущена, условие при постройке пропускает прыжок — тело `if` выполняется, как будто условие верно, — а цикл на нём проходится один раз), и код, который шёл слишком долго. Каждую модель посмотрите в игре рядом с оригиналом.

## Проверка

Собравшийся мод — ещё не работающий. Смотрите на него в игре.

### Открытая игра

`start_game` собирает мод, поднимает сервер со своим миром и заходит в него настоящим клиентом. Окна не видно, звука нет, мышь и буфер обмена остаются вашими. Игра открыта, пока её не закроет `stop_game` или не закончит работу помощник.

`play` играет шаги по порядку и отвечает снимком, состоянием игрока, чатом, предупреждениями из логов и списком надписей и предметов на экране с их местами. По этим местам и щёлкают, а значки без надписей ищут на снимке:

| Шаг | Что делает |
|---|---|
| `key:e`, `key:ctrl+shift+a` | нажать и отпустить клавишу; имена как в `options.txt`: `1`, `space`, `escape`, `f5`, `left.control` |
| `down:w`, `up:w`, `down:mouse.left` | зажать и отпустить клавишу или кнопку мыши |
| `type:текст` | напечатать |
| `move:640,360`, `click:640,360`, `click:right:640,360` | мышь; места — пиксели снимка. `click` без места щёлкает там, где мышь, а в мире — туда, куда смотрит игрок |
| `press`, `release` | зажать и отпустить кнопку мыши, например чтобы тащить |
| `scroll:1` | колесо: вверх больше нуля, вниз меньше |
| `look:90,0`, `look-at:10.5,64,3.5` | повернуться: поворот и наклон или точка мира |
| `say:/give @s lamps:lamp` | строка чата или команда |
| `server:time set day` | команда в консоль сервера |
| `wait:20` | подождать столько тиков, 20 в секунду |
| `ready:60` | подождать, пока мир появится и нарисуется, не дольше стольких секунд |
| `picture` | ещё один снимок посреди шагов |

`swap_mod` собирает мод после правки и подменяет его на ходу. Если изменились блоки, предметы, мобы или машины, сервер и клиенты запускаются заново в том же мире.

Когда мод молчит, тормозит или упал, спросите саму игру. `mod_trace` показывает каждый вызов в мод: пришло ли событие, с какими значениями, что мод ответил (`call` оставляет только нужные, например `block-place`). `mod_stats` меряет время, топливо и память каждого мода и называет функции и строки кода, в которых моды падали. `read_log` отдаёт журнал с нужным словом. Руками то же делают `/mods trace`, `/mods stats` и пульт движка, F3+F7 (MODS, «Отладка»).

Параметры `start_game`: `world` выбирает мир, `players` — имена игроков, до четырёх сразу (`play` с `player` играет за каждого), `options` — строки `options.txt`, например `{"lang": "ru_ru", "guiScale": 3}`, `config` — настройки мода. Без `folder` откроется игра без мода, для сравнения.

`world` есть и у `test_mod`. Без него мир плоский, мирный и творческий. В нём задают `type` (`flat`, `normal`, `amplified`, `large_biomes`), `seed`, `gamemode`, `difficulty`, `hardcore`, `structures` и другое или `save` — папку сохранения или имя мира из `saves` игры. Сохранение копируется, сам ваш мир не меняется. Так проверяют и `[forge]`: мир 1.7.10 с оригиналом откроется с вашим портом, а в предупреждениях сервера будут старые имена из загруженных чанков, для которых у порта ничего нет или нет места под их вещи. В другое измерение переходят командой: `/execute in minecraft:the_nether run tp @s 0 80 0`.

Без помощника этими инструментами не воспользоваться: игра закрывается вместе с программой, которая её открыла.

### Одна проверка

`test_mod` поднимает такой же сервер, заходит клиентом, играет заданное, делает один снимок и закрывает всё:

```powershell
cargo-tachyon tool test_mod '{"folder": "C:/mods/lamps", "say": ["/give @s lamps:lamp", "/setblock ~ ~ ~3 lamps:lamp"], "client": {"wait": 2, "lang": "ru_ru"}}'
```

Windows PowerShell 5.1 теряет кавычки внутри такого JSON: в нём перед каждой `"` ставят `\`. У помощника с ИИ этой трудности нет. Что умеют параметры клиента, написано в MODS «Проверка без окна».

### На что смотреть

- Прочитайте предупреждения сервера: он называет файлы, которых не понял, и причину, по которой мод не запустился.
- **Посмотрите на снимок каждого нового вида**: блока, предмета, меню, моба. Тесты логики не видят невидимую модель или розовый квадрат вместо текстуры.
- Клавиши проверяйте настоящим нажатием: шагом `key:…` в `play` или в `mod-input` у `test_mod`. `mod-key` зовёт мод напрямую и пропускает путь, на котором клавиша открывает окно и тут же его закрывает.
- Предметы проверяйте щелчком (`click:right`, у `test_mod` — `use`), а не командой: так видно, не перехватила ли щелчок сама игра.
- Проверьте перезаход в мир, выключение мода на экране «Моды» и обе раскладки сторон: свой мир и отдельный сервер.
- Логику без вызовов игры проверяет `cargo test --target host-tuple`, пример — `mousetweaks` из `read_example`.

## Если в API чего-то нет

Не изображайте возможность обходным путём: невидимые сущности, команды каждый тик и опрос мира в цикле потом дороже, чем честный пропуск. Вместо этого:

1. Проверьте MODDING «Дальше»: возможно, этого нет намеренно или пока.
2. Сделайте остальное так, чтобы мод был полезен без этой части.
3. Опишите владельцу Tachyon, чего не хватает: что видит игрок в оригинале, какие данные нужны моду, когда его звать, как часто. Хорошая просьба описывает результат, а не класс Java. Почти каждая версия API 0.4 появилась из такого порта.

## Отдать мод

`dist/<id>-<версия>.tachyonmod` — готовый файл: игрок кладёт его в папку `mods` игры. В него попадают `README*`, `LICENSE*`, `CREDITS*` и лицензия SDK (`LICENSE-tachyon-sdk`), исходники — нет. Мод со своими блоками и предметами (`like`) закрывает сервер для ванильных клиентов, скажите об этом в описании.

Перед этим:

- [ ] лицензия или разрешение есть, авторы названы в `CREDITS.md` и `mod.toml`;
- [ ] в моде нет файлов Mojang и файлов чужих модов;
- [ ] `api` в `mod.toml` называет версию, с которой появилось самое новое из используемого;
- [ ] список из шага 2 пройден, отличия записаны;
- [ ] у каждого блока, предмета и настройки есть название и перевод;
- [ ] в логах сервера и клиента нет предупреждений о моде.
