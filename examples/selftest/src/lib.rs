//! Selftest: tries the world API of 0.4 on a live server. `/selftest` works around the place it
//! is run at, in the dimension it is run in, and says how many checks passed or which one did
//! not. `/selftest who <entities>` names the entities a selector finds, and `/selftest crash`
//! shows what the game tells of a mod that panics. The mod also says in
//! chat which of the newer events and happenings it sees, and stops some of them. The server's
//! tests run it; for authors it is a short sample of nearly every call. It is built for a world
//! of its own with several optional handlers, though it declares neither machines nor mobs. Since
//! API 0.4.180 it hears players dig (`dig-progress-handler`), what mobs drop (`loot-handler`), every
//! projectile before it hits (`shot-handler`) and teleports (`teleport-handler`), and has a say
//! about some of them: projectiles bounce off glass, pass through a mob called `Ghost` and stop at
//! one called `Wall`; a mob called `Pinata` drops a golden apple; what is called `Anchor` never
//! teleports and what is called `Homing` lands three blocks east of where it was. With API 0.4.182 it
//! hears trips through portals too (`portal-handler`) and says in chat who goes by which portal and
//! where to: `Anchor` goes through none, `Homing` comes out three blocks east of where it went in,
//! and the rest go where the portal leads. With API 0.4.239 it says which hits did nothing to a player
//! only because they are in creative mode (`spared-handler`). It says in chat which block lightning
//! strikes (`lightning-handler`, API 0.4.244) and where the bolt spawned
//! (`lightning-spawn-handler`, API 0.4.264).
//! Who holds nothing but daylight against sleep lies down at noon in a red
//! bed until evening, and in a black one nobody sleeps (`sleep-handler`, API 0.4.266). It hears hits on every block and
//! lets nobody dig a lodestone (`world::hear_all_block_hits`, API 0.4.266).

wit_bindgen::generate!({
    path: "../../wit",
    inline: "
        package mods:selftest;
        world selftest {
            include tachyon:api/machine-mod@0.4.0;
            include tachyon:api/mob-mod@0.4.0;
            include tachyon:api/happening-mod@0.4.0;
            include tachyon:api/dig-progress-mod@0.4.0;
            include tachyon:api/loot-mod@0.4.0;
            include tachyon:api/shot-mod@0.4.0;
            include tachyon:api/teleport-mod@0.4.0;
            include tachyon:api/portal-mod@0.4.0;
            include tachyon:api/lightning-mod@0.4.0;
            include tachyon:api/lightning-spawn-mod@0.4.0;
            include tachyon:api/spared-mod@0.4.0;
            include tachyon:api/sleep-mod@0.4.0;
            include tachyon:api/block-hit-mod@0.4.0;
            include tachyon:api/events-next-mod@0.4.0;
            include tachyon:api/effect-check-mod@0.4.0;
            include tachyon:api/lightning-flash-mod@0.4.0;
            include tachyon:api/hurt-mod@0.4.0;
            include tachyon:api/ground-jump-mod@0.4.0;
            include tachyon:api/falling-placement-mod@0.4.0;
            import tachyon:api/items@0.4.0;
        }
    ",
    world: "mods:selftest/selftest",
    generate_all,
});

use exports::tachyon::api::block_hit_handler::{self, BlockHit};
use exports::tachyon::api::dig_progress_handler::{self, DigChange};
use exports::tachyon::api::handler::Guest;
use exports::tachyon::api::happening_handler;
use exports::tachyon::api::lightning_handler::{self, Bolt};
use exports::tachyon::api::lightning_spawn_handler::{self, BoltSpawn};
use exports::tachyon::api::loot_handler::{self, LootCall, MobLoot};
use exports::tachyon::api::machine_handler::{self, MachineEvent};
use exports::tachyon::api::mob_handler::{self, Arrival, Click, Death, Hit, Reaction};
use exports::tachyon::api::portal_handler::{
    self, PortalAnswer, PortalExit, PortalKind, PortalTrip,
};
use exports::tachyon::api::shot_handler::{self, ShotAnswer, ShotHit, ShotTarget};
use exports::tachyon::api::sleep_handler::{self, BedAnswer, BedWays, Bedtime, Waking};
use exports::tachyon::api::spared_handler::{self, SparedHit};
use exports::tachyon::api::teleport_handler::{self, TeleportAnswer, TeleportCause, Teleporting};
use tachyon::api::commands::{
    Argument, ArgumentKind, ArgumentValue, CommandNode, CommandSpec, Invocation,
    accept_item_or_tag, accept_long, accept_number, blame, register, reply, require_permission,
};
use tachyon::api::entities::ModifierOperation;
use tachyon::api::events::{Event, EventKind, Filter, Outcome, subscribe, subscribe_filtered};
use tachyon::api::food::{self, FoodChange};
use tachyon::api::game::{CommandSource, broadcast};
use tachyon::api::happenings::{Happening, HappeningKind, Verdict, watch, watch_filtered};
use tachyon::api::inventory::{BlockFace, BlockRef, Owner};
use tachyon::api::log::{Level, write};
use tachyon::api::machines::{Ticking, Update};
use tachyon::api::mobs::{self, Mob};
use tachyon::api::types::{
    BlockPos, ConfigEntry, Direction, GameMode, ItemStack, Player, Text, Vec3,
};
use tachyon::api::world::{BlockChange, Heightmap, Poured};
use tachyon::api::{
    entities, game, inventory, items, machines, mods, networks, permissions, recipes, registries,
    storage, world,
};

const STONE: &str = "minecraft:stone";
/// A UUID no player has.
const NOBODY: &str = "00000000-0000-0000-0000-000000000000";
const PLANKS: &str = "minecraft:oak_planks";
const STICK: &str = "minecraft:stick";
const AIR: &str = "minecraft:air";
/// Where nothing is loaded.
const FAR: BlockPos = BlockPos {
    x: 1_000_000,
    y: 5,
    z: 1_000_000,
};

/// Counts checks and stops at the first that fails.
struct Checks(i32);

impl Checks {
    fn is(&mut self, what: &str, ok: bool) -> Result<(), String> {
        self.0 += 1;
        if ok {
            Ok(())
        } else {
            Err(format!("failed: {what}"))
        }
    }

    fn same<T: PartialEq + std::fmt::Debug>(
        &mut self,
        what: &str,
        got: T,
        want: T,
    ) -> Result<(), String> {
        self.0 += 1;
        if got == want {
            Ok(())
        } else {
            Err(format!("failed: {what}: {got:?}, not {want:?}"))
        }
    }
}

fn up(pos: BlockPos, by: i32) -> BlockPos {
    BlockPos {
        y: pos.y + by,
        ..pos
    }
}

fn middle(pos: BlockPos) -> Vec3 {
    Vec3 {
        x: f64::from(pos.x) + 0.5,
        y: f64::from(pos.y),
        z: f64::from(pos.z) + 0.5,
    }
}

fn around(pos: Vec3, by: f64) -> (Vec3, Vec3) {
    let corner = |by: f64| Vec3 {
        x: pos.x + by,
        y: pos.y + by,
        z: pos.z + by,
    };
    (corner(-by), corner(by))
}

fn stack(item: &str, count: u32) -> ItemStack {
    ItemStack {
        item: item.into(),
        count,
        components: String::new(),
    }
}

