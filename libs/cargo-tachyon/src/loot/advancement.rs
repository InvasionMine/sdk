//! Advancements of older versions as the game of today writes them. Today's reader leaves out a
//! file whose icon names its item the old way, and passes over the old fields of a criterion, which
//! then holds for any item.

use serde_json::{Map, Value, json};

use super::{Fields, Renewer, item_id, moved, path};

/// What stands in a criterion that may be given as what an entity has to be, not as a condition.
const WHOM: &[&str] = &[
    "bystander",
    "cause",
    "child",
    "entity",
    "lightning",
    "parent",
    "partner",
    "player",
    "projectile",
    "source",
    "villager",
    "zombie",
];

/// The kinds of conditions, to tell `{"type": "all_of"}` from a predicate for `{"type": "zombie"}`.
const CONDITIONS: &[&str] = &[
    "all_of",
    "any_of",
    "damage_source_properties",
    "enchantment_active_check",
    "entity_properties",
    "entity_scores",
    "environment_attribute_check",
    "float_value_check",
    "int_value_check",
    "inverted",
    "killed_by_player",
    "location_check",
    "match_block",
    "match_tool",
    "random_chance",
    "random_chance_with_enchanted_bonus",
    "survives_explosion",
    "table_bonus",
    "time_check",
    "weather_check",
];

/// Triggers that ask for nothing but the player.
const OF_THE_PLAYER: &[&str] = &[
    "avoid_vibration",
    "hero_of_the_village",
    "location",
    "slept_in_bed",
    "started_riding",
    "tick",
    "voluntary_exile",
];

/// Fields some trigger of today reads.
const KNOWN: &[&str] = &[
    "blocks",
    "count",
    "damage",
    "delta",
    "distance",
    "duration",
    "durability",
    "effects",
    "fired_from_weapon",
    "from",
    "ingredients",
    "item",
    "items",
    "killing_blow",
    "level",
    "levels",
    "location",
    "loot_tables",
    "num_bees_inside",
    "potion",
    "recipes",
    "rod",
    "signal_strength",
    "slots",
    "start_position",
    "state",
    "to",
    "unique_entity_types",
    "victims",
];

fn is_condition(value: &Value) -> bool {
    let Some(fields) = value.as_object() else {
        return true;
    };
    let kind = fields.get("type").and_then(Value::as_str);
    fields.get("condition").is_some_and(Value::is_string)
        || kind.is_some_and(|kind| CONDITIONS.contains(&path(kind)))
}

impl Renewer {
    /// An advancement: its icon, its background and what its criteria ask for. `was_old` is one of
    /// 1.20.6 or before.
    pub fn advancement(&mut self, value: &mut Value, was_old: bool) {
        let Some(fields) = value.as_object_mut() else {
            return;
        };
        let is_root = fields.get("parent").is_none_or(Value::is_null);
        if let Some(display) = fields.get_mut("display").and_then(Value::as_object_mut) {
            // Older versions passed over that of the others, today such an advancement is not read.
            if !is_root {
                display.remove("background");
            }
            self.display(display);
        }
        let criteria = fields.get_mut("criteria").and_then(Value::as_object_mut);
        for criterion in criteria.into_iter().flat_map(Map::values_mut) {
            if let Some(criterion) = criterion.as_object_mut() {
                self.criterion(criterion, was_old);
            }
        }
    }

    fn display(&mut self, display: &mut Fields) {
        if let Some(icon) = display.get_mut("icon").and_then(Value::as_object_mut) {
            moved(icon, "item", "id");
            if let Some(id) = icon.get_mut("id") {
                item_id(id);
            }
            if icon.remove("data").is_some_and(|kind| kind != json!(0)) {
                self.note("icons of advancements picked a kind of their item by number (data): name the item of today in its place");
            }
            if let Some(nbt) = icon.remove("nbt") {
                self.note("the nbt of icons of advancements became custom_data: what the game itself shows of an item (its potion, its colour) is in components now");
                let parts = icon.entry("components").or_insert_with(|| json!({}));
                if let Some(parts) = parts.as_object_mut() {
                    parts.entry("minecraft:custom_data").or_insert(nbt);
                }
            }
        }
        // Until 1.21.4 it was the picture's whole path.
        let Some(Value::String(background)) = display.get_mut("background") else {
            return;
        };
        let (space, file) = match background.split_once(':') {
            Some((space, file)) => (format!("{space}:"), file),
            None => (String::new(), background.as_str()),
        };
        let file = file.strip_prefix("textures/");
        let Some(file) = file.and_then(|file| file.strip_suffix(".png")) else {
            return;
        };
        let file = match file.split_once('/') {
            Some(("blocks", name)) => format!("block/{name}"),
            Some(("items", name)) => format!("item/{name}"),
            _ => file.to_owned(),
        };
        *background = format!("{space}{file}");
    }

