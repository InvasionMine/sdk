//! The traits a mod implements and the macro that makes a component of them.

use std::cell::RefCell;

use crate::Config;
use crate::api::carrying::Lift;
use crate::api::commands::Invocation;
use crate::api::events::{Event, Outcome};
use crate::api::inventory::{BlockRef, Slot};
use crate::api::machines::{Machine, Ticking, Update, Viewing};
use crate::api::menus::Refusal;
use crate::api::mobs::Mob;
use crate::api::moving::BodyId;
use crate::api::types::{BlockPos, ItemStack, Text, Vec3};
use crate::api::world::BlockChange;
use crate::events::{
    Aim, AimedBlocks, AirUse, Arrival, Ask, Assembling, Attack, Bargain, BedAnswer, Bedtime,
    BiomeRequest, BlockClick, BlockHit, BlockKnock, BlockLift, BlockPick, BlockSurface, BlowAnswer,
    BodyClick, BodyImpact, BodyPassage, Bolt, BoltSpawn, BookChange, BrokenBlock, Carried,
    CarveRequest, ChunkArrival, ChunkRequest, Click, ClickGuess, Contact, CraftingGrid, DamageBlow,
    DealtHit, Death, Deed, DigChange, DigStart, Dispensed, Dispensing, EffectMoment, Ending,
    EntityHit, EntityLift, ExperienceDrop, FeaturePlace, Feeding, FluidOffer, FluidStore, Forges,
    Forging, Frame, GridCraft, Grinding, Grinds, GuiEvent, HandUse, Happening, Harvest, Hit,
    Holder, HurtHit, ImpactAnswer, IngredientItems, ItemOnBlock, ItemPress, ItemReaction, ItemUse,
    Jump, KeyboardEvent, Keyframe, Kill, LaidPiece, Landing, LaunchedShot, Layout, LayoutRequest,
    LiftedLoad, LitTnt, LoginAttempt, LoginVerdict, LootCall, LyingThing, MachineEvent, MantleBook,
    MapEvent, MenuPress, MobLoot, MovingThing, OldEntity, OldItem, OldMachine, OwnClick, Pickup,
    PieceRequest, PlayedNote, PortalAnswer, PortalTrip, ProcessorRun, RailPass, RandomTick,
    Reaction, SchematicEvent, Settled, ShotAnswer, ShotHit, ShotImpact, ShownTake, ShownTaken,
    SlotAnswer, SlotEvent, SparedHit, StackClick, Stacked, StartCell, SteerWay, SteeredMob, Step,
    StoreMove, StoreTanks, Strike, StructureBlock, StructureBuild, Suggestion, SuggestionAsk,
    TeleportAnswer, Teleporting, ThingsRow, TickedShot, Tooltip, Touch, Transfer, TreeGrowth,
    UseResult, Verdict, Waking, Wearing, WorldInput,
};
use crate::slots::MenuSlot;

/// A mod. Its value lives from the start of the game (or a reload) to the end; what has to last
/// longer belongs in `storage` or `settings`.
pub trait Mod: Sized + 'static {
    /// Once at the start, with the mod's config: subscribe to events, register commands, keys and
    /// permissions here. There is no world yet. An error keeps the mod from running.
    fn start(config: Config) -> Result<Self, String>;

    /// An event the mod subscribed to, or one of those that come by themselves: scheduled tasks,
    /// keys, screens, messages.
    fn event(&mut self, event: Event) -> Outcome {
        let _ = event;
        Outcome::Pass
    }

    /// One of the mod's commands. The number is the result, as `execute store result` sees it;
    /// an error is shown to whoever ran the command.
    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        Err(format!("/{} does nothing", call.command))
    }
}

/// The turns of the machines `mod.toml` declares: `run!(MyMod, machines)`.
pub trait Machines: Mod {
    /// The machines whose turn it is, at most 1024 at a time, all in one dimension. Those left
    /// out of the answer do not change.
    fn tick_machines(&mut self, machines: Vec<Ticking>) -> Vec<Update>;

    /// Something happened to a machine. For `used`, `true` keeps the menu closed.
    fn machine_event(&mut self, event: MachineEvent) -> bool {
        let _ = event;
        false
    }
}

/// The mobs `mod.toml` declares: `run!(MyMod, mobs)`.
pub trait Mobs: Mod {
    /// Mobs that are new or were loaded, before their first tick.
    fn mobs_appeared(&mut self, mobs: Vec<Arrival>) {
        let _ = mobs;
    }

    /// Every `tick` ticks of `mod.toml`: all loaded mobs of a kind.
    fn tick_mobs(&mut self, mobs: Vec<Mob>) {
        let _ = mobs;
    }

    /// A mob is about to be hurt; the answer is the damage it takes before armor.
    fn mob_hurt(&mut self, hit: Hit) -> f32 {
        hit.amount
    }

    /// A player right-clicks a mob.
    fn mob_clicked(&mut self, click: Click) -> Reaction {
        let _ = click;
        Reaction::Pass
    }

    /// A mob died; it is still there.
    fn mob_died(&mut self, death: Death) {
        let _ = death;
    }
}

/// The items of `[[items]]` with `like`: `run!(MyMod, items)`.
pub trait Items: Mod {
    /// A player clicks with an item. [`ItemReaction::Pass`] lets the engine go on: hold it, open
    /// its inventory or do what the item it is like does.
    fn item_used(&mut self, item: ItemUse) -> ItemReaction {
        let _ = item;
        ItemReaction::Pass
    }

    /// Every `tick` ticks of `[items.use]` while a player holds the item in use; `false` lets go.
    fn item_held(&mut self, item: ItemUse) -> bool {
        let _ = item;
        true
    }

    /// The player no longer holds the item in use.
    fn item_ended(&mut self, item: ItemUse, ending: Ending) {
        let _ = (item, ending);
    }

    /// A player hits something living with the item; the answer is the damage before armor.
    fn item_hit(&mut self, strike: Strike) -> f32 {
        strike.amount
    }

    /// Every `tick` ticks of `[items.carried]`: the items that players carry, at most 1024 at a
    /// time.
    fn tick_items(&mut self, items: Vec<Carried>) {
        let _ = items;
    }

    /// A button of the menu inside an item.
    fn item_pressed(&mut self, press: ItemPress) {
        let _ = press;
    }
}

/// Receives additional events and private replies (API 0.4.270): `run!(MyMod, events_next)`.
pub trait EventsNext: Mod {
    fn event_next(&mut self, event: crate::events::EventNext) -> crate::events::OutcomeNext;
}

/// Hears what the mod watches with `happenings::watch`: `run!(MyMod, happenings)`.
pub trait Happenings: Mod {
    fn happened(&mut self, happening: Happening) -> Verdict;
}

/// Hears what happens to the mod's effects with `code = true` and to those it watches with
/// `effects::watch`: `run!(MyMod, effects)`.
pub trait Effects: Mod {
    /// Everything of the last tick, at most 1024 at a time.
    fn on_effects(&mut self, moments: Vec<EffectMoment>);
}

/// Menus and windows on the client: `run!(MyMod, gui)`.
pub trait Gui: Mod {
    /// What happens around the menus. `true` keeps clicks, scrolling and keys from the game.
    fn gui_event(&mut self, event: GuiEvent) -> bool;
}

/// Hears time go by in a window of the mod that holds the world still (`gui::pause_game`), on the client:
/// `run!(MyMod, window_ticks)`. The mod's world is `window-tick-mod` (API 0.4.244).
pub trait WindowTicks: Mod {
    /// A twentieth of a second went by. While the world goes on there is `Event::Tick` in its place.
    fn window_tick(&mut self);
}

/// Hears every frame of the picture before it is drawn, on the client, to pose what is in a hand with
/// `held_models::show`: `run!(MyMod, frames)`. The mod's world is `frame-mod` (API 0.4.259).
pub trait EachFrame: Mod {
    /// Hundreds of times a second: do little here.
    fn frame(&mut self, frame: Frame);
}

/// Hears of changes to the mod's config while it runs: `run!(MyMod, settings)`.
pub trait Settings: Mod {
    /// The changed values as they are now; [`Config::current`] has all of them.
    fn settings_changed(&mut self, changed: Config);
}

/// Adds lines to the tooltips of items, on the client: `run!(MyMod, tooltips)`.
pub trait Tooltips: Mod {
    /// The lines below those of the game, 256 at most (32 before API 0.4.179).
    fn tooltip(&mut self, of: Tooltip) -> Vec<Text>;
}

/// Shows rows of things in the tooltips of items, right under the name, on the client:
/// `run!(MyMod, tooltip_things)` (API 0.4.171).
pub trait TooltipThings: Mod {
    /// The rows of an item, 32 at most (4 before API 0.4.254), each with 16 things at most. `shift` is held.
    fn things(&mut self, item: ItemStack, shift: bool) -> Vec<ThingsRow>;
}

/// Says which blocks a tool takes beside the one looked at, on the client: `run!(MyMod, aims)`
/// (API 0.4.194).
pub trait Aims: Mod {
    /// The blocks outlined with the one looked at, and those cracked with it while it is dug.
    fn aimed(&mut self, aim: Aim) -> AimedBlocks;
}

/// Hears of every attack of the player, on the client, also of one in the air: `run!(MyMod, attacks)`
/// (API 0.4.229). The mod's world is `attack-mod`.
pub trait Attacks: Mod {
    /// Once for a press of the attack key the game acts on, whatever is held.
    fn attacked(&mut self, attack: Attack);
}

/// Actual use of an item in the air on the client (API 0.4.272).
pub trait OwnUses: Mod {
    fn used_in_air(&mut self, used: AirUse) -> u8;
}

/// Says at once what a click with an item of the mod comes to, on the client:
/// `run!(MyMod, click_guesses)` (API 0.4.229). The mod's world is `click-guess-mod`.
pub trait ClickGuesses: Mod {
    /// Asked before the player clicks, over and over: only look, and change nothing. The server decides
    /// all the same; [`ClickGuess::Done`] swings the arm without waiting for it.
    fn guess(&mut self, click: OwnClick) -> ClickGuess;
}

/// Moves the mobs of the mod with `steered = "code"` while the player steers them, on the client:
/// `run!(MyMod, steers)` (API 0.4.269). The mod's world is `steer-mod`. Who steers which one the server half
/// says with [`riding::set_seat`](crate::api::riding::set_seat).
pub trait Steers: Mod {
    /// How it goes in the next tick; `None` for one that stands. Called every tick of the ride, so answer
    /// from what the mob is and what the server half told of it (`mobs::variable`).
    fn steer(&mut self, mob: SteeredMob) -> Option<SteerWay>;
}

/// Lays out in the mod's menus what a recipe viewer wants there, on the client:
/// `run!(MyMod, transfers)` (API 0.4.229). The mod's world is `transfer-mod`.
pub trait Transfers: Mod {
    /// `Some(Ok(()))` when the mod does it itself, `Some(Err(_))` for why it cannot be, `None` to leave
    /// it to the engine, which moves things between the player's slots and those of the menu.
    fn transfer(&mut self, transfer: Transfer) -> Option<Result<(), Refusal>>;
}

/// The mouse over the slots of menus, on the client: `run!(MyMod, slots)`.
pub trait Slots: Mod {
    /// What a gesture comes to, with all the slots on the screen. [`SlotAnswer::pass`] leaves it
    /// to the next mod and the game.
    fn on_slot(&mut self, event: SlotEvent, slots: Vec<MenuSlot>) -> SlotAnswer;
}

/// Hears how the jobs of `schematics` go, on the client: `run!(MyMod, schematics)`.
pub trait Schematics: Mod {
    fn schematic_event(&mut self, event: SchematicEvent);
}

/// Builds the structures of `"type": "tachyon:code"` and runs the processors of
/// `"processor_type": "tachyon:code"` of the mod's pack, on the server: `run!(MyMod, structures)`.
/// The mod's world is `structure-mod` (API 0.4.67).
pub trait Structures: Mod {
    /// The blocks of one chunk of a structure, at places from 0 to `size` - 1 before turning.
    /// Called for every chunk the structure reaches: draw from `build.seed`, not from a random
    /// of your own, so that the parts fit.
    fn build(&mut self, build: StructureBuild) -> Vec<StructureBlock> {
        let _ = build;
        Vec::new()
    }

    /// One answer per block of `run.blocks`: a block instead, its own state, or `None` for
    /// what the world had.
    fn process(&mut self, run: ProcessorRun) -> Vec<Option<String>> {
        run.blocks.into_iter().map(|b| Some(b.state)).collect()
    }
}

/// Hears of the random ticks of the mod's blocks with `random_ticks = true`, on the server:
/// `run!(MyMod, blocks)`. The mod's world is `block-mod` (API 0.4.78).
pub trait Blocks: Mod {
    /// The mod's blocks that got a random tick in this game tick. Change the world with `world`.
    fn random_ticks(&mut self, ticks: Vec<RandomTick>);
}

/// Hears how players dig, on the server: `run!(MyMod, dig)`. The mod's world is `dig-mod` (API
/// 0.4.79). Mods hear it one after the other in load order; each sees what the one before left.
pub trait Dig: Mod {
    /// What a block a player dug out leaves instead of `block.drops`, at most 64 stacks; `None`
    /// leaves it as it is.
    fn drops(&mut self, block: BrokenBlock) -> Option<Vec<ItemStack>> {
        let _ = block;
        None
    }

    /// The points a player's thing loses instead of `wearing.amount`; 0 spares it.
    fn wear(&mut self, wearing: Wearing) -> u32 {
        wearing.amount
    }
}

/// Loot by code, on the server: `run!(MyMod, loot)`. The mod's world is `loot-mod` (API 0.4.179). A
/// table of any pack names code by `<mod>:<name>` (`{"type": "tachyon:code", "code": ...}`, or a type
/// of the mod's namespace the game does not know, as `tconstruct:add_tool_data`); this mod answers
/// those of its own namespace. `function`, `condition`, `entry` and `modify` run in the middle of a
/// roll: calls of the API find nothing there. `mob_drops` hears every mob that dies, after the mods
/// before it.
pub trait Loot: Mod {
    /// What a function makes of `stack`; air takes it away.
    fn function(&mut self, call: LootCall, stack: ItemStack) -> ItemStack {
        let _ = call;
        stack
    }

    /// Whether a condition holds.
    fn condition(&mut self, call: LootCall) -> bool {
        let _ = call;
        false
    }

    /// The stacks an entry gives, at most 64.
    fn entry(&mut self, call: LootCall) -> Vec<ItemStack> {
        let _ = call;
        Vec::new()
    }

    /// What a modifier of `loot_modifiers/` makes of the stacks of a table; `None` leaves them.
    fn modify(&mut self, call: LootCall, stacks: Vec<ItemStack>) -> Option<Vec<ItemStack>> {
        let _ = (call, stacks);
        None
    }

    /// What a mob that died drops instead of `death.drops`; `None` leaves it.
    fn mob_drops(&mut self, death: MobLoot) -> Option<Vec<ItemStack>> {
        let _ = death;
        None
    }
}

/// Hears every hit before it is dealt, on the server: `run!(MyMod, blows)`. The mod's world is
/// `damage-mod` (API 0.4.179). Beside what `Event::EntityDamage` says it hears what struck (`direct`),
/// whether it is a critical blow and how hard it pushes, and may change all three, as
/// `LivingHurtEvent`, `LivingKnockBackEvent` and `CriticalHitEvent` of Forge. Mods hear it after
/// `EntityDamage`, one after another in load order.
pub trait Blows: Mod {
    /// `BlowAnswer::Pass` leaves the hit, `Cancel` stops it, `Change` gives it another damage,
    /// push or critical look.
    fn damage(&mut self, blow: DamageBlow) -> BlowAnswer;
}

/// Hears when living things it watches (`living::watch_steps`) came to another block, on the server:
/// `run!(MyMod, steps)`. The mod's world is `step-mod` (API 0.4.194).
pub trait Steps: Mod {
    /// Those of the last tick, all at once.
    fn stepped(&mut self, steps: Vec<Step>);
}

/// Hears where lightning strikes, on the server: `run!(MyMod, lightning)`. The mod's world is
/// `lightning-mod` (API 0.4.244).
pub trait Lightning: Mod {
    /// Once for each bolt, in its first tick. One of `world::strike_lightning` has the UUID that gave.
    fn struck(&mut self, bolt: Bolt);
}

/// Hears bolts entering a server level: `run!(MyMod, lightning_spawns)` (API 0.4.264).
pub trait LightningSpawns: Mod {
    /// Before the first tick of the bolt. The server skips notifications while this mod is in a call.
    fn spawned(&mut self, bolt: BoltSpawn);
}

/// Hears the arrows the bows, crossbows and dispensers of the game shoot, on the server:
/// `run!(MyMod, launches)`. The mod's world is `launch-mod` (API 0.4.190); it changes the arrow with
/// `projectiles::tune` and `set_carried`.
pub trait Launches: Mod {
    fn launched(&mut self, shot: LaunchedShot);
}

/// Hears its projectiles of `[[projectiles]]` with `tick = true` after every tick they had, on the
/// server: `run!(MyMod, shot_ticks)`. The mod's world is `shot-tick-mod` (API 0.4.229), as the `tick` of a
/// projectile of a Forge mod; it ends one with `entities::remove` and turns it with
/// `entities::set_velocity`.
pub trait ShotTicks: Mod {
    /// Those of the last tick in one dimension, at most 1024 at once.
    fn ticked(&mut self, shots: Vec<TickedShot>);
}