fn blocks(c: &mut Checks, dim: &str, at: BlockPos) -> Result<(), String> {
    c.is("three dimensions", world::dimensions().len() == 3)?;
    c.is("time passes", world::game_time() > 0)?;
    c.is("the place is loaded", world::is_loaded(dim, at))?;
    c.is("far away is not loaded", !world::is_loaded(dim, FAR))?;
    c.is(
        "nothing to read there",
        world::get_block(dim, FAR).is_none(),
    )?;
    c.is(
        "nothing to set there",
        world::set_block(dim, FAR, STONE).is_err(),
    )?;
    world::set_block(dim, at, AIR)?;
    c.same("stone is set", world::set_block(dim, at, STONE)?, true)?;
    c.same(
        "stone is there",
        world::get_block(dim, at),
        Some(STONE.into()),
    )?;
    c.same(
        "stone again is no change",
        world::set_block(dim, at, STONE)?,
        false,
    )?;
    c.is(
        "unknown blocks are refused",
        world::set_block(dim, at, "no:block").is_err(),
    )?;
    const ORE: &str = "minecraft:redstone_ore";
    world::set_block(dim, at, &format!("{ORE}[lit=true]"))?;
    c.is("a random tick out of turn", world::random_tick(dim, at))?;
    c.same(
        "puts the ore out",
        world::get_block(dim, at),
        Some(format!("{ORE}[lit=false]")),
    )?;
    c.is(
        "none where nothing is loaded",
        !world::random_tick(dim, FAR),
    )?;
    world::set_block(dim, at, STONE)?;
    c.is(
        "no breaking for a player who is not there",
        world::break_as(NOBODY, at).is_none(),
    )?;
    c.is(
        "no structure on a flat world",
        world::structures_at(dim, at).is_empty(),
    )?;
    c.is(
        "and none starts there",
        world::structure_starts(dim, at.x >> 4, at.z >> 4).is_empty(),
    )?;
    c.same(
        "the stone stays",
        world::get_block(dim, at),
        Some(STONE.into()),
    )?;

    let change = |by: i32, block: &str| BlockChange {
        pos: up(at, by),
        block: block.into(),
    };
    world::set_blocks(dim, &[change(1, AIR), change(2, AIR), change(3, AIR)])?;
    let changes = [change(0, STONE), change(1, PLANKS), change(2, STONE)];
    c.same("two of three change", world::set_blocks(dim, &changes)?, 2)?;
    let area = world::get_blocks(dim, up(at, 2), at)?;
    let column: Vec<&str> = area
        .blocks
        .iter()
        .map(|&i| area.palette[usize::from(i)].as_str())
        .collect();
    c.same("the column reads back", column, vec![STONE, PLANKS, STONE])?;
    let wide = BlockPos {
        x: at.x + 1000,
        ..up(at, 100)
    };
    c.is(
        "huge boxes are refused",
        world::get_blocks(dim, at, wide).is_err(),
    )?;

    let down = world::raycast(dim, middle(up(at, 4)), middle(at), false);
    let hit = down.ok_or("failed: the ray meets the column")?;
    c.same(
        "the ray stops at the top",
        (hit.pos.y, hit.face),
        (at.y + 2, Direction::Up),
    )?;
    c.is("the ray names the block", hit.block == STONE)?;
    // A little flowing water over the column (API 0.4.122): only `raycast_fluids` stops at it.
    world::set_block(dim, up(at, 3), "minecraft:water[level=7]")?;
    let wet = world::raycast_fluids(dim, middle(up(at, 4)), middle(at));
    let wet = wet.ok_or("failed: the ray meets the water")?;
    c.same("the ray stops at flowing water", wet.pos.y, at.y + 3)?;
    let sources = world::raycast(dim, middle(up(at, 4)), middle(at), true);
    c.same("sources only", sources.map(|hit| hit.pos.y), Some(at.y + 2))?;
    // Against what things bump into (API 0.4.158): a shot goes through the water.
    let shot = world::raycast_solid(dim, middle(up(at, 4)), middle(at));
    let shot = shot.map(|hit| (hit.pos.y, hit.face));
    let top = Some((at.y + 2, Direction::Up));
    c.same("a shot stops at the top", shot, top)?;
    // The same for all shots of a tick in one call (API 0.4.244).
    let ways = [world::SweepWay {
        from: middle(up(at, 4)),
        to: middle(at),
    }];
    let swept = world::sweep(dim, &ways, 0.5);
    let shot = swept.first().and_then(|own| own.solid.as_ref());
    let shot = shot.map(|hit| (hit.pos.y, hit.face));
    c.same("all shots of a tick stop there", shot, top)?;
    let sturdy = |by: i32| world::is_sturdy(dim, up(at, by), Direction::Up);
    c.same("stone holds a torch", sturdy(2), Some(true))?;
    c.same("air holds none", sturdy(4), Some(false))?;
    c.is(
        "nobody knows far away",
        world::is_sturdy(dim, FAR, Direction::Up).is_none(),
    )?;
    c.is("nobody looks", entities::sight_of(NOBODY).is_none())?;
    c.is(
        "nobody throws",
        game::throw_item(NOBODY, &stack(STICK, 1)).is_err(),
    )?;
    c.is(
        "a game event goes out",
        world::game_event(dim, "minecraft:step", middle(up(at, 3)), None),
    )?;
    c.is(
        "an unknown one does not",
        !world::game_event(dim, "minecraft:no_such_event", middle(up(at, 3)), None),
    )?;
    world::set_block(dim, up(at, 3), AIR)?;
    // The loot of a block without breaking it, and breaking without loot (API 0.4.122).
    let pick = ItemStack {
        item: "minecraft:iron_pickaxe".into(),
        count: 1,
        components: String::new(),
    };
    c.is(
        "the loot of a block",
        world::block_loot(dim, at, &pick, None).is_some(),
    )?;
    c.is(
        "none where nothing is loaded",
        world::block_loot(dim, FAR, &pick, None).is_none(),
    )?;
    // One roll of a table at a place (API 0.4.244).
    let place = |pos: BlockPos| Vec3 {
        x: f64::from(pos.x) + 0.5,
        y: f64::from(pos.y) + 0.5,
        z: f64::from(pos.z) + 0.5,
    };
    let table = "selftest:two_sticks";
    let rolled = world::roll_loot(dim, place(at), table).unwrap_or_default();
    let sticks = |stack: &ItemStack| stack.item == STICK && stack.count == 2;
    c.is(
        "a table gives its sticks",
        rolled.len() == 1 && rolled.iter().all(sticks),
    )?;
    c.is(
        "no such table",
        world::roll_loot(dim, place(at), "selftest:none").is_none(),
    )?;
    c.is(
        "no loot far away",
        world::roll_loot(dim, place(FAR), table).is_none(),
    )?;
    // What a composter takes (API 0.4.244).
    let compost = items::compostables();
    let chance = |item: &str| compost.iter().find(|(id, _)| id == item).map(|(_, n)| *n);
    c.is(
        "cake is a layer",
        chance("minecraft:cake").is_none_or(|layers| layers == 1.0),
    )?;
    c.is("stone is no compost", chance("minecraft:stone").is_none())?;
    // The creative tabs of an item (API 0.4.244).
    let tabs = items::tabs_of("minecraft:redstone_torch");
    let tabs: Vec<&str> = tabs.iter().map(|tab| tab.title.as_str()).collect();
    c.same(
        "the tabs of a redstone torch",
        tabs,
        vec!["itemGroup.functional", "itemGroup.redstone"],
    )?;
    // The experience beside the loot (API 0.4.178): none in stone, another amount each time in ore.
    let experience = |pos| world::block_experience(dim, pos, &pick);
    c.same("stone gives no experience", experience(at), Some(0))?;
    c.is("nobody knows of any far away", experience(FAR).is_none())?;
    world::set_block(dim, up(at, 3), "minecraft:redstone_ore")?;
    let ore: Vec<_> = (0..20).filter_map(|_| experience(up(at, 3))).collect();
    let right = ore.len() == 20 && ore.iter().all(|amount| (1..=5).contains(amount));
    c.is("ore gives some, and stands after that", right)?;
    world::set_block(dim, up(at, 3), STONE)?;
    c.is("a block is removed", world::remove_block(dim, up(at, 3)))?;
    c.same(
        "air is left",
        world::get_block(dim, up(at, 3)).as_deref(),
        Some(AIR),
    )?;
    c.is("air is not removed", !world::remove_block(dim, up(at, 3)))?;
    // The places of parts on buses (API 0.4.129); no bus stands here, so there is nothing on it.
    let block = BlockRef {
        dimension: dim.into(),
        pos: at,
    };
    let place = machines::part_place(&block, Direction::North);
    c.is("a part has a place of its own", place.pos.y > at.y)?;
    let back = machines::part_of(&place).map(|(bus, side)| (bus.pos.x, bus.pos.y, bus.pos.z, side));
    c.same(
        "the place stands for its side of the bus",
        back,
        Some((at.x, at.y, at.z, Direction::North)),
    )?;
    c.is(
        "a block's place is no part",
        machines::part_of(&block).is_none(),
    )?;
    c.is(
        "no item of a part there either",
        machines::part_item(&place).is_none(),
    )?;
    c.is(
        "nobody watches for things there",
        !machines::watch_items(&block, None),
    )?;
    c.is(
        "no parts without a bus",
        machines::parts_at(&block).is_empty(),
    )?;
    let stick = ItemStack {
        item: STICK.into(),
        count: 1,
        components: String::new(),
    };
    c.is(
        "a stick is no part",
        !machines::put_part(&block, Direction::Up, &stick),
    )?;
    c.is(
        "nothing to take off",
        machines::take_part(&block, Direction::Up).is_none(),
    )?;
    // Shapes and light of parts (API 0.4.132), of no part here.
    c.is(
        "no light without a part",
        !machines::set_part_light(&place, 7),
    )?;
    let corner = |x: f64, y: f64, z: f64| Vec3 { x, y, z };
    let plate = (corner(0.0, 0.0, 15.0), corner(16.0, 16.0, 16.0));
    c.is(
        "no boxes without a part",
        machines::set_part_boxes(&place, &[plate]).is_err(),
    )?;
    c.is(
        "no boxes to bump into without a part",
        machines::set_part_collision(&place, &[plate]).is_err(),
    )?;
    c.is(
        "no looks without a part",
        !machines::set_part_looks(&place, &[1]),
    )?;
    c.is(
        "no screen without a part",
        machines::set_part_screen(&place, None).is_err(),
    )?;
    let height = world::height(dim, at.x, at.z, Heightmap::WorldSurface);
    c.is("the surface is above", height.is_some_and(|y| y > at.y + 2))?;
    c.is("there is a biome", world::biome(dim, at).is_some())?;
    c.is(
        "there is light",
        world::light(dim, up(at, 3)).is_some_and(|l| l.sky <= 15),
    )?;
    c.is("no light far away", world::light(dim, FAR).is_none())?;

    c.is("a block breaks", world::break_block(dim, up(at, 2), false))?;
    c.is("air does not", !world::break_block(dim, up(at, 2), false))?;
    // An explosion of a mod (API 0.4.131) breaks the blocks it names, and the planks under them stay.
    // Glass drops nothing, and five blocks up the blast hurts nobody who runs the test.
    world::set_block(dim, up(at, 5), "minecraft:glass")?;
    world::set_block(dim, up(at, 4), PLANKS)?;
    let blast = world::Blast {
        dimension: dim.into(),
        center: middle(up(at, 5)),
        power: 0.5,
        fire: false,
        interaction: world::BlastBlocks::Tnt,
        source: None,
        blocks: Some(vec![up(at, 5)]),
    };
    world::explode_quietly(&blast)?;
    c.same(
        "a blast breaks the block it names",
        world::get_block(dim, up(at, 5)).as_deref(),
        Some(AIR),
    )?;
    c.same(
        "and no other",
        world::get_block(dim, up(at, 4)).as_deref(),
        Some(PLANKS),
    )?;
    world::set_block(dim, up(at, 4), AIR)?;
    let strong = world::Blast {
        power: 200.0,
        ..blast.clone()
    };
    c.is("no power past 128", world::explode(&strong).is_err())?;
    let far = world::Blast {
        center: middle(FAR),
        ..blast
    };
    c.is(
        "no blast where nothing is loaded",
        world::explode(&far).is_err(),
    )?;
    // Workstations from the code (API 0.4.135): air cuts into nothing, sticks smith into nothing,
    // and nobody crafts for a player who is not there.
    let air = ItemStack {
        item: AIR.into(),
        count: 0,
        components: String::new(),
    };
    let stick = ItemStack {
        item: STICK.into(),
        count: 1,
        components: String::new(),
    };
    c.is("air has no cuts", recipes::cuts(&air).is_empty())?;
    c.is(
        "sticks smith into nothing",
        recipes::smith(&stick, &stick, &stick).is_none(),
    )?;
    // One recipe by its id (API 0.4.151) keeps to its own kind of workstation.
    let three = [stick.clone(), stick.clone(), stick.clone()];
    c.is(
        "sticks are not smithed by the recipe for sticks",
        recipes::craft_by(STICK, &three).is_none(),
    )?;
    let made = game::CraftedByPlayer {
        recipe: None,
        result: stick.clone(),
        ingredients: Vec::new(),
    };
    c.is("nobody crafts for nobody", !game::crafted_by(NOBODY, &made))?;
    // Swaps of boxes (API 0.4.142): boxes of other sizes, too long ones and ones that meet are
    // refused at once.
    let block_box = |dx: i32, size: i32| world::BlockBox {
        dimension: dim.into(),
        min: BlockPos { x: at.x + dx, ..at },
        size: BlockPos {
            x: size,
            y: 1,
            z: size,
        },
    };
    c.is(
        "boxes of other sizes do not swap",
        world::swap(&block_box(10, 2), &block_box(20, 3), None).is_err(),
    )?;
    c.is(
        "too long boxes do not swap",
        world::swap(&block_box(10, 129), &block_box(400, 129), None).is_err(),
    )?;
    c.is(
        "boxes that meet do not swap",
        world::swap(&block_box(10, 3), &block_box(11, 3), None).is_err(),
    )?;
    let mut rules = world::SwapRules {
        keep: None,
        blank: None,
        wall: Some("selftest:nothing".into()),
    };
    c.is(
        "nobody builds walls of unknown blocks",
        world::swap_with(&block_box(10, 2), &block_box(20, 2), &rules).is_err(),
    )?;
    rules.wall = Some("minecraft:stone".into());
    let mut bottom = block_box(20, 2);
    bottom.min.y = world::bounds(dim).ok_or("no bounds")?.min_y;
    c.is(
        "no wall reaches out of the world",
        world::swap_with(&block_box(10, 2), &bottom, &rules).is_err(),
    )?;

    world::play_sound(
        dim,
        middle(at),
        "minecraft:entity.generic.eat",
        "block",
        1.0,
        1.0,
    );
    // Particles seen from afar (API 0.4.176).
    let far = |distance: f32| {
        let still = Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        world::spawn_particles_far(dim, middle(at), "minecraft:flame", still, 0.0, 1, distance)
    };
    // The rules of a spawner (API 0.4.177).
    c.is(
        "a spawner's rules are asked",
        world::may_spawn(dim, middle(at), "minecraft:pig").is_ok()
            && world::may_spawn(dim, middle(at), "selftest:nothing").is_err(),
    )?;
    c.is(
        "particles are seen from 1 to 512 blocks",
        far(256.0).is_ok() && far(600.0).is_err() && far(f32::NAN).is_err(),
    )?;

    storage::block_set(dim, at, "here", dim.as_bytes());
    let other = if dim == "minecraft:the_end" {
        "minecraft:overworld"
    } else {
        "minecraft:the_end"
    };
    c.same(
        "block storage",
        storage::block_get(dim, at, "here"),
        Some(dim.into()),
    )?;
    c.is(
        "by dimension",
        storage::block_get(other, at, "here").is_none(),
    )?;
    storage::block_remove(dim, at, "here");
    Ok(())
}