    fn criterion(&mut self, criterion: &mut Fields, was_old: bool) {
        let trigger = criterion.get("trigger").and_then(Value::as_str);
        let Some(mut trigger) = trigger.map(|trigger| path(trigger).to_owned()) else {
            return;
        };
        // What the trigger of a mod asks for is the mod's own business.
        if trigger.contains(':') {
            return;
        }
        if trigger == "killed_by_crossbow" {
            trigger = "killed_by_arrow".to_owned();
            criterion.insert("trigger".into(), "minecraft:killed_by_arrow".into());
            let asked = criterion.entry("conditions").or_insert_with(|| json!({}));
            if let Some(asked) = asked.as_object_mut() {
                let crossbow = json!({ "items": "minecraft:crossbow" });
                asked.entry("fired_from_weapon").or_insert(crossbow);
            }
        }
        let asked = criterion.get_mut("conditions");
        let Some(asked) = asked.and_then(Value::as_object_mut) else {
            return;
        };
        for (old, new) in [
            ("loot_table", "loot_tables"),
            ("recipe", "recipes"),
            ("recipe_id", "recipes"),
        ] {
            moved(asked, old, new);
        }
        match trigger.as_str() {
            "allay_drop_item_on_block"
            | "any_block_use"
            | "default_block_use"
            | "item_used_on_block"
            | "placed_block" => self.place(asked),
            _ => moved(asked, "block", "blocks"),
        }
        let only_player = OF_THE_PLAYER.contains(&trigger.as_str());
        for (key, value) in asked.iter_mut() {
            match key.as_str() {
                key if WHOM.contains(&key) => self.whom(value),
                key if only_player || !KNOWN.contains(&key) => self.note(format!(
                    "criteria of {trigger} asked for {key}, which nothing reads now: they hold without it"
                )),
                "victims" => match value {
                    Value::Array(all) => all.iter_mut().for_each(|one| self.whom(one)),
                    one => self.whom(one),
                },
                "fired_from_weapon" | "item" | "rod" => self.item(value),
                "ingredients" | "items" => {
                    let all = value.as_array_mut().into_iter().flatten();
                    all.for_each(|item| self.item(item));
                }
                "killing_blow" => self.damage(value, was_old),
                "damage" => {
                    if let Some(source) = value.get_mut("type") {
                        self.damage(source, was_old);
                    }
                    if let Some(entity) = value.get_mut("source_entity") {
                        self.entity(entity);
                    }
                }
                "start_position" => self.location(value),
                _ => {}
            }
        }
    }

    /// Somebody a criterion asks for: a condition now, once also what the entity has to be, or a
    /// list of conditions.
    fn whom(&mut self, value: &mut Value) {
        if !is_condition(value) {
            *value = json!({
                "type": "minecraft:entity_properties",
                "entity": "this",
                "predicate": value.take(),
            });
        }
        self.predicate(value);
    }