/// Stack-dependent furnace fuel (API 0.4.272).
pub trait Fuels: Mod {
    fn burns(&mut self, fuel: crate::BurningFuel) -> u32;
    fn burned(&mut self, fuel: crate::BurningFuel) -> Option<crate::api::types::ItemStack>;
}

/// Lends tools enchantments for the loot of blocks and changes the experience players get, on the
/// server: `run!(MyMod, harvests)`. The mod's world is `harvest-mod` (API 0.4.190), as
/// `HarvestEnchantmentsModifierHook` of Tinkers' Construct and `BreakEvent.setExpToDrop` and
/// `LivingExperienceDropEvent` of Forge.
pub trait Harvests: Mod {
    /// Enchantments that count as on the tool for this block's loot: `(id, level)`.
    fn enchantments(&mut self, harvest: Harvest) -> Vec<(String, u32)> {
        let _ = harvest;
        Vec::new()
    }

    /// The experience that drops instead (`drop.amount` leaves it).
    fn experience(&mut self, drop: ExperienceDrop) -> u32 {
        drop.amount
    }
}

/// Hears what hits do to the health of the living, on the server: `run!(MyMod, hurts)`. The mod's
/// world is `hurt-mod` (API 0.4.190), as `LivingDamageEvent` of Forge and the hooks that come after a
/// blow. Mods hear both one after another in load order, in the tick of the hit.
pub trait Hurts: Mod {
    /// What the health is about to lose, after armour, enchantments, resistance and absorption:
    /// the answer is what it loses instead (`hit.amount` leaves it).
    fn hurt(&mut self, hit: HurtHit) -> f32 {
        hit.amount
    }

    /// A hit was dealt: what the health lost, whether it landed and killed.
    fn dealt(&mut self, hit: DealtHit) {
        let _ = hit;
    }
}

/// Hears hits that do nothing to a player only because they are in creative mode, on the server:
/// `run!(MyMod, spared_hits)`. The mod's world is `spared-mod` (API 0.4.239), as `LivingAttackEvent` of
/// Forge 1.7.10 told of them: armour whose own shield is spent in creative mode as well needs it.
pub trait SparedHits: Mod {
    /// One hit; what hurts all the time is told every tick, for nothing spares the player after a hit
    /// that did nothing.
    fn spared(&mut self, hit: SparedHit);
}

/// Hears an arrow, a trident or a projectile of a mod about to hit somebody, before any damage,
/// on the server: `run!(MyMod, impacts)`. The mod's world is `impact-mod` (API 0.4.179), as
/// `ProjectileImpactEvent` of Forge.
pub trait Impacts: Mod {
    /// `Hit`, `Through` (it flies on through them), `Damage(amount)` or `Reflect(velocity)`.
    fn impact(&mut self, impact: ShotImpact) -> ImpactAnswer;
}

/// Hears every projectile about to hit somebody or a block, before it does anything there, on the
/// server: `run!(MyMod, shots)`. The mod's world is `shot-mod` (API 0.4.180), as `ProjectileImpactEvent`
/// of Forge, which every projectile raises: arrows and tridents, snowballs, eggs, pearls, potions,
/// fireballs, wind charges, shulker bullets, llama spit, bobbers and rockets. A mod with `Impacts`
/// too hears of hits through this one only.
pub trait Shots: Mod {
    /// `Hit`, `Through` (it flies on through somebody or a block), `Damage(amount)` of a hit on
    /// somebody, `Reflect(velocity)` or `Stop` (it is gone without hitting).
    fn shot(&mut self, hit: ShotHit) -> ShotAnswer;
}

/// Hears entities about to teleport, on the server: `run!(MyMod, teleports)`. The mod's world is
/// `teleport-mod` (API 0.4.180), as `EntityTeleportEvent` of Forge: endermen, shulkers, chorus fruit,
/// ender pearls, `/teleport`, `/spreadplayers` and `entities::teleport` of other mods.
pub trait Teleports: Mod {
    /// `Pass`, `Cancel` (it stays) or `Target(place)` in the same dimension.
    fn teleport(&mut self, teleporting: Teleporting) -> TeleportAnswer;
}

/// Hears entities about to go through a portal, on the server: `run!(MyMod, portals)`. The mod's
/// world is `portal-mod` (API 0.4.182), as `EntityTravelToDimensionEvent` of Forge and NeoForge:
/// nether portals, end portals both ways, end gateways and the portals of mods.
pub trait Portals: Mod {
    /// `Pass`, `Cancel` (it stays) or `Target(exit)`, a place in this or another dimension.
    fn portal(&mut self, trip: PortalTrip) -> PortalAnswer;
}

/// Hears players start and stop digging a block, on the server: `run!(MyMod, dig_progress)`. The
/// mod's world is `dig-progress-mod` (API 0.4.179); how far a block is dug says `entities::digging`.
pub trait DigProgress: Mod {
    fn dig_changed(&mut self, change: DigChange);
}

/// Says how fast players dig, on the server: `run!(MyMod, dig_speed)`. The mod's world is
/// `dig-speed-mod` (API 0.4.96). Asked when a player starts to dig a block; the factors of all mods
/// multiply, and the engine digs at that speed by the attribute `minecraft:block_break_speed`.
pub trait DigSpeed: Mod {
    /// The factor of the speed: 1 leaves it, 2 digs twice as fast, 0 never breaks the block.
    fn factor(&mut self, dig: DigStart) -> f32;
}

/// Hears how players jump and land, on the server: `run!(MyMod, motion)`. The mod's world is
/// `motion-mod` (API 0.4.179), as `LivingJumpEvent` and `LivingFallEvent` of a Forge or NeoForge mod.
pub trait Motion: Mod {
    /// The jump key of a player went down, on the ground or in the air; `air_jump` says which
    /// jump in the air of `game::set_air_jumps` it made.
    fn jumped(&mut self, jump: Jump) {
        let _ = jump;
    }

    /// A player lands after a fall, before it hurts: the factor of the damage, 1 leaves it, 0
    /// spares the player.
    fn landed(&mut self, landing: Landing) -> f32 {
        let _ = landing;
        1.0
    }
}

/// Says which item the pick-block key gives for the mod's blocks, on the server:
/// `run!(MyMod, picks)`. The mod's world is `pick-mod` (API 0.4.124). Asked when a player picks a block
/// of this mod with the middle mouse button, as `getCloneItemStack` of a block of a NeoForge or Fabric
/// mod; the player gets one of the item.
pub trait Picks: Mod {
    /// The item to give; `None` gives what the game would, the item of the block.
    fn picked(&mut self, pick: BlockPick) -> Option<ItemStack>;
}

/// Hears players hit the mod's blocks, the left click that starts digging, on the server:
/// `run!(MyMod, block_hits)`. The mod's world is `block-hit-mod` (API 0.4.125), as `Block.attack` of a
/// block of a NeoForge or Fabric mod; in creative mode too.
pub trait BlockHits: Mod {
    /// True takes the hit: nothing is dug. False lets the digging begin as for any block.
    fn hit(&mut self, hit: BlockHit) -> bool;
}

/// Hears players hit entities by hand, on the server: `run!(MyMod, entity_hits)`. The mod's world is
/// `entity-hit-mod` (API 0.4.244), as `AttackEntityEvent` of NeoForge: before the game does anything, also of whom
/// nothing hurts.
pub trait EntityHits: Mod {
    /// True takes the blow: nothing more comes of it. False lets the game go on.
    fn hit_entity(&mut self, hit: EntityHit) -> bool;
}

/// Has its say when players lie down, and hears when they get up, on the server: `run!(MyMod, sleep)`. The mod's
/// world is `sleep-mod` (API 0.4.266), as `PlayerSleepInBedEvent` and `PlayerWakeUpEvent` of Forge.
pub trait Sleep: Mod {
    /// A click on a bed, before any rule of the game; the first answer of a mod but `Pass` holds.
    fn lies_down(&mut self, bed: Bedtime) -> BedAnswer;

    /// They are up again.
    fn woke(&mut self, waking: Waking) {
        let _ = waking;
    }
}

/// Says what players may lift and carry about, on the server: `run!(MyMod, carries)`. The mod's world is
/// `carry-mod` (API 0.4.225), and it calls `carrying::set_rules`.
pub trait Carries: Mod {
    /// Whether a player may lift a block, and what goes with it; `None` lets the click go on.
    fn lift_block(&mut self, ask: BlockLift) -> Option<Lift>;

    /// The same for an entity or a player.
    fn lift_entity(&mut self, ask: EntityLift) -> Option<Lift>;

    /// Something was lifted: the level of the burden, 0 is level I.
    fn lifted(&mut self, load: LiftedLoad) -> Option<u8> {
        let _ = load;
        None
    }

    /// Whether loads may be put on an entity of this kind.
    fn stands_under(&mut self, kind: String) -> bool {
        let _ = kind;
        true
    }

    /// A load with a tag came from the save.
    fn recall(&mut self, tag: String) -> Option<Lift> {
        Some(Lift {
            tag: Some(tag),
            look: None,
            on_lift: None,
            each_tick: None,
            on_place: None,
        })
    }
}

/// Hears what happens to living bodies, those of all mods, on the server: `run!(MyMod, physics)`. The
/// mod's world is `physics-mod` (API 0.4.244).
pub trait LivingBodies: Mod {
    /// Bodies are there: made just now, or loaded with their chunks when `saved`.
    fn came(&mut self, dimension: String, bodies: Vec<BodyId>, saved: bool) {
        let _ = (dimension, bodies, saved);
    }

    /// Bodies are gone, or went with their chunks when `saved`.
    fn went(&mut self, dimension: String, bodies: Vec<BodyId>, saved: bool) {
        let _ = (dimension, bodies, saved);
    }

    /// A body was cut in two: what was at `b` in the plot of `from` is at `b + shift` in that of
    /// `into`, when it is one of its blocks.
    fn split(&mut self, dimension: String, from: BodyId, into: BodyId, shift: BlockPos) {
        let _ = (dimension, from, into, shift);
    }

    /// Bodies went from one dimension to another together (`physics::send`): what was at `b` in the plot of one is
    /// at `b + shift` there, and `way` tells how points of the world went. Neither `went` nor `came` tells of them.
    fn crossed(
        &mut self,
        from: String,
        to: String,
        bodies: Vec<(BodyId, BlockPos)>,
        way: BodyPassage,
    ) {
        let _ = (from, to, bodies, way);
    }

    /// Before each sub-step of physics, once the mod said `physics::watch_steps(true)`: impulses given now
    /// (`physics::strike`) count in it.
    fn step(&mut self, dimension: String, seconds: f64) {
        let _ = (dimension, seconds);
    }

    /// Hits of the last tick.
    fn impacts(&mut self, dimension: String, impacts: Vec<BodyImpact>) {
        let _ = (dimension, impacts);
    }

    /// Blocks that something ran into, those with `tachyon:knocks` in a data pack.
    fn knocks(&mut self, dimension: String, knocks: Vec<BlockKnock>) {
        let _ = (dimension, knocks);
    }

    /// How blocks go that a body leans on or may come to in this tick, those with `tachyon:surface` in a data pack.
    fn surfaces(&mut self, dimension: String, places: Vec<BlockPos>) -> Vec<Option<BlockSurface>> {
        let _ = (dimension, places);
        Vec::new()
    }
}

/// Hears what happens to the mod's bodies of blocks off the grid, on the server: `run!(MyMod, bodies)`.
/// The mod's world is `moving-mod` (API 0.4.244), and it makes the bodies with `moving::assemble`.
pub trait Bodies: Mod {
    /// A player uses a block of a body; whether the mod did something with it.
    fn used(&mut self, click: BodyClick) -> bool {
        let _ = click;
        false
    }

    /// A player hits a block of a body; whether the mod did something with it.
    fn hit(&mut self, click: BodyClick) -> bool {
        let _ = click;
        false
    }

    /// What touches the bodies made with `contacts`, once a tick.
    fn contacts(&mut self, contacts: Vec<Contact>) {
        let _ = contacts;
    }

    /// Bodies came with their chunks, after a start of the server too.
    fn loaded(&mut self, bodies: Vec<BodyId>) {
        let _ = bodies;
    }

    /// The engine is about to save these bodies: now is the time for `moving::set_data`.
    fn saving(&mut self, bodies: Vec<BodyId>) {
        let _ = bodies;
    }

    /// Bodies went with their chunks.
    fn unloaded(&mut self, bodies: Vec<BodyId>) {
        let _ = bodies;
    }

    /// Somebody got off a seat of a body.
    fn got_off(&mut self, body: BodyId, entity: String, seat: Vec3) {
        let _ = (body, entity, seat);
    }
}

/// Hears clicks on blocks nothing else hears, on the server: `run!(MyMod, clicks)`. The mod's world is
/// `click-mod` (API 0.4.194), as `PlayerInteractEvent.LeftClickBlock` and `RightClickBlock` of Forge.
pub trait Clicks: Mod {
    /// A player starts to dig a block with an item of the mod; true takes the click, and nothing is
    /// dug.
    fn hit_on(&mut self, click: BlockClick) -> bool {
        let _ = click;
        false
    }

    /// A player clicks a block with an empty hand and nothing answered; true uses the click up.
    fn bare_use_on(&mut self, click: BlockClick) -> bool {
        let _ = click;
        false
    }
}

/// Says how much Looting counts for what a mob leaves, on the server: `run!(MyMod, lootings)`. The
/// mod's world is `looting-mod` (API 0.4.194), as `LootingLevelEvent` of Forge.
pub trait Lootings: Mod {
    /// The level that counts; `kill.level` changes nothing.
    fn looting(&mut self, kill: Kill) -> u32;
}

/// Says what the mod's items do to the blocks players use them on, on the server:
/// `run!(MyMod, use_on)`. The mod's world is `use-on-mod` (API 0.4.145), as `Item.useOn` of an item of a
/// NeoForge or Fabric mod. The block comes first: a chest opens instead, unless the player sneaks.
pub trait UseOn: Mod {
    /// `UseResult::Done` swings the arm and ends the click, `Refuse` ends it without a sign, and with
    /// `Pass` the item does what the one it is `like` does. What the use costs the mod takes itself.
    fn use_on(&mut self, click: ItemOnBlock) -> UseResult;
}

/// Says what comes of a click in a menu with one of the mod's items on a stack, or with a stack on one
/// of them, on the server: `run!(MyMod, stacking)`. The mod's world is `stacking-mod` (API 0.4.157), as
/// `Item.overrideStackedOnOther` and `overrideOtherStackedOnMe` of an item of a NeoForge or Fabric mod:
/// so the bundles of the game are filled.
pub trait Stacking: Mod {
    /// What the mouse carries and what lies in the slot now; `None` lets the menu do what it does with
    /// any items.
    fn stack_clicked(&mut self, click: StackClick) -> Option<Stacked>;
}

/// Hears the note blocks that play, on the server: `run!(MyMod, notes)`. The mod's world is `note-mod`
/// (API 0.4.150).
pub trait Notes: Mod {
    /// Those of the last tick, from all dimensions.
    fn notes_played(&mut self, notes: Vec<PlayedNote>);
}

/// Says how much of a fluid the mod's ports with `asks = true` take, on the server:
/// `run!(MyMod, machines, fluid_offers)`. The mod's world is `fluid-offer-mod` (API 0.4.179), as `fill` of
/// the `IFluidHandler` of a Forge mod that takes only what its recipes need, the casting table of
/// Tinkers' Construct. Pipes ask once a tick while fluid waits; buckets, dispensers, slots with `bucket`
/// and `networks::pour_at` of other mods ask when they pour. The mod's own `pour_at` asks nothing.
pub trait FluidOffers: Mod {
    /// How much of each offer goes in, in the same order, each at most its `amount`; what is missing
    /// takes nothing. `fluid` of an offer is the fluid without its data; meanwhile
    /// `networks::offered_numbers()` gives the numbers of the offers with their data, in the same
    /// order (API 0.4.183).
    fn fluid_offered(&mut self, offers: Vec<FluidOffer>) -> Vec<u32>;
}

/// Is the tanks behind the mod's ports with `code = true`, on the server: `run!(MyMod, machines, fluid_stores)`.
/// The mod's world is `fluid-store-mod` (API 0.4.244), as an `IFluidHandler` of a mod for NeoForge that is no plain
/// tank: one that takes everything, that draws out of the world or lets a fluid into one of its tanks only.
/// Asked once a tick for a network of pipes that reaches such a port, and when other mods look, pour or draw
/// there; not while the mod itself runs.
pub trait FluidStores: Mod {
    /// The tanks of each port, in the same order, and the block they are of when it is another one of a big tank.
    fn stored_fluids(&mut self, stores: Vec<FluidStore>) -> Vec<StoreTanks>;

    /// Moves fluid, one after another: how much went of each. What `gives` and `simulate` said has to go when it
    /// is asked for in the same tick.
    fn move_fluids(&mut self, moves: Vec<StoreMove>) -> Vec<u32>;
}

/// Works out what arguments of the mod's commands suggest from what is typed, on the server:
/// `run!(MyMod, suggestions)`. The mod's world is `suggestion-mod` (API 0.4.180), as a
/// `SuggestionProvider` of Brigadier in a Forge or Fabric mod. Only arguments the mod named in
/// `commands::ask_suggestions` ask.
pub trait Suggestions: Mod {
    /// At most 256, each at most 256 bytes with a tooltip of at most 1024; give those that fit
    /// `ask.typed`.
    fn suggest(&mut self, ask: SuggestionAsk) -> Vec<Suggestion>;
}