/// What a mob does with the things it holds, and land that becomes another biome (API 0.4.166).
fn hands(c: &mut Checks, dim: &str, at: BlockPos) -> Result<(), String> {
    let spot = up(at, 5);
    let there = || world::get_block(dim, spot);
    world::set_block(dim, spot, STONE)?;
    let pick = stack("minecraft:iron_pickaxe", 1);
    c.is("it cracks", world::set_cracks(dim, spot, Some(5)))?;
    c.is(
        "not further than 9",
        !world::set_cracks(dim, spot, Some(10)),
    )?;
    c.is("and is whole again", world::set_cracks(dim, spot, None))?;
    let dug = world::dig_with(dim, spot, &pick)?.ok_or("stone did not break")?;
    c.same("the block is gone", there().as_deref(), Some(AIR))?;
    c.same("the pickaxe is there", &dug.tool.item, &pick.item)?;
    c.is("it is worn", dug.tool.components != pick.components)?;
    let again = world::dig_with(dim, spot, &pick)?;
    c.is("nothing breaks air", again.is_none())?;
    if dim != "minecraft:the_nether" {
        let full = stack("minecraft:water_bucket", 1);
        let poured = world::use_item(dim, spot, Direction::Up, &full)?.ok_or("no water")?;
        c.same("it is empty", poured.item.as_str(), "minecraft:bucket")?;
        let back = world::use_item(dim, spot, Direction::Up, &poured)?;
        c.same("and full again", back.map(|s| s.item), Some(full.item))?;
        c.same("the water is gone", there().as_deref(), Some(AIR))?;
    }
    let nothing = stack("mods:nothing", 1);
    let refused = world::use_item(dim, spot, Direction::Up, &nothing);
    c.is("an item nobody knows", refused.is_err())?;

    let pig = entities::spawn(dim, "minecraft:pig", middle(spot), "{NoAI:1b}")?;
    let fed = entities::use_item(&pig.uuid, &stack("minecraft:carrot", 3))?;
    c.same("a pig eats a carrot", fed.map(|s| s.count), Some(2))?;
    let stone = entities::use_item(&pig.uuid, &stack(STONE, 1))?;
    c.is("but no stone", stone.is_none())?;
    c.is("it goes", entities::remove(&pig.uuid))?;

    let was = world::biome(dim, spot).ok_or("no biome")?;
    let (desert, forest) = ("minecraft:desert", "minecraft:forest");
    let set = |biome: &str, only: &[String]| world::set_biome(dim, spot, spot, biome, only);
    set(desert, &[])?;
    c.same("a desert", world::biome(dim, spot).as_deref(), Some(desert))?;
    // Where the world has a generator it says what was there.
    let generated = world::generated_biome(dim, spot);
    c.is(
        "the generator's biome stays",
        generated.is_none_or(|generated| generated == was),
    )?;
    c.is(
        "no generator there",
        world::generated_biome("mods:nowhere", spot).is_none(),
    )?;
    let made = |dim| world::generated_height(dim, spot.x, spot.z, world::Heightmap::WorldSurface);
    c.is("no ground there", made("mods:nowhere").is_none())?;
    c.is(
        "the generator's ground is that of the generator's biome",
        made(dim).is_some() == world::generated_biome(dim, spot).is_some(),
    )?;
    c.same("one seed", world::seed(), world::seed())?;
    let other = set(forest, &[forest.to_owned()])?;
    c.same("another biome is not there", other, 0)?;
    c.same("one cell", set(forest, &[desert.to_owned()])?, 1)?;
    c.is("a biome nobody knows", set("mods:nothing", &[]).is_err())?;
    set(&was, &[])?;
    c.same("as it was", world::biome(dim, spot), Some(was))
}

/// What machines do in the world with nobody behind them (API 0.4.149): a block, a source of water and
/// things that lie there.
fn alone(c: &mut Checks, dim: &str, at: BlockPos) -> Result<(), String> {
    let spot = up(at, 3);
    let there = || world::get_block(dim, spot);
    let stone = stack(STONE, 1);
    let place = |simulate| world::place_item(dim, spot, Direction::Down, &stone, simulate);
    c.same("a block would go there", place(true)?, true)?;
    c.same("it does not stand yet", there().as_deref(), Some(AIR))?;
    c.same("a block without a player", place(false)?, true)?;
    c.same("it stands", there().as_deref(), Some(STONE))?;
    c.same("no other one goes there", place(true)?, false)?;
    // API 0.4.244: a lever on it turns as whoever is not there looks.
    let above = BlockPos {
        y: spot.y + 1,
        ..spot
    };
    let look = |yaw| world::PlacingLook {
        face: Direction::Up,
        point: Vec3 {
            x: 0.5,
            y: 0.5,
            z: 0.5,
        },
        yaw,
        pitch: 90.0,
    };
    let was = world::get_block(dim, above).unwrap_or_default();
    world::set_block(dim, above, AIR)?;
    let lever = stack("minecraft:lever", 1);
    let puts = |yaw, simulate| world::place_item_looking(dim, above, look(yaw), &lever, simulate);
    c.same("a lever would go there", puts(270.0, true)?, true)?;
    c.same("a lever for one who looks", puts(270.0, false)?, true)?;
    c.same(
        "it goes their way",
        world::get_block(dim, above).as_deref(),
        Some("minecraft:lever[face=floor,facing=east,powered=false]"),
    )?;
    c.is("no look at all", puts(f32::NAN, true).is_err())?;
    world::set_block(dim, above, &was)?;
    let nothing = stack("mods:nothing", 1);
    c.is(
        "an item nobody knows",
        world::place_item(dim, spot, Direction::Down, &nothing, true).is_err(),
    )?;
    let water = "minecraft:water";
    let pour = |simulate| world::put_source(dim, spot, water, simulate);
    c.same("stone takes no water", pour(true)?, Poured::Refused)?;
    c.is(
        "a fluid nobody knows",
        world::put_source(dim, spot, "mods:nothing", true).is_err(),
    )?;
    world::set_block(dim, spot, AIR)?;
    let take = |simulate| world::take_source(dim, spot, simulate);
    c.same("no source in the air", take(true), None)?;
    let poured = pour(false)?;
    c.is("water goes there", poured != Poured::Refused)?;
    // In the Nether it steams away.
    if poured == Poured::Stands {
        c.same("a source", take(true), Some(water.into()))?;
        c.same("it comes out", take(false), Some(water.into()))?;
    }
    c.same("nothing is left", take(true), None)?;

    world::drop_item(dim, middle(spot), &stack(STICK, 5))?;
    let (low, high) = around(middle(spot), 0.5);
    let found = entities::in_box(dim, low, high, &["minecraft:item".into()]);
    let thing = found.first().ok_or("failed: sticks lie there")?;
    let take = |count, simulate| {
        let taken = entities::take_item(&thing.uuid, count, simulate);
        taken.map(|stack| (stack.item, stack.count))
    };
    let sticks = |count| Some((STICK.to_owned(), count));
    c.same("a look at them", take(3, true), sticks(3))?;
    c.same("three of them", take(3, false), sticks(3))?;
    c.same("the others", take(9, false), sticks(2))?;
    c.same("none are left", take(1, true), None)
}

/// What items, blocks and dimensions are wherever they stand (API 0.4.109). Only what the game's
/// catalog knows without its data, so that the server's tests can check it too.
fn facts(c: &mut Checks, dim: &str, at: BlockPos) -> Result<(), String> {
    let stick = items::info(STICK).ok_or("failed: a stick has facts")?;
    c.is("sticks stack", stick.max_stack_size > 1)?;
    c.same(
        "milk leaves a bucket",
        items::info("minecraft:milk_bucket").and_then(|i| i.remainder),
        Some("minecraft:bucket".into()),
    )?;
    c.is("an unknown item", items::info("mods:nothing").is_none())?;
    let obsidian = world::block_info("minecraft:obsidian").ok_or("failed: obsidian has facts")?;
    c.same("obsidian is hard", obsidian.hardness, 50.0)?;
    let torch = world::block_info("minecraft:wall_torch[facing=east]")
        .ok_or("failed: a torch has facts")?;
    c.same("a torch shines", torch.light, 14)?;
    c.is(
        "its properties",
        torch.properties.contains(&("facing".into(), "east".into())),
    )?;
    c.is(
        "a chest has data",
        world::block_info("minecraft:chest").is_some_and(|b| b.has_data),
    )?;
    c.is(
        "air gives way",
        world::block_info(AIR).is_some_and(|b| b.replaceable && !b.has_data),
    )?;
    c.is(
        "an unknown block",
        world::block_info("mods:nothing").is_none(),
    )?;
    // API 0.4.146.
    let torch = world::block_properties("minecraft:wall_torch");
    c.same("a wall torch has a facing", torch.len(), 1)?;
    c.same("of four", torch[0].1.len(), 4)?;
    c.is("stone has none", world::block_properties(STONE).is_empty())?;
    let sounds = world::sounds_of(STONE).ok_or("failed: stone has sounds")?;
    let placed = "minecraft:block.stone.place";
    c.same("stone sounds like stone", sounds.placed.as_str(), placed)?;
    c.is(
        "nothing has none",
        world::sounds_of("mods:nothing").is_none(),
    )?;
    let bounds = world::bounds(dim).ok_or("failed: the dimension has bounds")?;
    let top = bounds.min_y + i32::try_from(bounds.height).unwrap_or(0);
    c.is("the place is inside", bounds.min_y <= at.y && at.y < top)?;
    c.is("nobody may build", !world::may_build(NOBODY, dim, at))?;
    Ok(())
}

