//! Prices: an item, or every item of a tag, costs something. `/prices of <item or #tag>` tells anybody;
//! `/prices set <item or #tag> <price>` and `/prices color <color>` are for operators and for whoever
//! was granted `prices.edit`, a permission of this mod that part of its command stands behind.
//!
//! The answers are those of the game's own commands (`commands::report`): a change is told to the
//! operators as well, and an item shows its name in its colour with its tooltip.
//!
//! `/prices worth` adds up what the things of the player cost. That is their score in the objectives
//! of the criterion `prices:worth` (`[[criteria]]` of mod.toml), and only this mod changes it.

use tachyon_sdk::prelude::*;

/// Who may change the prices.
const EDIT: &str = "edit";

/// The colours of the game's texts a price may have.
const COLORS: [&str; 6] = ["aqua", "gold", "gray", "green", "white", "yellow"];

/// The criterion of scoreboard objectives that shows what the things of a player cost.
const WORTH: &str = "worth";

/// The price somebody gave an item, by its id, or a tag, by `#` and its id.
fn price(what: &str) -> Option<i64> {
    let bytes = storage::get(&format!("price:{what}"))?;
    Some(i64::from_le_bytes(bytes.try_into().ok()?))
}

/// What an item costs: its own price, else that of the first of its tags that has one.
fn price_of(item: &str) -> Option<i64> {
    price(item).or_else(|| {
        let tags = registries::tags_of("minecraft:item", item);
        tags.iter().find_map(|tag| price(&format!("#{tag}")))
    })
}

/// What everything a player has on them costs together.
fn worth(player: &Player) -> i64 {
    let slots = inventory::contents(&inventory::Owner::Entity(player.uuid.clone()));
    slots.iter().fold(0, |sum: i64, slot| {
        let one = price_of(&slot.item.item).unwrap_or(0);
        sum.saturating_add(one.saturating_mul(i64::from(slot.item.count)))
    })
}

/// A price as a text, in the colour of prices.
fn shown(price: i64) -> Styled {
    let color = storage::get("color").and_then(|color| String::from_utf8(color).ok());
    Styled::new(&price.to_string()).color(color.as_deref().unwrap_or("gold"))
}

/// The result of a command that found a price, or a score: the game knows those of 32 bits only.
fn result(price: i64) -> i32 {
    i32::try_from(price).unwrap_or(i32::MAX)
}

/// What the argument names, as prices are kept and as a message shows it.
fn named(call: &Invocation) -> Result<(String, Styled), String> {
    if let Some(item) = call.item_at("what") {
        let name = items::display_name_of(item).ok_or("nobody knows this item")?;
        return Ok((item.item.clone(), name.into()));
    }
    let tag = call.text_at("what").ok_or("name an item or a tag")?;
    Ok((tag.to_owned(), Styled::new(tag)))
}

struct Prices;

impl Mod for Prices {
    fn start(_: Config) -> Result<Self, String> {
        // The owner of the server may give it another level: [permissions] of the mod's config.
        permissions::declare(EDIT, 2)?;
        let price = long_argument("price", 0..).runs();
        let color = argument("name", ArgumentKind::Word).suggest(&COLORS);
        Command::new("prices", "What things cost")
            .then(literal("of").then(item_or_tag("what").runs()))
            .then(
                literal("set")
                    .needs(EDIT)
                    .then(item_or_tag("what").then(price)),
            )
            .then(literal("color").needs(EDIT).then(color.runs()))
            .then(literal("worth").runs())
            .register()?;
        Ok(Self)
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        if call.has("color") {
            let color = call.text_at("name").unwrap_or_default();
            if !COLORS.contains(&color) {
                return call.wrong("name", format!("Prices have no color '{color}'"));
            }
            storage::set("color", color.as_bytes());
            let text = Styled::new("Prices are ").then(Styled::new(color).color(color));
            commands::report(&text.into(), true);
            return Ok(1);
        }
        if call.has("worth") {
            let player = call.player.as_ref().ok_or("Only players carry things")?;
            let worth = worth(player);
            // Nobody has to have made an objective of it.
            game::set_criterion(&player.uuid, WORTH, result(worth))?;
            let text = Styled::new("Your things cost ").then(shown(worth));
            commands::report(&text.into(), false);
            return Ok(result(worth));
        }
        let (key, name) = named(&call)?;
        let line = Styled::new("").then(name);
        if let Some(price) = call.long_at("price") {
            storage::set(&format!("price:{key}"), &price.to_le_bytes());
            let text = line.then(Styled::new(" now costs ")).then(shown(price));
            commands::report(&text.into(), true);
            return Ok(result(price));
        }
        // A tag has only the price somebody gave it.
        let price = match key.starts_with('#') {
            true => price(&key),
            false => price_of(&key),
        };
        let price = price.ok_or("It has no price")?;
        let text = line.then(Styled::new(" costs ")).then(shown(price));
        commands::report(&text.into(), false);
        Ok(result(price))
    }
}

tachyon_sdk::run!(Prices);
