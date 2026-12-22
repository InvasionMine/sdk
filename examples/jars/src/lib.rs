//! Jars: honey in jars, a number in the data of their stacks. Crafted into another jar they take all of
//! it along. The recipes are files as any other (`data/jars/recipe`), and this code says what comes out of
//! the grid (`Assembly`, API 0.4.229), as a recipe class with an `assemble` of its own and a handler of
//! `ItemCraftedEvent` do in a Forge mod.
//!
//! Whose result is asked for says `mod.toml` with `assembled = true`: of the recipe type
//! `jars:gathering`, and of the item `jars:big_jar`, whatever recipe makes it.

use tachyon_sdk::prelude::*;
use tachyon_sdk::stack::{self, BAR_COLOR, BAR_WIDTH};

/// The honey in a jar, in its `custom_data`.
const HONEY: &str = "honey";

/// What a bottle of honey pours into a jar; the engine leaves the empty bottle in its cell.
const BOTTLE: u32 = 250;

struct Jars;

impl Mod for Jars {
    fn start(_: Config) -> Result<Self, String> {
        Ok(Self)
    }
}

/// The most honey a jar holds; `None` for what is no jar.
fn capacity(item: &str) -> Option<u32> {
    match item {
        "jars:jar" => Some(1000),
        "jars:big_jar" => Some(9000),
        _ => None,
    }
}

/// The honey in what lies in a cell.
fn honey_of(cell: &ItemStack) -> u32 {
    if cell.item == "minecraft:honey_bottle" {
        return BOTTLE;
    }
    let honey = stack::own(&cell.components, HONEY);
    honey.and_then(|honey| honey.parse().ok()).unwrap_or(0)
}

/// The jar with so much honey, which the bar on its icon shows.
fn filled(jar: ItemStack, honey: u32, most: u32) -> Option<ItemStack> {
    let mut components = jar.components.clone();
    for (key, value) in [
        (HONEY, honey),
        (BAR_WIDTH, honey * 13 / most),
        (BAR_COLOR, 0xf0a020),
    ] {
        components = stack::set_own(&components, key, Some(value.to_string()))?;
    }
    Some(ItemStack { components, ..jar })
}

impl Assembly for Jars {
    /// What the recipe makes, with all the honey of the grid. `None` makes nothing: more honey than
    /// the jar holds would be lost.
    fn assemble(&mut self, what: Assembling) -> Option<ItemStack> {
        let made = what.result;
        // A pack may make anything by a recipe of our type.
        let Some(most) = capacity(&made.item) else {
            return Some(made);
        };
        match what.grid.iter().map(honey_of).sum() {
            0 => Some(made),
            honey if honey <= most => filled(made, honey, most),
            _ => None,
        }
    }
}

tachyon_sdk::run!(Jars, assembly);