fn containers(c: &mut Checks, dim: &str, at: BlockPos) -> Result<(), String> {
    world::set_block(dim, at, AIR)?;
    let place = BlockRef {
        dimension: dim.into(),
        pos: at,
    };
    let chest = Owner::Block(place.clone());
    c.is("air holds nothing", inventory::size(&place).is_none())?;
    world::set_block(dim, at, "minecraft:chest[facing=east]")?;
    c.same("a chest has 27 slots", inventory::size(&place), Some(27))?;
    c.is("it is empty", inventory::contents(&chest).is_empty())?;
    c.is(
        "a slot takes sticks",
        inventory::set(&chest, 3, &stack(STICK, 5))?,
    )?;
    let held = inventory::get(&chest, 3).ok_or("failed: slot 3 is there")?;
    c.same(
        "it holds them",
        (held.item.as_str(), held.count),
        (STICK, 5),
    )?;
    c.is("no slot 27", inventory::get(&chest, 27).is_none())?;
    c.is(
        "65 are too many",
        inventory::set(&chest, 4, &stack(STICK, 65)).is_err(),
    )?;
    c.is(
        "unknown items too",
        inventory::set(&chest, 4, &stack("no:item", 1)).is_err(),
    )?;
    c.same(
        "70 more fit",
        inventory::insert(&chest, &stack(STICK, 70))?,
        0,
    )?;
    c.same("75 come out", inventory::take(&chest, STICK, 100), 75)?;
    c.same(
        "planks fit",
        inventory::insert(&chest, &stack(PLANKS, 10))?,
        0,
    )?;
    c.same(
        "a tag takes planks",
        inventory::take(&chest, "#minecraft:planks", 4),
        4,
    )?;
    let id = world::block_data(dim, at, "Items[0].id");
    c.same("the chest's data", id, Some(format!("\"{PLANKS}\"")))?;
    world::merge_block_data(dim, at, "{CustomName:\"Box\"}")?;
    let name = world::block_data(dim, at, "CustomName");
    c.is("data merges", name.is_some_and(|n| n.contains("Box")))?;
    let wand = ItemStack {
        components: "{\"minecraft:custom_name\":\"Wand\"}".into(),
        ..stack(STICK, 1)
    };
    inventory::set(&chest, 8, &wand)?;
    let held = inventory::get(&chest, 8).ok_or("failed: slot 8 is there")?;
    c.is("components stay", held.components.contains("Wand"))?;
    // What the mod wrote as the engine writes it (API 0.4.149).
    let written = items::canonical(&wand).map(|wand| (wand.components, wand.count));
    let wanted = Some((held.components.clone(), 1));
    c.same("components in the engine's words", written, wanted)?;
    let other = ItemStack {
        components: "{\"mods:nothing\":1}".into(),
        ..wand.clone()
    };
    c.is(
        "a component nobody knows",
        items::canonical(&other).is_none(),
    )?;
    // Things wear (API 0.4.158).
    inventory::set(&chest, 9, &stack("minecraft:iron_pickaxe", 1))?;
    c.same("a pickaxe wears", items::wear(&chest, 9, 5), Some(false))?;
    let worn = inventory::get(&chest, 9).ok_or("failed: slot 9 is there")?;
    c.is("it is worn", worn.components.contains("minecraft:damage"))?;
    c.same("it mends by two", items::mend(&chest, 9, 2), Some(2))?;
    c.same("and by what is left", items::mend(&chest, 9, 9), Some(3))?;
    c.same("a stick never mends", items::mend(&chest, 8, 1), None)?;
    c.same("it breaks", items::wear(&chest, 9, 10_000), Some(true))?;
    c.same("there is none to wear", items::wear(&chest, 9, 1), None)?;
    c.same("a stick never wears", items::wear(&chest, 8, 1), None)?;
    // Through a face, as hoppers reach containers (API 0.4.111).
    let top = BlockFace {
        block: place.clone(),
        face: Direction::Up,
    };
    let before = inventory::changes(&place).ok_or("failed: the chest has a number")?;
    // The same without a look at the slots (API 0.4.147).
    let cheap = inventory::revision(&place).ok_or("failed: the chest has a revision")?;
    let seen = inventory::slots_at(&top).map(|slots| slots.len());
    c.same("a hopper reaches all 27 slots", seen, Some(27))?;
    let tried = inventory::insert_at(&top, &stack(STICK, 5), true)?;
    c.same("trying fits five", tried, 5)?;
    c.same(
        "and changes nothing",
        (inventory::changes(&place), inventory::revision(&place)),
        (Some(before), Some(cheap)),
    )?;
    c.same(
        "five go in from above",
        inventory::insert_at(&top, &stack(STICK, 5), false)?,
        5,
    )?;
    c.is(
        "the number is another",
        inventory::changes(&place).is_some_and(|now| now != before)
            && inventory::revision(&place).is_some_and(|now| now != cheap),
    )?;
    let plain = inventory::take_at(&top, &stack(STICK, 1), 9, false)?;
    c.same("a plain stick is no wand", plain.count, 5)?;
    // Every item once, however many slots hold it (API 0.4.148).
    let all = inventory::contents_at(&top, false).ok_or("failed: the chest has contents")?;
    let wands = all
        .iter()
        .filter(|s| s.item == held.item && s.components == held.components);
    c.same("the wand is there once", wands.count(), 1)?;
    let wand_out = inventory::take_at(&top, &wand, 1, true)?;
    c.same("the wand would come as it is", wand_out.count, 1)?;
    let oven = BlockRef {
        dimension: dim.into(),
        pos: up(at, 1),
    };
    world::set_block(dim, oven.pos, "minecraft:furnace[facing=north]")?;
    let face = |face| BlockFace {
        block: oven.clone(),
        face,
    };
    let reached = |face| -> Vec<i32> {
        let slots = inventory::slots_at(&BlockFace {
            block: oven.clone(),
            face,
        });
        slots.unwrap_or_default().iter().map(|s| s.index).collect()
    };
    c.same(
        "a furnace by its faces",
        (
            reached(Direction::Up),
            reached(Direction::West),
            reached(Direction::Down),
        ),
        (vec![0], vec![1], vec![2, 1]),
    )?;
    c.same(
        "what to smelt goes in on top",
        inventory::insert_at(&face(Direction::Up), &stack(PLANKS, 3), false)?,
        3,
    )?;
    world::set_block(dim, oven.pos, AIR)?;
    // Tanks through a side, as a pipe for fluids reaches them (API 0.4.112).
    world::set_block(dim, oven.pos, "minecraft:water_cauldron[level=3]")?;
    let top = face(Direction::Up);
    let held = networks::tanks_at(&top).map(|tanks| {
        let first = tanks.first().cloned();
        first.map(|t| (t.fluid.unwrap_or_default(), t.amount, t.capacity))
    });
    c.same(
        "a full cauldron holds a bucket",
        held,
        Some(Some(("minecraft:water".to_string(), 1000, 1000))),
    )?;
    c.same(
        "a layer would come out",
        networks::draw_at(&top, "minecraft:water", 500, true)?,
        334,
    )?;
    c.same(
        "lava does not go into water",
        networks::pour_at(&top, "minecraft:lava", 1000, false)?,
        0,
    )?;
    c.same(
        "a layer comes out",
        networks::draw_at(&top, "minecraft:water", 500, false)?,
        334,
    )?;
    let left = networks::tanks_at(&top).and_then(|t| t.first().map(|t| t.amount));
    c.same("two layers are left", left, Some(666))?;
    c.is(
        "a fluid nobody declared is refused",
        networks::pour_at(&top, "selftest:nothing", 1, true).is_err(),
    )?;
    // Energy has calls of its own (API 0.4.176).
    c.is(
        "a cauldron has no energy, and fluids are no energy",
        networks::stores_at(&top, "energy").is_none()
            && networks::stores_at(&top, "fluid").is_none()
            && networks::feed_at(&top, "energy", 5, true).is_err()
            && networks::drain_at(&top, "fluid", 5, true).is_err(),
    )?;
    world::set_block(dim, oven.pos, AIR)?;
    c.is("air holds no tank", networks::tanks_at(&top).is_none())?;
    c.same(
        "slots have names",
        inventory::slot_index("armor.head"),
        Some(103),
    )?;

    c.is("the chest breaks", world::break_block(dim, at, true))?;
    let (min, max) = around(middle(at), 2.0);
    let kinds = ["minecraft:item".to_owned()];
    let dropped = entities::in_box(dim, min, max, &kinds);
    c.is("its contents drop", dropped.len() >= 2)?;
    for item in dropped {
        c.is("items go away", entities::remove(&item.uuid))?;
    }
    c.is(
        "all of them",
        entities::in_box(dim, min, max, &kinds).is_empty(),
    )
}

fn recipe_files(c: &mut Checks, dim: &str, at: BlockPos) -> Result<(), String> {
    let shaped = "minecraft:crafting_shaped";
    let recipe = recipes::get(STICK).ok_or("failed: sticks have a recipe")?;
    c.same("its type", recipe.kind.as_str(), shaped)?;
    c.is("the whole file", recipe.json.contains("\"pattern\""))?;
    let all = recipes::of_kind(shaped);
    c.is("it is in its type", all.iter().any(|r| r.id == STICK))?;
    c.is("no other file", recipes::get("no:recipe").is_none())?;
    c.is(
        "patterns are for craft",
        recipes::find(shaped, &[stack(PLANKS, 9)]).is_none(),
    )?;
    let (some, none) = (stack(PLANKS, 1), stack(AIR, 0));
    let grid = [none.clone(), some.clone(), none, some];
    let made = recipes::craft(2, 2, &grid).ok_or("failed: planks make sticks")?;
    c.same(
        "four of them",
        (made.recipe.as_str(), made.result.item.as_str()),
        (STICK, STICK),
    )?;
    c.same("count", made.result.count, 4)?;
    c.same("a slot each", made.remainders.len(), 4)?;
    c.is("a wrong grid", recipes::craft(3, 3, &grid).is_none())?;
    let mut table = vec![stack(AIR, 0); 9];
    table[4] = stack(PLANKS, 1);
    table[7] = stack(PLANKS, 1);
    let made = recipes::craft_by(STICK, &table).ok_or("failed: sticks by their recipe")?;
    c.same(
        "the same four",
        (made.result.item.as_str(), made.result.count),
        (STICK, 4),
    )?;
    c.same("a slot each of the table", made.remainders.len(), 9)?;
    table[0] = stack(STONE, 1);
    c.is(
        "stone does not belong there",
        recipes::craft_by(STICK, &table).is_none(),
    )?;
    let needs = recipes::needs_of(STICK).ok_or("failed: sticks need something")?;
    c.same("two ingredients", needs.ingredients.len(), 2)?;
    c.is(
        "any planks",
        (needs.ingredients.iter()).all(|items| items.iter().any(|item| item == PLANKS)),
    )?;
    c.is("components do not matter", needs.items_only)?;
    c.is("nobody knows it", recipes::needs_of("no:recipe").is_none())?;
    let place = BlockRef {
        dimension: dim.into(),
        pos: at,
    };
    c.is("no machine here", machines::get(&place).is_none())?;
    c.is("nor one to wake", !machines::wake(&place, 1))?;
    // Changes outside a turn leave out what is no machine (API 0.4.113).
    let quiet = machines::ValueChange {
        block: place.clone(),
        index: 0,
        value: 1,
    };
    c.same("no value to write", machines::put_values(&[quiet]), 0)?;
    c.is(
        "no slots to fill",
        machines::put_slots(&place, &[]).is_err(),
    )?;
    c.same(
        "no block to light",
        machines::set_states(&[(place.clone(), "lit=true".into())]),
        Ok(0),
    )
}

/// The calls about mobs, with a pig.
fn minds(c: &mut Checks, id: &str) -> Result<(), String> {
    let pig = mobs::get(id).ok_or("failed: the pig is a mob")?;
    c.same("its full health", pig.max_health, 10.0)?;
    c.is("no target", pig.target.is_none() && !pig.walking)?;
    let loaded = mobs::loaded("minecraft:pig");
    c.is("among the loaded", loaded.iter().any(|m| m.uuid == id))?;
    c.is("a variable", mobs::set_variable(id, "mood", 0.5))?;
    c.same("it stays", mobs::variable(id, "mood"), Some(0.5))?;
    c.is("no such name", !mobs::set_variable(id, "No Name", 1.0))?;
    c.is("no such number", !mobs::set_variable(id, "mood", f32::NAN))?;
    c.is("an animation", mobs::play(id, "wag"))?;
    c.is("it ends", mobs::stop_playing(id, "wag"))?;
    c.is("once", !mobs::stop_playing(id, "wag"))?;
    mobs::set_data(id, "note", b"oink")?;
    c.same("data", mobs::get_data(id, "note"), Some(b"oink".to_vec()))?;
    let huge = vec![0; 70_000];
    c.is("not too much", mobs::set_data(id, "note", &huge).is_err())?;
    c.is("data goes", mobs::remove_data(id, "note"))?;
    c.is("all of it", mobs::get_data(id, "note").is_none())?;
    let bar = |color, progress| mobs::BossBar {
        color,
        notches: 0,
        darken_sky: false,
        boss_music: false,
        fog: false,
        progress,
    };
    c.is("a boss bar", mobs::set_boss_bar(id, Some(bar(3, None))))?;
    c.same(
        "it is there",
        mobs::boss_bar_of(id).map(|b| b.color),
        Some(3),
    )?;
    c.is(
        "no such colour",
        !mobs::set_boss_bar(id, Some(bar(9, None))),
    )?;
    c.is(
        "nor progress",
        !mobs::set_boss_bar(id, Some(bar(3, Some(2.0)))),
    )?;
    c.is("nobody's bar", !mobs::set_boss_bar("nobody", None))?;
    c.is("it goes", mobs::set_boss_bar(id, None))?;
    c.is("and is gone", mobs::boss_bar_of(id).is_none())?;
    let ways = mobs::DragonWays {
        bite: 4.0,
        wings: 0.0,
        throws: true,
        smashes: false,
    };
    c.is("a pig is no dragon", !mobs::set_dragon_ways(id, ways))?;
    // API 0.4.187: a pig of the game has no parts.
    c.is("a pig has no parts", !mobs::set_part(id, "head", None))?;
    c.is("nor boxes of them", mobs::part_boxes(id).is_empty())?;
    c.is("nor a part struck", mobs::hit_part(id).is_none())?;
    let goals = mobs::goals(id);
    let panic = goals.iter().find(|g| g.name == "panic");
    c.is(
        "its goals by name",
        panic.is_some_and(|g| g.place == "goals" && !g.removed && !g.running),
    )?;
    c.is("nobody's goals", mobs::goals("nobody").is_empty())?;
    c.is("a goal taken away", mobs::remove_goal(id, "panic", true))?;
    let removed = |name: &str| mobs::goals(id).iter().any(|g| g.name == name && g.removed);
    c.is("it shows", removed("panic"))?;
    c.is("not a name", !mobs::remove_goal(id, "Panic Goal", true))?;
    c.is(
        "given back",
        mobs::remove_goal(id, "panic", false) && !removed("panic"),
    )?;
    c.is("goals off", mobs::set_goals(id, false))?;
    c.is("and on", mobs::set_goals(id, true))?;
    c.is("not its own target", !mobs::set_target(id, Some(id)))?;
    c.is("nobody's mind", mobs::get("nobody").is_none())
}

