//! What a Minecraft mod adds and changes, and where the API of tachyon has the same: the first look
//! at a mod before it is ported.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use crate::class::{self, Class};
use crate::jar::{Mod, lenient_json};
use crate::licence;
use crate::names::Names;

/// A part of the game mods work with, and what stands for it here.
pub struct Area {
    pub name: &'static str,
    /// Classes of the game or a loader a mod's class comes from; `*` is any text.
    parents: &'static [&'static str],
    /// Classes it mentions.
    uses: &'static [&'static str],
    ours: &'static str,
    /// Where to read on: a document and a section of it.
    pub read: &'static [(&'static str, &'static str)],
}

/// The names are those of Mojang, as in jars for 26.x, NeoForge and newer Forge, and where they
/// differ those of older Forge.
pub const AREAS: &[Area] = &[
    Area {
        name: "Items",
        parents: &["net/minecraft/world/item/*Item", "net/minecraft/item/Item*"],
        uses: &[],
        ours: "`[[items]]` with `like`: an item of the game whose behaviour it takes. What it does on its own: `use`, `charge`, `inventory`, `carried` and `item-handler`",
        read: &[
            ("mods", "Блоки и предметы в mod.toml"),
            ("mods", "Предметы, которые что-то делают"),
        ],
    },
    Area {
        name: "Blocks",
        parents: &[
            "net/minecraft/world/level/block/*Block",
            "net/minecraft/block/Block*",
        ],
        uses: &[],
        ours: "`[[blocks]]` with `like`, states in `properties`, shapes and light in fields; no class for each block",
        read: &[("mods", "Блоки и предметы в mod.toml")],
    },
    Area {
        name: "Machines and other blocks with data",
        parents: &[
            "net/minecraft/world/level/block/entity/*BlockEntity",
            "net/minecraft/tileentity/TileEntity*",
        ],
        uses: &[],
        ours: "`[[machines]]`: slots, numbers and the menu are described, the engine keeps them; `machine-handler` gets the turns of all machines in one call; `keep = true` takes it all into the block's item when it is broken",
        read: &[("mods", "Машины в mod.toml"), ("api", "machine-handler")],
    },
    Area {
        name: "Looks of machines",
        parents: &[
            "net/minecraft/client/renderer/blockentity/BlockEntityRenderer",
            "net/minecraft/client/renderer/tileentity/TileEntity*Renderer",
        ],
        uses: &[],
        ours: "`[machines.look]`: a model `.mdl`, numbers for its animation, the slots to show",
        read: &[("mods", "Как машина выглядит")],
    },
    Area {
        name: "Energy, fluids and pipes",
        parents: &[],
        uses: &[
            "team/reborn/energy/api/*",
            "net/fabricmc/fabric/api/transfer/*",
            "net/neoforged/neoforge/energy/*",
            "net/neoforged/neoforge/fluids/*",
            "net/neoforged/neoforge/transfer/*",
            "net/minecraftforge/energy/*",
            "net/minecraftforge/fluids/*",
        ],
        ours: "`[[machines.ports]]`, `[[fluids]]` and `[[pipes]]`: the engine builds the networks and moves everything; `bucket` on a slot pours buckets and bottles into a tank and fills them from it, `charges` and `drains` on a slot charge an item with `[items.charge]` from a port or feed the port from it (an `IEnergyStorage` item in a charger or a battery slot), dispensers do the same toward a machine, and cauldrons join fluid pipes; a wrench of `c:tools/wrench` closes sides of pipes, and `side` gives sides of pipes a filter (of items, or of fluids by buckets), priority, pulling and redstone; `[machines.faces]` lets a player set what each face of a machine opens and whether it ejects (items from slots; with 0.4.35 a battery or tank port pushes all it holds into the machine or pipe in front, as an output side does), and `redstone` when it works. NOT THERE: items and fluids seen moving inside pipes",
        read: &[
            ("mods", "Сети: энергия, жидкости, предметы"),
            ("mods", "Трубы и провода"),
        ],
    },
    Area {
        name: "Rotation of Create",
        parents: &[
            "com/simibubi/create/content/kinetics/base/*KineticBlockEntity",
            "com/simibubi/create/content/kinetics/base/*KineticBlock",
        ],
        uses: &[
            "com/simibubi/create/content/kinetics/base/IRotate",
            "com/simibubi/create/content/kinetics/simpleRelays/ICogWheel",
            "com/simibubi/create/api/stress/*",
        ],
        ours: "`[machines.rotation]` (API 0.4.185): shafts, cogs and gearboxes join into networks the engine works out as Create does; `makes`, `capacity` and `impact` are sources and users, `ratio` and `cut` gearshifts and clutches; speed, stress and limit go into numbers of the machine, `machines::rotation_of` reads them, `turns` in `[machines.process]` works while it turns, and a look turns by its input `spin`. NOT THERE: belts, chain drives, moving contraptions, trains",
        read: &[("mods", "Вращение: валы и шестерни")],
    },
    Area {
        name: "Machines that act as a player",
        parents: &[],
        uses: &[
            "net/minecraftforge/common/util/FakePlayer*",
            "net/neoforged/neoforge/common/util/FakePlayer*",
            "net/fabricmc/fabric/api/entity/FakePlayer",
        ],
        ours: "`machines::place`, `machines::use-on` and `machines::dig` with the item in a slot of the machine: blocks placed, tools and buckets used on blocks, blocks broken with the tool's enchantments and wear, the drops back to the mod; `machines::strike` hits a living entity with the weapon in a slot as a player's kill (loot, experience, looting), `machines::pick-up` and `pick-up-experience` take items and orbs lying around. NOT THERE: clicks with an empty hand, items used in the air, critical hits and sweeps, hits on players",
        read: &[("mods", "machines — машины")],
    },
    Area {
        name: "Multiblock machines",
        parents: &[],
        uses: &[
            "net/minecraft/world/level/block/state/pattern/BlockPattern",
            "net/minecraft/world/level/block/state/pattern/BlockPatternBuilder",
            "mekanism/common/lib/multiblock/*",
            "blusunrize/immersiveengineering/api/multiblocks/*",
        ],
        ours: "`[machines.structure]` of the controller: a `pattern` of layers that turns with it, or a box of `walls`, `frame` and `inside` between `min` and `max`; the engine checks it, writes `formed`, `size` and `count` into the machine's numbers, and `hatches` are the machine for pipes, hoppers and players; `whole = true` in `[machines.look]` draws the whole structure as one model while it is whole, its blocks hidden (as a formed Immersive Engineering multiblock). NOT THERE: ports that grow with it",
        read: &[("mods", "Машины в mod.toml")],
    },
    Area {
        name: "Menus with slots",
        parents: &[
            "net/minecraft/world/inventory/AbstractContainerMenu",
            "net/minecraft/client/gui/screens/inventory/AbstractContainerScreen",
            "net/minecraft/inventory/Container",
            "net/minecraft/inventory/container/Container",
        ],
        uses: &[],
        ours: "the menu in `[[machines]]` or the `inventory` of an item; no screen class",
        read: &[("mods", "Машины в mod.toml")],
    },
    Area {
        name: "Own screens",
        parents: &[
            "net/minecraft/client/gui/screens/Screen",
            "net/minecraft/client/gui/GuiScreen",
            "net/minecraft/client/gui/screen/Screen",
        ],
        uses: &[],
        ours: "`gui` with `gui-handler` for windows that are drawn, `screens` for labels and buttons; screens of settings come from `[[settings]]` by themselves",
        read: &[
            ("mods", "Интерфейс над меню"),
            ("mods", "Настройки в mod.toml"),
        ],
    },
    Area {
        name: "Settings",
        parents: &[],
        uses: &[
            "me/shedaniel/clothconfig2/*",
            "me/shedaniel/autoconfig/*",
            "dev/isxander/yacl3/*",
            "com/terraformersmc/modmenu/api/*",
            "net/neoforged/neoforge/common/ModConfigSpec*",
            "net/minecraftforge/common/ForgeConfigSpec*",
        ],
        ours: "`[[settings]]` in mod.toml: the client makes the screen and keeps the file; `settings-handler` tells of changes. Libraries for settings are not ported",
        read: &[("mods", "Настройки в mod.toml")],
    },
    Area {
        name: "Mobs",
        parents: &[
            "net/minecraft/world/entity/*Mob",
            "net/minecraft/world/entity/animal/*",
            "net/minecraft/world/entity/monster/*",
            "net/minecraft/entity/EntityLiving",
            "net/minecraft/entity/EntityCreature",
            "net/minecraft/entity/monster/*",
            "net/minecraft/entity/passive/*",
        ],
        uses: &[],
        ours: "`[[entities]]` with `like`, goals and attributes as data; `mob-handler` for the rest; the model is a file `.mdl`, or GeckoLib's files as they are",
        read: &[("mods", "Мобы в mod.toml"), ("mods", "Как моб выглядит")],
    },
    Area {
        name: "Mobs of several parts",
        parents: &[
            "net/minecraftforge/entity/PartEntity",
            "net/neoforged/neoforge/entity/PartEntity",
            "net/minecraft/world/entity/boss/EnderDragonPart",
            "net/minecraft/entity/MultiPartEntityPart",
            "net/minecraft/entity/boss/EntityDragonPart",
        ],
        uses: &["net/minecraft/entity/IEntityMultiPart"],
        ours: "`[[entities.parts]]` (API 0.4.187): named boxes of the mob with a size and a place that turns with its body or its look; blows, shots, blasts, hooks and clicks on a part reach the mob with the part's `damage` share, `mobs::hit_part` says which part (in `hurt`, `interact` and the damage events), `mobs::set_part` moves one as `setPos` of a part does, `mobs::part_boxes` says where they are. NOT THERE: parts that push others or stop them, parts as entities of their own (no data, riders or sounds of their own)",
        read: &[("mods", "Мобы из частей")],
    },
    Area {
        name: "Models and animations of GeckoLib",
        parents: &["software/bernie/geckolib/*", "software/bernie/geckolib3/*"],
        uses: &[],
        ours: "the files `geo/**/*.json` and `animations/**/*.json` go over as they are (API 0.4.183): `geo/entity/<id>.geo.json` draws the mob `<id>`, walking and standing play by themselves, `mobs::play` starts the others by name (`attack_bite` for `attack.bite`); what controllers and `setCustomAnimations` do in Java is a script `.mdl` built on the model; items with `builtin/entity` and `geo/item/` draw themselves (`tachyon:geo`), blocks are a machine look, armour a worn look, and keyframe handlers an `animation-handler` (API 0.4.185)",
        read: &[("mods", "Модели GeckoLib")],
    },
    Area {
        name: "Models built in Java code",
        parents: &[],
        uses: &[
            "net/minecraft/client/model/geom/builders/LayerDefinition",
            "net/minecraft/client/model/ModelRenderer",
            "net/minecraft/client/model/ModelBox",
            "com/github/alexthe666/citadel/client/model/AdvancedModelBox",
        ],
        ours: "files `.mdl`: import_files of the developers' kit makes them of the Java code by itself (read_models shows them first) with the parts, boxes, places on the texture, turns and the texture's size; how the parts move (setupAnim, setRotationAngles, Citadel's animators, AnimationDefinition) becomes the script `anim` and its `motion`s, with inputs the mod's code sets",
        read: &[("porting", "Модели из кода Java"), ("mods", "Формат .mdl")],
    },
    Area {
        name: "Projectiles",
        parents: &[
            "net/minecraft/world/entity/projectile/*",
            "net/minecraft/entity/projectile/*",
        ],
        uses: &[],
        ours: "`[[projectiles]]`: flight, jumps, homing, damage, effects, explosion, looks and the items that launch them; `projectiles::shoot` from code, `happenings` tell of hits; with `tick = true` (API 0.4.229) the code of the mod hears of each tick of its projectile (`shot-tick-handler`)",
        read: &[
            ("mods", "Снаряды и частицы в mod.toml"),
            ("mods", "projectiles — выстрел из кода"),
        ],
    },
    Area {
        name: "Fluids in the world",
        parents: &[
            "net/minecraft/world/level/material/FlowingFluid",
            "net/minecraft/world/level/material/*Fluid",
            "net/minecraft/world/level/block/LiquidBlock",
            "net/minecraft/world/item/BucketItem",
            "net/minecraft/fluid/FlowingFluid",
            "net/minecraft/block/FlowingFluidBlock",
        ],
        uses: &[],
        ours: "`[[fluids]]` with `flows = \"water\"` or `\"lava\"`: it flows as that one without mixing with it, a `bucket` item pours it and takes it back, a `bottle` item holds a third of a bucket; own pictures and colour",
        read: &[("mods", "Жидкости")],
    },
    Area {
        name: "Dimensions and portals",
        parents: &[
            "net/minecraft/world/level/chunk/ChunkGenerator",
            "net/minecraft/world/level/block/NetherPortalBlock",
            "net/minecraft/world/level/portal/*",
            "net/minecraft/world/gen/ChunkGenerator",
            "net/minecraft/block/NetherPortalBlock",
        ],
        uses: &[
            "net/minecraft/world/level/dimension/*",
            "net/minecraftforge/common/world/ForgeChunkManager",
            "net/neoforged/neoforge/common/world/chunk/*",
            "net/minecraft/server/level/TicketType",
        ],
        ours: "`dimension/` and `dimension_type/` files in `data/` with the game's `minecraft:noise` or `minecraft:flat` generator, or the generator `tachyon:code` whose terrain and biomes the mod's code makes; `[[portals]]`: a frame, what lights it, where it leads; `world::force_chunk` keeps chunks loaded",
        read: &[("mods", "Моды-данные"), ("mods", "world — блоки и места")],
    },
    Area {
        name: "Vehicles",
        parents: &[
            "net/minecraft/world/entity/vehicle/*",
            "net/minecraft/entity/item/*",
        ],
        uses: &[
            "net/minecraft/world/entity/PlayerRideable",
            "net/minecraft/world/entity/PlayerRideableJumping",
            "net/minecraft/world/entity/ItemSteerable",
        ],
        ours: "`[[entities]]` `like` a boat, raft or minecart of the game: an own id, look and item that places it; it sails and rolls as the game's. A mob `like` a horse, camel, pig, strider, happy ghast or nautilus with `steered = true`: anybody gets on, the first player steers it without a saddle, and it runs, jumps or flies as that one with its own attributes. NOT THERE: steering and physics of code",
        read: &[
            ("mods", "Транспорт"),
            ("mods", "riding — посадка и сиденья"),
        ],
    },
    Area {
        name: "Recipes",
        parents: &[
            "net/minecraft/world/item/crafting/Recipe",
            "net/minecraft/world/item/crafting/RecipeSerializer",
            "net/minecraft/world/item/crafting/*Recipe",
            "net/minecraft/item/crafting/IRecipe",
        ],
        uses: &[
            "net/neoforged/neoforge/fluids/crafting/*",
            "net/minecraftforge/fluids/FluidStack",
        ],
        ours: "`[[recipe_types]]` and files in `data/`; `recipes.find` picks the recipe for the inputs, and `recipes.find-with-fluids` for the inputs and the tanks: an ingredient or a result `{\"fluid\": …, \"amount\": …}` is a fluid; a fluid with data (`FluidStack` with a tag, a potion) has a number of its own (`networks::number_of`), and `components` of a fluid in a recipe file match its data. A recipe of the crafting grid whose class only has an `assemble` of its own (`ShapedRecipe`, `ShapelessRecipe` behind it) is a type `like` that of the game with `assembled = true`: the code says what comes out (`assembly-handler`); one with `matches` of its own is a recipe of code (`crafting-handler`)",
        read: &[("mods", "recipes — рецепты"), ("mods", "Машины в mod.toml")],
    },
    Area {
        name: "Catalogue of recipes (JEI, REI, EMI)",
        parents: &[],
        uses: &[
            "mezz/jei/api/*",
            "me/shedaniel/rei/api/*",
            "dev/emi/emi/api/*",
        ],
        ours: "recipes of machines are shown by themselves; descriptions and names are files `assets/<mod>/catalog/*.json`; the catalogue lays a recipe into the input slots shown now, or where `menus::set_recipe_slots` of a station says",
        read: &[("mods", "Файлы для каталога")],
    },
    Area {
        name: "Server events",
        parents: &[],
        uses: &[
            "net/fabricmc/fabric/api/event/*",
            "net/fabricmc/fabric/api/entity/event/*",
            "net/neoforged/neoforge/event/*",
            "net/minecraftforge/event/*",
        ],
        ours: "`events.subscribe`, better with a filter (`subscribe-filtered`), and `happenings` for crafting, pickups, explosions and more",
        read: &[("mods", "События"), ("mods", "happenings — ещё события")],
    },
    Area {
        name: "Work every tick",
        parents: &[],
        uses: &[
            "net/fabricmc/fabric/api/event/lifecycle/v1/*TickEvents",
            "net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents",
            "net/neoforged/neoforge/event/tick/*",
            "net/neoforged/neoforge/client/event/ClientTickEvent",
            "net/minecraftforge/event/TickEvent",
        ],
        ours: "look for what it waits for: usually an event, `scheduler` or a description the engine follows does the same without a call each tick",
        read: &[
            ("porting", "Скорость"),
            ("mods", "scheduler — отложенные задачи"),
        ],
    },
    Area {
        name: "Commands",
        parents: &[],
        uses: &[
            "com/mojang/brigadier/*",
            "net/minecraft/command/CommandBase",
        ],
        ours: "`Command::new(…)` of the SDK, the same tree of arguments; words an argument suggests from data (`commands::set_suggestions`) or worked out by code from what is typed (`suggestion-handler`, `commands::ask_suggestions`); `sendSuccess` and `sendFailure` are `commands::report` and `commands::fail`; a node behind a permission of the mod is `.needs(\"name\")`, a `LongArgumentType` `long_argument`, an error with its place `call.wrong`",
        read: &[("mods", "Команды")],
    },
    Area {
        name: "Packets between client and server",
        parents: &["net/minecraft/network/protocol/common/custom/CustomPacketPayload"],
        uses: &[
            "net/fabricmc/fabric/api/networking/*",
            "net/fabricmc/fabric/api/client/networking/*",
            "net/neoforged/neoforge/network/*",
            "net/minecraftforge/network/*",
            "net/minecraftforge/fml/common/network/*",
        ],
        ours: "often not needed: the engine sends what machines, items and mobs show. Else `channel` between the two halves of the mod",
        read: &[("api", "channel"), ("modding", "Что в API 0.3")],
    },
    Area {
        name: "Keys",
        parents: &[],
        uses: &[
            "net/minecraft/client/KeyMapping",
            "net/minecraft/client/settings/KeyBinding",
            "net/fabricmc/fabric/api/client/keybinding/*",
            "net/fabricmc/fabric/api/client/keymapping/*",
        ],
        ours: "`keys::register` in `start` and the event `KeyPressed`; `input-handler` for combinations and for taking a key from the game",
        read: &[
            ("api", "keys"),
            ("mods", "input-handler — клавиши и мышь в мире"),
        ],
    },
    Area {
        name: "HUD",
        parents: &[],
        uses: &[
            "net/fabricmc/fabric/api/client/rendering/v1/Hud*",
            "net/fabricmc/fabric/api/client/rendering/v1/hud/*",
            "net/neoforged/neoforge/client/event/RenderGui*",
            "net/neoforged/neoforge/client/gui/*",
            "net/minecraftforge/client/event/Render*Overlay*",
            "net/minecraftforge/client/gui/overlay/*",
        ],
        ours: "`hud::draw` keeps what was drawn until the next call; icons on the bars of health, hunger, armour and air, bars of the mod's own above them (`set_bars`, NeoForge's `leftHeight`/`rightHeight`) and lines of F3 are described once with `overlays`; numbers the server counts reach them with `set_amount`",
        read: &[
            ("mods", "overlays — шкалы, подсказки еды и F3"),
            ("api", "hud"),
        ],
    },
    Area {
        name: "Drawing in the world",
        parents: &[],
        uses: &[
            "net/fabricmc/fabric/api/client/rendering/v1/World*",
            "net/fabricmc/fabric/api/client/rendering/v1/world/*",
            "net/fabricmc/fabric/api/client/rendering/v1/level/*",
            "net/neoforged/neoforge/client/event/RenderLevel*",
            "net/minecraftforge/client/event/RenderLevel*",
            "net/minecraftforge/client/event/RenderWorld*",
        ],
        ours: "`scene`: layers of lines, boxes, pictures, labels, items and blocks that stay until they change",
        read: &[("mods", "scene — рисование в мире")],
    },
    Area {
        name: "Tooltips",
        parents: &["net/minecraft/client/gui/screens/inventory/tooltip/ClientTooltipComponent"],
        uses: &[
            "net/fabricmc/fabric/api/client/item/v1/ItemTooltipCallback",
            "net/fabricmc/fabric/api/client/rendering/v1/*Tooltip*",
            "net/neoforged/neoforge/event/entity/player/ItemTooltipEvent",
            "net/minecraftforge/event/entity/player/ItemTooltipEvent",
        ],
        ours: "`tooltip-handler` adds lines",
        read: &[("mods", "tooltip-handler — подсказки предметов")],
    },
    Area {
        name: "World generation",
        parents: &[
            "net/minecraft/world/level/levelgen/feature/*Feature",
            "net/minecraft/world/level/levelgen/structure/*Structure",
            "net/minecraft/world/gen/feature/WorldGen*",
        ],
        uses: &[
            "net/fabricmc/fabric/api/biome/*",
            "net/minecraftforge/fml/common/IWorldGenerator",
        ],
        ours: "files in `data/`: `worldgen/`, and `structure/` for templates, and `neoforge/biome_modifier/` to add ores, plants and spawns to biomes; structures, processors, carvers and features of code are `tachyon:code` (`layout-handler`, `structure-handler`, `carver-handler`, `feature-handler`)",
        read: &[("mods", "Моды-данные")],
    },
    Area {
        name: "Particles",
        parents: &[
            "net/minecraft/client/particle/*Particle",
            "net/minecraft/client/particle/Particle",
        ],
        uses: &[],
        ours: "`[[particles]]`: pictures, time, size, colours and motion as data, or `like` one of the game; effects, projectiles and `world::spawn_particles` show them",
        read: &[("mods", "Частицы"), ("mods", "world — блоки и места")],
    },
    Area {
        name: "Animations of the player's body (playerAnimator)",
        parents: &["dev/kosmx/playerAnim/*", "com/zigythebird/playeranim/*"],
        uses: &["dev/kosmx/playerAnim/*", "com/zigythebird/playeranim/*"],
        ours: "the files `player_animation/*.json` and `player_animations/*.json` go over as they are, Emotecraft's format and Bedrock's (API 0.4.186); `game::play_body_animation` with a layer, a priority, a fade, a speed, mirroring and the arms seen in first person stands for `ModifierLayer.replaceAnimationWithFade` with `KeyframeAnimationPlayer`, `SpeedModifier`, `MirrorModifier` and `FirstPersonMode`; the server tells every client of tachyon, so a mod's own packets to show it to others are not needed; `stop_body_animation` fades it out",
        read: &[("mods", "Анимации тела игрока")],
    },
    Area {
        name: "Looks of the player",
        parents: &["net/minecraft/client/renderer/entity/layers/*"],
        uses: &[],
        ours: "`[[player_layers]]` and `game::show_layer` put layers over the model of a player; what is worn in slots of mods shows by `[items.worn]`",
        read: &[("mods", "Как выглядит надетое")],
    },
    Area {
        name: "Own fluids in the world",
        parents: &["net/minecraft/world/level/material/*Fluid"],
        uses: &[],
        ours: "`[[fluids]]` with `flows` flow in the world as water or lava do, without mixing with them; `bucket` gives them a bucket",
        read: &[("mods", "Жидкости")],
    },
    Area {
        name: "Effects",
        parents: &[
            "net/minecraft/world/effect/MobEffect",
            "net/minecraft/potion/Potion",
        ],
        uses: &[],
        ours: "`[[effects]]`: time, levels, attributes, healing, damage and particles without code; `effect-handler` for the rest",
        read: &[
            ("mods", "Эффекты, зелья и атрибуты в mod.toml"),
            ("mods", "effect-handler — что ещё делает эффект"),
        ],
    },
    Area {
        name: "Potions and brewing",
        parents: &["net/minecraft/world/item/alchemy/Potion"],
        uses: &[
            "net/minecraft/world/item/alchemy/Potion",
            "net/minecraft/world/item/alchemy/PotionBrewing*",
            "net/fabricmc/fabric/api/registry/FabricBrewingRecipeRegistry*",
            "net/fabricmc/fabric/api/registry/FabricPotionBrewing*",
            "net/neoforged/neoforge/common/brewing/*",
            "net/minecraftforge/common/brewing/*",
        ],
        ours: "`[[potions]]` with `brew`, for all bottles and arrows; other brewing is recipe files of type `minecraft:brewing`",
        read: &[("mods", "Эффекты, зелья и атрибуты в mod.toml")],
    },
    Area {
        name: "Attributes",
        parents: &["net/minecraft/world/entity/ai/attributes/Attribute"],
        uses: &["net/minecraft/world/entity/ai/attributes/RangedAttribute"],
        ours: "`[[attributes]]`; what one does is up to the code that asks `entities::attribute`",
        read: &[("mods", "Эффекты, зелья и атрибуты в mod.toml")],
    },
    Area {
        name: "Damage types",
        parents: &[],
        uses: &["net/minecraft/world/damagesource/DamageType"],
        ours: "a file `data/<mod>/damage_type/*.json` with tags and a translation for the death message",
        read: &[("mods", "Эффекты, зелья и атрибуты в mod.toml")],
    },
    Area {
        name: "Changes of the game's loot",
        parents: &[
            "net/neoforged/neoforge/common/loot/LootModifier",
            "net/minecraftforge/common/loot/LootModifier",
        ],
        uses: &[
            "net/fabricmc/fabric/api/loot/*",
            "net/neoforged/neoforge/common/loot/*",
            "net/neoforged/neoforge/event/LootTableLoadEvent",
            "net/minecraftforge/common/loot/*",
            "net/minecraftforge/event/LootTableLoadEvent",
        ],
        ours: "files `loot_modifiers/`: `neoforge:add_table` and `tachyon:change_loot` add, replace and take away",
        read: &[("mods", "Моды-данные")],
    },
    Area {
        name: "Data of entities, chunks and worlds",
        parents: &["net/minecraft/world/level/saveddata/SavedData"],
        uses: &[
            "net/fabricmc/fabric/api/attachment/*",
            "org/ladysnake/cca/api/*",
            "net/neoforged/neoforge/attachment/*",
            "net/minecraftforge/common/capabilities/*",
        ],
        ours: "`storage` of the mod, saved with the world, by key or by place; `mobs` keeps data with a mob",
        read: &[
            ("mods", "storage — данные мода"),
            ("mods", "mobs — мобы модов"),
        ],
    },
    Area {
        name: "Slots for equipment",
        parents: &[],
        uses: &[
            "top/theillusivec4/curios/api/*",
            "dev/emi/trinkets/api/*",
            "io/wispforest/accessories/api/*",
        ],
        ours: "`[[equipment_slots]]`; `acts_as` makes a slot one of the armour's; `[items.worn]` shows what is worn, `[[player_layers]]` with `game::show-layer` adds layers over the player",
        read: &[("mods", "Предметы, которые что-то делают")],
    },
    Area {
        name: "Books",
        parents: &[],
        uses: &["guideme/*", "vazkii/patchouli/api/*"],
        ours: "a book of Patchouli goes over as its files are (API 0.4.186): `patchouli_books/` with categories, entries, templates, macros, `i18n`, `advancement` and `flag`, pages other mods add and books that `extend` it, entities, read marks and the book's sounds (API 0.4.188); `patchouli:guide_book` names its book in `custom_data` in place of the component `patchouli:book`. NOT THERE: what Java draws (`IComponentProcessor` variables, `patchouli:custom`, page types of code) keeps only its words, items and recipes, `multiblock_id` registered by code. Books of GuideME and others: `[[guides]]`, pages of Markdown in the format of GuideME",
        read: &[
            ("mods", "Книги Patchouli"),
            ("mods", "Блоки и предметы в mod.toml"),
        ],
    },
    Area {
        name: "Shaders and the renderer itself",
        parents: &[],
        uses: &[
            "net/irisshaders/iris/*",
            "net/caffeinemc/mods/sodium/*",
            "com/mojang/blaze3d/pipeline/*",
        ],
        ours: "NOT FOR MODS: that is the engine's work. It has its own renderer and runs shader packs",
        read: &[("modding", "Что нужно модам и чего не хватало в 0.2")],
    },
];

