//! Pouch: `/pouch collect <item>` makes the player's pouch gather that item from the ground before
//! the inventory does, also when the inventory is full (API 0.4.83), as the pickup upgrade of a
//! backpack. `/pouch` tells what it holds and `/pouch empty` gives it back. The pouch is the mod's
//! storage: what it takes leaves the ground in `pickup-handler` and is the mod's to keep.

use tachyon_sdk::prelude::*;

/// What a player's pouch gathers.
fn item_key(player: &str) -> String {
    format!("pouch:{player}:item")
}

/// How many it holds.
fn count_key(player: &str) -> String {
    format!("pouch:{player}:count")
}

fn held(player: &str) -> u32 {
    storage::get(&count_key(player))
        .and_then(|bytes| bytes.try_into().ok())
        .map_or(0, u32::from_le_bytes)
}

fn set_held(player: &str, count: u32) {
    match count {
        0 => storage::remove(&count_key(player)),
        _ => storage::set(&count_key(player), &count.to_le_bytes()),
    }
}

fn gathers(player: &str) -> Option<String> {
    let bytes = storage::get(&item_key(player))?;
    String::from_utf8(bytes).ok()
}

fn say(text: &str) {
    reply(&Styled::new(text).into());
}

struct Pouch;

impl Mod for Pouch {
    fn start(_: Config) -> Result<Self, String> {
        Command::new("pouch", "Tells what your pouch holds")
            .runs()
            .then(literal("collect").then(argument("item", ArgumentKind::GreedyText).runs()))
            .then(literal("empty").runs())
            .register()?;
        Ok(Self)
    }

    fn command(&mut self, call: Invocation) -> Result<i32, String> {
        let player = call
            .player
            .as_ref()
            .ok_or("only players have pouches")?
            .uuid
            .clone();
        if let Some(item) = call.text_at("item") {
            let item = item.trim();
            let item = match item.contains(':') {
                true => item.to_owned(),
                false => format!("minecraft:{item}"),
            };
            if held(&player) > 0 && gathers(&player).as_deref() != Some(item.as_str()) {
                return Err("empty the pouch first".into());
            }
            storage::set(&item_key(&player), item.as_bytes());
            say(&format!("The pouch gathers {item}"));
            return Ok(1);
        }
        let count = held(&player);
        let item = gathers(&player).unwrap_or_else(|| "nothing".into());
        if call.has("empty") {
            let mut given = 0;
            if count > 0 {
                let stack = ItemStack {
                    item: item.clone(),
                    count,
                    components: String::new(),
                };
                let owner = inventory::Owner::Entity(player.clone());
                // What does not fit stays in the pouch.
                let left = inventory::insert(&owner, &stack)?;
                given = count - left.min(count);
                set_held(&player, count - given);
            }
            say(&format!("Emptied {given} {item}"));
            return Ok(given as i32);
        }
        say(&format!("Pouch holds {count} {item}"));
        Ok(count as i32)
    }
}

impl Pickups for Pouch {
    fn take(&mut self, pickup: Pickup) -> u32 {
        let own = pickup.item.components.is_empty() || pickup.item.components == "{}";
        if !own || gathers(&pickup.player).as_deref() != Some(pickup.item.item.as_str()) {
            return 0;
        }
        let count = held(&pickup.player);
        set_held(&pickup.player, count.saturating_add(pickup.item.count));
        pickup.item.count
    }
}

tachyon_sdk::run!(Pouch, pickups);