/// The scores of its own criterion (API 0.4.229): `/scoreboard` makes the objective, and only this mod
/// changes what it shows.
fn scores(c: &mut Checks, uuid: &str) -> Result<(), String> {
    let run = |command: &str| game::run_command(command, None);
    c.same("nobody counts it", game::set_criterion(uuid, "runs", 3)?, 0)?;
    let add = "scoreboard objectives add selftest_runs selftest:runs";
    c.is("an objective of a criterion of a mod", run(add).success)?;
    c.same("one counts it", game::set_criterion(uuid, "runs", 3)?, 1)?;
    let more = game::add_to_criterion(uuid, "selftest:runs", 2)?;
    c.same("by its whole name", more, 1)?;
    let get = format!("scoreboard players get {uuid} selftest_runs");
    c.same("the score", run(&get).value, 5)?;
    let set = format!("scoreboard players set {uuid} selftest_runs 1");
    c.is("commands do not change it", !run(&set).success)?;
    for other in ["steps", "health", "minecraft:trigger", "other:runs"] {
        c.is(other, game::set_criterion(uuid, other, 1).is_err())?;
    }
    let nobody = game::set_criterion("nobody", "runs", 1);
    c.is("a score of nobody", nobody.is_err())?;
    let remove = "scoreboard objectives remove selftest_runs";
    c.is("the objective goes", run(remove).success)
}

fn creatures(c: &mut Checks, dim: &str, at: BlockPos) -> Result<(), String> {
    let place = middle(at);
    let data = "{NoAI:1b,NoGravity:1b,Tags:[\"selftest\"]}";
    let pig = entities::spawn(dim, "minecraft:pig", place, data)?;
    let id = pig.uuid.as_str();
    c.same("a pig comes", pig.kind.as_str(), "minecraft:pig")?;
    c.same("where it should", pig.dimension.as_str(), dim)?;
    c.same("with its health", pig.health, Some(10.0))?;
    c.is("it can be found", entities::get(id).is_some())?;
    let (min, max) = around(place, 1.5);
    let near = |kind: &str| {
        let found = entities::in_box(dim, min, max, &[kind.to_owned()]);
        found.iter().any(|e| e.uuid == id)
    };
    c.is("by its kind", near("minecraft:pig"))?;
    c.is("by no other", !near("minecraft:zombie"))?;
    let facts = |kind: &str| entities::facts_of(kind).map(|f| (f.category, f.enemy, f.animal));
    c.same(
        "what a pig is",
        facts("minecraft:pig"),
        Some(("creature".into(), false, true)),
    )?;
    c.same(
        "and a zombie",
        facts("minecraft:zombie"),
        Some(("monster".into(), true, false)),
    )?;
    c.same("and nobody", facts("mods:nobody"), None)?;
    c.is("its tag", entities::has_tag(id, "selftest"))?;
    c.is(
        "a new tag",
        entities::add_tag(id, "more") && entities::has_tag(id, "more"),
    )?;
    c.is(
        "and away",
        entities::remove_tag(id, "more") && !entities::has_tag(id, "more"),
    )?;
    minds(c, id)?;
    scores(c, id)?;
    entities::merge_data(id, "{Health:4.0f}")?;
    c.same(
        "its data",
        entities::data(id, "Health"),
        Some("4.0f".into()),
    )?;
    entities::set_health(id, 7.0)?;
    c.same(
        "health set",
        entities::get(id).and_then(|e| e.health),
        Some(7.0),
    )?;
    entities::set_health(id, 100.0)?;
    c.same(
        "to the most",
        entities::get(id).and_then(|e| e.health),
        Some(10.0),
    )?;
    c.is("not to death", entities::set_health(id, 0.0).is_err())?;
    entities::set_air(id, 50)?;
    c.same("air set", entities::data(id, "Air"), Some("50s".into()))?;
    entities::set_fire(id, 100)?;
    c.same("on fire", entities::data(id, "Fire"), Some("100s".into()))?;
    entities::set_fire(id, 40)?;
    c.same(
        "a longer fire stays",
        entities::data(id, "Fire"),
        Some("100s".into()),
    )?;
    entities::set_fire(id, 0)?;
    c.same("put out", entities::data(id, "Fire"), Some("0s".into()))?;
    c.is("nobody burns", entities::set_fire("nobody", 5).is_err())?;
    c.same("it has not fallen", entities::fall_distance(id), Some(0.0))?;
    c.is("now it has", entities::set_fall_distance(id, 1.5))?;
    c.same("by so much", entities::fall_distance(id), Some(1.5))?;
    c.is("never below 0", !entities::set_fall_distance(id, -4.0))?;
    c.is("it lands", entities::set_fall_distance(id, 0.0))?;
    c.same("it stands", entities::fall_distance(id), Some(0.0))?;
    c.same("nobody falls", entities::fall_distance("nobody"), None)?;
    let boxes = entities::boxes(&[id.to_owned(), "nobody".to_owned()]);
    let (low, high) = boxes
        .first()
        .cloned()
        .flatten()
        .ok_or("failed: the pig has a box")?;
    c.is("a pig is 0.9 high", (high.y - low.y - 0.9).abs() < 1e-6)?;
    c.same(
        "nobody has none",
        boxes.get(1).cloned().flatten().is_none(),
        true,
    )?;
    c.is(
        "not of nobody",
        entities::set_health("nobody", 5.0).is_err(),
    )?;
    entities::merge_data(id, "{Health:4.0f}")?;

    let health = "minecraft:max_health";
    let found = entities::attribute(id, health).ok_or("failed: pigs have a max health")?;
    c.same("the base", found.base, 10.0)?;
    c.is("a new base", entities::set_attribute_base(id, health, 30.0))?;
    let add = || {
        let operation = ModifierOperation::AddValue;
        entities::add_attribute_modifier(id, health, "selftest:more", 5.0, operation)
    };
    c.is("a modifier", add())?;
    c.is("not twice", !add())?;
    c.same(
        "both count",
        entities::attribute(id, health).map(|a| a.value),
        Some(35.0),
    )?;
    let gone = entities::remove_attribute_modifier(id, health, "selftest:more");
    c.is("the modifier goes", gone)?;
    c.is(
        "an effect",
        entities::add_effect(id, "minecraft:speed", 200, 1, false),
    )?;
    c.is(
        "goes too",
        entities::remove_effect(id, Some("minecraft:speed")),
    )?;
    c.is(
        "once",
        !entities::remove_effect(id, Some("minecraft:speed")),
    )?;

    c.is(
        "unknown damage",
        entities::damage(id, 1.0, "no:damage", None).is_err(),
    )?;
    c.is(
        "a hit lands",
        entities::damage(id, 1.0, "minecraft:generic", None)?,
    )?;
    c.is(
        "it hurts",
        entities::get(id).is_some_and(|e| e.health < Some(4.0)),
    )?;
    let still = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    c.is("a push", entities::set_velocity(id, still))?;
    let there = middle(up(at, 1));
    c.is("a move", entities::teleport(id, dim, there, None))?;
    c.is(
        "it moved",
        entities::get(id).is_some_and(|e| e.position.y == there.y),
    )?;
    c.is(
        "it goes",
        entities::remove(id) && entities::get(id).is_none(),
    )?;
    c.is(
        "unknown kinds",
        entities::spawn(dim, "no:entity", place, "").is_err(),
    )
}

/// What eating a golden apple gives, changed for one player and for everyone (API 0.4.75).
/// Hunger, health and air of the player, set and given back (0.4.77).
fn body(c: &mut Checks, uuid: &str) -> Result<(), String> {
    c.is(
        "legacy entity states are available",
        entities::states(uuid).is_some(),
    )?;
    c.is(
        "airborne impulse is available for a player",
        entities::airborne_impulse(uuid).is_some(),
    )?;
    c.same(
        "airborne impulse of nobody",
        entities::airborne_impulse("nobody"),
        None,
    )?;
    let before = food::hunger_of(uuid).ok_or("failed: the player has hunger")?;
    let health = game::get_player(uuid)
        .map(|p| p.health)
        .ok_or("failed: online")?;
    food::set_hunger(uuid, 7, 30.0, 1.5)?;
    let now = food::hunger_of(uuid).map(|h| (h.food, h.saturation, h.exhaustion));
    c.same("hunger set, saturation cut", now, Some((7, 7.0, 1.5)))?;
    food::set_hunger(uuid, 99, -1.0, 99.0)?;
    let now = food::hunger_of(uuid).map(|h| (h.food, h.saturation, h.exhaustion));
    c.same(
        "food and exhaustion clamped, legacy saturation kept",
        now,
        Some((20, -1.0, 40.0)),
    )?;
    c.is(
        "hunger of nobody",
        food::set_hunger("nobody", 1, 1.0, 1.0).is_err(),
    )?;
    food::set_hunger(uuid, before.food, before.saturation, before.exhaustion)?;
    entities::set_health(uuid, 3.0)?;
    let now = game::get_player(uuid).map(|p| p.health);
    c.same("the player's health", now, Some(3.0))?;
    entities::set_health(uuid, health)?;
    entities::set_air(uuid, 120)?;
    c.same(
        "the player's air",
        entities::data(uuid, "Air"),
        Some("120s".into()),
    )?;
    entities::set_air(uuid, 300)?;
    Ok(())
}

fn food_values(c: &mut Checks, uuid: &str) -> Result<(), String> {
    const APPLE: &str = "minecraft:golden_apple";
    let apple = stack(APPLE, 1);
    let nutrition = |value: Option<food::FoodValue>| value.map(|v| v.nutrition);
    let base = nutrition(food::value_of(&apple));
    c.is("an apple is food", base.is_some())?;
    let change = |nutrition| {
        Some(FoodChange {
            nutrition,
            saturation: 0.5,
        })
    };
    food::change_value(APPLE, Some(uuid), change(1))?;
    c.same(
        "the player's own",
        nutrition(food::value_for(&apple, uuid)),
        Some(1),
    )?;
    c.same("not everyone's", nutrition(food::value_of(&apple)), base)?;
    food::change_value(APPLE, None, change(7))?;
    c.same("everyone's", nutrition(food::value_of(&apple)), Some(7))?;
    c.same(
        "the player's still",
        nutrition(food::value_for(&apple, uuid)),
        Some(1),
    )?;
    food::change_value(APPLE, Some(uuid), None)?;
    c.same(
        "then everyone's",
        nutrition(food::value_for(&apple, uuid)),
        Some(7),
    )?;
    food::change_value(APPLE, None, None)?;
    c.same(
        "all taken back",
        nutrition(food::value_for(&apple, uuid)),
        base,
    )?;
    c.is(
        "no such item",
        food::change_value("no:item", None, change(1)).is_err(),
    )?;
    c.is(
        "no such player",
        food::change_value(APPLE, Some("Nobody"), change(1)).is_err(),
    )
}