/// Fabric mods up to 1.21.11 name the game's classes by numbers. These are the ones the areas ask
/// for most.
const NUMBERED: &[(&str, &str)] = &[
    ("net/minecraft/class_1792", "net/minecraft/world/item/Item"),
    (
        "net/minecraft/class_1747",
        "net/minecraft/world/item/BlockItem",
    ),
    (
        "net/minecraft/class_2248",
        "net/minecraft/world/level/block/Block",
    ),
    (
        "net/minecraft/class_2237",
        "net/minecraft/world/level/block/BaseEntityBlock",
    ),
    (
        "net/minecraft/class_2586",
        "net/minecraft/world/level/block/entity/BlockEntity",
    ),
    (
        "net/minecraft/class_827",
        "net/minecraft/client/renderer/blockentity/BlockEntityRenderer",
    ),
    (
        "net/minecraft/class_1703",
        "net/minecraft/world/inventory/AbstractContainerMenu",
    ),
    (
        "net/minecraft/class_437",
        "net/minecraft/client/gui/screens/Screen",
    ),
    (
        "net/minecraft/class_465",
        "net/minecraft/client/gui/screens/inventory/AbstractContainerScreen",
    ),
    ("net/minecraft/class_304", "net/minecraft/client/KeyMapping"),
    ("net/minecraft/class_1308", "net/minecraft/world/entity/Mob"),
    (
        "net/minecraft/class_1314",
        "net/minecraft/world/entity/PathfinderMob",
    ),
    (
        "net/minecraft/class_1676",
        "net/minecraft/world/entity/projectile/Projectile",
    ),
    (
        "net/minecraft/class_1291",
        "net/minecraft/world/effect/MobEffect",
    ),
    (
        "net/minecraft/class_1860",
        "net/minecraft/world/item/crafting/Recipe",
    ),
    (
        "net/minecraft/class_1865",
        "net/minecraft/world/item/crafting/RecipeSerializer",
    ),
];