/// Hears who is in the mod's blocks and fluids with `touch = true` or stands on them, on the server:
/// `run!(MyMod, touches)`. The mod's world is `touch-mod` (API 0.4.168), as `entityInside` and `stepOn`
/// of a block of a NeoForge or Fabric mod. Each client calls it too, for its own player and the blocks with
/// `touch_client = true` (API 0.4.272).
pub trait Touches: Mod {
    /// Those who came in this tick, and every 10 ticks those who stay, of one dimension.
    fn blocks_touched(&mut self, touches: Vec<Touch>);
}

/// Hears of minecarts on the mod's rails (its blocks `like` a rail of the game), on the server:
/// `run!(MyMod, rails)`. The mod's world is `rail-mod` (API 0.4.179), as `onMinecartPass` of a rail of
/// a Forge mod: every cart that is on such a rail in a tick.
pub trait Rails: Mod {
    /// The carts on the mod's rails in this tick, of one dimension.
    fn minecarts_passed(&mut self, passes: Vec<RailPass>);
}

/// Makes the trees of the mod's saplings, those with `tachyon:code` in `[blocks.grows]`, on the server:
/// `run!(MyMod, trees)`. The mod's world is `tree-mod` (API 0.4.178): what a NeoForge or Fabric mod does in a
/// `Feature` of its own and a mod for 1.7.10 in a `WorldGenAbstractTree`.
pub trait Trees: Mod {
    /// The blocks of the tree at their places in the world, or `None` when it does not fit: the
    /// sapling stays and asks again. What is at these places goes, so look first whether there is room.
    fn grow_tree(&mut self, growth: TreeGrowth) -> Option<Vec<BlockChange>>;
}

/// Hears what players ask for in the windows of crafting orders, on the server:
/// `run!(MyMod, machines, terminals, crafting_windows)`. The mod's world is `crafting-window-mod`
/// (API 0.4.160). What is in the windows the mod says with `crafting_windows::tell`, as the autocrafting of
/// AE2 or Refined Storage does.
pub trait CraftingWindows: Mod {
    fn window_asked(&mut self, viewing: Viewing, ask: Ask);
}

/// Makes something of things that lie in the world as items, on the server: `run!(MyMod, lying)`. The
/// mod's world is `lying-mod` (API 0.4.159). Which items it hears of the mod says with `lying::watch`: what
/// becomes another thing in water, or when TNT goes off beside it.
pub trait Lying: Mod {
    /// The watched things that are in a fluid, once a tick and dimension.
    fn things_soak(&mut self, things: Vec<LyingThing>) {
        let _ = things;
    }

    /// An explosion reaches watched things: the UUIDs of those it does not hurt.
    fn things_blasted(&mut self, things: Vec<LyingThing>) -> Vec<String> {
        let _ = things;
        Vec::new()
    }
}

/// Hears in every tick of things that lie in the world, on the server: `run!(MyMod, lying_ticks)`. The mod's
/// world is `lying-tick-mod` (API 0.4.244). Which items it hears of the mod says with
/// `lying::watch_each_tick`; what it makes of them goes through `entities`.
pub trait LyingTicks: Mod {
    /// The watched things of one dimension, once a tick; no call without such things.
    fn things_tick(&mut self, things: Vec<MovingThing>);
}

/// Hears of things whose time in the world is up, on the server: `run!(MyMod, expiry)`. The mod's world is
/// `expiry-mod` (API 0.4.232). Which items it hears of the mod says with `lying::watch_expiring`: salts that
/// dissolve, ice that melts. How long an item of the mod lies is `lifespan` in its `[[items]]`; everything
/// else lies for 6000 ticks.
pub trait Expiry: Mod {
    /// These are about to vanish: for how many ticks more each of them stays, in their order. 0, and none in
    /// the list, lets it go.
    fn things_expire(&mut self, things: Vec<LyingThing>) -> Vec<u32>;
}

/// Says what the mod's TNT does, its blocks with `code = true` in `[blocks.tnt]`, on the server:
/// `run!(MyMod, tnt)`. The mod's world is `tnt-mod` (API 0.4.159), as the `PrimedTnt` of its own of a
/// NeoForge or Fabric mod. `world::explode` makes an explosion of the game.
pub trait Tnt: Mod {
    /// The fuse is burnt down. Without code for it nothing happens.
    fn tnt_goes_off(&mut self, tnt: LitTnt);
}

/// Hears what players do in the lists of the mod's menus with `[machines.menu.terminal]`, on the
/// server: `run!(MyMod, machines, menus, terminals)`. The mod's world is `terminal-mod` (API 0.4.155). What
/// there is in a list the mod says with `terminals::set_rows`, as a terminal of AE2 or Refined
/// Storage does.
pub trait Terminals: Mod {
    /// A player clicked the thing with this number, or beside the things. What is on the cursor is
    /// in slot 499 of the player (`inventory`).
    fn list_clicked(&mut self, viewing: Viewing, serial: Option<u32>, deed: Deed);

    /// A player clicked a slot with Shift, one of the machine (`slot`) or of the inventory: what is
    /// left of the stack after the mod stored what it takes.
    fn put_away(&mut self, viewing: Viewing, slot: Option<u32>, stack: ItemStack) -> ItemStack {
        let _ = (viewing, slot);
        stack
    }
}

/// Hears of the buttons of the mod's `[[entity_menus]]`, the menus that entities carry, on the server:
/// `run!(MyMod, mobs, entity_menus)`. The mod's world is `entity-menu-mod` (API 0.4.150).
pub trait EntityMenus: Mod {
    /// A player pressed a button. One with a `value` has switched the number already.
    fn menu_pressed(&mut self, press: MenuPress);
}

/// Hears what players did in the trading windows of mobs the mod opened (`merchants::open`), on the
/// server: `run!(MyMod, mobs, merchants)`. The mod's world is `merchant-mod` (API 0.4.269).
pub trait Merchants: Mod {
    /// What happened since the last tick, in order.
    fn bargained(&mut self, bargains: Vec<Bargain>);
}

/// Keeps the containers of the mod's machines with `inventory = true`, on the server:
/// `run!(MyMod, inventories)`. The mod's world is `inventory-mod` (API 0.4.134), as a NeoForge or
/// Fabric mod gives its block an item handler of its own. Hoppers, pipes, droppers, the faces of
/// machines and `inventory` of other mods ask it in the middle of their moves.
pub trait Inventories: Mod {
    /// What the slots hold at that face, empty ones as `minecraft:air`.
    fn slots(&mut self, at: Holder) -> Vec<ItemStack>;
    /// Puts as much of `item` in as the container takes: what is left. With `simulate` nothing
    /// changes.
    fn insert(&mut self, at: Holder, item: ItemStack, simulate: bool) -> ItemStack;
    /// Takes up to `count` of what a slot holds: what came out. With `simulate` nothing changes.
    fn take(&mut self, at: Holder, slot: u32, count: u32, simulate: bool) -> ItemStack;
}

/// Says what dispensers do with the mod's items, on the server: `run!(MyMod, dispensers)`. The
/// mod's world is `dispense-mod` (API 0.4.130), as a `DispenseItemBehavior` that a NeoForge or Fabric
/// mod registers for its item. Asked when a dispenser fires an item of this mod.
pub trait Dispensers: Mod {
    /// What came of it: the slot's new stack and the sound, or `Dispensed::Thrown` to let the item
    /// fly out as any other.
    fn dispense(&mut self, at: Dispensing) -> Dispensed;
}

/// Says what bone meal does to the mod's blocks with `bone_meal = true`, on the server:
/// `run!(MyMod, bone_meals)`. The mod's world is `bone-meal-mod` (API 0.4.244), as a `BonemealableBlock` of a
/// NeoForge or Fabric mod.
pub trait BoneMeals: Mod {
    /// Whether it does something here; unless `simulate`, the blocks change before the answer.
    fn feed(&mut self, feeding: Feeding) -> bool;
}

/// Makes recipes of crafting grids by code: `run!(MyMod, crafting)`. The mod's world is
/// `crafting-mod` (API 0.4.137), as a `CustomRecipe` that a NeoForge or Fabric mod registers: what a
/// recipe file cannot say. Asked when no recipe of the data fits a grid, mods in load order; it runs
/// without the world, so what it asks of the game gets nothing back.
pub trait Crafting: Mod {
    /// What the grid makes, with its recipe and what stays in each cell, or `None`.
    fn craft(&mut self, grid: CraftingGrid) -> Option<GridCraft>;
}

/// Says what crafting recipes make where `mod.toml` says `assembled = true`: of a type in
/// `[[recipe_types]]` that is `like` one of the game's, or of an item in `[[items]]`, whatever recipe
/// makes it: `run!(MyMod, assembly)`. The mod's world is `assembly-mod` (API 0.4.229), as a recipe class
/// with an `assemble` of its own and a handler of `ItemCraftedEvent` of a Forge mod. The recipes
/// are files all the same, in the recipe book and for crafters too. Asked when the grid shows what
/// it makes, before anybody takes it, so the answer comes from `what` alone; it runs without the
/// world, so what it asks of the game gets nothing back.
pub trait Assembly: Mod {
    /// What the grid makes; `None` makes nothing. `what.result` is what the file of the recipe says,
    /// `what.grid` has the one item a craft takes of each cell.
    fn assemble(&mut self, what: Assembling) -> Option<ItemStack>;
}

/// Tests ingredients of recipes of the game's types that 26.3 does not know:
/// `run!(MyMod, ingredients)`. The mod's world is `ingredient-mod` (API 0.4.190), as an `Ingredient`
/// with a serializer of its own of a Forge or NeoForge mod: an object of a crafting, furnace,
/// stonecutter or smithing recipe with a `type` in the mod's namespace
/// (`{"type": "mymod:charged", "item": "mymod:battery"}`) or `{"type": "tachyon:code", "code":
/// "mymod:charged", ...}`. Both functions run without the world, so what they ask of the game gets
/// nothing back: read what they need beforehand (in `start` and `data_reloaded`).
pub trait Ingredients: Mod {
    /// The items an ingredient may take (`kind` its `type`, `json` the whole object), asked once
    /// each time the data is read; they are shown in the recipe book and the catalogue. With
    /// `exact` every stack of them fits and [`Self::ingredient_matches`] is not asked.
    fn ingredient_items(&mut self, kind: String, json: String) -> IngredientItems;
    /// Whether a stack of one of those items fits.
    fn ingredient_matches(&mut self, kind: String, json: String, stack: ItemStack) -> bool {
        let _ = (kind, json, stack);
        true
    }
}

/// Tests item predicates of advancements: `run!(MyMod, item_predicates)`. The mod's world is
/// `item-predicate-mod` (API 0.4.190), as an `ItemPredicate` with a serializer of its own of a Forge
/// mod: in the conditions of the game's triggers (`minecraft:inventory_changed` and others) a
/// predicate with a `type` in the mod's namespace (`{"type": "mymod:charged", "min": 10}`). It runs
/// without the world. A trigger of the mod's own the mod fires itself with
/// `game::award_advancement`.
pub trait ItemPredicates: Mod {
    /// Whether a stack passes the predicate (`kind` its `type`, `json` the whole predicate).
    fn item_matches(&mut self, kind: String, json: String, stack: ItemStack) -> bool;
}

/// Does long work on a thread of its own: `run!(MyMod, background)`. The mod's world is
/// `background-mod` (API 0.4.151). `background::start` gives a task to a second copy of the mod, and the
/// game goes on meanwhile: a search, a plan, a big table.
pub trait Background: Mod {
    /// Does a work in the second copy. [`Mod::start`] did not run there and the mod's value does not
    /// exist; the functions of the game (`world`, `storage`, logging...) end the work with an error.
    /// So everything it needs is in `task`.
    fn work(kind: &str, task: Vec<u8>) -> Vec<u8>;

    /// What came of a work, in one of the next ticks: the answer, or why there is none.
    fn work_done(&mut self, number: u64, answer: Result<Vec<u8>, String>);
}

/// Takes what players pick up before the inventory does, on the server: `run!(MyMod, pickups)`.
/// The mod's world is `pickup-mod` (API 0.4.83). Mods are asked one after the other in load
/// order, also when the inventory is full; each about what the one before left.
pub trait Pickups: Mod {
    /// How many of `pickup.item` the mod takes, at most its `count`; the mod keeps them itself.
    /// The rest goes into the inventory as usual.
    fn take(&mut self, pickup: Pickup) -> u32;
}

/// Hears when chunks come into the world and go out of it, on the server: `run!(MyMod, chunks)`. The
/// mod's world is `chunk-mod` (API 0.4.232). For what the code of a generator cannot know, since it runs
/// without the mod's `storage`: the rooms of a labyrinth a player opened. The mod hears of a chunk before
/// any player gets it, so what it builds there is there from the first sight.
pub trait Chunks: Mod {
    /// Chunks of a dimension that came in, at most 1024 at a time. Those beside them may still be on
    /// their way: `world::is_loaded` tells. A mod that starts again hears of all the chunks there are.
    fn chunks_loaded(&mut self, dimension: String, chunks: Vec<ChunkArrival>);

    /// Chunks of a dimension that went, x and z of each.
    fn chunks_unloaded(&mut self, dimension: String, chunks: Vec<(i32, i32)>) {
        let _ = (dimension, chunks);
    }
}

/// Hears what the hands of players did and may fill up what they used, on the server:
/// `run!(MyMod, hands)`. The mod's world is `hands-mod` (API 0.4.230).
pub trait Hands: Mod {
    /// How many of `used.item` are in its slot from now on; `None` changes nothing.
    fn spent(&mut self, used: HandUse) -> Option<u32>;

    /// The player picked a block or an entity whose item they do not carry.
    fn not_carried(&mut self, player: String, item: crate::api::types::ItemStack) {
        let _ = (player, item);
    }
}

/// Hears when the mod's machines come and go with their chunks, on the server:
/// `run!(MyMod, machines, machine_life)`. The mod's world is `machine-life-mod` (API 0.4.110). For a
/// mod that keeps its machines in memory of its own (a network, a multiblock): it hears of each
/// machine in the world when its chunk comes in, when the server starts and when the mod starts
/// again. A machine that is broken comes as [`MachineEvent::Removed`] instead.
pub trait MachineLife: Mod {
    /// Machines whose chunk came in, at most 1024 of one dimension; they get their turn as well.
    fn machines_loaded(&mut self, machines: Vec<Machine>) {
        let _ = machines;
    }
    /// Machines whose chunk went, as they were; they come back with `machines_loaded`.
    fn machines_unloaded(&mut self, machines: Vec<Machine>) {
        let _ = machines;
    }
}

/// Says what the mod keeps in memory of its machines with `settles = true`, on the server:
/// `run!(MyMod, machines, machine_settle)`. The mod's world is `machine-settle-mod` (API 0.4.147). The
/// engine asks right before somebody reads or changes such a machine: a click in its menu, a
/// hopper, a command, the save, its block breaking.
pub trait MachineSettle: Mod {
    /// The machines somebody is about to look at, at most 64 of one dimension. Leave out those
    /// that are as the engine has them. After this, look at their slots again before you count on
    /// what you keep of them; `inventory::revision` tells whether they are others now. An empty list
    /// says that the world is about to be saved (API 0.4.230): write what you keep for your `storage`.
    fn settle_machines(&mut self, machines: Vec<BlockRef>) -> Vec<Settled>;
}

/// Has all machines of the mod work in one call a tick, on the server: `run!(MyMod, machines,
/// machine_world)`. The mod's world is `machine-world-mod` (API 0.4.226). For a mod that runs its
/// machines in memory of its own ([`MachineSettle`]): it comes after the turns of the machines that
/// changed and before pipes move, so the mod knows them as they are.
pub trait MachineWorld: Mod {
    /// The machines of one dimension shall work a tick; `time` is the age of the world in ticks.
    fn run_machines(&mut self, dimension: String, time: u64);
}

/// Reads what an older version of the mod saved of its machines, on the server:
/// `run!(MyMod, machines, old_data)`. The mod's world is `old-data-mod` (API 0.4.162). Machines saved
/// with a lower `save_version` than `[mod]` in `mod.toml` has come here once, before they are there.
/// With `reads_machines` in `[forge]` (API 0.4.181) so do those that stand for a block of a mod of Forge, with
/// what Forge saved of it under `Forge`, until the mod answers with their data. [`snbt`](crate::snbt) reads
/// and writes the text.
pub trait OldData: Mod {
    /// What is saved of these machines shall be this, in their order: all of it, or `None` to leave
    /// it as it is.
    fn renew(&mut self, machines: Vec<OldMachine>) -> Vec<Option<String>>;
}

/// Reads what Forge saved of the entities of a mod of Minecraft 1.7.10 that others stand for now
/// (`[forge.entities]` of `mod.toml`), on the server: `run!(MyMod, old_entities)`. The mod's world is
/// `old-entity-mod` (API 0.4.193). Where they stand, their names, health, attributes, effects, what they wear
/// and who rides them the engine has brought over; the rest comes here, and [`snbt`](crate::snbt) reads
/// its text.
pub trait OldEntities: Mod {
    /// Such entities came with their chunk and stand in the world, all of one dimension; of the mod's own
    /// mobs [`Mobs::mobs_appeared`] comes after this. For each, in their order, whether the mod has read
    /// it: then the engine forgets what Forge saved. The others come again the next time their chunk is
    /// loaded.
    fn renew_entities(&mut self, entities: Vec<OldEntity>) -> Vec<bool>;
}