/// A survival player's flight from mods (API 0.4.80).
fn flight(c: &mut Checks, uuid: &str) -> Result<(), String> {
    let allowed = || game::flight_of(uuid).map(|f| (f.allowed, f.speed));
    c.same(
        "a survival player does not fly",
        allowed(),
        Some((false, 0.05)),
    )?;
    game::set_flight(uuid, true, 0.1)?;
    c.same("until a mod lets it", allowed(), Some((true, 0.1)))?;
    c.is(
        "not at any speed",
        game::set_flight(uuid, true, f32::NAN).is_err()
            && game::set_flight(uuid, true, 2.0).is_err(),
    )?;
    game::shake_camera(uuid, 2.0, 20)?;
    c.is(
        "no camera shakes like that",
        game::shake_camera(uuid, 21.0, 20).is_err()
            && game::shake_camera(uuid, 1.0, 0).is_err()
            && game::shake_camera(NOBODY, 1.0, 20).is_err(),
    )?;
    game::set_fov_shift(uuid, -0.5)?;
    game::set_fov_shift(uuid, 0.0)?;
    c.is(
        "nobody sees that wide",
        game::set_fov_shift(uuid, 1.5).is_err()
            && game::set_fov_shift(uuid, f32::NAN).is_err()
            && game::set_fov_shift(NOBODY, 0.1).is_err(),
    )?;
    let hum = world::SoundLoop {
        sound: "minecraft:block.beacon.ambient".into(),
        category: "block".into(),
        volume: 1.0,
        pitch: 1.0,
        range: 32.0,
    };
    let on = world::SoundPlace::Entity(uuid.into());
    let dim = "minecraft:overworld";
    world::set_sound_loop("hum", dim, &on, &hum, 10)?;
    world::set_sound_loop(
        "hum",
        dim,
        &on,
        &world::SoundLoop {
            pitch: 1.5,
            ..hum.clone()
        },
        10,
    )?;
    c.is(
        "not at that pitch",
        world::set_sound_loop(
            "hum",
            dim,
            &on,
            &world::SoundLoop {
                pitch: 3.0,
                ..hum.clone()
            },
            0,
        )
        .is_err(),
    )?;
    c.is(
        "nobody to hum",
        world::set_sound_loop(
            "other",
            dim,
            &world::SoundPlace::Entity("nobody".into()),
            &hum,
            0,
        )
        .is_err(),
    )?;
    c.is("it ends", world::stop_sound_loop("hum", 5))?;
    c.is("once", !world::stop_sound_loop("hum", 5))?;
    let flies = || game::flight_of(uuid).map(|f| f.flying);
    c.same("it takes off", game::set_flying(uuid, true), Ok(true))?;
    c.same("and flies", flies(), Some(true))?;
    let ways = |climb| {
        Some(game::FlightWays {
            climb,
            halts: true,
            stays: true,
        })
    };
    game::set_flight_ways(uuid, ways(0.5))?;
    c.is(
        "not up at any speed",
        game::set_flight_ways(uuid, ways(f32::NAN)).is_err()
            && game::set_flight_ways(uuid, ways(5.0)).is_err(),
    )?;
    game::set_flight_ways(uuid, None)?;
    game::set_air_speed(uuid, 2.0)?;
    c.is(
        "not at any speed in the air",
        game::set_air_speed(uuid, 11.0).is_err() && game::set_air_speed(uuid, f32::NAN).is_err(),
    )?;
    game::set_air_speed(uuid, 1.0)?;
    // The push of the walk (API 0.4.201).
    let boots = game::WalkPush {
        ground: 0.055,
        water: 0.01375,
        air: 0.05,
        step: 1.0,
    };
    game::set_walk_push(uuid, Some(boots))?;
    c.is(
        "no push past 10",
        game::set_walk_push(
            uuid,
            Some(game::WalkPush {
                step: 11.0,
                ..boots
            }),
        )
        .is_err()
            && game::set_walk_push(
                uuid,
                Some(game::WalkPush {
                    air: f32::NAN,
                    ..boots
                }),
            )
            .is_err(),
    )?;
    game::set_walk_push(uuid, None)?;
    // The push of jumps (API 0.4.226).
    let leap = |up: f32, fades: f32| {
        let boots = game::JumpPush {
            key: "key.sprint".into(),
            up,
            fades,
            sideways: 3.5,
        };
        game::set_jump_push(uuid, Some(&boots))
    };
    leap(0.3, 0.75)?;
    c.is(
        "no push of jumps past its bounds",
        leap(11.0, 0.75).is_err() && leap(0.3, 1.5).is_err() && leap(f32::NAN, 0.0).is_err(),
    )?;
    game::set_jump_push(uuid, None)?;
    // The push of the sprint (API 0.4.226).
    let run = |ground: f32, lift: f32| {
        let leggings = game::SprintPush {
            ground,
            water: 0.1,
            lift,
        };
        game::set_sprint_push(uuid, Some(leggings))
    };
    run(0.22, 0.1)?;
    c.is(
        "no push of the sprint past 10",
        run(11.0, 0.1).is_err() && run(0.22, f32::NAN).is_err(),
    )?;
    game::set_sprint_push(uuid, None)?;
    // The push of the keys of movement (API 0.4.231).
    let keys = |back: f32| {
        let boots = game::KeyPush {
            forward: 0.15,
            back,
            sideways: 0.075,
            flying: 1.1,
            sneaking: 0.1,
        };
        game::set_key_push(uuid, Some(boots))
    };
    keys(0.045)?;
    c.is(
        "no push of the keys past 10",
        keys(11.0).is_err() && keys(f32::NAN).is_err(),
    )?;
    game::set_key_push(uuid, None)?;
    // Jumps in the air, the walk with an item, bounces (API 0.4.179).
    game::set_air_jumps(uuid, 3)?;
    game::set_use_speed(uuid, 2.5)?;
    let bounce = |up: f32, keep: f32| Some(game::Bounce { up, keep });
    game::set_bounce(uuid, bounce(0.9, 0.975))?;
    c.is(
        "not any jumps, pace or bounce",
        game::set_air_jumps(uuid, 17).is_err()
            && game::set_use_speed(uuid, 6.0).is_err()
            && game::set_use_speed(uuid, f32::NAN).is_err()
            && game::set_bounce(uuid, bounce(1.5, 0.975)).is_err()
            && game::set_bounce(uuid, bounce(0.9, 0.4)).is_err(),
    )?;
    game::set_air_jumps(uuid, 0)?;
    game::set_use_speed(uuid, 1.0)?;
    game::set_bounce(uuid, None)?;
    c.same("it lands", game::set_flying(uuid, false), Ok(false))?;
    game::set_flight(uuid, false, 0.05)?;
    c.same("and stays down", game::set_flying(uuid, true), Ok(false))?;
    c.same("and takes it back", allowed(), Some((false, 0.05)))?;
    c.is(
        "nobody flies",
        game::flight_of(NOBODY).is_none()
            && game::set_flight(NOBODY, true, 0.05).is_err()
            && game::set_flying(NOBODY, true).is_err()
            && game::set_flight_ways(NOBODY, None).is_err()
            && game::set_air_speed(NOBODY, 2.0).is_err()
            && game::set_air_jumps(NOBODY, 1).is_err()
            && game::set_use_speed(NOBODY, 2.0).is_err()
            && game::set_bounce(NOBODY, None).is_err(),
    )
}

/// A picture of a mod on a map of the game (0.4.90).
fn maps(c: &mut Checks, dim: &str) -> Result<(), String> {
    let map = world::create_map(dim, 0, 0, 0, true)?;
    c.is(
        "a picture fits",
        world::paint_map(map, 126, 0, 2, &[8, 9, 10, 11]),
    )?;
    let colors = world::map_colors(map).ok_or("failed: the map is there")?;
    c.same(
        "the picture is on it",
        (colors[126], colors[127], colors[254]),
        (8, 9, 10),
    )?;
    c.is(
        "but not past its edge",
        !world::paint_map(map, 127, 0, 2, &[1, 2]) && !world::paint_map(map, 0, 0, 2, &[1]),
    )?;
    c.is("no such map", world::map_colors(-5).is_none())?;
    c.is(
        "in no such dimension",
        world::create_map("selftest:nowhere", 0, 0, 0, true).is_err(),
    )
}

/// Blocks placed for the player, and who stands in their way (API 0.4.146).
fn placing(c: &mut Checks, dim: &str, uuid: &str, me: &Player) -> Result<(), String> {
    let floor = |v: f64| v.floor() as i32;
    let feet = BlockPos {
        x: floor(me.position.x),
        y: floor(me.position.y),
        z: floor(me.position.z),
    };
    let corner = |v: f64| Vec3 { x: v, y: v, z: v };
    let whole = [(corner(0.0), corner(16.0))];
    c.is(
        "the player is in the way",
        !world::is_free(dim, feet, &whole),
    )?;
    let over = up(feet, 5);
    c.is("not up there", world::is_free(dim, over, &whole))?;
    c.is(
        "nor where nothing is loaded",
        !world::is_free(dim, FAR, &whole),
    )?;
    c.is(
        "air",
        world::get_block(dim, over).as_deref() == Some("minecraft:air"),
    )?;
    c.same(
        "placed",
        world::place_as(uuid, over, "minecraft:stone")?,
        true,
    )?;
    let there = world::get_block(dim, over);
    c.same("it is there", there.as_deref(), Some("minecraft:stone"))?;
    c.same(
        "no room",
        world::place_as(uuid, over, "minecraft:stone")?,
        false,
    )?;
    c.same(
        "not into the player",
        world::place_as(uuid, feet, "minecraft:stone")?,
        false,
    )?;
    c.is(
        "no such block",
        world::place_as(uuid, over, "no:block").is_err(),
    )?;
    c.same(
        "nobody places",
        world::place_as(NOBODY, over, "minecraft:stone")?,
        false,
    )?;
    world::set_block(dim, over, "minecraft:air")?;
    Ok(())
}