/// Annotations that change a method of the game.
const CHANGES: &[&str] = &[
    "Inject",
    "Redirect",
    "Overwrite",
    "ModifyArg",
    "ModifyArgs",
    "ModifyVariable",
    "ModifyConstant",
    "ModifyExpressionValue",
    "ModifyReturnValue",
    "ModifyReceiver",
    "WrapOperation",
    "WrapWithCondition",
    "WrapMethod",
];

/// How many names of one kind the report lists.
const FEW: usize = 12;

fn readable(class: &str) -> &str {
    let numbered = NUMBERED.iter().find(|(number, _)| *number == class);
    numbered.map_or(class, |(_, name)| name)
}

fn fits(class: &str, pattern: &str) -> bool {
    let Some((start, rest)) = pattern.split_once('*') else {
        return class == pattern;
    };
    let Some(class) = class.strip_prefix(start) else {
        return false;
    };
    let (middle, end) = rest.rsplit_once('*').unwrap_or(("", rest));
    let Some(mut class) = class.strip_suffix(end) else {
        return false;
    };
    middle.split('*').all(|part| match class.find(part) {
        Some(at) => {
            class = &class[at + part.len()..];
            true
        }
        None => false,
    })
}

/// The first `FEW` of `all`, and how many more there are.
fn some<T: AsRef<str>>(all: impl IntoIterator<Item = T>) -> String {
    let all: Vec<T> = all.into_iter().collect();
    let shown: Vec<&str> = all.iter().take(FEW).map(AsRef::as_ref).collect();
    let more = match all.len().saturating_sub(FEW) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!("{}{more}", shown.join(", "))
}