    /// Where a block was placed or used: one condition now, a list of them since 1.20. Before that
    /// the block, the place and the item stood apart.
    fn place(&mut self, asked: &mut Fields) {
        let mut terms = Vec::new();
        let mut block = Fields::new();
        for (old, new) in [("block", "blocks"), ("state", "state")] {
            if let Some(value) = asked.remove(old) {
                block.insert(new.into(), value);
            }
        }
        if !block.is_empty() {
            block.insert("type".into(), "minecraft:match_block".into());
            terms.push(block.into());
        }
        match asked.remove("location") {
            Some(Value::Array(all)) => terms.extend(all),
            Some(place) if !is_condition(&place) => {
                terms.push(json!({ "type": "minecraft:location_check", "predicate": place }));
            }
            other => terms.extend(other),
        }
        if let Some(item) = asked.remove("item") {
            terms.push(json!({ "type": "minecraft:match_tool", "predicate": item }));
        }
        if !terms.is_empty() {
            let mut all = Value::Array(terms);
            self.predicate(&mut all);
            asked.insert("location".into(), all);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn renewed(mut value: Value) -> (Value, BTreeSet<String>) {
        let mut renewer = Renewer::default();
        renewer.advancement(&mut value, true);
        // What is of today stays as it is.
        let mut again = value.clone();
        Renewer::default().advancement(&mut again, false);
        assert_eq!(again, value);
        (value, renewer.notes)
    }

    /// What a criterion asks for in today's words.
    fn asked(trigger: &str, conditions: Value) -> (Value, BTreeSet<String>) {
        let (new, notes) = renewed(json!({
            "criteria": { "it": { "trigger": trigger, "conditions": conditions } }
        }));
        (new["criteria"]["it"]["conditions"].clone(), notes)
    }

    #[test]
    fn a_root_keeps_its_background() {
        let (new, _) = renewed(json!({
            "display": { "background": "minecraft:textures/blocks/dirt.png" },
            "criteria": {}
        }));
        assert_eq!(new["display"]["background"], "minecraft:block/dirt");
    }

    #[test]
    fn an_advancement_of_1_20_is_read_today() {
        let (new, notes) = renewed(json!({
            "parent": "lamps:root",
            "display": {
                "icon": { "item": "lamps:white_lamp" },
                "background": "minecraft:textures/block/dirt.png",
                "title": { "translate": "advancements.lamps.lamp" },
                "description": { "translate": "advancements.lamps.lamp.description" }
            },
            "criteria": {
                "lamp": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": { "items": [
                        { "tag": "lamps:lamps" },
                        { "items": ["lamps:lantern"], "count": { "min": 2 } }
                    ] }
                },
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": { "recipe": "lamps:lamp" }
                }
            },
            "requirements": [["lamp", "has_the_recipe"]],
            "rewards": { "recipes": ["lamps:lamp"] }
        }));
        assert_eq!(
            new,
            json!({
                "parent": "lamps:root",
                "display": {
                    "icon": { "id": "lamps:white_lamp" },
                    "title": { "translate": "advancements.lamps.lamp" },
                    "description": { "translate": "advancements.lamps.lamp.description" }
                },
                "criteria": {
                    "lamp": {
                        "trigger": "minecraft:inventory_changed",
                        "conditions": { "items": [
                            { "items": "#lamps:lamps" },
                            { "items": ["lamps:lantern"], "count": { "min": 2 } }
                        ] }
                    },
                    "has_the_recipe": {
                        "trigger": "minecraft:recipe_unlocked",
                        "conditions": { "recipes": "lamps:lamp" }
                    }
                },
                "requirements": [["lamp", "has_the_recipe"]],
                "rewards": { "recipes": ["lamps:lamp"] }
            })
        );
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn what_an_entity_has_to_be_becomes_a_condition() {
        let of = |predicate: Value| json!({ "type": "minecraft:entity_properties", "entity": "this", "predicate": predicate });
        let (new, notes) = asked(
            "minecraft:player_killed_entity",
            json!({
                "entity": { "type": "minecraft:zombie" },
                "player": [{
                    "condition": "minecraft:entity_properties", "entity": "this",
                    "predicate": { "equipment": { "mainhand": { "items": ["lamps:lamp"] } } }
                }],
                "killing_blow": { "tags": [{ "id": "minecraft:is_fire", "expected": true }] }
            }),
        );
        assert_eq!(
            new,
            json!({
                "entity": of(json!({ "minecraft:entity_type": "minecraft:zombie" })),
                "player": of(json!({ "equipment": { "mainhand": { "items": ["lamps:lamp"] } } })),
                "killing_blow": { "tags": [{ "id": "#minecraft:is_fire", "expected": true }] }
            })
        );
        assert!(notes.is_empty(), "{notes:?}");
        let (new, _) = asked(
            "minecraft:killed_by_crossbow",
            json!({ "victims": [{ "type": "minecraft:pillager" }] }),
        );
        assert_eq!(new["fired_from_weapon"]["items"], "minecraft:crossbow");
        assert_eq!(
            new["victims"][0]["predicate"]["minecraft:entity_type"],
            "minecraft:pillager"
        );
    }

    #[test]
    fn a_block_placed_is_one_condition() {
        let block = json!({ "type": "minecraft:match_block", "blocks": "lamps:lamp" });
        // Of 1.20, and of 1.19.4 and before.
        let list = json!({ "location": [
            { "condition": "minecraft:block_state_property", "block": "lamps:lamp" }
        ] });
        let (new, _) = asked("minecraft:placed_block", list);
        assert_eq!(new, json!({ "location": block }));
        let (new, _) = asked(
            "minecraft:placed_block",
            json!({ "block": "lamps:lamp", "item": { "tag": "lamps:lamps" } }),
        );
        let tool =
            json!({ "type": "minecraft:match_tool", "predicate": { "items": "#lamps:lamps" } });
        assert_eq!(
            new,
            json!({ "location": { "type": "minecraft:all_of", "terms": [block, tool] } })
        );
    }

    #[test]
    fn what_nothing_reads_now_is_told() {
        let (_, notes) = asked(
            "minecraft:nether_travel",
            json!({ "entered": { "dimension": "minecraft:overworld" } }),
        );
        assert!(notes.iter().any(|note| note.contains("entered")));
        let (_, notes) = asked("minecraft:location", json!({ "location": {} }));
        assert!(notes.iter().any(|note| note.contains("location")));
        let (new, notes) = renewed(json!({
            "display": { "icon": { "item": "minecraft:potion", "nbt": "{Potion:\"minecraft:water\"}" } }
        }));
        assert_eq!(new["display"]["icon"]["id"], "minecraft:potion");
        assert_eq!(notes.len(), 1);
    }
}