fn players(c: &mut Checks, dim: &str, uuid: &str) -> Result<(), String> {
    let me = game::get_player(uuid).ok_or("failed: the player is online")?;
    c.same("the player's dimension", me.dimension.as_str(), dim)?;
    // API 0.4.123: no click of the player is heard now, so nothing is used up.
    c.is(
        "no click to use up",
        !game::use_up_click(uuid, tachyon::api::types::Hand::MainHand, false),
    )?;
    c.is(
        "not of nobody",
        !game::use_up_click("nobody", tachyon::api::types::Hand::MainHand, false),
    )?;
    c.is(
        "in the list",
        game::players().iter().any(|p| p.uuid == uuid),
    )?;
    c.is(
        "by name",
        game::player_by_name(&me.name).is_some_and(|p| p.uuid == uuid),
    )?;
    c.is(
        "an entity too",
        entities::get(uuid).is_some_and(|e| e.player.is_some()),
    )?;
    c.is("players stay", !entities::remove(uuid))?;
    c.is(
        "the player may build, loaded or not",
        world::may_build(uuid, dim, FAR),
    )?;
    placing(c, dim, uuid, &me)?;
    let pockets = Owner::Entity(uuid.into());
    game::give_item(uuid, &stack(STICK, 3))?;
    c.is(
        "sticks come and go",
        inventory::take(&pockets, STICK, 3) == 3,
    )?;
    c.is("no charge", items::charge(&pockets, 98).is_none())?;
    c.is(
        "nor one to set",
        items::set_charge(&pockets, 98, 5).is_err(),
    )?;
    c.is("nor slots inside", items::contents(&pockets, 98).is_none())?;
    c.is("to open", items::open(uuid, 98).is_err())?;
    c.is("nothing in use", items::using(uuid).is_none())?;
    c.same("no cooldown", items::cooldown(uuid, STICK), 0)?;
    items::set_cooldown(uuid, STICK, 50)?;
    c.same("a cooldown", items::cooldown(uuid, STICK), 50)?;
    items::set_cooldown(uuid, STICK, 0)?;
    c.same("it ends", items::cooldown(uuid, STICK), 0)?;
    c.is(
        "unknown items have none",
        items::set_cooldown(uuid, "no:item", 5).is_err(),
    )?;
    let before = me.experience_level;
    let level = || game::get_player(uuid).map(|p| p.experience_level);
    game::add_experience(uuid, 2, true);
    c.same("two levels", level(), Some(before + 2))?;
    game::add_experience(uuid, -2, true);
    c.same("and back", level(), Some(before))?;
    if me.game_mode == GameMode::Creative {
        c.is("survival", game::set_game_mode(uuid, GameMode::Survival))?;
        let mode = game::get_player(uuid).map(|p| p.game_mode);
        c.is("it is", mode == Some(GameMode::Survival))?;
        flight(c, uuid)?;
        c.is(
            "creative again",
            game::set_game_mode(uuid, GameMode::Creative),
        )?;
    }
    c.is(
        "no such advancement",
        game::advancement_done(uuid, "selftest:nothing", None).is_none()
            && game::award_advancement(uuid, "selftest:nothing", None, true).is_err(),
    )?;
    c.is(
        "nobody has advancements",
        game::advancement_done(NOBODY, "minecraft:story/root", None).is_none()
            && game::award_advancement(NOBODY, "minecraft:story/root", None, true).is_err(),
    )?;
    food_values(c, uuid)?;
    body(c, uuid)?;
    let count = mods::call("lumber", "count", uuid.as_bytes())?;
    c.same("lumber answers", count.len(), 4)?;
    c.is("or refuses", mods::call("lumber", "nothing", b"").is_err())?;
    c.is(
        "nobody does not",
        mods::call("nobody", "count", b"").is_err(),
    )?;
    c.is(
        "a mod cannot ask itself",
        mods::call("selftest", "count", b"").is_err(),
    )?;
    c.is("both run", mods::running() == ["lumber", "selftest"])
}

fn commands(c: &mut Checks, dim: &str, at: BlockPos) -> Result<(), String> {
    let seed = game::run_command("seed", None);
    c.is("a command answers", seed.success && !seed.output.is_empty())?;
    let source = |permission: u8| CommandSource {
        dimension: dim.into(),
        position: middle(at),
        entity: None,
        permission,
    };
    let set = "setblock ~ ~ ~ minecraft:glass";
    c.is(
        "not without rights",
        !game::run_command(set, Some(&source(0))).success,
    )?;
    c.is(
        "with them",
        game::run_command(set, Some(&source(2))).success,
    )?;
    let glass = Some("minecraft:glass".to_owned());
    c.same("glass is there", world::get_block(dim, at), glass)?;
    world::set_block(dim, at, AIR)?;
    let entities = ["selftest", "who", "entities"].map(str::to_owned);
    c.is(
        "kinds are said in init",
        accept_long(&entities, None, None).is_err(),
    )?;
    c.is("it came without them", blame("entities", 0).is_err())?;
    let (blocks, logs) = ("minecraft:block", "minecraft:logs");
    let log = "minecraft:oak_log";
    c.is("stone is a block", registries::exists(blocks, STONE))?;
    c.is(
        "in the list",
        registries::ids(blocks).iter().any(|id| id == STONE),
    )?;
    c.is("nothing is not", !registries::exists(blocks, "no:block"))?;
    c.is("oak is a log", registries::in_tag(blocks, logs, log))?;
    c.is("stone is none", !registries::in_tag(blocks, logs, STONE))?;
    c.is(
        "the tag lists it",
        registries::tag(blocks, "#logs").iter().any(|id| id == log),
    )
}

fn node(
    parent: Option<u32>,
    name: &str,
    argument: Option<ArgumentKind>,
    executes: bool,
) -> CommandNode {
    CommandNode {
        parent,
        name: name.into(),
        argument,
        executes,
        permission: 2,
        suggestions: Vec::new(),
    }
}

/// What nodes of a command are besides what `register` says (API 0.4.229): each of these is refused but
/// the last, which puts `/selftest crash` behind a permission.
fn rules(c: &mut Checks) -> Result<(), String> {
    let path = |names: &str| -> Vec<String> { names.split(' ').map(str::to_owned).collect() };
    let entities = path("selftest who entities");
    c.is(
        "a word is no number",
        accept_long(&path("selftest who"), None, None).is_err(),
    )?;
    c.is(
        "nor is nothing",
        accept_long(&path("selftest no"), None, None).is_err(),
    )?;
    c.is(
        "no number is there",
        accept_long(&entities, Some(2), Some(1)).is_err(),
    )?;
    c.is(
        "no share is there",
        accept_number(&entities, Some(1.0), Some(0.5)).is_err()
            && accept_number(&entities, Some(f64::NAN), None).is_err(),
    )?;
    c.is(
        "a word is no item",
        accept_item_or_tag(&path("selftest")).is_err(),
    )?;
    c.is(
        "nobody's command",
        accept_item_or_tag(&path("give item")).is_err(),
    )?;
    let crash = path("selftest crash");
    c.is("not declared", require_permission(&crash, "crash").is_err())?;
    c.is("nothing runs", blame("entities", 0).is_err())?;
    permissions::declare("crash", 2)?;
    require_permission(&crash, "crash")
}

fn saw(text: String) {
    broadcast(&Text::Plain(format!("selftest saw {text}")));
}

struct Selftest;

impl Guest for Selftest {
    fn init(_config: Vec<ConfigEntry>) -> Result<(), String> {
        // The words of a panic, as the SDK sends them: the game tells them with the crash.
        std::panic::set_hook(Box::new(|panic| {
            write(Level::Error, &panic.to_string().replace('\n', " "));
        }));
        tachyon::api::events_next::subscribe(&[tachyon::api::events_next::EventKind::MobGrief]);
        world::hear_all_block_hits();
        register(&CommandSpec {
            nodes: vec![
                node(None, "selftest", None, true),
                node(Some(0), "who", None, false),
                node(Some(1), "entities", Some(ArgumentKind::Entities), true),
                node(Some(0), "crash", None, true),
                node(Some(0), "profile", None, false),
                node(Some(4), "who", Some(ArgumentKind::Word), true),
                node(Some(0), "creative", None, true),
            ],
            description: "Checks the mod API".into(),
        })?;
        tachyon::api::commands::accept_profile(&[
            "selftest".into(),
            "profile".into(),
            "who".into(),
        ])?;
        tachyon::api::commands::require_game_mode(
            &["selftest".into(), "creative".into()],
            GameMode::Creative,
        )?;
        rules(&mut Checks(0))?;
        subscribe(&[
            EventKind::EntityInteract,
            EventKind::InventoryClick,
            EventKind::PlayerRespawn,
            EventKind::PlayerChangeDimension,
        ]);
        let of_kinds = Filter {
            blocks: Vec::new(),
            items: Vec::new(),
            entities: vec!["pig".into(), "zombie".into()],
        };
        subscribe_filtered(EventKind::EntitySpawn, &of_kinds);
        let on_tables = Filter {
            blocks: vec!["crafting_table".into()],
            items: Vec::new(),
            entities: Vec::new(),
        };
        subscribe_filtered(EventKind::BlockInteract, &on_tables);
        let pigs = Filter {
            blocks: Vec::new(),
            items: Vec::new(),
            entities: vec!["pig".into()],
        };
        subscribe_filtered(EventKind::EntityDamage, &pigs);
        watch(&[
            HappeningKind::ItemCrafted,
            HappeningKind::ItemPickedUp,
            HappeningKind::ItemDropped,
            HappeningKind::ItemConsumed,
            HappeningKind::Explosion,
            HappeningKind::Blast,
            HappeningKind::ProjectileHit,
            HappeningKind::ExperienceGained,
            HappeningKind::AdvancementDone,
        ]);
        let sticks = Filter {
            blocks: Vec::new(),
            items: vec![STICK.into()],
            entities: Vec::new(),
        };
        watch_filtered(HappeningKind::EquipmentChanged, &sticks);
        Ok(())
    }

    fn handle(event: Event) -> Outcome {
        match event {
            // No zombies while the mod runs.
            Event::EntitySpawn(e) if e.entity.kind == "minecraft:zombie" => return Outcome::Cancel,
            Event::EntitySpawn(e) => saw(format!("{} by {}", e.entity.kind, e.reason)),
            Event::EntityInteract(e) => saw(format!("a click on {}", e.target.kind)),
            Event::InventoryClick(e) => saw(format!("slot {} with {}", e.slot, e.item.item)),
            Event::BlockInteract(e) => {
                saw(format!("{} used from {:?}", e.block, e.face));
                return Outcome::Cancel;
            }
            Event::EntityDamage(e) => {
                saw(format!("{} hurt by {}", e.victim.kind, e.cause));
                // Pigs do not mind arrows.
                if e.cause == "minecraft:arrow" {
                    return Outcome::Cancel;
                }
            }
            Event::PlayerRespawn(p) => saw(format!("{} come back", p.name)),
            Event::PlayerChangeDimension(e) => {
                saw(format!("a move from {} to {}", e.from, e.player.dimension));
            }
            _ => {}
        }
        Outcome::Pass
    }

    fn command(invocation: Invocation) -> Result<i32, String> {
        if invocation.path.get(1).is_some_and(|name| name == "profile") {
            if let Some(Argument {
                value: ArgumentValue::Text(found),
                ..
            }) = invocation.arguments.first()
            {
                reply(&Text::Plain(found.clone()));
                return Ok(1);
            }
            return Err("Missing profile".into());
        }
        for argument in &invocation.arguments {
            if let ArgumentValue::Entities(found) = &argument.value {
                let names: Vec<&str> = found.iter().map(|e| e.kind.as_str()).collect();
                let text = format!("{{\"text\":\"Found {}\",\"bold\":true}}", names.join(", "));
                reply(&Text::Formatted(text));
                return Ok(i32::try_from(found.len()).unwrap_or(i32::MAX));
            }
        }
        if invocation
            .path
            .get(1)
            .is_some_and(|name| name == "creative")
        {
            return Ok(1);
        }
        if invocation.path.last().is_some_and(|name| name == "crash") {
            panic!("as asked");
        }
        let dim = invocation.dimension.as_str();
        let at = BlockPos {
            x: invocation.position.x.floor() as i32 + 2,
            y: invocation.position.y.floor() as i32 + 3,
            z: invocation.position.z.floor() as i32 + 2,
        };
        let mut c = Checks(0);
        blocks(&mut c, dim, at)?;
        alone(&mut c, dim, at)?;
        hands(&mut c, dim, at)?;
        facts(&mut c, dim, at)?;
        containers(&mut c, dim, at)?;
        recipe_files(&mut c, dim, at)?;
        creatures(&mut c, dim, at)?;
        commands(&mut c, dim, at)?;
        maps(&mut c, dim)?;
        if let Some(player) = &invocation.player {
            players(&mut c, dim, &player.uuid)?;
        }
        reply(&Text::Plain(format!(
            "selftest: all checks passed in {dim}"
        )));
        Ok(c.0)
    }
}

impl machine_handler::Guest for Selftest {
    fn tick(_machines: Vec<Ticking>) -> Vec<Update> {
        Vec::new()
    }