/// The last part of a class's name.
fn short(class: &str) -> &str {
    class.rsplit('/').next().unwrap_or(class)
}

struct Found<'a> {
    area: &'a Area,
    /// Classes that come from one of the area's.
    children: Vec<&'a str>,
    /// How many classes mention one of them.
    users: usize,
}

/// What of the API the classes will need.
fn areas(classes: &BTreeMap<String, Class>) -> Vec<Found<'_>> {
    // Everything a class comes from, through the mod's own classes.
    let parents = |class: &Class| {
        let mut seen = BTreeSet::new();
        let mut open = vec![class.parent.clone()];
        open.extend(class.interfaces.iter().cloned());
        while let Some(name) = open.pop() {
            if let Some(class) = classes.get(&name)
                && !seen.contains(&name)
            {
                open.push(class.parent.clone());
                open.extend(class.interfaces.iter().cloned());
            }
            seen.insert(readable(&name).to_owned());
        }
        seen
    };
    let parents: BTreeMap<&str, BTreeSet<String>> = classes
        .iter()
        .map(|(name, class)| (name.as_str(), parents(class)))
        .collect();
    let mut found = Vec::new();
    for area in AREAS {
        let is_parent = |name: &String| area.parents.iter().any(|p| fits(name, p));
        let children = parents.iter().filter(|(_, all)| all.iter().any(is_parent));
        let children: Vec<&str> = children.map(|(name, _)| *name).collect();
        let is_used = |name: &String| area.uses.iter().any(|p| fits(readable(name), p));
        let users = classes.values().filter(|c| c.classes.iter().any(is_used));
        let users = users.count();
        if !children.is_empty() || users > 0 {
            found.push(Found {
                area,
                children,
                users,
            });
        }
    }
    found
}