/// Says what single things of a mod of Minecraft 1.7.10 become, where a table does not do (`[forge.items]`
/// and `[forge.blocks]` of `mod.toml`), on the server: `run!(MyMod, old_items)`. The mod's world is
/// `old-item-mod` (API 0.4.232). A phial keeps what is in it and shows its colour, a jar in the hand has its
/// essence where the jars of now have it.
///
/// It runs on the world's threads as [`Features`] does, without `start` and the mod's value, and only the
/// log, `settings::get` and `settings::all`, `world::block_info` and `block_properties` and all of
/// `registries` work there. The other functions of the game stop the call, and the thing stays as the table has it.
pub trait OldItems: Mod {
    /// The thing it is now, or `None` to leave it as it is in `old.item`. What 1.7.10 had in its NBT and the
    /// game does not know is under `minecraft:custom_data` there.
    fn renew_item(old: OldItem) -> Option<ItemStack>;
}

/// Hears when players open and close the menus of the mod: of its machines and items and its
/// `[[player_menus]]`, on the server: `run!(MyMod, machines, menus)`. The mod's world is `menu-mod`
/// (API 0.4.114). For a mod that keeps something up to date for those who look, as a terminal shows
/// what its network holds. The news comes at the start of the next tick, in order; a mod that
/// starts again hears `menus_opened` of every menu of it that is open.
pub trait Menus: Mod {
    /// Players opened these menus.
    fn menus_opened(&mut self, menus: Vec<Viewing>) {
        let _ = menus;
    }
    /// These menus closed, by the player or the server: the player went away or died, the
    /// machine or the item went, another menu took the place, a mod called `close_menu`.
    fn menus_closed(&mut self, menus: Vec<Viewing>) {
        let _ = menus;
    }
}

/// Takes part in clicks on the menus of the mod's machines, on the server:
/// `run!(MyMod, machines, menu_slots)`. The mod's world is `menu-slot-mod` (API 0.4.115). Both calls
/// come in the middle of the click, so that the player sees the menu right at once: a crafting
/// grid shows its result in a `shown` slot, and a click there makes it.
pub trait MenuSlots: Mod {
    /// A click, a drag or a recipe viewer changed slots of the menu of a machine of the mod: the
    /// slots of the machine to change at once, `shown` ones too.
    fn slots_changed(&mut self, viewing: Viewing) -> Vec<Slot> {
        let _ = viewing;
        Vec::new()
    }
    /// A click on a `shown` slot: what it gives, at most `take.room` of it, and the slots to
    /// change; `None` for nothing.
    fn take_shown(&mut self, take: ShownTake) -> Option<ShownTaken> {
        let _ = take;
        None
    }
}

/// Hears what players type into the field of a menu of the mod (`name` in `[machines.menu]` and
/// `[items.inventory.menu]`), on the server: `run!(MyMod, menu_text)`. The mod's world is
/// `menu-text-mod` (API 0.4.158). So an anvil names things, and a cutting knife of AE2 its presses.
pub trait MenuText: Mod {
    /// What is in the field now, at most 32 characters: the slots of the machine or the item to change
    /// at once, `shown` ones too. The field is empty when a menu opens, and nothing comes then.
    fn typed(&mut self, viewing: Viewing, text: String) -> Vec<Slot>;
}

/// Hears that the data packs were loaded again (`/reload`), on the server, and since API 0.4.179 on
/// the client when the server's `pack-files` and recipes came: `run!(MyMod, data_reload)`. The
/// mod's world is `data-reload-mod` (API 0.4.110).
pub trait DataReload: Mod {
    /// Recipes, tags, loot tables, functions and the files of `pack-files` may be others now: read
    /// again what the mod keeps of them.
    fn data_reloaded(&mut self);
}

/// Hears that something came from the web: `run!(MyMod, web)`. The mod's world is `web-mod` (API 0.4.244).
/// `web::ask` and `web::open` begin something under a number, on the server and only for a mod its owner
/// allows it, and `web::next` says what became of it.
pub trait Web: Mod {
    /// Read `web::next` until it has nothing more. Called once a tick at most.
    fn web_news(&mut self);
}

/// Hears that the resource packs were loaded again, on the client: `run!(MyMod,
/// resource_reload)`. The mod's world is `resource-reload-mod` (API 0.4.179).
pub trait ResourceReload: Mod {
    /// What the mod read with `resource-files` may be old: read it again.
    fn resources_reloaded(&mut self);
}

/// Makes the chunks of dimensions whose generator is `{"type": "tachyon:code", "generator":
/// "<mod>:<name>", "blocks": [...]}`, on the server: `run!(MyMod, generators)`. The mod's world is
/// `generator-mod` (API 0.4.69).
///
/// The world is made on threads of its own, each with an instance of the mod of its own: `start`
/// does not run there and the mod's value does not exist, the functions of the game (`world`,
/// `storage`, logging...) stop the call. Only `settings::get` and `settings::all` answer
/// (API 0.4.244), with the config as it was when the server started the world's code. Everything comes
/// from `request` and those: the same request must give the same chunk.
pub trait Generators: Mod {
    /// 256 columns, x fastest, then z, each made with [`Column`]; a column that is missing is
    /// air.
    fn fill(request: ChunkRequest) -> Vec<Vec<u32>>;
}

/// Chooses the biomes of dimensions whose biome source is `{"type": "tachyon:code", "generator":
/// "<mod>:<name>", "biomes": [...]}`, on the server: `run!(MyMod, biomes)`. The mod exports
/// `biome-handler` (the world `biome-mod`), with [`Generators`] beside it if it has them
/// (API 0.4.70).
///
/// It runs as [`Generators`] does: on the world's threads, without `start` and the mod's value,
/// and the functions of the game stop the call. The same request must give the same biomes.
pub trait Biomes: Mod {
    /// One place in `"biomes"` per cell of 4×4×4 blocks: x fastest (4), then z (4), then y from
    /// `request.min_y` up (`request.height / 4` layers). Cells left out take the first biome.
    fn biomes(request: BiomeRequest) -> Vec<u32>;
}

/// Cuts the caves of carvers of `{"type": "tachyon:code", "carver": "<mod>:<name>", "probability":
/// ...}` in `worldgen/carver` of the mod's pack, on the server: `run!(MyMod, carvers)`. The mod
/// exports `carver-handler` (the world `carver-mod`), with [`Generators`] and [`Biomes`] beside it
/// if it has them (API 0.4.74).
///
/// It runs as [`Generators`] does: on the world's threads, without `start` and the mod's value,
/// and the functions of the game stop the call. The same request must give the same blocks. Since API 0.4.244
/// `world::height` tells the ground of the chunk before any carver, `world::generated_height` that of any
/// column as the generator makes it, and `world::generated_biome`, all of `registries` and the log work.
pub trait Carvers: Mod {
    /// What the carver's starts around the chunk (`request.starts`) cut into it: 256 columns, x
    /// fastest, then z, most easily made with [`Cuts`].
    fn carve(request: CarveRequest) -> Vec<Vec<u32>>;
}

/// Puts the blocks of features of `{"type": "tachyon:code", "feature": "<mod>:<name>"}` in
/// `worldgen/feature` of the mod's pack, on the server: `run!(MyMod, features)`. The mod exports
/// `feature-handler` (the world `feature-mod`), with [`Generators`] and the others beside it if it has
/// them (API 0.4.193). What a NeoForge or Fabric mod does in a `Feature` of its own and a mod for 1.7.10 in an
/// `IWorldGenerator`.
///
/// It runs on the world's threads as [`Generators`] does, without `start` and the mod's value. But there
/// is a world around the place: `world::is_loaded`, `get_block`, `get_blocks`, `biome`, `height`,
/// `bounds`, `is_sturdy`, `block_info` and `block_properties`, all of `registries` and the log work for
/// the dimension of the request, in the chunk being decorated and the eight around it, and
/// `settings::get` and `settings::all` answer as for [`Generators`] (API 0.4.218). Since API 0.4.232 so do
/// `world::structures_at` and `structure_starts` (a node over a temple), `generated_biome` and
/// `set_biome`, whose cells change with the blocks of the feature, and since API 0.4.244 `generated_height`. The other functions of the game stop
/// the call. The same place with the same blocks around must give the same answer.
pub trait Features: Mod {
    /// The blocks of the feature at their places in the world, or `None` when it does not fit there.
    /// What is at these places goes, so look first.
    fn place(at: FeaturePlace) -> Option<Vec<BlockChange>>;
}

/// Makes the structures of `{"type": "tachyon:code", "layout": "<mod>:<name>"}` in `worldgen/structure` of the
/// mod's pack while the world is made, and says where those of a structure set with the placement
/// `{"type": "tachyon:code", "placement": "<mod>:<name>", "spacing": ...}` start, on the server:
/// `run!(MyMod, layouts)`. The mod exports `layout-handler` (the world `layout-mod`), with [`Generators`] and
/// the others beside it if it has them (API 0.4.269).
///
/// It runs on the world's threads as [`Generators`] does, without `start` and the mod's value. In [`Layouts::lay`]
/// `world::generated_height`, `generated_biome` and `world_spawn` tell of any place, and in [`Layouts::build`] the land around
/// the chunk answers as it does to [`Features`]; all of `registries`, `settings::get`, `settings::all` and the log
/// work in both. The other functions of the game stop the call. The same request must give the same answer.
pub trait Layouts: Mod {
    /// The chunk of the cell where a structure of the set may start. Without code of its own a set has a
    /// placement of the game's, and nobody asks.
    fn start_of(cell: StartCell) -> Option<(i32, i32)> {
        let _ = cell;
        None
    }

    /// The structure that starts in a chunk: the boxes of its pieces in the order they are built, not farther
    /// than 128 blocks from the chunk. `None` when it cannot stand there.
    fn lay(request: LayoutRequest) -> Option<Layout>;

    /// The blocks and the entities of one piece in one chunk. What lies outside the chunk is left out, so the
    /// code may as well give the whole piece each time.
    fn build(request: PieceRequest) -> LaidPiece;
}

/// The blocks a carver of code cuts into one chunk, for [`Carvers::carve`]: mark them by place
/// and the runs come out as the game takes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cuts {
    min_y: i32,
    height: u32,
    /// By column (`z * 16 + x`), one bit per block from `min_y` up.
    bits: Vec<Vec<u64>>,
}

impl Cuts {
    /// Nothing cut yet in a chunk whose carving starts at `request.min_y` and is
    /// `request.height` high.
    pub fn new(request: &CarveRequest) -> Self {
        Self {
            min_y: request.min_y,
            height: request.height,
            bits: vec![Vec::new(); 256],
        }
    }

    /// Cuts the block at `x` and `z` from 0 to 15 in the chunk and at height `y`; places beyond
    /// the chunk or the carving's heights are left.
    pub fn cut(&mut self, x: i32, y: i32, z: i32) -> &mut Self {
        if let Some((column, i)) = self.place(x, y, z) {
            let words = &mut self.bits[column];
            if words.len() <= i / 64 {
                words.resize(i / 64 + 1, 0);
            }
            words[i / 64] |= 1 << (i % 64);
        }
        self
    }

    /// Whether the block is cut.
    pub fn is_cut(&self, x: i32, y: i32, z: i32) -> bool {
        self.place(x, y, z).is_some_and(|(column, i)| {
            (self.bits[column].get(i / 64)).is_some_and(|w| w & 1 << (i % 64) != 0)
        })
    }

    fn place(&self, x: i32, y: i32, z: i32) -> Option<(usize, usize)> {
        let i = y.checked_sub(self.min_y)?;
        let inside = (0..16).contains(&x) && (0..16).contains(&z) && i >= 0;
        (inside && (i as u32) < self.height).then(|| ((z * 16 + x) as usize, i as usize))
    }

    /// 256 columns of runs from the lowest y up, `cut << 16 | count`.
    pub fn runs(&self) -> Vec<Vec<u32>> {
        let runs = |words: &Vec<u64>| {
            let mut out: Vec<u32> = Vec::new();
            let mut at = 0;
            let top = words.len() * 64;
            while at < top {
                let cut = words[at / 64] & 1 << (at % 64) != 0;
                let mut count = 0;
                while at < top && count < 0xffff && (words[at / 64] & 1 << (at % 64) != 0) == cut {
                    at += 1;
                    count += 1;
                }
                out.push(u32::from(cut) << 16 | count);
            }
            // What is left above the last cut needs no run.
            while out.last().is_some_and(|run| run >> 16 == 0) {
                out.pop();
            }
            out
        };
        self.bits.iter().map(runs).collect()
    }
}

/// One column of a chunk from the dimension's lowest y up, for [`Generators::fill`]: runs of one
/// block of the generator's `"blocks"` (0 is the first). What goes above the dimension is cut off.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Column(Vec<u32>);

impl Column {
    /// A place in `"blocks"` that is air.
    pub const AIR: u16 = u16::MAX;

    pub fn new() -> Self {
        Self::default()
    }

    /// `count` blocks of `"blocks"[place]` on top of what is there.
    pub fn put(&mut self, place: u16, mut count: u32) -> &mut Self {
        while count > 0 {
            let here = count.min(u32::from(u16::MAX));
            match self.0.last_mut() {
                Some(last)
                    if *last >> 16 == u32::from(place) && (*last & 0xffff) + here <= 0xffff =>
                {
                    *last += here;
                }
                _ => self.0.push(u32::from(place) << 16 | here),
            }
            count -= here;
        }
        self
    }

    /// `count` blocks of air.
    pub fn skip(&mut self, count: u32) -> &mut Self {
        self.put(Self::AIR, count)
    }

    /// The runs as the game takes them.
    pub fn runs(&self) -> Vec<u32> {
        self.0.clone()
    }
}

/// Hears the clicks on the maps of `maps`, on the client: `run!(MyMod, maps)`.
pub trait Maps: Mod {
    fn map_event(&mut self, event: MapEvent);
}

/// Decides how players come in and hears the custom actions of dialogs, on the server:
/// `run!(MyMod, logins)`. The mod's world is `login-mod` (API 0.4.39).
pub trait Logins: Mod {
    /// Before the player is let in. The first refusal of any mod wins, then `premium` over
    /// `auto` over `offline`.
    fn login(&mut self, attempt: LoginAttempt) -> LoginVerdict {
        let _ = attempt;
        LoginVerdict::Offline
    }

    /// A player clicked a `minecraft:custom` action (in a dialog or a text); `payload` is the
    /// dialog's inputs as JSON.
    fn action(&mut self, player: String, id: String, payload: Option<String>) {
        let _ = (player, id, payload);
    }
}

/// The keys and the mouse while the player plays, on the client: `run!(MyMod, input)`.
pub trait Input: Mod {
    /// `held` are the keys and buttons that are down. `true` keeps a press or the wheel from the
    /// game.
    fn world_input(&mut self, input: WorldInput, held: Vec<String>) -> bool;
}

/// The whole keyboard, on the client, while a menu or a window of the mod has it
/// (`keyboard::hold`): `run!(MyMod, keyboard)` (API 0.4.244). The mod's world is `keyboard-mod`.
pub trait Keyboard: Mod {
    fn keyboard(&mut self, event: KeyboardEvent);
}

/// What the keyframes of animations of models ask for, on the client: `run!(MyMod, animations)`
/// (API 0.4.185). The mod's world is `animation-mod`.
pub trait Animations: Mod {
    /// A sound, a particle or an instruction of an animation of GeckoLib came. `true`: the mod did
    /// what it asks, and neither the mods after it nor the client do it.
    fn keyframe(&mut self, keyframe: Keyframe) -> bool;
}

/// Pages of books of Mantle that the mod's code makes, on the client: `run!(MyMod, books)`
/// (API 0.4.190). The mod's world is `book-mod`.
pub trait Books: Mod {
    /// A book opens the first time in a session: what the mod changes in it. `book` is as its
    /// files are, before any mod changed it.
    fn book_changes(&mut self, book: MantleBook) -> Vec<BookChange>;
}

/// Where [`run!`](crate::run) keeps the mod's value. The engine never calls a mod that is
/// running, so there is always one borrower.
pub struct State<M>(RefCell<Option<M>>);

impl<M: Mod> State<M> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self(RefCell::new(None))
    }

    pub fn start(&self, config: Config) -> Result<(), String> {
        // Without it the game's log has the functions a panic went through, but not its words.
        #[cfg(target_arch = "wasm32")]
        std::panic::set_hook(Box::new(|panic| {
            crate::error!("{}", panic.to_string().replace('\n', " "));
        }));
        let value = M::start(config)?;
        *self.0.borrow_mut() = Some(value);
        Ok(())
    }

    /// Asks the generator; the mod's value is not needed.
    pub fn fill(&self, request: crate::events::ChunkRequest) -> Vec<Vec<u32>>
    where
        M: Generators,
    {
        M::fill(request)
    }

    /// Asks the biome source; the mod's value is not needed.
    pub fn biomes(&self, request: crate::events::BiomeRequest) -> Vec<u32>
    where
        M: Biomes,
    {
        M::biomes(request)
    }

    /// Asks the carver; the mod's value is not needed.
    pub fn carve(&self, request: crate::events::CarveRequest) -> Vec<Vec<u32>>
    where
        M: Carvers,
    {
        M::carve(request)
    }

    /// Asks the feature; the mod's value is not needed.
    pub fn place(
        &self,
        at: crate::events::FeaturePlace,
    ) -> Option<Vec<crate::api::world::BlockChange>>
    where
        M: Features,
    {
        M::place(at)
    }

    /// Asks where structures start; the mod's value is not needed.
    pub fn start_of(&self, cell: StartCell) -> Option<(i32, i32)>
    where
        M: Layouts,
    {
        M::start_of(cell)
    }

    /// Asks for the pieces of a structure; the mod's value is not needed.
    pub fn lay(&self, request: LayoutRequest) -> Option<Layout>
    where
        M: Layouts,
    {
        M::lay(request)
    }

    /// Asks for the blocks of a piece; the mod's value is not needed.
    pub fn build(&self, request: PieceRequest) -> LaidPiece
    where
        M: Layouts,
    {
        M::build(request)
    }

    /// Asks what a thing of an old world becomes; the mod's value is not needed.
    pub fn renew_item(&self, old: crate::events::OldItem) -> Option<crate::api::types::ItemStack>
    where
        M: OldItems,
    {
        M::renew_item(old)
    }

    /// Does a long work; the mod's value is not needed.
    pub fn work(&self, kind: &str, task: Vec<u8>) -> Vec<u8>
    where
        M: Background,
    {
        M::work(kind, task)
    }

    /// Calls the mod; `otherwise` when it did not start.
    pub fn call<R>(&self, call: impl FnOnce(&mut M) -> R, otherwise: impl FnOnce() -> R) -> R {
        match self.0.borrow_mut().as_mut() {
            Some(value) => call(value),
            None => otherwise(),
        }
    }
}