    fn on_machine(_event: MachineEvent) -> bool {
        true
    }
}

impl mob_handler::Guest for Selftest {
    fn appeared(_mobs: Vec<Arrival>) {}

    fn tick(_mobs: Vec<Mob>) {}

    fn hurt(hit: Hit) -> f32 {
        hit.amount / 2.0
    }

    fn interact(_click: Click) -> Reaction {
        Reaction::Pass
    }

    fn died(_death: Death) {}
}

impl exports::tachyon::api::event_next_handler::Guest for Selftest {
    fn handle(event: tachyon::api::events_next::Event) -> tachyon::api::events_next::Outcome {
        use tachyon::api::events_next::{Event, Outcome};
        match event {
            Event::MobGrief(event) if event.entity.name == "NoGrief" => Outcome::Cancel,
            _ => Outcome::Pass,
        }
    }
}

impl exports::tachyon::api::lightning_flash_handler::Guest for Selftest {
    fn targets(
        flash: exports::tachyon::api::lightning_flash_handler::Flash,
    ) -> Option<Vec<(String, f32)>> {
        (flash.index == 1).then(Vec::new)
    }
}

impl exports::tachyon::api::falling_placement_handler::Guest for Selftest {
    fn placed(event: tachyon::api::events::FallingBlockLanding) {
        if event.pos.y == 42
            && event.block.starts_with("minecraft:chest")
            && world::block_data(&event.dimension, event.pos, "CustomName").is_none()
        {
            let _ = world::set_block(&event.dimension, event.pos, "minecraft:air");
        }
    }
}

impl exports::tachyon::api::ground_jump_handler::Guest for Selftest {
    fn jumped(who: tachyon::api::types::Player) {
        if who.position.y > 9.0 && who.position.y < 10.0 {
            let _ = game::set_flight(&who.uuid, true, 0.05);
        }
    }
}

impl exports::tachyon::api::hurt_handler::Guest for Selftest {
    fn hurt(hit: exports::tachyon::api::hurt_handler::HurtHit) -> f32 {
        if hit.cause == "minecraft:lightning_bolt" && hit.victim.name == "FlashTarget" {
            hit.amount * 0.5
        } else {
            hit.amount
        }
    }

    fn dealt(_hit: exports::tachyon::api::hurt_handler::DealtHit) {}
}

impl exports::tachyon::api::effect_check_handler::Guest for Selftest {
    fn allow(_player: String, effect: String, duration: i32, _amplifier: i32) -> bool {
        effect != "minecraft:wither" || duration != 1234
    }
}

impl happening_handler::Guest for Selftest {
    fn happened(happening: Happening) -> Verdict {
        let (text, verdict) = match happening {
            Happening::ItemCrafted(e) => (
                format!("{} {} made", e.item.count, e.item.item),
                Verdict::Pass,
            ),
            // Levers stay on the ground.
            Happening::ItemPickedUp(e) => (
                format!("{} picked up", e.item.item),
                match e.item.item.as_str() {
                    "minecraft:lever" => Verdict::Cancel,
                    _ => Verdict::Pass,
                },
            ),
            // Chests stay in the pocket.
            Happening::ItemDropped(e) => (
                format!("{} {} thrown", e.item.count, e.item.item),
                match e.item.item.as_str() {
                    "minecraft:chest" => Verdict::Cancel,
                    _ => Verdict::Pass,
                },
            ),
            Happening::ItemConsumed(e) => (format!("{} eaten", e.item.item), Verdict::Pass),
            Happening::EquipmentChanged(e) => (
                format!(
                    "{} instead of {} in {}",
                    e.after.item, e.before.item, e.slot
                ),
                Verdict::Pass,
            ),
            Happening::Explosion(e) => {
                let source = e.source.map_or("nothing".into(), |s| s.kind);
                let text = format!("{source} explode with {}", e.power);
                (text, Verdict::Amount(3.0))
            }
            // Planks stay.
            Happening::Blast(e) => {
                let dim = &e.explosion.dimension;
                let mut spared = e.blocks.clone();
                spared.retain(|pos| world::get_block(dim, *pos).as_deref() == Some(PLANKS));
                let text = format!(
                    "a blast with {} that breaks blocks: {}",
                    e.explosion.power,
                    !e.blocks.is_empty()
                );
                (text, Verdict::Spare(spared))
            }
            Happening::ProjectileHit(e) => {
                let target = e.target.map_or("a block".into(), |t| t.kind);
                (format!("{} hit {target}", e.projectile.kind), Verdict::Pass)
            }
            Happening::ExperienceGained(e) => {
                (format!("{} points", e.amount), Verdict::Amount(1.0))
            }
            Happening::AdvancementDone(e) => (e.advancement, Verdict::Pass),
        };
        saw(text);
        verdict
    }
}

impl dig_progress_handler::Guest for Selftest {
    fn dig_changed(change: DigChange) {
        let what = if change.started { "start" } else { "stop" };
        let at = change.pos;
        saw(format!(
            "{} {what} digging at {} {} {}",
            change.player.name, at.x, at.y, at.z
        ));
    }
}

impl lightning_handler::Guest for Selftest {
    fn struck(bolt: Bolt) {
        let BlockPos { x, y, z } = bolt.struck;
        let kind = if bolt.visual_only { "harmless " } else { "" };
        saw(format!("{kind}lightning strike {x} {y} {z}"));
    }
}

impl lightning_spawn_handler::Guest for Selftest {
    fn spawned(bolt: BoltSpawn) {
        let at = bolt.position;
        saw(format!("lightning spawn {} {} {}", at.x, at.y, at.z));
    }
}

impl loot_handler::Guest for Selftest {
    fn function(call: LootCall, input: ItemStack) -> ItemStack {
        if call.code == "queue_structure_test" {
            let query = world::StructureIdSearch {
                dimension: call.context.dimension,
                targets: vec![
                    "minecraft:village_plains".into(),
                    "minecraft:desert_pyramid".into(),
                ],
                origin: tachyon::api::types::BlockPos { x: 0, y: 64, z: 0 },
                radius: 5,
                skip_existing: false,
            };
            return if world::request_structure_search_ids("loot-test", &query).is_ok() {
                stack("minecraft:coal", 1)
            } else {
                stack("minecraft:stick", 1)
            };
        }
        input
    }

    fn condition(_call: LootCall) -> bool {
        false
    }

    fn entry(_call: LootCall) -> Vec<ItemStack> {
        Vec::new()
    }

    fn modify(_call: LootCall, _stacks: Vec<ItemStack>) -> Option<Vec<ItemStack>> {
        None
    }

    /// A mob called `Pinata` drops a golden apple instead of its loot.
    fn mob_drops(death: MobLoot) -> Option<Vec<ItemStack>> {
        if death.victim.name != "Pinata" {
            return None;
        }
        let kind = &death.victim.kind;
        saw(format!("{kind} drop a golden apple for {}", death.cause));
        Some(vec![stack("minecraft:golden_apple", 1)])
    }
}

fn side_name(face: Direction) -> &'static str {
    match face {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

impl shot_handler::Guest for Selftest {
    /// Projectiles bounce off glass, pass through a mob called `Ghost` and stop at `Wall`.
    fn hit(hit: ShotHit) -> ShotAnswer {
        let kind = &hit.projectile.kind;
        match &hit.target {
            ShotTarget::Block(b) if b.block.starts_with("minecraft:glass") => {
                let side = side_name(b.face);
                saw(format!("{kind} bounce off {} on {side}", b.block));
                ShotAnswer::Reflect(None)
            }
            ShotTarget::Entity(e) if e.name == "Ghost" => {
                saw(format!("{kind} pass through Ghost"));
                ShotAnswer::Through
            }
            ShotTarget::Entity(e) if e.name == "Wall" => {
                saw(format!("{kind} stop at Wall"));
                ShotAnswer::Stop
            }
            _ => ShotAnswer::Hit,
        }
    }
}

fn cause_name(cause: TeleportCause) -> &'static str {
    match cause {
        TeleportCause::Enderman => "enderman",
        TeleportCause::Shulker => "shulker",
        TeleportCause::ChorusFruit => "chorus fruit",
        TeleportCause::EnderPearl => "ender pearl",
        TeleportCause::Command => "command",
        TeleportCause::SpreadPlayers => "spreadplayers",
        TeleportCause::ByMod => "mod",
    }
}

impl teleport_handler::Guest for Selftest {
    /// What is called `Anchor` stays; what is called `Homing` lands three blocks east of where it
    /// was instead.
    fn teleport(teleporting: Teleporting) -> TeleportAnswer {
        let e = &teleporting.entity;
        let cause = cause_name(teleporting.cause);
        match e.name.as_str() {
            "Anchor" => {
                saw(format!("{} stay put by {cause}", e.kind));
                TeleportAnswer::Cancel
            }
            "Homing" => {
                saw(format!("{} go east by {cause}", e.kind));
                TeleportAnswer::Target(Vec3 {
                    x: e.position.x + 3.0,
                    ..e.position
                })
            }
            _ => TeleportAnswer::Pass,
        }
    }
}

fn portal_name(kind: PortalKind) -> &'static str {
    match kind {
        PortalKind::NetherPortal => "nether portal",
        PortalKind::EndPortal => "end portal",
        PortalKind::EndGateway => "end gateway",
        PortalKind::ModPortal => "mod portal",
    }
}

impl portal_handler::Guest for Selftest {
    /// What is called `Anchor` stays; what is called `Homing` comes out three blocks east of where
    /// it went in, in its own dimension; the rest go. Every trip is told in chat with where it
    /// would end.
    fn portal(trip: PortalTrip) -> PortalAnswer {
        let e = &trip.entity;
        let kind = portal_name(trip.kind);
        let Vec3 { x, y, z } = trip.to;
        let to = format!("to {} {x:.1} {y:.1} {z:.1}", trip.dimension);
        match e.name.as_str() {
            "Anchor" => {
                saw(format!("{} stay put by {kind} {to}", e.kind));
                PortalAnswer::Cancel
            }
            "Homing" => {
                saw(format!("{} go east by {kind} {to}", e.kind));
                PortalAnswer::Target(PortalExit {
                    dimension: e.dimension.clone(),
                    to: Vec3 {
                        x: e.position.x + 3.0,
                        ..e.position
                    },
                })
            }
            _ => {
                saw(format!("{} pass by {kind} {to}", e.kind));
                PortalAnswer::Pass
            }
        }
    }
}

impl spared_handler::Guest for Selftest {
    /// A hit creative mode took away: how hard, of what and with what.
    fn spared(hit: SparedHit) {
        let with = hit.direct.map_or("nothing".into(), |e| e.kind);
        saw(format!(
            "{} feel nothing of {} ({}) with {with}",
            hit.victim.name, hit.amount, hit.cause
        ));
    }
}

impl block_hit_handler::Guest for Selftest {
    /// Nobody digs a lodestone, though it is the game's.
    fn hit(hit: BlockHit) -> bool {
        hit.block == "minecraft:lodestone"
    }
}

impl sleep_handler::Guest for Selftest {
    /// Red beds are for the day, black ones for nobody.
    fn lies_down(bed: Bedtime) -> BedAnswer {
        match &*bed.block {
            "minecraft:red_bed" if !bed.dark => BedAnswer::Sleep(BedWays {
                until: Some(13_000),
                monsters: true,
            }),
            "minecraft:black_bed" => BedAnswer::Refuse(Some(Text::Plain("Not this one".into()))),
            _ => BedAnswer::Pass,
        }
    }

    fn woke(waking: Waking) {
        let how = match (waking.rested, waking.slept_through) {
            (_, true) => "after the night",
            (true, _) => "rested",
            _ => "too early",
        };
        saw(format!("{} up {how}", waking.player.name));
    }
}

export!(Selftest);