/// Which methods of the game the mod changes: the target, and what is done to it.
fn mixins(classes: &BTreeMap<String, Class>, names: &Names) -> BTreeMap<String, Vec<String>> {
    let mut changed: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for class in classes.values() {
        let Some(mixin) = class
            .annotations
            .iter()
            .find(|a| a.kind.ends_with("mixin/Mixin"))
        else {
            continue;
        };
        let mut targets = mixin.texts("value");
        targets.extend(mixin.texts("targets"));
        let mut changes = Vec::new();
        for method in &class.methods {
            for how in &method.annotations {
                if !CHANGES.contains(&how.short()) {
                    continue;
                }
                let into = how.texts("method");
                // Without the types of the arguments.
                let into = into.iter().map(|m| m.split('(').next().unwrap_or(m));
                let into = into.collect::<Vec<_>>().join(", ");
                let into = if into.is_empty() {
                    method.name.clone()
                } else {
                    into
                };
                changes.push(format!("{} {}", how.short(), names.translate(&into)));
            }
        }
        for target in targets {
            let target = target.replace('.', "/");
            let target = readable(names.class(&target)).to_owned();
            changed.entry(target).or_default().extend(changes.clone());
        }
    }
    changed
}

/// Counts of the files below `assets/` or `data/` by what they are.
fn contents(of: &Mod) -> String {
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for path in of.files.keys() {
        let mut parts = path.split('/');
        let (root, namespace) = (parts.next(), parts.next());
        let (Some(root @ ("assets" | "data")), Some(namespace)) = (root, namespace) else {
            continue;
        };
        let mut parts: Vec<&str> = parts.collect();
        parts.pop();
        let deep = match parts.first() {
            Some(&("tags" | "textures" | "models" | "worldgen" | "neoforge" | "forge")) => 2,
            _ => 1,
        };
        parts.truncate(deep);
        let kind = format!("{root}/{namespace}/{}", parts.join("/"));
        *kinds.entry(kind).or_default() += 1;
    }
    let lines = kinds
        .iter()
        .map(|(kind, count)| format!("- {kind}: {count}\n"));
    lines.collect()
}

