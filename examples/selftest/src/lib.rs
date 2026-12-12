//! Selftest: tries the world API of 0.4 on a live server. `/selftest` works around the place it
//! is run at, in the dimension it is run in, and says how many checks passed or which one did
//! not. `/selftest who <entities>` names the entities a selector finds. The mod also says in
//! chat which of the newer events and happenings it sees, and stops some of them. The server's
//! tests run it; for authors it is a short sample of nearly every call. It is built for a world
//! of its own with several optional handlers, though it declares neither machines nor mobs.

wit_bindgen::generate!({
    path: "../../wit/api.wit",
    inline: "
        package mods:selftest;
        world selftest {
            include mcr:api/machine-and-mob-mod@0.4.0;
            include mcr:api/happening-mod@0.4.0;
            import mcr:api/items@0.4.0;
        }
    ",
    world: "mods:selftest/selftest",
    generate_all,
});

use exports::mcr::api::handler::Guest;
use exports::mcr::api::happening_handler;
use exports::mcr::api::machine_handler::{self, MachineEvent};
use exports::mcr::api::mob_handler::{self, Arrival, Click, Death, Hit, Reaction};
use mcr::api::commands::{
    ArgumentKind, ArgumentValue, CommandNode, CommandSpec, Invocation, register, reply,
};
use mcr::api::entities::ModifierOperation;
use mcr::api::events::{Event, EventKind, Filter, Outcome, subscribe, subscribe_filtered};
use mcr::api::food::{self, FoodChange};
use mcr::api::game::{CommandSource, broadcast};
use mcr::api::happenings::{Happening, HappeningKind, Verdict, watch, watch_filtered};
use mcr::api::inventory::{BlockRef, Owner};
use mcr::api::machines::{Ticking, Update};
use mcr::api::mobs::{self, Mob};
use mcr::api::types::{BlockPos, ConfigEntry, Direction, GameMode, ItemStack, Text, Vec3};
use mcr::api::world::{BlockChange, Heightmap};
use mcr::api::{
    entities, game, inventory, items, machines, mods, recipes, registries, storage, world,
};

const STONE: &str = "minecraft:stone";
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

    world::play_sound(
        dim,
        middle(at),
        "minecraft:entity.generic.eat",
        "block",
        1.0,
        1.0,
    );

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
    let place = BlockRef {
        dimension: dim.into(),
        pos: at,
    };
    c.is("no machine here", machines::get(&place).is_none())?;
    c.is("nor one to wake", !machines::wake(&place, 1))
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
    entities::merge_data(id, "{Health:4.0f}")?;
    c.same(
        "its data",
        entities::data(id, "Health"),
        Some("4.0f".into()),
    )?;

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

fn players(c: &mut Checks, dim: &str, uuid: &str) -> Result<(), String> {
    let me = game::get_player(uuid).ok_or("failed: the player is online")?;
    c.same("the player's dimension", me.dimension.as_str(), dim)?;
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
        c.is(
            "creative again",
            game::set_game_mode(uuid, GameMode::Creative),
        )?;
    }
    food_values(c, uuid)?;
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

fn saw(text: String) {
    broadcast(&Text::Plain(format!("selftest saw {text}")));
}

struct Selftest;

impl Guest for Selftest {
    fn init(_config: Vec<ConfigEntry>) -> Result<(), String> {
        register(&CommandSpec {
            nodes: vec![
                node(None, "selftest", None, true),
                node(Some(0), "who", None, false),
                node(Some(1), "entities", Some(ArgumentKind::Entities), true),
            ],
            description: "Checks the mod API".into(),
        })?;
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
        for argument in &invocation.arguments {
            if let ArgumentValue::Entities(found) = &argument.value {
                let names: Vec<&str> = found.iter().map(|e| e.kind.as_str()).collect();
                let text = format!("{{\"text\":\"Found {}\",\"bold\":true}}", names.join(", "));
                reply(&Text::Formatted(text));
                return Ok(i32::try_from(found.len()).unwrap_or(i32::MAX));
            }
        }
        let dim = invocation.dimension.as_str();
        let at = BlockPos {
            x: invocation.position.x.floor() as i32 + 2,
            y: invocation.position.y.floor() as i32 + 3,
            z: invocation.position.z.floor() as i32 + 2,
        };
        let mut c = Checks(0);
        blocks(&mut c, dim, at)?;
        containers(&mut c, dim, at)?;
        recipe_files(&mut c, dim, at)?;
        creatures(&mut c, dim, at)?;
        commands(&mut c, dim, at)?;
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

export!(Selftest);