/// Makes the component of a type that implements [`Mod`](crate::Mod). The handlers it has besides
/// follow: `machines`, `mobs`, `items`, `happenings`, `effects`, `gui`, `settings`, `tooltips`,
/// Says what grindstones and anvils make: `run!(MyMod, stations)`. The mod's world is `station-mod`
/// (API 0.4.269), as handlers of `GrindstoneEvent` and `AnvilUpdateEvent` of a NeoForge mod. Asked when
/// the window shows what comes out, before anybody takes it, so the answer comes from `what` alone;
/// it runs without the world, so what it asks of the game gets nothing back.
pub trait Stations: Mod {
    /// What a grindstone makes of its two slots; `Grinds::Pass` leaves it to the game.
    fn grind(&mut self, what: Grinding) -> Grinds {
        let _ = what;
        Grinds::Pass
    }
    /// What an anvil makes of its two slots and the name; `Forges::Pass` leaves it to the game.
    fn forge(&mut self, what: Forging) -> Forges {
        let _ = what;
        Forges::Pass
    }
}

/// `tooltip_things`, `aims` (API 0.4.194, `aim-mod`), `attacks`, `click_guesses` and `transfers` (API 0.4.229), `slots`, `schematics`, `maps`, `input`, `keyboard` (API 0.4.244), `logins`, `structures`, `generators`, `biomes`,
/// `carvers`, `features`, `blocks`, `dig`, `loot`, `blows`, `hurts`, `harvests` and `launches` (API 0.4.190), `impacts`, `shots`, `teleports`, `portals`, `dig_progress`, `pickups`, `hands` (API 0.4.230), `dig_speed`, `picks`, `block_hits`, `use_on`, `stacking`,
/// `clicks` and `lootings` (API 0.4.194), `carries` (API 0.4.225, `carry-mod`), `bodies` (API 0.4.244, `moving-mod`),
/// `physics` (API 0.4.244, `physics-mod`),
/// `notes`, `dispensers`, `entity_menus`, `terminals`, `crafting`, `inventories`, `machine_life`, `machine_settle`, `machine_world` (API 0.4.226),
/// `data_reload`, `resource_reload`, `menus`, `menu_slots`, `menu_text`, `background`,
/// `crafting_windows`, `lying`, `tnt`, `touches`, `rails`, `trees`, `fluid_offers`, `fluid_stores` (API 0.4.244), `suggestions`,
/// `old_data`, `old_entities`, `motion`, `animations`, `books` (API 0.4.190, `book-mod`), `ingredients`,
/// `item_predicates` (API 0.4.190), `steers` (API 0.4.269, `steer-mod`), `steps` (API 0.4.194), `shot_ticks` and `assembly` (API 0.4.229),
/// `expiry`, `old_items` and `chunks` (API 0.4.232), `spared_hits` (API 0.4.239), `bone_meals`,
/// `entity_hits`, `lightning`, `lying_ticks`, `web` and `window_ticks` (API 0.4.244), `frames` (API 0.4.259),
/// `sleep` (API 0.4.266), `layouts`, `stations` and `merchants` (API 0.4.269), and `events_next` (API 0.4.270).
#[macro_export]
macro_rules! run {
    ($mod:ty $(, $part:ident)* $(,)?) => {
        // Elsewhere (tests on the developer's machine) there is no component to make.
        #[cfg(not(target_arch = "wasm32"))]
        const _: () = {
            let _ = <$mod as $crate::Mod>::start;
        };
        #[cfg(target_arch = "wasm32")]
        const _: () = {
            ::std::thread_local! {
                static MOD: $crate::State<$mod> = const { $crate::State::new() };
            }

            struct Component;

            impl $crate::exports::handler::exports::tachyon::api::handler::Guest for Component {
                fn init(
                    config: ::std::vec::Vec<$crate::api::types::ConfigEntry>,
                ) -> ::std::result::Result<(), ::std::string::String> {
                    MOD.with(|m| m.start($crate::Config::from(config)))
                }

                fn handle(event: $crate::api::events::Event) -> $crate::api::events::Outcome {
                    let pass = || $crate::api::events::Outcome::Pass;
                    MOD.with(|m| m.call(|m| $crate::Mod::event(m, event), pass))
                }

                fn command(
                    call: $crate::api::commands::Invocation,
                ) -> ::std::result::Result<i32, ::std::string::String> {
                    let none = || Err("the mod did not start".into());
                    MOD.with(|m| m.call(|m| $crate::Mod::command(m, call), none))
                }
            }

            $crate::exports::handler::export_handler!(
                Component with_types_in $crate::exports::handler
            );
            $($crate::__part!($part, Component, MOD);)*
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __part {
    (machines, $component:ident, $state:ident) => {
        impl $crate::exports::machines::exports::tachyon::api::machine_handler::Guest for $component {
            fn tick(
                machines: ::std::vec::Vec<$crate::api::machines::Ticking>,
            ) -> ::std::vec::Vec<$crate::api::machines::Update> {
                let none = ::std::vec::Vec::new;
                $state.with(|m| m.call(|m| $crate::Machines::tick_machines(m, machines), none))
            }

            fn on_machine(event: $crate::events::MachineEvent) -> bool {
                $state.with(|m| m.call(|m| $crate::Machines::machine_event(m, event), || false))
            }
        }

        $crate::exports::machines::export_machines!(
            $component with_types_in $crate::exports::machines
        );
    };
    (mobs, $component:ident, $state:ident) => {
        impl $crate::exports::mobs::exports::tachyon::api::mob_handler::Guest for $component {
            fn appeared(mobs: ::std::vec::Vec<$crate::events::Arrival>) {
                $state.with(|m| m.call(|m| $crate::Mobs::mobs_appeared(m, mobs), || ()))
            }

            fn tick(mobs: ::std::vec::Vec<$crate::api::mobs::Mob>) {
                $state.with(|m| m.call(|m| $crate::Mobs::tick_mobs(m, mobs), || ()))
            }

            fn hurt(hit: $crate::events::Hit) -> f32 {
                let amount = hit.amount;
                $state.with(|m| m.call(|m| $crate::Mobs::mob_hurt(m, hit), || amount))
            }

            fn interact(click: $crate::events::Click) -> $crate::events::Reaction {
                let pass = || $crate::events::Reaction::Pass;
                $state.with(|m| m.call(|m| $crate::Mobs::mob_clicked(m, click), pass))
            }

            fn died(death: $crate::events::Death) {
                $state.with(|m| m.call(|m| $crate::Mobs::mob_died(m, death), || ()))
            }
        }

        $crate::exports::mobs::export_mobs!($component with_types_in $crate::exports::mobs);
    };
    (items, $component:ident, $state:ident) => {
        impl $crate::exports::items::exports::tachyon::api::item_handler::Guest for $component {
            fn used(item: $crate::events::ItemUse) -> $crate::events::ItemReaction {
                let pass = || $crate::events::ItemReaction::Pass;
                $state.with(|m| m.call(|m| $crate::Items::item_used(m, item), pass))
            }

            fn held(item: $crate::events::ItemUse) -> bool {
                $state.with(|m| m.call(|m| $crate::Items::item_held(m, item), || true))
            }

            fn ended(item: $crate::events::ItemUse, ending: $crate::events::Ending) {
                $state.with(|m| m.call(|m| $crate::Items::item_ended(m, item, ending), || ()))
            }

            fn hit(strike: $crate::events::Strike) -> f32 {
                let amount = strike.amount;
                $state.with(|m| m.call(|m| $crate::Items::item_hit(m, strike), || amount))
            }

            fn tick(items: ::std::vec::Vec<$crate::events::Carried>) {
                $state.with(|m| m.call(|m| $crate::Items::tick_items(m, items), || ()))
            }

            fn pressed(press: $crate::events::ItemPress) {
                $state.with(|m| m.call(|m| $crate::Items::item_pressed(m, press), || ()))
            }
        }

        $crate::exports::items::export_items!($component with_types_in $crate::exports::items);
    };
    (events_next, $component:ident, $state:ident) => {
        impl $crate::exports::events_next::exports::tachyon::api::event_next_handler::Guest
            for $component
        {
            fn handle(event: $crate::events::EventNext) -> $crate::events::OutcomeNext {
                let pass = || $crate::events::OutcomeNext::Pass;
                $state.with(|m| m.call(|m| $crate::EventsNext::event_next(m, event), pass))
            }
        }

        $crate::exports::events_next::export_events_next!(
            $component with_types_in $crate::exports::events_next
        );
    };
    (happenings, $component:ident, $state:ident) => {
        impl $crate::exports::happenings::exports::tachyon::api::happening_handler::Guest
            for $component
        {
            fn happened(happening: $crate::events::Happening) -> $crate::events::Verdict {
                let pass = || $crate::events::Verdict::Pass;
                $state.with(|m| m.call(|m| $crate::Happenings::happened(m, happening), pass))
            }
        }

        $crate::exports::happenings::export_happenings!(
            $component with_types_in $crate::exports::happenings
        );
    };
    (effects, $component:ident, $state:ident) => {
        impl $crate::exports::effects::exports::tachyon::api::effect_handler::Guest for $component {
            fn on_effects(moments: ::std::vec::Vec<$crate::events::EffectMoment>) {
                $state.with(|m| m.call(|m| $crate::Effects::on_effects(m, moments), || ()))
            }
        }

        $crate::exports::effects::export_effects!(
            $component with_types_in $crate::exports::effects
        );
    };
    (gui, $component:ident, $state:ident) => {
        impl $crate::exports::gui::exports::tachyon::api::gui_handler::Guest for $component {
            fn on_gui(event: $crate::events::GuiEvent) -> bool {
                $state.with(|m| m.call(|m| $crate::Gui::gui_event(m, event), || false))
            }
        }

        $crate::exports::gui::export_gui!($component with_types_in $crate::exports::gui);
    };
    (settings, $component:ident, $state:ident) => {
        impl $crate::exports::settings::exports::tachyon::api::settings_handler::Guest for $component {
            fn settings_changed(changed: ::std::vec::Vec<$crate::api::types::ConfigEntry>) {
                let changed = $crate::Config::from(changed);
                $state.with(|m| m.call(|m| $crate::Settings::settings_changed(m, changed), || ()))
            }
        }

        $crate::exports::settings::export_settings!(
            $component with_types_in $crate::exports::settings
        );
    };
    (tooltips, $component:ident, $state:ident) => {
        impl $crate::exports::tooltips::exports::tachyon::api::tooltip_handler::Guest for $component {
            fn tooltip_lines(
                of: $crate::events::Tooltip,
            ) -> ::std::vec::Vec<$crate::api::types::Text> {
                let none = ::std::vec::Vec::new;
                $state.with(|m| m.call(|m| $crate::Tooltips::tooltip(m, of), none))
            }
        }

        $crate::exports::tooltips::export_tooltips!(
            $component with_types_in $crate::exports::tooltips
        );
    };
    (tooltip_things, $component:ident, $state:ident) => {
        impl $crate::exports::tooltip_things::exports::tachyon::api::tooltip_things_handler::Guest
            for $component
        {
            fn tooltip_things(
                item: $crate::api::types::ItemStack,
                shift: bool,
            ) -> ::std::vec::Vec<$crate::events::ThingsRow> {
                let none = ::std::vec::Vec::new;
                $state.with(|m| {
                    m.call(|m| $crate::TooltipThings::things(m, item, shift), none)
                })
            }
        }

        $crate::exports::tooltip_things::export_tooltip_things!(
            $component with_types_in $crate::exports::tooltip_things
        );
    };
    (aims, $component:ident, $state:ident) => {
        impl $crate::exports::aims::exports::tachyon::api::aim_handler::Guest for $component {
            fn aimed(aim: $crate::events::Aim) -> $crate::events::AimedBlocks {
                let none = || $crate::events::AimedBlocks {
                    outlined: ::std::vec::Vec::new(),
                    cracked: ::std::vec::Vec::new(),
                };
                $state.with(|m| m.call(|m| $crate::Aims::aimed(m, aim), none))
            }
        }

        $crate::exports::aims::export_aims!($component with_types_in $crate::exports::aims);
    };
    (attacks, $component:ident, $state:ident) => {
        impl $crate::exports::attacks::exports::tachyon::api::attack_handler::Guest for $component {
            fn on_attack(attack: $crate::events::Attack) {
                $state.with(|m| m.call(|m| $crate::Attacks::attacked(m, attack), || ()));
            }
        }

        $crate::exports::attacks::export_attacks!($component with_types_in $crate::exports::attacks);
    };
    (own_uses, $component:ident, $state:ident) => {
        impl $crate::exports::own_uses::exports::tachyon::api::own_use_handler::Guest
            for $component
        {
            fn used_in_air(used: $crate::events::AirUse) -> u8 {
                $state.with(|m| m.call(|m| $crate::OwnUses::used_in_air(m, used), || 0))
            }
        }

        $crate::exports::own_uses::export_own_uses!(
            $component with_types_in $crate::exports::own_uses
        );
    };
    (click_guesses, $component:ident, $state:ident) => {
        impl $crate::exports::click_guesses::exports::tachyon::api::click_guess_handler::Guest
            for $component
        {
            fn guess(click: $crate::events::OwnClick) -> $crate::events::ClickGuess {
                let pass = || $crate::events::ClickGuess::Pass;
                $state.with(|m| m.call(|m| $crate::ClickGuesses::guess(m, click), pass))
            }
        }

        $crate::exports::click_guesses::export_click_guesses!(
            $component with_types_in $crate::exports::click_guesses
        );
    };
    (steers, $component:ident, $state:ident) => {
        impl $crate::exports::steers::exports::tachyon::api::steer_handler::Guest for $component {
            fn steer(
                mob: $crate::events::SteeredMob,
            ) -> ::std::option::Option<$crate::events::SteerWay> {
                $state.with(|m| m.call(|m| $crate::Steers::steer(m, mob), || None))
            }
        }

        $crate::exports::steers::export_steers!($component with_types_in $crate::exports::steers);
    };
    (transfers, $component:ident, $state:ident) => {
        impl $crate::exports::transfers::exports::tachyon::api::transfer_handler::Guest
            for $component
        {
            fn on_transfer(
                transfer: $crate::events::Transfer,
            ) -> ::std::option::Option<::std::result::Result<(), $crate::api::menus::Refusal>> {
                $state.with(|m| m.call(|m| $crate::Transfers::transfer(m, transfer), || None))
            }
        }

        $crate::exports::transfers::export_transfers!(
            $component with_types_in $crate::exports::transfers
        );
    };
    (slots, $component:ident, $state:ident) => {
        impl $crate::exports::slots::exports::tachyon::api::slot_handler::Guest for $component {
            fn on_slot(
                event: $crate::events::SlotEvent,
                slots: ::std::vec::Vec<u32>,
            ) -> $crate::events::SlotAnswer {
                let slots = $crate::MenuSlot::read(&slots);
                let pass = $crate::events::SlotAnswer::pass;
                $state.with(|m| m.call(|m| $crate::Slots::on_slot(m, event, slots), pass))
            }
        }

        $crate::exports::slots::export_slots!(
            $component with_types_in $crate::exports::slots
        );
    };
    (schematics, $component:ident, $state:ident) => {
        impl $crate::exports::schematics::exports::tachyon::api::schematic_handler::Guest
            for $component
        {
            fn on_schematic(event: $crate::events::SchematicEvent) {
                $state.with(|m| m.call(|m| $crate::Schematics::schematic_event(m, event), || ()))
            }
        }

        $crate::exports::schematics::export_schematics!(
            $component with_types_in $crate::exports::schematics
        );
    };
    (maps, $component:ident, $state:ident) => {
        impl $crate::exports::maps::exports::tachyon::api::map_handler::Guest for $component {
            fn on_map(event: $crate::events::MapEvent) {
                $state.with(|m| m.call(|m| $crate::Maps::map_event(m, event), || ()))
            }
        }

        $crate::exports::maps::export_maps!(
            $component with_types_in $crate::exports::maps
        );
    };
    (logins, $component:ident, $state:ident) => {
        impl $crate::exports::logins::exports::tachyon::api::login_handler::Guest for $component {
            fn on_login(attempt: $crate::events::LoginAttempt) -> $crate::events::LoginVerdict {
                let offline = || $crate::events::LoginVerdict::Offline;
                $state.with(|m| m.call(|m| $crate::Logins::login(m, attempt), offline))
            }

            fn on_action(
                player: ::std::string::String,
                id: ::std::string::String,
                payload: ::std::option::Option<::std::string::String>,
            ) {
                $state.with(|m| m.call(|m| $crate::Logins::action(m, player, id, payload), || ()))
            }
        }

        $crate::exports::logins::export_logins!(
            $component with_types_in $crate::exports::logins
        );
    };
    (structures, $component:ident, $state:ident) => {
        impl $crate::exports::structures::exports::tachyon::api::structure_handler::Guest
            for $component
        {
            fn build(
                build: $crate::events::StructureBuild,
            ) -> ::std::vec::Vec<$crate::events::StructureBlock> {
                $state.with(|m| m.call(|m| $crate::Structures::build(m, build), ::std::vec::Vec::new))
            }

            fn process(
                run: $crate::events::ProcessorRun,
            ) -> ::std::vec::Vec<::std::option::Option<::std::string::String>> {
                $state.with(|m| m.call(|m| $crate::Structures::process(m, run), ::std::vec::Vec::new))
            }
        }

        $crate::exports::structures::export_structures!(
            $component with_types_in $crate::exports::structures
        );
    };
    (blocks, $component:ident, $state:ident) => {
        impl $crate::exports::blocks::exports::tachyon::api::block_handler::Guest for $component {
            fn random_ticks(ticks: ::std::vec::Vec<$crate::events::RandomTick>) {
                $state.with(|m| m.call(|m| $crate::Blocks::random_ticks(m, ticks), || ()))
            }
        }

        $crate::exports::blocks::export_blocks!(
            $component with_types_in $crate::exports::blocks
        );
    };
    (dig, $component:ident, $state:ident) => {
        impl $crate::exports::dig::exports::tachyon::api::dig_handler::Guest for $component {
            fn drops(
                block: $crate::events::BrokenBlock,
            ) -> ::std::option::Option<::std::vec::Vec<$crate::api::types::ItemStack>> {
                $state.with(|m| m.call(|m| $crate::Dig::drops(m, block), || None))
            }

            fn wear(wearing: $crate::events::Wearing) -> u32 {
                let amount = wearing.amount;
                $state.with(|m| m.call(|m| $crate::Dig::wear(m, wearing), || amount))
            }
        }

        $crate::exports::dig::export_dig!(
            $component with_types_in $crate::exports::dig
        );
    };
    (blows, $component:ident, $state:ident) => {
        impl $crate::exports::damage::exports::tachyon::api::damage_handler::Guest for $component {
            fn damage(blow: $crate::events::DamageBlow) -> $crate::events::BlowAnswer {
                let pass = || $crate::events::BlowAnswer::Pass;
                $state.with(|m| m.call(|m| $crate::Blows::damage(m, blow), pass))
            }
        }

        $crate::exports::damage::export_damage!(
            $component with_types_in $crate::exports::damage
        );
    };
    (steps, $component:ident, $state:ident) => {
        impl $crate::exports::steps::exports::tachyon::api::step_handler::Guest for $component {
            fn stepped(steps: ::std::vec::Vec<$crate::events::Step>) {
                $state.with(|m| m.call(|m| $crate::Steps::stepped(m, steps), || ()))
            }
        }

        $crate::exports::steps::export_steps!(
            $component with_types_in $crate::exports::steps
        );
    };
    (lightning, $component:ident, $state:ident) => {
        impl $crate::exports::lightning::exports::tachyon::api::lightning_handler::Guest
            for $component
        {
            fn struck(bolt: $crate::events::Bolt) {
                $state.with(|m| m.call(|m| $crate::Lightning::struck(m, bolt), || ()))
            }
        }

        $crate::exports::lightning::export_lightning!(
            $component with_types_in $crate::exports::lightning
        );
    };
    (lightning_spawns, $component:ident, $state:ident) => {
        impl $crate::exports::lightning_spawn::exports::tachyon::api::lightning_spawn_handler::Guest
            for $component
        {
            fn spawned(bolt: $crate::events::BoltSpawn) {
                $state.with(|m| m.call(|m| $crate::LightningSpawns::spawned(m, bolt), || ()))
            }
        }

        $crate::exports::lightning_spawn::export_lightning_spawn!(
            $component with_types_in $crate::exports::lightning_spawn
        );
    };
    (launches, $component:ident, $state:ident) => {
        impl $crate::exports::launch::exports::tachyon::api::launch_handler::Guest for $component {
            fn launched(shot: $crate::events::LaunchedShot) {
                $state.with(|m| m.call(|m| $crate::Launches::launched(m, shot), || ()))
            }
        }

        $crate::exports::launch::export_launch!(
            $component with_types_in $crate::exports::launch
        );
    };
    (shot_ticks, $component:ident, $state:ident) => {
        impl $crate::exports::shot_tick::exports::tachyon::api::shot_tick_handler::Guest
            for $component
        {
            fn ticked(shots: ::std::vec::Vec<$crate::events::TickedShot>) {
                $state.with(|m| m.call(|m| $crate::ShotTicks::ticked(m, shots), || ()))
            }
        }

        $crate::exports::shot_tick::export_shot_tick!(
            $component with_types_in $crate::exports::shot_tick
        );
    };
    (fuels, $component:ident, $state:ident) => {
        impl $crate::exports::fuel::exports::tachyon::api::fuel_handler::Guest for $component {
            fn burns(fuel: $crate::BurningFuel) -> u32 {
                $state.with(|m| m.call(|m| $crate::Fuels::burns(m, fuel), || 0))
            }
            fn burned(fuel: $crate::BurningFuel) -> Option<$crate::api::types::ItemStack> {
                $state.with(|m| m.call(|m| $crate::Fuels::burned(m, fuel), || None))
            }
        }
        $crate::exports::fuel::export_fuel!($component with_types_in $crate::exports::fuel);
    };
    (harvests, $component:ident, $state:ident) => {
        impl $crate::exports::harvest::exports::tachyon::api::harvest_handler::Guest for $component {
            fn enchantments(harvest: $crate::events::Harvest) -> Vec<(String, u32)> {
                $state.with(|m| m.call(|m| $crate::Harvests::enchantments(m, harvest), Vec::new))
            }

            fn experience(drop: $crate::events::ExperienceDrop) -> u32 {
                let amount = drop.amount;
                $state.with(|m| m.call(|m| $crate::Harvests::experience(m, drop), || amount))
            }
        }

        $crate::exports::harvest::export_harvest!(
            $component with_types_in $crate::exports::harvest
        );
    };
    (hurts, $component:ident, $state:ident) => {
        impl $crate::exports::hurt::exports::tachyon::api::hurt_handler::Guest for $component {
            fn hurt(hit: $crate::events::HurtHit) -> f32 {
                let amount = hit.amount;
                $state.with(|m| m.call(|m| $crate::Hurts::hurt(m, hit), || amount))
            }

            fn dealt(hit: $crate::events::DealtHit) {
                $state.with(|m| m.call(|m| $crate::Hurts::dealt(m, hit), || ()))
            }
        }

        $crate::exports::hurt::export_hurt!(
            $component with_types_in $crate::exports::hurt
        );
    };
    (spared_hits, $component:ident, $state:ident) => {
        impl $crate::exports::spared::exports::tachyon::api::spared_handler::Guest for $component {
            fn spared(hit: $crate::events::SparedHit) {
                $state.with(|m| m.call(|m| $crate::SparedHits::spared(m, hit), || ()))
            }
        }

        $crate::exports::spared::export_spared!(
            $component with_types_in $crate::exports::spared
        );
    };
    (impacts, $component:ident, $state:ident) => {
        impl $crate::exports::impact::exports::tachyon::api::impact_handler::Guest for $component {
            fn impact(impact: $crate::events::ShotImpact) -> $crate::events::ImpactAnswer {
                let hit = || $crate::events::ImpactAnswer::Hit;
                $state.with(|m| m.call(|m| $crate::Impacts::impact(m, impact), hit))
            }
        }

        $crate::exports::impact::export_impact!(
            $component with_types_in $crate::exports::impact
        );
    };
    (shots, $component:ident, $state:ident) => {
        impl $crate::exports::shot::exports::tachyon::api::shot_handler::Guest for $component {
            fn hit(hit: $crate::events::ShotHit) -> $crate::events::ShotAnswer {
                let goes_on = || $crate::events::ShotAnswer::Hit;
                $state.with(|m| m.call(|m| $crate::Shots::shot(m, hit), goes_on))
            }
        }

        $crate::exports::shot::export_shot!(
            $component with_types_in $crate::exports::shot
        );
    };
    (teleports, $component:ident, $state:ident) => {
        impl $crate::exports::teleport::exports::tachyon::api::teleport_handler::Guest for $component {
            fn teleport(
                teleporting: $crate::events::Teleporting,
            ) -> $crate::events::TeleportAnswer {
                let pass = || $crate::events::TeleportAnswer::Pass;
                $state.with(|m| m.call(|m| $crate::Teleports::teleport(m, teleporting), pass))
            }
        }

        $crate::exports::teleport::export_teleport!(
            $component with_types_in $crate::exports::teleport
        );
    };
    (portals, $component:ident, $state:ident) => {
        impl $crate::exports::portal::exports::tachyon::api::portal_handler::Guest for $component {
            fn portal(trip: $crate::events::PortalTrip) -> $crate::events::PortalAnswer {
                let pass = || $crate::events::PortalAnswer::Pass;
                $state.with(|m| m.call(|m| $crate::Portals::portal(m, trip), pass))
            }
        }

        $crate::exports::portal::export_portal!(
            $component with_types_in $crate::exports::portal
        );
    };
    (dig_progress, $component:ident, $state:ident) => {
        impl $crate::exports::dig_progress::exports::tachyon::api::dig_progress_handler::Guest
            for $component
        {
            fn dig_changed(change: $crate::events::DigChange) {
                $state.with(|m| m.call(|m| $crate::DigProgress::dig_changed(m, change), || ()))
            }
        }

        $crate::exports::dig_progress::export_dig_progress!(
            $component with_types_in $crate::exports::dig_progress
        );
    };
    (loot, $component:ident, $state:ident) => {
        impl $crate::exports::loot::exports::tachyon::api::loot_handler::Guest for $component {
            fn function(
                call: $crate::events::LootCall,
                stack: $crate::api::types::ItemStack,
            ) -> $crate::api::types::ItemStack {
                let kept = stack.clone();
                $state.with(|m| m.call(|m| $crate::Loot::function(m, call, stack), || kept))
            }

            fn condition(call: $crate::events::LootCall) -> bool {
                $state.with(|m| m.call(|m| $crate::Loot::condition(m, call), || false))
            }

            fn entry(
                call: $crate::events::LootCall,
            ) -> ::std::vec::Vec<$crate::api::types::ItemStack> {
                let none = ::std::vec::Vec::new;
                $state.with(|m| m.call(|m| $crate::Loot::entry(m, call), none))
            }

            fn modify(
                call: $crate::events::LootCall,
                stacks: ::std::vec::Vec<$crate::api::types::ItemStack>,
            ) -> ::std::option::Option<::std::vec::Vec<$crate::api::types::ItemStack>> {
                $state.with(|m| m.call(|m| $crate::Loot::modify(m, call, stacks), || None))
            }

            fn mob_drops(
                death: $crate::events::MobLoot,
            ) -> ::std::option::Option<::std::vec::Vec<$crate::api::types::ItemStack>> {
                $state.with(|m| m.call(|m| $crate::Loot::mob_drops(m, death), || None))
            }
        }

        $crate::exports::loot::export_loot!(
            $component with_types_in $crate::exports::loot
        );
    };
    (pickups, $component:ident, $state:ident) => {
        impl $crate::exports::pickup::exports::tachyon::api::pickup_handler::Guest for $component {
            fn take(pickup: $crate::events::Pickup) -> u32 {
                $state.with(|m| m.call(|m| $crate::Pickups::take(m, pickup), || 0))
            }
        }

        $crate::exports::pickup::export_pickup!(
            $component with_types_in $crate::exports::pickup
        );
    };
    (chunks, $component:ident, $state:ident) => {
        impl $crate::exports::chunks::exports::tachyon::api::chunk_handler::Guest for $component {
            fn loaded(
                dimension: ::std::string::String,
                chunks: ::std::vec::Vec<$crate::events::ChunkArrival>,
            ) {
                let heard = |m: &mut _| $crate::Chunks::chunks_loaded(m, dimension, chunks);
                $state.with(|m| m.call(heard, || ()))
            }

            fn unloaded(dimension: ::std::string::String, chunks: ::std::vec::Vec<(i32, i32)>) {
                let heard = |m: &mut _| $crate::Chunks::chunks_unloaded(m, dimension, chunks);
                $state.with(|m| m.call(heard, || ()))
            }
        }

        $crate::exports::chunks::export_chunks!(
            $component with_types_in $crate::exports::chunks
        );
    };
    (hands, $component:ident, $state:ident) => {
        impl $crate::exports::hands::exports::tachyon::api::hands_handler::Guest for $component {
            fn spent(used: $crate::events::HandUse) -> Option<u32> {
                $state.with(|m| m.call(|m| $crate::Hands::spent(m, used), || None))
            }

            fn not_carried(player: String, item: $crate::api::types::ItemStack) {
                $state.with(|m| m.call(|m| $crate::Hands::not_carried(m, player, item), || ()))
            }
        }

        $crate::exports::hands::export_hands!(
            $component with_types_in $crate::exports::hands
        );
    };
    (machine_life, $component:ident, $state:ident) => {
        impl $crate::exports::machine_life::exports::tachyon::api::machine_life_handler::Guest
            for $component
        {
            fn loaded(machines: ::std::vec::Vec<$crate::api::machines::Machine>) {
                let heard = |m: &mut _| $crate::MachineLife::machines_loaded(m, machines);
                $state.with(|m| m.call(heard, || ()))
            }

            fn unloaded(machines: ::std::vec::Vec<$crate::api::machines::Machine>) {
                let heard = |m: &mut _| $crate::MachineLife::machines_unloaded(m, machines);
                $state.with(|m| m.call(heard, || ()))
            }
        }

        $crate::exports::machine_life::export_machine_life!(
            $component with_types_in $crate::exports::machine_life
        );
    };
    (machine_settle, $component:ident, $state:ident) => {
        impl $crate::exports::machine_settle::exports::tachyon::api::machine_settle_handler::Guest
            for $component
        {
            fn settle(
                machines: ::std::vec::Vec<$crate::api::inventory::BlockRef>,
            ) -> ::std::vec::Vec<$crate::events::Settled> {
                let kept = |m: &mut _| $crate::MachineSettle::settle_machines(m, machines);
                $state.with(|m| m.call(kept, ::std::vec::Vec::new))
            }
        }

        $crate::exports::machine_settle::export_machine_settle!(
            $component with_types_in $crate::exports::machine_settle
        );
    };
    (machine_world, $component:ident, $state:ident) => {
        impl $crate::exports::machine_world::exports::tachyon::api::machine_world_handler::Guest
            for $component
        {
            fn run(dimension: ::std::string::String, time: u64) {
                let work = |m: &mut _| $crate::MachineWorld::run_machines(m, dimension, time);
                $state.with(|m| m.call(work, || ()))
            }
        }

        $crate::exports::machine_world::export_machine_world!(
            $component with_types_in $crate::exports::machine_world
        );
    };
    (old_data, $component:ident, $state:ident) => {
        impl $crate::exports::old_data::exports::tachyon::api::old_data_handler::Guest for $component {
            fn renew(
                machines: ::std::vec::Vec<$crate::events::OldMachine>,
            ) -> ::std::vec::Vec<::std::option::Option<::std::string::String>> {
                let renewed = |m: &mut _| $crate::OldData::renew(m, machines);
                $state.with(|m| m.call(renewed, ::std::vec::Vec::new))
            }
        }

        $crate::exports::old_data::export_old_data!(
            $component with_types_in $crate::exports::old_data
        );
    };
    (old_entities, $component:ident, $state:ident) => {
        impl $crate::exports::old_entities::exports::tachyon::api::old_entity_handler::Guest
            for $component
        {
            fn renew(
                entities: ::std::vec::Vec<$crate::events::OldEntity>,
            ) -> ::std::vec::Vec<bool> {
                let read = |m: &mut _| $crate::OldEntities::renew_entities(m, entities);
                $state.with(|m| m.call(read, ::std::vec::Vec::new))
            }
        }

        $crate::exports::old_entities::export_old_entities!(
            $component with_types_in $crate::exports::old_entities
        );
    };
    (old_items, $component:ident, $state:ident) => {
        impl $crate::exports::old_items::exports::tachyon::api::old_item_handler::Guest
            for $component
        {
            fn renew(
                old: $crate::events::OldItem,
            ) -> ::std::option::Option<$crate::api::types::ItemStack> {
                $state.with(|m| m.renew_item(old))
            }
        }

        $crate::exports::old_items::export_old_items!(
            $component with_types_in $crate::exports::old_items
        );
    };
    (menus, $component:ident, $state:ident) => {
        impl $crate::exports::menus::exports::tachyon::api::menu_handler::Guest for $component {
            fn opened(menus: ::std::vec::Vec<$crate::api::machines::Viewing>) {
                let heard = |m: &mut _| $crate::Menus::menus_opened(m, menus);
                $state.with(|m| m.call(heard, || ()))
            }

            fn closed(menus: ::std::vec::Vec<$crate::api::machines::Viewing>) {
                let heard = |m: &mut _| $crate::Menus::menus_closed(m, menus);
                $state.with(|m| m.call(heard, || ()))
            }
        }

        $crate::exports::menus::export_menus!(
            $component with_types_in $crate::exports::menus
        );
    };
    (menu_slots, $component:ident, $state:ident) => {
        impl $crate::exports::menu_slots::exports::tachyon::api::menu_slot_handler::Guest
            for $component
        {
            fn changed(
                viewing: $crate::api::machines::Viewing,
            ) -> ::std::vec::Vec<$crate::api::inventory::Slot> {
                let answer = |m: &mut _| $crate::MenuSlots::slots_changed(m, viewing);
                $state.with(|m| m.call(answer, ::std::vec::Vec::new))
            }

            fn take_shown(
                take: $crate::events::ShownTake,
            ) -> ::std::option::Option<$crate::events::ShownTaken> {
                let answer = |m: &mut _| $crate::MenuSlots::take_shown(m, take);
                $state.with(|m| m.call(answer, || None))
            }
        }

        $crate::exports::menu_slots::export_menu_slots!(
            $component with_types_in $crate::exports::menu_slots
        );
    };
    (menu_text, $component:ident, $state:ident) => {
        impl $crate::exports::menu_text::exports::tachyon::api::menu_text_handler::Guest
            for $component
        {
            fn typed(
                viewing: $crate::api::machines::Viewing,
                text: ::std::string::String,
            ) -> ::std::vec::Vec<$crate::api::inventory::Slot> {
                let answer = |m: &mut _| $crate::MenuText::typed(m, viewing, text);
                $state.with(|m| m.call(answer, ::std::vec::Vec::new))
            }
        }

        $crate::exports::menu_text::export_menu_text!(
            $component with_types_in $crate::exports::menu_text
        );
    };
    (data_reload, $component:ident, $state:ident) => {
        impl $crate::exports::data_reload::exports::tachyon::api::data_reload_handler::Guest
            for $component
        {
            fn data_reloaded() {
                $state.with(|m| m.call($crate::DataReload::data_reloaded, || ()))
            }
        }

        $crate::exports::data_reload::export_data_reload!(
            $component with_types_in $crate::exports::data_reload
        );
    };
    (resource_reload, $component:ident, $state:ident) => {
        impl $crate::exports::resource_reload::exports::tachyon::api::resource_reload_handler::Guest
            for $component
        {
            fn resources_reloaded() {
                $state.with(|m| m.call($crate::ResourceReload::resources_reloaded, || ()))
            }
        }

        $crate::exports::resource_reload::export_resource_reload!(
            $component with_types_in $crate::exports::resource_reload
        );
    };
    (web, $component:ident, $state:ident) => {
        impl $crate::exports::web::exports::tachyon::api::web_handler::Guest for $component {
            fn news() {
                $state.with(|m| m.call($crate::Web::web_news, || ()))
            }
        }

        $crate::exports::web::export_web!(
            $component with_types_in $crate::exports::web
        );
    };
    (inventories, $component:ident, $state:ident) => {
        impl $crate::exports::inventories::exports::tachyon::api::inventory_handler::Guest
            for $component
        {
            fn slots(
                at: $crate::events::Holder,
            ) -> ::std::vec::Vec<$crate::api::types::ItemStack> {
                $state.with(|m| m.call(|m| $crate::Inventories::slots(m, at), Default::default))
            }

            fn insert(
                at: $crate::events::Holder,
                item: $crate::api::types::ItemStack,
                simulate: bool,
            ) -> $crate::api::types::ItemStack {
                let back = item.clone();
                $state.with(|m| {
                    m.call(
                        |m| $crate::Inventories::insert(m, at, item, simulate),
                        || back,
                    )
                })
            }

            fn take(
                at: $crate::events::Holder,
                slot: u32,
                count: u32,
                simulate: bool,
            ) -> $crate::api::types::ItemStack {
                $state.with(|m| {
                    m.call(
                        |m| $crate::Inventories::take(m, at, slot, count, simulate),
                        || $crate::api::types::ItemStack::new("minecraft:air", 0),
                    )
                })
            }
        }

        $crate::exports::inventories::export_inventories!(
            $component with_types_in $crate::exports::inventories
        );
    };
    (dispensers, $component:ident, $state:ident) => {
        impl $crate::exports::dispensers::exports::tachyon::api::dispense_handler::Guest
            for $component
        {
            fn dispense(at: $crate::events::Dispensing) -> $crate::events::Dispensed {
                $state.with(|m| {
                    m.call(
                        |m| $crate::Dispensers::dispense(m, at),
                        || $crate::events::Dispensed::Thrown,
                    )
                })
            }
        }

        $crate::exports::dispensers::export_dispensers!(
            $component with_types_in $crate::exports::dispensers
        );
    };
    (bone_meals, $component:ident, $state:ident) => {
        impl $crate::exports::bone_meals::exports::tachyon::api::bone_meal_handler::Guest
            for $component
        {
            fn feed(feeding: $crate::events::Feeding) -> bool {
                $state.with(|m| m.call(|m| $crate::BoneMeals::feed(m, feeding), || false))
            }
        }

        $crate::exports::bone_meals::export_bone_meals!(
            $component with_types_in $crate::exports::bone_meals
        );
    };
    (crafting, $component:ident, $state:ident) => {
        impl $crate::exports::crafting::exports::tachyon::api::crafting_handler::Guest
            for $component
        {
            fn craft(
                grid: $crate::events::CraftingGrid,
            ) -> Option<$crate::events::GridCraft> {
                $state.with(|m| m.call(|m| $crate::Crafting::craft(m, grid), || None))
            }
        }

        $crate::exports::crafting::export_crafting!(
            $component with_types_in $crate::exports::crafting
        );
    };
    (assembly, $component:ident, $state:ident) => {
        impl $crate::exports::assembly::exports::tachyon::api::assembly_handler::Guest
            for $component
        {
            fn assemble(
                what: $crate::events::Assembling,
            ) -> Option<$crate::api::types::ItemStack> {
                $state.with(|m| m.call(|m| $crate::Assembly::assemble(m, what), || None))
            }
        }

        $crate::exports::assembly::export_assembly!(
            $component with_types_in $crate::exports::assembly
        );
    };
    (stations, $component:ident, $state:ident) => {
        impl $crate::exports::stations::exports::tachyon::api::station_handler::Guest
            for $component
        {
            fn grind(what: $crate::events::Grinding) -> $crate::events::Grinds {
                $state.with(|m| {
                    m.call(
                        |m| $crate::Stations::grind(m, what),
                        || $crate::events::Grinds::Pass,
                    )
                })
            }

            fn forge(what: $crate::events::Forging) -> $crate::events::Forges {
                $state.with(|m| {
                    m.call(
                        |m| $crate::Stations::forge(m, what),
                        || $crate::events::Forges::Pass,
                    )
                })
            }
        }

        $crate::exports::stations::export_stations!(
            $component with_types_in $crate::exports::stations
        );
    };
    (ingredients, $component:ident, $state:ident) => {
        impl $crate::exports::ingredients::exports::tachyon::api::ingredient_handler::Guest
            for $component
        {
            fn items(kind: String, json: String) -> $crate::events::IngredientItems {
                $state.with(|m| {
                    m.call(
                        |m| $crate::Ingredients::ingredient_items(m, kind, json),
                        || $crate::events::IngredientItems {
                            items: Vec::new(),
                            exact: true,
                        },
                    )
                })
            }

            fn matches(kind: String, json: String, stack: $crate::api::types::ItemStack) -> bool {
                $state.with(|m| {
                    m.call(
                        |m| $crate::Ingredients::ingredient_matches(m, kind, json, stack),
                        || false,
                    )
                })
            }
        }

        $crate::exports::ingredients::export_ingredients!(
            $component with_types_in $crate::exports::ingredients
        );
    };
    (item_predicates, $component:ident, $state:ident) => {
        impl $crate::exports::item_predicates::exports::tachyon::api::item_predicate_handler::Guest
            for $component
        {
            fn matches(kind: String, json: String, stack: $crate::api::types::ItemStack) -> bool {
                $state.with(|m| {
                    m.call(
                        |m| $crate::ItemPredicates::item_matches(m, kind, json, stack),
                        || false,
                    )
                })
            }
        }

        $crate::exports::item_predicates::export_item_predicates!(
            $component with_types_in $crate::exports::item_predicates
        );
    };
    (background, $component:ident, $state:ident) => {
        impl $crate::exports::background::exports::tachyon::api::background_handler::Guest
            for $component
        {
            fn work(
                kind: ::std::string::String,
                task: ::std::vec::Vec<u8>,
            ) -> ::std::vec::Vec<u8> {
                $state.with(|m| m.work(&kind, task))
            }

            fn done(
                number: u64,
                answer: ::std::result::Result<::std::vec::Vec<u8>, ::std::string::String>,
            ) {
                $state.with(|m| m.call(|m| $crate::Background::work_done(m, number, answer), || ()))
            }
        }

        $crate::exports::background::export_background!(
            $component with_types_in $crate::exports::background
        );
    };
    (clicks, $component:ident, $state:ident) => {
        impl $crate::exports::click::exports::tachyon::api::click_handler::Guest for $component {
            fn hit_on(click: $crate::events::BlockClick) -> bool {
                $state.with(|m| m.call(|m| $crate::Clicks::hit_on(m, click), || false))
            }

            fn bare_use_on(click: $crate::events::BlockClick) -> bool {
                $state.with(|m| m.call(|m| $crate::Clicks::bare_use_on(m, click), || false))
            }
        }

        $crate::exports::click::export_click!(
            $component with_types_in $crate::exports::click
        );
    };
    (lootings, $component:ident, $state:ident) => {
        impl $crate::exports::looting::exports::tachyon::api::looting_handler::Guest for $component {
            fn looting(kill: $crate::events::Kill) -> u32 {
                let level = kill.level;
                $state.with(|m| m.call(|m| $crate::Lootings::looting(m, kill), || level))
            }
        }

        $crate::exports::looting::export_looting!(
            $component with_types_in $crate::exports::looting
        );
    };
    (keyboard, $component:ident, $state:ident) => {
        impl $crate::exports::keyboards::exports::tachyon::api::keyboard_handler::Guest
            for $component
        {
            fn on_keyboard(event: $crate::events::KeyboardEvent) {
                $state.with(|m| m.call(|m| $crate::Keyboard::keyboard(m, event), || ()));
            }
        }

        $crate::exports::keyboards::export_keyboards!(
            $component with_types_in $crate::exports::keyboards
        );
    };
    (carries, $component:ident, $state:ident) => {
        impl $crate::exports::carries::exports::tachyon::api::carry_handler::Guest for $component {
            fn lift_block(
                ask: $crate::events::BlockLift,
            ) -> ::std::option::Option<$crate::api::carrying::Lift> {
                $state.with(|m| m.call(|m| $crate::Carries::lift_block(m, ask), || None))
            }

            fn lift_entity(
                ask: $crate::events::EntityLift,
            ) -> ::std::option::Option<$crate::api::carrying::Lift> {
                $state.with(|m| m.call(|m| $crate::Carries::lift_entity(m, ask), || None))
            }

            fn lifted(load: $crate::events::LiftedLoad) -> ::std::option::Option<u8> {
                $state.with(|m| m.call(|m| $crate::Carries::lifted(m, load), || None))
            }

            fn stands_under(kind: ::std::string::String) -> bool {
                $state.with(|m| m.call(|m| $crate::Carries::stands_under(m, kind), || false))
            }

            fn recall(
                tag: ::std::string::String,
            ) -> ::std::option::Option<$crate::api::carrying::Lift> {
                $state.with(|m| m.call(|m| $crate::Carries::recall(m, tag), || None))
            }
        }

        $crate::exports::carries::export_carries!(
            $component with_types_in $crate::exports::carries
        );
    };
    (physics, $component:ident, $state:ident) => {
        impl $crate::exports::physics::exports::tachyon::api::physics_handler::Guest for $component {
            fn came(
                dimension: ::std::string::String,
                bodies: ::std::vec::Vec<$crate::api::moving::BodyId>,
                saved: bool,
            ) {
                $state.with(|m| {
                    m.call(|m| $crate::LivingBodies::came(m, dimension, bodies, saved), || ())
                })
            }

            fn went(
                dimension: ::std::string::String,
                bodies: ::std::vec::Vec<$crate::api::moving::BodyId>,
                saved: bool,
            ) {
                $state.with(|m| {
                    m.call(|m| $crate::LivingBodies::went(m, dimension, bodies, saved), || ())
                })
            }

            fn split(
                dimension: ::std::string::String,
                from: $crate::api::moving::BodyId,
                into: $crate::api::moving::BodyId,
                shift: $crate::api::types::BlockPos,
            ) {
                $state.with(|m| {
                    m.call(|m| $crate::LivingBodies::split(m, dimension, from, into, shift), || ())
                })
            }

            fn crossed(
                from: ::std::string::String,
                to: ::std::string::String,
                bodies: ::std::vec::Vec<(
                    $crate::api::moving::BodyId,
                    $crate::api::types::BlockPos,
                )>,
                way: $crate::events::BodyPassage,
            ) {
                $state.with(|m| {
                    m.call(|m| $crate::LivingBodies::crossed(m, from, to, bodies, way), || ())
                })
            }

            fn step(dimension: ::std::string::String, seconds: f64) {
                $state.with(|m| {
                    m.call(|m| $crate::LivingBodies::step(m, dimension, seconds), || ())
                })
            }

            fn impacts(
                dimension: ::std::string::String,
                impacts: ::std::vec::Vec<$crate::events::BodyImpact>,
            ) {
                $state.with(|m| {
                    m.call(|m| $crate::LivingBodies::impacts(m, dimension, impacts), || ())
                })
            }

            fn knocks(
                dimension: ::std::string::String,
                knocks: ::std::vec::Vec<$crate::events::BlockKnock>,
            ) {
                $state.with(|m| {
                    m.call(|m| $crate::LivingBodies::knocks(m, dimension, knocks), || ())
                })
            }

            fn surfaces(
                dimension: ::std::string::String,
                places: ::std::vec::Vec<$crate::api::types::BlockPos>,
            ) -> ::std::vec::Vec<::std::option::Option<$crate::events::BlockSurface>> {
                $state.with(|m| {
                    m.call(
                        |m| $crate::LivingBodies::surfaces(m, dimension, places),
                        ::std::vec::Vec::new,
                    )
                })
            }
        }

        $crate::exports::physics::export_physics!(
            $component with_types_in $crate::exports::physics
        );
    };
    (bodies, $component:ident, $state:ident) => {
        impl $crate::exports::bodies::exports::tachyon::api::body_handler::Guest for $component {
            fn used(click: $crate::events::BodyClick) -> bool {
                $state.with(|m| m.call(|m| $crate::Bodies::used(m, click), || false))
            }

            fn hit(click: $crate::events::BodyClick) -> bool {
                $state.with(|m| m.call(|m| $crate::Bodies::hit(m, click), || false))
            }

            fn contacts(contacts: ::std::vec::Vec<$crate::events::Contact>) {
                $state.with(|m| m.call(|m| $crate::Bodies::contacts(m, contacts), || ()))
            }

            fn loaded(bodies: ::std::vec::Vec<$crate::api::moving::BodyId>) {
                $state.with(|m| m.call(|m| $crate::Bodies::loaded(m, bodies), || ()))
            }

            fn saving(bodies: ::std::vec::Vec<$crate::api::moving::BodyId>) {
                $state.with(|m| m.call(|m| $crate::Bodies::saving(m, bodies), || ()))
            }

            fn unloaded(bodies: ::std::vec::Vec<$crate::api::moving::BodyId>) {
                $state.with(|m| m.call(|m| $crate::Bodies::unloaded(m, bodies), || ()))
            }

            fn got_off(
                body: $crate::api::moving::BodyId,
                entity: ::std::string::String,
                seat: $crate::api::types::Vec3,
            ) {
                $state.with(|m| m.call(|m| $crate::Bodies::got_off(m, body, entity, seat), || ()))
            }
        }

        $crate::exports::bodies::export_bodies!(
            $component with_types_in $crate::exports::bodies
        );
    };
    (block_hits, $component:ident, $state:ident) => {
        impl $crate::exports::block_hits::exports::tachyon::api::block_hit_handler::Guest
            for $component
        {
            fn hit(hit: $crate::events::BlockHit) -> bool {
                $state.with(|m| m.call(|m| $crate::BlockHits::hit(m, hit), || false))
            }
        }

        $crate::exports::block_hits::export_block_hits!(
            $component with_types_in $crate::exports::block_hits
        );
    };
    (entity_hits, $component:ident, $state:ident) => {
        impl $crate::exports::entity_hits::exports::tachyon::api::entity_hit_handler::Guest
            for $component
        {
            fn hit(hit: $crate::events::EntityHit) -> bool {
                $state.with(|m| m.call(|m| $crate::EntityHits::hit_entity(m, hit), || false))
            }
        }

        $crate::exports::entity_hits::export_entity_hits!(
            $component with_types_in $crate::exports::entity_hits
        );
    };
    (sleep, $component:ident, $state:ident) => {
        impl $crate::exports::sleep::exports::tachyon::api::sleep_handler::Guest for $component {
            fn lies_down(bed: $crate::events::Bedtime) -> $crate::events::BedAnswer {
                let pass = || $crate::events::BedAnswer::Pass;
                $state.with(|m| m.call(|m| $crate::Sleep::lies_down(m, bed), pass))
            }

            fn woke(waking: $crate::events::Waking) {
                $state.with(|m| m.call(|m| $crate::Sleep::woke(m, waking), || ()))
            }
        }

        $crate::exports::sleep::export_sleep!(
            $component with_types_in $crate::exports::sleep
        );
    };
    (stacking, $component:ident, $state:ident) => {
        impl $crate::exports::stacking::exports::tachyon::api::stacking_handler::Guest for $component {
            fn clicked(
                click: $crate::events::StackClick,
            ) -> ::std::option::Option<$crate::events::Stacked> {
                $state.with(|m| m.call(|m| $crate::Stacking::stack_clicked(m, click), || None))
            }
        }

        $crate::exports::stacking::export_stacking!(
            $component with_types_in $crate::exports::stacking
        );
    };
    (use_on, $component:ident, $state:ident) => {
        impl $crate::exports::use_on::exports::tachyon::api::use_on_handler::Guest for $component {
            fn use_on(click: $crate::events::ItemOnBlock) -> $crate::events::UseResult {
                let pass = || $crate::events::UseResult::Pass;
                $state.with(|m| m.call(|m| $crate::UseOn::use_on(m, click), pass))
            }
        }

        $crate::exports::use_on::export_use_on!(
            $component with_types_in $crate::exports::use_on
        );
    };
    (notes, $component:ident, $state:ident) => {
        impl $crate::exports::notes::exports::tachyon::api::note_handler::Guest for $component {
            fn played(notes: ::std::vec::Vec<$crate::events::PlayedNote>) {
                $state.with(|m| m.call(|m| $crate::Notes::notes_played(m, notes), || ()))
            }
        }

        $crate::exports::notes::export_notes!(
            $component with_types_in $crate::exports::notes
        );
    };
    (crafting_windows, $component:ident, $state:ident) => {
        impl $crate::exports::crafting_windows::exports::tachyon::api::crafting_window_handler::Guest
            for $component
        {
            fn asked(viewing: $crate::api::machines::Viewing, ask: $crate::events::Ask) {
                $state.with(|m| {
                    m.call(
                        |m| $crate::CraftingWindows::window_asked(m, viewing, ask),
                        || (),
                    )
                })
            }
        }

        $crate::exports::crafting_windows::export_crafting_windows!(
            $component with_types_in $crate::exports::crafting_windows
        );
    };
    (lying, $component:ident, $state:ident) => {
        impl $crate::exports::lying::exports::tachyon::api::lying_handler::Guest for $component {
            fn soaking(things: ::std::vec::Vec<$crate::events::LyingThing>) {
                $state.with(|m| m.call(|m| $crate::Lying::things_soak(m, things), || ()))
            }

            fn blasted(
                things: ::std::vec::Vec<$crate::events::LyingThing>,
            ) -> ::std::vec::Vec<::std::string::String> {
                let none = ::std::vec::Vec::new;
                $state.with(|m| m.call(|m| $crate::Lying::things_blasted(m, things), none))
            }
        }

        $crate::exports::lying::export_lying!(
            $component with_types_in $crate::exports::lying
        );
    };
    (lying_ticks, $component:ident, $state:ident) => {
        impl $crate::exports::lying_ticks::exports::tachyon::api::lying_tick_handler::Guest
            for $component
        {
            fn ticked(things: ::std::vec::Vec<$crate::events::MovingThing>) {
                $state.with(|m| m.call(|m| $crate::LyingTicks::things_tick(m, things), || ()))
            }
        }

        $crate::exports::lying_ticks::export_lying_ticks!(
            $component with_types_in $crate::exports::lying_ticks
        );
    };
    (window_ticks, $component:ident, $state:ident) => {
        impl $crate::exports::window_ticks::exports::tachyon::api::window_tick_handler::Guest
            for $component
        {
            fn window_ticked() {
                $state.with(|m| m.call(|m| $crate::WindowTicks::window_tick(m), || ()))
            }
        }

        $crate::exports::window_ticks::export_window_ticks!(
            $component with_types_in $crate::exports::window_ticks
        );
    };
    (frames, $component:ident, $state:ident) => {
        impl $crate::exports::frames::exports::tachyon::api::frame_handler::Guest for $component {
            fn on_frame(frame: $crate::events::Frame) {
                $state.with(|m| m.call(|m| $crate::EachFrame::frame(m, frame), || ()))
            }
        }

        $crate::exports::frames::export_frames!(
            $component with_types_in $crate::exports::frames
        );
    };
    (expiry, $component:ident, $state:ident) => {
        impl $crate::exports::expiry::exports::tachyon::api::expiry_handler::Guest for $component {
            fn expired(
                things: ::std::vec::Vec<$crate::events::LyingThing>,
            ) -> ::std::vec::Vec<u32> {
                let none = ::std::vec::Vec::new;
                $state.with(|m| m.call(|m| $crate::Expiry::things_expire(m, things), none))
            }
        }

        $crate::exports::expiry::export_expiry!(
            $component with_types_in $crate::exports::expiry
        );
    };
    (fluid_offers, $component:ident, $state:ident) => {
        impl $crate::exports::fluid_offers::exports::tachyon::api::fluid_offer_handler::Guest
            for $component
        {
            fn offered(
                offers: ::std::vec::Vec<$crate::events::FluidOffer>,
            ) -> ::std::vec::Vec<u32> {
                let taken = |m: &mut _| $crate::FluidOffers::fluid_offered(m, offers);
                $state.with(|m| m.call(taken, ::std::vec::Vec::new))
            }
        }

        $crate::exports::fluid_offers::export_fluid_offers!(
            $component with_types_in $crate::exports::fluid_offers
        );
    };
    (fluid_stores, $component:ident, $state:ident) => {
        impl $crate::exports::fluid_stores::exports::tachyon::api::fluid_store_handler::Guest
            for $component
        {
            fn tanks(
                stores: ::std::vec::Vec<$crate::events::FluidStore>,
            ) -> ::std::vec::Vec<$crate::events::StoreTanks> {
                let tanks = |m: &mut _| $crate::FluidStores::stored_fluids(m, stores);
                $state.with(|m| m.call(tanks, ::std::vec::Vec::new))
            }

            fn moved(
                moves: ::std::vec::Vec<$crate::events::StoreMove>,
            ) -> ::std::vec::Vec<u32> {
                let moved = |m: &mut _| $crate::FluidStores::move_fluids(m, moves);
                $state.with(|m| m.call(moved, ::std::vec::Vec::new))
            }
        }

        $crate::exports::fluid_stores::export_fluid_stores!(
            $component with_types_in $crate::exports::fluid_stores
        );
    };
    (suggestions, $component:ident, $state:ident) => {
        impl $crate::exports::suggestions::exports::tachyon::api::suggestion_handler::Guest
            for $component
        {
            fn suggest(
                ask: $crate::events::SuggestionAsk,
            ) -> ::std::vec::Vec<$crate::events::Suggestion> {
                let said = |m: &mut _| $crate::Suggestions::suggest(m, ask);
                $state.with(|m| m.call(said, ::std::vec::Vec::new))
            }
        }

        $crate::exports::suggestions::export_suggestions!(
            $component with_types_in $crate::exports::suggestions
        );
    };
    (touches, $component:ident, $state:ident) => {
        impl $crate::exports::touches::exports::tachyon::api::touch_handler::Guest for $component {
            fn touched(touches: ::std::vec::Vec<$crate::events::Touch>) {
                $state.with(|m| m.call(|m| $crate::Touches::blocks_touched(m, touches), || ()))
            }
        }

        $crate::exports::touches::export_touches!(
            $component with_types_in $crate::exports::touches
        );
    };
    (rails, $component:ident, $state:ident) => {
        impl $crate::exports::rails::exports::tachyon::api::rail_handler::Guest for $component {
            fn passed(passes: ::std::vec::Vec<$crate::events::RailPass>) {
                $state.with(|m| m.call(|m| $crate::Rails::minecarts_passed(m, passes), || ()))
            }
        }

        $crate::exports::rails::export_rails!(
            $component with_types_in $crate::exports::rails
        );
    };
    (trees, $component:ident, $state:ident) => {
        impl $crate::exports::trees::exports::tachyon::api::tree_handler::Guest for $component {
            fn grow(
                growth: $crate::events::TreeGrowth,
            ) -> ::std::option::Option<::std::vec::Vec<$crate::api::world::BlockChange>> {
                $state.with(|m| m.call(|m| $crate::Trees::grow_tree(m, growth), || None))
            }
        }

        $crate::exports::trees::export_trees!(
            $component with_types_in $crate::exports::trees
        );
    };
    (tnt, $component:ident, $state:ident) => {
        impl $crate::exports::tnt::exports::tachyon::api::tnt_handler::Guest for $component {
            fn goes_off(tnt: $crate::events::LitTnt) {
                $state.with(|m| m.call(|m| $crate::Tnt::tnt_goes_off(m, tnt), || ()))
            }
        }

        $crate::exports::tnt::export_tnt!(
            $component with_types_in $crate::exports::tnt
        );
    };
    (terminals, $component:ident, $state:ident) => {
        impl $crate::exports::terminals::exports::tachyon::api::terminal_handler::Guest for $component {
            fn clicked(
                viewing: $crate::api::machines::Viewing,
                serial: Option<u32>,
                deed: $crate::events::Deed,
            ) {
                $state.with(|m| {
                    m.call(
                        |m| $crate::Terminals::list_clicked(m, viewing, serial, deed),
                        || (),
                    )
                })
            }

            fn put_away(
                viewing: $crate::api::machines::Viewing,
                slot: Option<u32>,
                stack: $crate::api::types::ItemStack,
            ) -> $crate::api::types::ItemStack {
                let same = stack.clone();
                $state.with(|m| {
                    m.call(
                        |m| $crate::Terminals::put_away(m, viewing, slot, stack),
                        || same,
                    )
                })
            }
        }

        $crate::exports::terminals::export_terminals!(
            $component with_types_in $crate::exports::terminals
        );
    };
    (entity_menus, $component:ident, $state:ident) => {
        impl $crate::exports::entity_menus::exports::tachyon::api::entity_menu_handler::Guest
            for $component
        {
            fn pressed(press: $crate::events::MenuPress) {
                $state.with(|m| m.call(|m| $crate::EntityMenus::menu_pressed(m, press), || ()))
            }
        }

        $crate::exports::entity_menus::export_entity_menus!(
            $component with_types_in $crate::exports::entity_menus
        );
    };
    (merchants, $component:ident, $state:ident) => {
        impl $crate::exports::merchants::exports::tachyon::api::merchant_handler::Guest
            for $component
        {
            fn heard(bargains: ::std::vec::Vec<$crate::events::Bargain>) {
                $state.with(|m| m.call(|m| $crate::Merchants::bargained(m, bargains), || ()))
            }
        }

        $crate::exports::merchants::export_merchants!(
            $component with_types_in $crate::exports::merchants
        );
    };
    (picks, $component:ident, $state:ident) => {
        impl $crate::exports::picks::exports::tachyon::api::pick_handler::Guest for $component {
            fn picked(pick: $crate::events::BlockPick) -> Option<$crate::api::types::ItemStack> {
                $state.with(|m| m.call(|m| $crate::Picks::picked(m, pick), || None))
            }
        }

        $crate::exports::picks::export_picks!(
            $component with_types_in $crate::exports::picks
        );
    };
    (motion, $component:ident, $state:ident) => {
        impl $crate::exports::motion::exports::tachyon::api::motion_handler::Guest for $component {
            fn jumped(jump: $crate::events::Jump) {
                $state.with(|m| m.call(|m| $crate::Motion::jumped(m, jump), || ()))
            }

            fn landed(landing: $crate::events::Landing) -> f32 {
                $state.with(|m| m.call(|m| $crate::Motion::landed(m, landing), || 1.0))
            }
        }

        $crate::exports::motion::export_motion!(
            $component with_types_in $crate::exports::motion
        );
    };
    (dig_speed, $component:ident, $state:ident) => {
        impl $crate::exports::dig_speed::exports::tachyon::api::dig_speed_handler::Guest
            for $component
        {
            fn factor(dig: $crate::events::DigStart) -> f32 {
                $state.with(|m| m.call(|m| $crate::DigSpeed::factor(m, dig), || 1.0))
            }
        }

        $crate::exports::dig_speed::export_dig_speed!(
            $component with_types_in $crate::exports::dig_speed
        );
    };
    (generators, $component:ident, $state:ident) => {
        impl $crate::exports::generators::exports::tachyon::api::generator_handler::Guest
            for $component
        {
            fn fill(
                request: $crate::events::ChunkRequest,
            ) -> ::std::vec::Vec<::std::vec::Vec<u32>> {
                $state.with(|m| m.fill(request))
            }
        }

        $crate::exports::generators::export_generators!(
            $component with_types_in $crate::exports::generators
        );
    };
    (biomes, $component:ident, $state:ident) => {
        impl $crate::exports::biomes::exports::tachyon::api::biome_handler::Guest for $component {
            fn biomes(request: $crate::events::BiomeRequest) -> ::std::vec::Vec<u32> {
                $state.with(|m| m.biomes(request))
            }
        }

        $crate::exports::biomes::export_biomes!(
            $component with_types_in $crate::exports::biomes
        );
    };
    (carvers, $component:ident, $state:ident) => {
        impl $crate::exports::carvers::exports::tachyon::api::carver_handler::Guest for $component {
            fn carve(
                request: $crate::events::CarveRequest,
            ) -> ::std::vec::Vec<::std::vec::Vec<u32>> {
                $state.with(|m| m.carve(request))
            }
        }

        $crate::exports::carvers::export_carvers!(
            $component with_types_in $crate::exports::carvers
        );
    };
    (features, $component:ident, $state:ident) => {
        impl $crate::exports::features::exports::tachyon::api::feature_handler::Guest for $component {
            fn place(
                at: $crate::events::FeaturePlace,
            ) -> ::std::option::Option<::std::vec::Vec<$crate::api::world::BlockChange>> {
                $state.with(|m| m.place(at))
            }
        }

        $crate::exports::features::export_features!(
            $component with_types_in $crate::exports::features
        );
    };
    (layouts, $component:ident, $state:ident) => {
        impl $crate::exports::layouts::exports::tachyon::api::layout_handler::Guest for $component {
            fn start_of(cell: $crate::events::StartCell) -> ::std::option::Option<(i32, i32)> {
                $state.with(|m| m.start_of(cell))
            }

            fn lay(
                request: $crate::events::LayoutRequest,
            ) -> ::std::option::Option<$crate::events::Layout> {
                $state.with(|m| m.lay(request))
            }

            fn build(request: $crate::events::PieceRequest) -> $crate::events::LaidPiece {
                $state.with(|m| m.build(request))
            }
        }

        $crate::exports::layouts::export_layouts!(
            $component with_types_in $crate::exports::layouts
        );
    };
    (books, $component:ident, $state:ident) => {
        impl $crate::exports::books::exports::tachyon::api::book_handler::Guest for $component {
            fn book_changes(
                book: $crate::events::MantleBook,
            ) -> ::std::vec::Vec<$crate::events::BookChange> {
                $state.with(|m| m.call(|m| $crate::Books::book_changes(m, book), ::std::vec::Vec::new))
            }
        }

        $crate::exports::books::export_books!(
            $component with_types_in $crate::exports::books
        );
    };
    (animations, $component:ident, $state:ident) => {
        impl $crate::exports::animations::exports::tachyon::api::animation_handler::Guest
            for $component
        {
            fn on_keyframe(keyframe: $crate::events::Keyframe) -> bool {
                $state.with(|m| m.call(|m| $crate::Animations::keyframe(m, keyframe), || false))
            }
        }

        $crate::exports::animations::export_animations!(
            $component with_types_in $crate::exports::animations
        );
    };
    (input, $component:ident, $state:ident) => {
        impl $crate::exports::input::exports::tachyon::api::input_handler::Guest for $component {
            fn on_input(
                input: $crate::events::WorldInput,
                held: ::std::vec::Vec<::std::string::String>,
            ) -> bool {
                $state.with(|m| m.call(|m| $crate::Input::world_input(m, input, held), || false))
            }
        }

        $crate::exports::input::export_input!(
            $component with_types_in $crate::exports::input
        );
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> CarveRequest {
        CarveRequest {
            carver: "test:galleries".into(),
            settings: "{}".into(),
            dimension: "minecraft:overworld".into(),
            seed: 1,
            chunk_x: 0,
            chunk_z: 0,
            min_y: -63,
            height: 376,
            starts: Vec::new(),
        }
    }

    #[test]
    fn cuts_become_runs_from_the_bottom() {
        let mut cuts = Cuts::new(&request());
        for y in 20..25 {
            cuts.cut(1, y, 2);
        }
        cuts.cut(1, -63, 2).cut(15, 100, 15);
        // Beyond the chunk or the carving's heights: left.
        cuts.cut(16, 0, 0)
            .cut(0, -64, 0)
            .cut(0, 313, 0)
            .cut(-1, 0, 0);
        assert!(cuts.is_cut(1, 22, 2) && !cuts.is_cut(1, 25, 2) && !cuts.is_cut(0, -64, 0));
        let runs = cuts.runs();
        assert_eq!(runs.len(), 256);
        assert_eq!(runs[2 * 16 + 1], vec![1 << 16 | 1, 82, 1 << 16 | 5]);
        assert_eq!(runs[255], vec![163, 1 << 16 | 1]);
        assert!(runs.iter().filter(|r| !r.is_empty()).count() == 2);
    }
}