/// What the language file names: blocks, items, entities and so on by kind.
fn named(of: &Mod) -> BTreeMap<String, Vec<String>> {
    let mut named: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let english = |path: &&String| path.ends_with("/lang/en_us.json");
    for path in of.files.keys().filter(english) {
        let Some(words) = of.files.get(path).and_then(|f| lenient_json(f)) else {
            continue;
        };
        for key in words.as_object().into_iter().flat_map(|all| all.keys()) {
            let parts: Vec<&str> = key.split('.').collect();
            if let [kind, namespace, id] = parts[..]
                && [
                    "block",
                    "item",
                    "entity",
                    "effect",
                    "enchantment",
                    "biome",
                    "fluid",
                ]
                .contains(&kind)
            {
                let all = named.entry(kind.to_owned()).or_default();
                all.push(format!("{namespace}:{id}"));
            }
        }
    }
    // Up to 1.12: "tile.lamp.name=Lamp".
    let english = |path: &&String| path.to_lowercase().ends_with("/lang/en_us.lang");
    for path in of.files.keys().filter(english) {
        let text = of.files.get(path).map(|f| String::from_utf8_lossy(f));
        for line in text.unwrap_or_default().lines() {
            let key = line.split('=').next().and_then(|k| k.strip_suffix(".name"));
            let (kind, id) = match key.and_then(|k| k.split_once('.')) {
                Some(("tile", id)) => ("block", id),
                Some((kind @ ("item" | "entity"), id)) => (kind, id),
                _ => continue,
            };
            named
                .entry(kind.to_owned())
                .or_default()
                .push(id.to_owned());
        }
    }
    named
}

/// The types of recipes that are not the game's, with how many recipes each has.
pub fn own_recipe_types(of: &Mod) -> BTreeMap<String, usize> {
    let mut types: BTreeMap<String, usize> = BTreeMap::new();
    let recipes = of.files.iter().filter(|(path, _)| {
        path.starts_with("data/") && (path.contains("/recipe/") || path.contains("/recipes/"))
    });
    for (_, text) in recipes {
        let kind = lenient_json(text).and_then(|v| Some(v["type"].as_str()?.to_owned()));
        if let Some(kind) = kind
            && kind.contains(':')
            && !kind.starts_with("minecraft:")
        {
            *types.entry(kind).or_default() += 1;
        }
    }
    types
}

/// A class that speaks of others by their readable names.
fn with_names(mut class: Class, names: &Names) -> Class {
    if !names.is_empty() {
        class.parent = names.class(&class.parent).to_owned();
        for name in &mut class.interfaces {
            *name = names.class(name).to_owned();
        }
        let all = class.classes.iter();
        class.classes = all.map(|name| names.class(name).to_owned()).collect();
    }
    class
}

/// The whole report, in Markdown.
pub fn report(of: &Mod, names: &Names) -> String {
    let about = &of.about;
    let mut out = format!("# {} {}\n\n", about.title(), about.version);
    let classes = of
        .files
        .iter()
        .filter(|(path, _)| path.ends_with(".class") && !path.starts_with("META-INF/"));
    let classes = classes.filter_map(|(_, data)| class::read(data));
    let classes = classes.map(|class| (class.name.clone(), with_names(class, names)));
    let classes: BTreeMap<String, Class> = classes.collect();

    let mut line = |what: &str, value: String| {
        if !value.is_empty() {
            let _ = writeln!(out, "- {what}: {value}");
        }
    };
    line("id", about.id.clone());
    line("loader", about.loaders.join(", "));
    line("Minecraft", about.game.clone());
    line("runs on", about.side.clone());
    line("authors", some(&about.authors));
    line("needs", about.needs.join(", "));
    line("links", about.links.join(", "));
    line("starts at", about.starts.join("; "));
    line("description", about.description.trim().to_owned());
    line("classes", classes.len().to_string());
    let inner = of.files.keys().filter(|path| path.ends_with(".jar"));
    line("libraries inside", some(inner.map(|path| short(path))));

    out.push_str("\n## Licence: settle this first\n\n");
    let metadata = match about.licence.as_str() {
        "" => "names none",
        licence => licence,
    };
    let _ = writeln!(out, "- the metadata: {metadata}");
    for file in &of.licences {
        let _ = writeln!(out, "- the file {}: {}", file.path, file.licence.name());
    }
    let _ = writeln!(out, "\n{}", licence::verdict(&of.all_licences()));
    out.push_str("This is a guess from the file, and a file can be changed by anyone: compare with the licence on the project's own page. Pictures and sounds often have another licence than the code.\n");

    let named = named(of);
    let contents = contents(of);
    if !named.is_empty() || !contents.is_empty() {
        out.push_str("\n## What it adds\n\n");
        for (kind, ids) in &named {
            let _ = writeln!(out, "- {} of kind {kind}: {}", ids.len(), some(ids));
        }
        out.push_str(&contents);
        let types = own_recipe_types(of);
        let types: Vec<String> = types.iter().map(|(t, n)| format!("{t} ({n})")).collect();
        if !types.is_empty() {
            let _ = writeln!(out, "- own types of recipes: {}", some(types));
        }
    }

    let found = areas(&classes);
    if !found.is_empty() {
        out.push_str("\n## What it works with, and what stands for it here\n\n");
        for Found {
            area,
            children,
            users,
        } in found
        {
            let _ = writeln!(out, "### {}", area.name);
            if !children.is_empty() {
                let names = children.iter().map(|name| short(name));
                let _ = writeln!(out, "- classes ({}): {}", children.len(), some(names));
            }
            if users > 0 {
                let _ = writeln!(out, "- mentioned in {users} classes");
            }
            let read = area.read.iter().map(|(doc, at)| format!("{doc} «{at}»"));
            let read = read.collect::<Vec<_>>().join(", ");
            let _ = writeln!(out, "- here: {}\n- read: {read}", area.ours);
        }
    }

    let mixins = mixins(&classes, names);
    if !mixins.is_empty() {
        let _ = writeln!(
            out,
            "\n## Where it changes the game's code ({} classes)\n\nThere are no mixins here. For each of these find out what the player gets from it, then look for a handler, an event or a description that gives the same.\n",
            mixins.len()
        );
        for (target, changes) in mixins.iter().take(80) {
            let changes = match changes.is_empty() {
                true => "only reads its fields or methods".to_owned(),
                false => some(changes),
            };
            let _ = writeln!(out, "- {target}: {changes}");
        }
        if mixins.len() > 80 {
            let _ = writeln!(out, "- and {} more classes", mixins.len() - 80);
        }
    }

    let numbered = |c: &Class| {
        c.classes
            .iter()
            .any(|n| n.starts_with("net/minecraft/class_"))
    };
    if classes.values().any(numbered) {
        out.push_str("\n## Names\n\nThis jar calls the game's classes by numbers (class_1234), so part of the above is missing. Give `names` (`--names` on the command line) the version of the game: if a launcher on this computer keeps the tables of names, the report is whole then.\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::class::testing;
    use crate::jar::tests::files;

    #[test]
    fn patterns_fit() {
        for (class, pattern, is) in [
            ("a/Item", "a/Item", true),
            ("a/Item2", "a/Item", false),
            ("a/Item", "a/*Item", true),
            ("a/BlockItem", "a/*Item", true),
            ("a/Items", "a/*Item", false),
            ("a/b/C", "a/*", true),
            ("ab", "abc*c", false),
            ("a/RenderTheOverlayEvent", "a/Render*Overlay*", true),
            ("a/RenderTheEvent", "a/Render*Overlay*", false),
        ] {
            assert_eq!(fits(class, pattern), is, "{class} {pattern}");
        }
    }

    #[test]
    fn says_what_a_mod_does() {
        let base = testing::class("lamps/Base", "net/minecraft/class_1792", &[], None);
        let lamp = testing::class("lamps/Lamp", "lamps/Base", &[], None);
        let start = testing::class(
            "lamps/Start",
            "java/lang/Object",
            &["net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry"],
            None,
        );
        let target = "net/minecraft/world/entity/player/Player";
        let mixin = testing::class(
            "lamps/M",
            "java/lang/Object",
            &[],
            Some((target, "tick()V")),
        );
        let of = Mod::of(files(&[
            (
                "fabric.mod.json",
                br#"{"id":"lamps","version":"1","license":"MIT"}"#,
            ),
            ("LICENSE.txt", b"All rights reserved"),
            ("lamps/Base.class", &base),
            ("lamps/Lamp.class", &lamp),
            ("lamps/Start.class", &start),
            ("lamps/M.class", &mixin),
            (
                "assets/lamps/lang/en_us.json",
                br#"{"item.lamps.lamp":"Lamp","item.lamps.lamp.tip":"x"}"#,
            ),
            ("data/lamps/recipes/x.json", br#"{"type":"lamps:melting"}"#),
            (
                "data/lamps/recipes/y.json",
                br#"{"type":"minecraft:smelting"}"#,
            ),
        ]));
        let report = report(&of.unwrap(), &Names::default());
        for part in [
            "- the metadata: MIT",
            "All Rights Reserved: without written permission",
            "- 1 of kind item: lamps:lamp",
            "- data/lamps/recipes: 2",
            "own types of recipes: lamps:melting (1)",
            "### Items\n- classes (2): Base, Lamp",
            "### Packets between client and server\n- mentioned in 1 classes",
            "- net/minecraft/world/entity/player/Player: Inject tick",
            "## Names",
        ] {
            assert!(report.contains(part), "{part} is not in\n{report}");
        }
    }
}
