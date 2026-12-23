//! Loot of older versions as the game of today writes it: tables, predicates, item modifiers, and
//! the loot modifiers of Forge and NeoForge. Today's reader passes over `conditions` and
//! `functions`, so a table left as it was would give everything, always. The conditions of
//! advancements are the same, see [`advancement`].

#[path = "loot/advancement.rs"]
mod advancement;

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

type Fields = Map<String, Value>;

/// Puts files into today's form, and keeps what it could not.
#[derive(Default)]
pub struct Renewer {
    pub notes: BTreeSet<String>,
}

fn path(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

fn tagged(id: &Value) -> Value {
    match id.as_str() {
        Some(id) if !id.starts_with('#') => format!("#{id}").into(),
        _ => id.clone(),
    }
}

/// `from` becomes `to`, unless that is there.
fn moved(fields: &mut Fields, from: &str, to: &str) {
    if let Some(value) = fields.remove(from) {
        fields.entry(to).or_insert(value);
    }
}

/// Items that have other names now.
fn item_id(id: &mut Value) {
    let new = match id.as_str().map(path) {
        Some("grass") => "minecraft:short_grass",
        Some("scute") => "minecraft:turtle_scute",
        Some("chain") => "minecraft:iron_chain",
        _ => return,
    };
    *id = new.into();
}

/// An `item` or a `tag` beside each other in an old predicate, as one set.
fn one_set(fields: &mut Fields, item: &str, set: &str) {
    if let Some(tag) = fields.remove("tag") {
        fields.entry(set).or_insert(tagged(&tag));
    }
    moved(fields, item, set);
}

/// The items of what Forge calls tool actions and NeoForge item abilities.
fn tools(action: &str) -> Option<&'static str> {
    Some(match action.split('_').next()? {
        "axe" => "#minecraft:axes",
        "pickaxe" => "#minecraft:pickaxes",
        "shovel" => "#minecraft:shovels",
        "hoe" => "#minecraft:hoes",
        "sword" => "#minecraft:swords",
        "shears" => "minecraft:shears",
        _ => return None,
    })
}

impl Renewer {
    fn note(&mut self, text: impl Into<String>) {
        self.notes.insert(text.into());
    }

    /// `{min, max}` without a type was an even spread.
    fn number(&mut self, value: &mut Value) {
        let Some(fields) = value.as_object_mut() else {
            return;
        };
        if !fields.contains_key("type") && fields.contains_key("min") && fields.contains_key("max")
        {
            fields.insert("type".into(), "minecraft:uniform".into());
        }
        for key in ["min", "max", "n", "p"] {
            if let Some(value) = fields.get_mut(key) {
                self.number(value);
            }
        }
    }

    fn numbers(&mut self, fields: &mut Fields, keys: &[&str]) {
        for key in keys {
            if let Some(value) = fields.get_mut(*key) {
                self.number(value);
            }
        }
    }

    /// Who is meant, under the names of today.
    fn target(fields: &mut Fields, key: &str) {
        let new = match fields.get(key).and_then(Value::as_str) {
            Some("killer") => "attacker",
            Some("direct_killer") => "direct_attacker",
            Some("killer_player") => "attacking_player",
            _ => return,
        };
        fields.insert(key.into(), new.into());
    }

    pub fn table(&mut self, table: &mut Value) {
        let Some(fields) = table.as_object_mut() else {
            return;
        };
        self.modifiers_of(fields);
        for pool in fields
            .get_mut("pools")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            let Some(pool) = pool.as_object_mut() else {
                continue;
            };
            // Forge gave pools names.
            pool.remove("name");
            self.conditions_of(pool);
            self.modifiers_of(pool);
            self.numbers(pool, &["rolls", "bonus_rolls"]);
            self.entries(pool, "entries");
        }
    }

    fn entries(&mut self, fields: &mut Fields, key: &str) {
        let all = fields.get_mut(key).and_then(Value::as_array_mut);
        for entry in all.into_iter().flatten().filter_map(Value::as_object_mut) {
            self.conditions_of(entry);
            self.modifiers_of(entry);
            match entry.get("type").and_then(Value::as_str).map(path) {
                Some("item") => {
                    if let Some(id) = entry.get_mut("name") {
                        item_id(id);
                    }
                }
                Some("loot_table") => {
                    moved(entry, "name", "value");
                    if let Some(table) = entry.get_mut("value") {
                        self.table(table);
                    }
                }
                Some("tag") => {
                    if let Some(tag) = entry.remove("name") {
                        entry.insert("items".into(), tagged(&tag));
                    }
                }
                Some("alternatives" | "sequence" | "group") => self.entries(entry, "children"),
                Some(own) if own.contains(':') => {
                    let own = format!("loot entries of type {own} are the mod's or a loader's");
                    self.note(own);
                }
                _ => {}
            }
        }
    }

    fn conditions_of(&mut self, fields: &mut Fields) {
        // A condition of old has `condition` for its kind; here it is what something needs.
        moved(fields, "conditions", "condition");
        if let Some(condition) = fields.get_mut("condition") {
            self.predicate(condition);
            if condition.as_array().is_some_and(Vec::is_empty) {
                fields.remove("condition");
            }
        }
    }

    fn modifiers_of(&mut self, fields: &mut Fields) {
        moved(fields, "functions", "modifier");
        if let Some(modifier) = fields.get_mut("modifier") {
            self.modifier(modifier);
            match modifier.as_array_mut() {
                Some(all) if all.is_empty() => {
                    fields.remove("modifier");
                }
                Some(all) if all.len() == 1 => *modifier = all.remove(0),
                _ => {}
            }
        }
    }

    /// A condition, or a list all of which has to hold: that one is an `all_of` now.
    pub fn predicate(&mut self, value: &mut Value) {
        match value {
            Value::Array(all) => {
                all.iter_mut().for_each(|c| self.predicate(c));
                match all.len() {
                    0 => {}
                    1 => *value = all.remove(0),
                    _ => *value = json!({ "type": "minecraft:all_of", "terms": all }),
                }
            }
            Value::Object(fields) => {
                if let Some(new) = self.condition(fields) {
                    *value = new;
                }
            }
            _ => {}
        }
    }

    /// Renews one condition in its place, or gives what stands for it.
    fn condition(&mut self, fields: &mut Fields) -> Option<Value> {
        let was_old = fields.get("condition").is_some_and(Value::is_string);
        if was_old {
            moved(fields, "condition", "type");
        }
        let kind = fields.get("type")?.as_str()?.to_owned();
        let of = |kind: &str| Value::from(format!("minecraft:{kind}"));
        match path(&kind) {
            "inverted" => self.predicate(fields.get_mut("term")?),
            "alternative" | "any_of" | "all_of" => {
                let terms = fields.get_mut("terms").and_then(Value::as_array_mut);
                terms.into_iter().flatten().for_each(|t| self.predicate(t));
                if path(&kind) == "alternative" {
                    fields.insert("type".into(), of("any_of"));
                }
            }
            "random_chance" => self.numbers(fields, &["chance"]),
            "random_chance_with_looting" => {
                let number = |key: &str| fields.get(key).and_then(Value::as_f64).unwrap_or(0.0);
                // In thousandths, so that 0.1 + 0.2 stays 0.3.
                let (chance, more) = (number("chance"), number("looting_multiplier"));
                let first = ((chance + more) * 1e6).round() / 1e6;
                return Some(json!({
                    "type": "minecraft:random_chance_with_enchanted_bonus",
                    "enchantment": "minecraft:looting",
                    "unenchanted_chance": chance,
                    "enchanted_chance": {
                        "type": "minecraft:linear",
                        "base": first,
                        "per_level_above_first": more,
                    },
                }));
            }
            "killed_by_player" => {
                if fields.remove("inverse") == Some(Value::Bool(true)) {
                    return Some(json!({ "type": "minecraft:inverted", "term": fields }));
                }
            }
            "entity_properties" => {
                Self::target(fields, "entity");
                if let Some(predicate) = fields.get_mut("predicate") {
                    self.entity(predicate);
                }
            }
            "entity_scores" => Self::target(fields, "entity"),
            "block_state_property" => {
                fields.insert("type".into(), of("match_block"));
                moved(fields, "block", "blocks");
                moved(fields, "properties", "state");
            }
            "match_tool" => {
                if let Some(predicate) = fields.get_mut("predicate") {
                    self.item(predicate);
                }
            }
            "damage_source_properties" => {
                if let Some(predicate) = fields.get_mut("predicate") {
                    self.damage(predicate, was_old);
                }
            }
            "location_check" => {
                if let Some(predicate) = fields.get_mut("predicate") {
                    self.location(predicate);
                }
            }
            "reference" => return fields.remove("name"),
            "value_check" => {
                fields.insert("type".into(), of("int_value_check"));
                moved(fields, "range", "test");
                self.numbers(fields, &["value"]);
            }
            "time_check" => {
                let clock = fields.entry("clock");
                clock.or_insert_with(|| "minecraft:overworld".into());
            }
            "forge:can_tool_perform_action" | "neoforge:can_item_perform_ability" => {
                let action = fields.get("action").or(fields.get("ability"))?.as_str()?;
                let Some(items) = tools(action) else {
                    let what = format!("the condition {kind} for {action} has no counterpart");
                    self.note(what);
                    return None;
                };
                return Some(
                    json!({ "type": "minecraft:match_tool", "predicate": { "items": items } }),
                );
            }
            "forge:loot_table_id" | "neoforge:loot_table_id" => {}
            own if own.contains(':') => {
                self.note(format!(
                    "conditions of type {own} are the mod's or a loader's"
                ));
            }
            _ => {}
        }
        None
    }

    /// An item modifier or a list of them.
    pub fn modifier(&mut self, value: &mut Value) {
        match value {
            Value::Array(all) => all.iter_mut().for_each(|f| self.modifier(f)),
            Value::Object(fields) => {
                if let Some(new) = self.function(fields) {
                    *value = new;
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_lines)]
    fn function(&mut self, fields: &mut Fields) -> Option<Value> {
        if let Some(kind) = fields.remove("function") {
            // `set_contents` and `set_loot_table` had a `type` of their own: the block's.
            fields.insert("type".into(), kind);
        }
        let kind = fields.get("type")?.as_str()?.to_owned();
        self.conditions_of(fields);
        let of = |kind: &str| Value::from(format!("minecraft:{kind}"));
        match path(&kind) {
            "set_count" => self.numbers(fields, &["count"]),
            "looting_enchant" | "enchanted_count_increase" => {
                self.numbers(fields, &["count"]);
                fields.insert("type".into(), of("enchanted_count_increase"));
                fields
                    .entry("enchantment")
                    .or_insert_with(|| "minecraft:looting".into());
            }
            "set_damage" => self.numbers(fields, &["damage"]),
            "enchant_with_levels" => {
                self.numbers(fields, &["levels"]);
                if let Some(treasure) = fields.remove("treasure") {
                    let options = match treasure.as_bool() {
                        Some(true) => "#minecraft:on_random_loot",
                        _ => "#minecraft:non_treasure",
                    };
                    fields.entry("options").or_insert_with(|| options.into());
                }
            }
            "enchant_randomly" => {
                moved(fields, "enchantments", "options");
                if fields
                    .get("options")
                    .and_then(Value::as_array)
                    .is_some_and(Vec::is_empty)
                {
                    fields.remove("options");
                }
            }
            "set_enchantments" => {
                let levels = fields
                    .get_mut("enchantments")
                    .and_then(Value::as_object_mut);
                let levels = levels.into_iter().flat_map(Map::values_mut);
                levels.for_each(|level| self.number(level));
            }
            "set_nbt" => {
                let tag = fields.remove("tag")?;
                let text = tag.as_str().unwrap_or_default();
                let bare: String = text.chars().filter(|c| !c.is_whitespace()).collect();
                let potion = bare
                    .strip_prefix("{Potion:")
                    .and_then(|rest| rest.strip_suffix('}'))
                    .map(|id| id.trim_matches(['"', '\'']))
                    .filter(|id| !id.contains([',', '{', '"']));
                if let Some(potion) = potion {
                    fields.insert("type".into(), of("set_potion"));
                    fields.insert("id".into(), potion.into());
                } else {
                    self.note("set_nbt became set_custom_data: what the game itself reads from an item (names, enchantments, colours) is in components now, set_components gives them");
                    fields.insert("type".into(), of("set_custom_data"));
                    fields.insert("tag".into(), tag);
                }
            }
            "copy_nbt" | "copy_custom_data" => {
                if path(&kind) == "copy_nbt" {
                    self.note("copy_nbt became copy_custom_data: the contents of a block are copied with copy_components now");
                    fields.insert("type".into(), of("copy_custom_data"));
                }
                Self::target(fields, "source");
                if let Some(source) = fields.get_mut("source").and_then(Value::as_object_mut) {
                    Self::target(source, "target");
                }
            }
            "copy_name" | "copy_components" => Self::target(fields, "source"),
            "fill_player_head" => Self::target(fields, "entity"),
            "set_contents" => {
                fields
                    .entry("component")
                    .or_insert_with(|| "minecraft:container".into());
                self.entries(fields, "entries");
            }
            "modify_contents" | "filtered" => {
                if path(&kind) == "filtered" {
                    moved(fields, "modifier", "on_pass");
                }
                if let Some(filter) = fields.get_mut("item_filter") {
                    self.item(filter);
                }
                for key in ["modifier", "on_pass", "on_fail"] {
                    if let Some(modifier) = fields.get_mut(key) {
                        self.modifier(modifier);
                    }
                }
            }
            "sequence" => {
                if let Some(all) = fields.get_mut("functions") {
                    self.modifier(all);
                }
            }
            "set_loot_table" => moved(fields, "name", "loot_table_id"),
            "exploration_map" => {
                if let Some(structures) = fields.get_mut("destination") {
                    *structures = tagged(structures);
                }
            }
            "set_stew_effect" => {
                let effects = fields.get_mut("effects").and_then(Value::as_array_mut);
                for effect in effects
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_object_mut)
                {
                    self.numbers(effect, &["duration"]);
                }
            }
            "set_attributes" => {
                let all = fields.get_mut("modifiers").and_then(Value::as_array_mut);
                for modifier in all.into_iter().flatten().filter_map(Value::as_object_mut) {
                    self.attribute(modifier);
                }
            }
            "reference" => return fields.remove("name"),
            "set_data" | "set_metadata" => {
                self.note("set_data of 1.12 picked a kind of an item by number: name the item of today in its place");
            }
            own if own.contains(':') => {
                self.note(format!(
                    "loot functions of type {own} are the mod's or a loader's"
                ));
            }
            _ => {}
        }
        None
    }

    fn attribute(&mut self, modifier: &mut Fields) {
        self.numbers(modifier, &["amount"]);
        let name = modifier.remove("name");
        let has_id = modifier.get("id").and_then(Value::as_str);
        if !has_id.is_some_and(|id| id.contains(':')) {
            let name = name.as_ref().and_then(Value::as_str).unwrap_or("loot");
            let allowed = |c: char| c.is_ascii_alphanumeric() || "_.-/".contains(c);
            let name = name.to_lowercase().replace(|c| !allowed(c), "_");
            modifier.insert("id".into(), format!("minecraft:{name}").into());
        }
        let operation = match modifier.get("operation").and_then(Value::as_str) {
            Some("addition") => "add_value",
            Some("multiply_base") => "add_multiplied_base",
            Some("multiply_total") => "add_multiplied_total",
            _ => "",
        };
        if !operation.is_empty() {
            modifier.insert("operation".into(), operation.into());
        }
        let attribute = modifier.get("attribute").and_then(Value::as_str).map(path);
        let bare = attribute.and_then(|a| {
            let groups = ["generic.", "player.", "zombie."];
            groups.iter().find_map(|group| a.strip_prefix(group))
        });
        if let Some(bare) = bare.map(str::to_owned) {
            modifier.insert("attribute".into(), format!("minecraft:{bare}").into());
        }
    }

    /// What an item has to be.
    pub fn item(&mut self, value: &mut Value) {
        let Some(fields) = value.as_object_mut() else {
            return;
        };
        if let Some(kind) = fields.get("type").and_then(Value::as_str) {
            let action = fields.get("action").or(fields.get("ability"));
            match action.and_then(Value::as_str).and_then(tools) {
                Some(items) => *value = json!({ "items": items }),
                None => {
                    let own = format!("item predicates of type {kind} are a loader's");
                    self.note(own);
                }
            }
            return;
        }
        one_set(fields, "item", "items");
        match fields.get_mut("items") {
            Some(Value::Array(all)) => all.iter_mut().for_each(item_id),
            Some(one) => item_id(one),
            None => {}
        }
        let mut parts = Fields::new();
        for key in ["enchantments", "stored_enchantments"] {
            let Some(mut all) = fields.remove(key) else {
                continue;
            };
            let each = all.as_array_mut().into_iter().flatten();
            for one in each.filter_map(Value::as_object_mut) {
                moved(one, "enchantment", "enchantments");
            }
            if all.as_array().is_some_and(|all| !all.is_empty()) {
                parts.insert(format!("minecraft:{key}"), all);
            }
        }
        if let Some(durability) = fields.remove("durability") {
            let damage = json!({ "durability": durability });
            parts.insert("minecraft:damage".into(), damage);
        }
        if let Some(nbt) = fields.remove("nbt") {
            self.note("a predicate for an item's nbt looks at its custom_data now; names, enchantments and the like are in components");
            parts.insert("minecraft:custom_data".into(), nbt);
        }
        if let Some(potion) = fields.remove("potion") {
            let potion = json!({ "potions": potion });
            parts.insert("minecraft:potion_contents".into(), potion);
        }
        if !parts.is_empty() {
            let all = fields.entry("predicates").or_insert_with(|| json!({}));
            if let Some(all) = all.as_object_mut() {
                all.extend(parts);
            }
        }
    }

    fn entity(&mut self, value: &mut Value) {
        let Some(fields) = value.as_object_mut() else {
            return;
        };
        moved(fields, "type", "minecraft:entity_type");
        moved(fields, "player", "minecraft:type_specific/player");
        moved(
            fields,
            "fishing_hook",
            "minecraft:type_specific/fishing_hook",
        );
        moved(
            fields,
            "lightning_bolt",
            "minecraft:type_specific/lightning",
        );
        if let Some(Value::Object(mut own)) = fields.remove("type_specific") {
            let kind = own.remove("type");
            let kind = path(kind.as_ref().and_then(Value::as_str).unwrap_or_default()).to_owned();
            match kind.as_str() {
                "any" | "" => {}
                "slime" => {
                    fields.insert("minecraft:type_specific/cube_mob".into(), own.into());
                }
                "cube_mob" | "fishing_hook" | "lightning" | "player" | "raider" | "sheep" => {
                    if let Some(color) = own.remove("color") {
                        let color = json!({ "minecraft:sheep/color": color });
                        fields.insert("minecraft:components".into(), color);
                    }
                    if !own.is_empty() {
                        fields.insert(format!("minecraft:type_specific/{kind}"), own.into());
                    }
                }
                // `{type: cat, variant: x}` is a component of the mob now.
                _ => match own.remove("variant") {
                    Some(variant) if own.is_empty() => {
                        let variant = json!({ format!("minecraft:{kind}/variant"): variant });
                        fields.insert("minecraft:components".into(), variant);
                    }
                    _ => self.note(format!(
                        "a predicate for an entity of type {kind} was left out of a condition"
                    )),
                },
            }
        }
        for (key, value) in fields.iter_mut() {
            match path(key) {
                "location" | "stepping_on" | "movement_affected_by" => self.location(value),
                "vehicle" | "passenger" | "targeted_entity" => self.entity(value),
                "equipment" => {
                    let slots = value.as_object_mut().into_iter().flat_map(Map::values_mut);
                    slots.for_each(|item| self.item(item));
                }
                _ => {}
            }
        }
    }

    fn location(&mut self, value: &mut Value) {
        let Some(fields) = value.as_object_mut() else {
            return;
        };
        moved(fields, "biome", "biomes");
        moved(fields, "feature", "structures");
        moved(fields, "structure", "structures");
        if let Some(block) = fields.get_mut("block").and_then(Value::as_object_mut) {
            one_set(block, "block", "blocks");
        }
        if let Some(fluid) = fields.get_mut("fluid").and_then(Value::as_object_mut) {
            one_set(fluid, "fluid", "fluids");
        }
    }

    fn damage(&mut self, value: &mut Value, was_old: bool) {
        let Some(fields) = value.as_object_mut() else {
            return;
        };
        // They could only be tags, and had no `#`.
        let known = fields.get_mut("tags").and_then(Value::as_array_mut);
        for tag in known.into_iter().flatten().filter(|_| was_old) {
            if let Some(id) = tag.get_mut("id") {
                *id = tagged(id);
            }
        }
        // Tags of damage types since 1.19.4.
        let mut tags = Vec::new();
        for flag in [
            "bypasses_armor",
            "bypasses_invulnerability",
            "is_explosion",
            "is_fire",
            "is_lightning",
            "is_projectile",
        ] {
            if let Some(expected) = fields.remove(flag) {
                tags.push(json!({ "id": format!("#minecraft:{flag}"), "expected": expected }));
            }
        }
        for flag in ["bypasses_magic", "is_magic"] {
            if fields.remove(flag).is_some() {
                self.note(format!(
                    "{flag} was left out of a condition for damage: name the types"
                ));
            }
        }
        if !tags.is_empty() {
            let all = fields.entry("tags").or_insert_with(|| json!([]));
            if let Some(all) = all.as_array_mut() {
                all.extend(tags);
            }
        }
        for key in ["direct_entity", "source_entity"] {
            if let Some(entity) = fields.get_mut(key) {
                self.entity(entity);
            }
        }
    }

    /// A loot modifier of Forge or NeoForge. The types are classes of the mods, so what one does is
    /// guessed from the names of its fields; an error names what there is to guess from.
    pub fn change(&mut self, value: &Value) -> Result<Value, String> {
        let mut fields = value.as_object().cloned().ok_or("not an object")?;
        let kind = fields.remove("type");
        let kind = kind
            .as_ref()
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let mut conditions = fields.remove("conditions").unwrap_or_else(|| json!([]));
        if let Some(all) = conditions.as_array_mut() {
            all.iter_mut().for_each(|c| self.predicate(c));
        }
        let mut conditions = conditions.as_array().cloned().unwrap_or_default();
        let mut made = Fields::new();
        if kind == "tachyon:change_loot" {
            return Ok(value.clone());
        }
        let known = kind == "neoforge:add_table" || kind == "forge:add_table";

        let mut take = |names: &[&str]| names.iter().find_map(|name| fields.remove(*name));
        let removed = take(&[
            "removed_item",
            "removedItem",
            "itemToRemove",
            "item_to_remove",
            "replaced_item",
            "replacedItem",
            "replaces",
            "original",
        ]);
        let table = take(&[
            "table",
            "lootTable",
            "loot_table",
            "subtable",
            "added_table",
        ]);
        let item = take(&[
            "item",
            "addition",
            "added_item",
            "addedItem",
            "itemToAdd",
            "replacement",
            "result",
            "stack",
        ]);
        let tag = take(&["tag"]);
        let count = take(&["count", "amount"]);
        let least = take(&[
            "minItems",
            "min",
            "minAmount",
            "min_count",
            "minCount",
            "min_amount",
        ]);
        let most = take(&[
            "maxItems",
            "max",
            "maxAmount",
            "max_count",
            "maxCount",
            "max_amount",
        ]);
        let chance = take(&["probability", "chance"]);
        if !fields.is_empty() || (table.is_none() && item.is_none() && tag.is_none()) {
            let names: Vec<&String> = fields.keys().collect();
            return Err(match names.is_empty() {
                true => format!("{kind}, which has no fields to go by"),
                false => format!("{kind} with {names:?}"),
            });
        }
        if let Some(chance) = chance {
            match chance.as_f64() {
                Some(c) if (0.0..=1.0).contains(&c) => {
                    conditions.push(json!({ "type": "minecraft:random_chance", "chance": chance }))
                }
                _ => return Err(format!("{kind} with a chance of {chance}")),
            }
        }
        let added = match (table, item, tag) {
            (Some(mut table), None, None) => {
                if count.is_some() || least.is_some() || most.is_some() {
                    return Err(format!("{kind}, a table with a count"));
                }
                self.table(&mut table);
                table
            }
            (None, item, tag) => {
                let (mut entry, mut own_count) = (Fields::new(), None);
                match (item, tag) {
                    (Some(Value::Object(stack)), None) => {
                        let id = stack.get("id").or(stack.get("item"));
                        let id = id.cloned().ok_or(format!("{kind}: no id in the item"))?;
                        own_count = stack.get("count").or(stack.get("Count")).cloned();
                        if stack.contains_key("components") || stack.contains_key("nbt") {
                            return Err(format!("{kind}, an item with data"));
                        }
                        entry.insert("type".into(), "minecraft:item".into());
                        entry.insert("name".into(), id);
                    }
                    (Some(id), None) if id.is_string() => {
                        entry.insert("type".into(), "minecraft:item".into());
                        entry.insert("name".into(), id);
                    }
                    (None, Some(tag)) if tag.is_string() => {
                        entry.insert("type".into(), "minecraft:tag".into());
                        entry.insert("items".into(), tagged(&tag));
                        entry.insert("expand".into(), true.into());
                    }
                    _ => return Err(format!("{kind}: more than one thing to add")),
                }
                let mut count = match (count.or(own_count), least, most) {
                    (None, Some(min), Some(max)) => Some(json!({ "min": min, "max": max })),
                    (None, None, Some(max)) => Some(json!({ "min": 1, "max": max })),
                    (None, Some(min), None) => Some(min),
                    (count, None, None) => count,
                    _ => return Err(format!("{kind}: a count and bounds for it")),
                };
                if let Some(id) = entry.get_mut("name") {
                    item_id(id);
                }
                if let Some(count) = count.as_mut().filter(|c| **c != json!(1)) {
                    self.number(count);
                    let set = json!({ "type": "minecraft:set_count", "count": count });
                    entry.insert("modifier".into(), set);
                }
                json!({ "pools": [{ "rolls": 1, "entries": [entry] }] })
            }
            _ => return Err(format!("{kind}: a table and an item")),
        };
        let new = match &removed {
            Some(removed) => {
                let id = removed.get("id").or(removed.get("item")).unwrap_or(removed);
                if !id.is_string() {
                    return Err(format!("{kind}: what it removes is no id"));
                }
                made.insert("items".into(), json!({ "items": id }));
                made.insert("remove".into(), true.into());
                "tachyon:change_loot"
            }
            None => "neoforge:add_table",
        };
        made.insert("type".into(), new.into());
        made.insert("conditions".into(), conditions.into());
        made.insert("table".into(), added);
        if removed.is_some() {
            self.note(format!("{kind} adds its item whether or not there was one to take away: see to it that the conditions name the right tables"));
        }
        if !known {
            self.note(format!("what the loot modifier {kind} does was guessed from the names of its fields: compare it with its class"));
        }
        Ok(made.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(mut value: Value) -> (Value, BTreeSet<String>) {
        let mut renewer = Renewer::default();
        renewer.table(&mut value);
        // What is of today stays as it is.
        let mut again = value.clone();
        Renewer::default().table(&mut again);
        assert_eq!(again, value);
        (value, renewer.notes)
    }

    #[test]
    fn tables_of_1_20_get_todays_names() {
        let (new, notes) = table(json!({
            "type": "minecraft:entity",
            "pools": [{
                "name": "main",
                "rolls": { "min": 1, "max": 2 },
                "conditions": [
                    { "condition": "minecraft:killed_by_player" },
                    { "condition": "minecraft:random_chance_with_looting",
                      "chance": 0.1, "looting_multiplier": 0.2 }
                ],
                "entries": [{
                    "type": "minecraft:item",
                    "name": "minecraft:scute",
                    "functions": [
                        { "function": "minecraft:set_count", "count": { "min": 0, "max": 2 } },
                        { "function": "minecraft:looting_enchant", "count": { "min": 0, "max": 1 },
                          "conditions": [{
                            "condition": "minecraft:entity_properties", "entity": "killer",
                            "predicate": {
                                "type": "minecraft:player",
                                "equipment": { "mainhand": { "tag": "c:knives" } }
                            }
                          }] }
                    ]
                }, {
                    "type": "minecraft:loot_table", "name": "lamps:more", "functions": []
                }, {
                    "type": "minecraft:tag", "name": "lamps:all", "expand": true
                }]
            }]
        }));
        let uniform =
            |min: i32, max: i32| json!({ "type": "minecraft:uniform", "min": min, "max": max });
        assert_eq!(
            new,
            json!({
                "type": "minecraft:entity",
                "pools": [{
                    "rolls": uniform(1, 2),
                    "condition": { "type": "minecraft:all_of", "terms": [
                        { "type": "minecraft:killed_by_player" },
                        { "type": "minecraft:random_chance_with_enchanted_bonus",
                          "enchantment": "minecraft:looting", "unenchanted_chance": 0.1,
                          "enchanted_chance": { "type": "minecraft:linear", "base": 0.3,
                                                "per_level_above_first": 0.2 } }
                    ] },
                    "entries": [{
                        "type": "minecraft:item",
                        "name": "minecraft:turtle_scute",
                        "modifier": [
                            { "type": "minecraft:set_count", "count": uniform(0, 2) },
                            { "type": "minecraft:enchanted_count_increase",
                              "enchantment": "minecraft:looting", "count": uniform(0, 1),
                              "condition": {
                                "type": "minecraft:entity_properties", "entity": "attacker",
                                "predicate": {
                                    "minecraft:entity_type": "minecraft:player",
                                    "equipment": { "mainhand": { "items": "#c:knives" } }
                                }
                              } }
                        ]
                    }, {
                        "type": "minecraft:loot_table", "value": "lamps:more"
                    }, {
                        "type": "minecraft:tag", "items": "#lamps:all", "expand": true
                    }]
                }]
            })
        );
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn blocks_ask_for_tools_and_states() {
        let entry = |condition: Value| json!({ "pools": [{ "rolls": 1, "entries": [{ "type": "minecraft:item", "name": "lamps:lamp", "conditions": condition }] }] });
        let condition = |old: Value| {
            let (new, _) = table(entry(json!([old])));
            new["pools"][0]["entries"][0]["condition"].clone()
        };
        assert_eq!(
            condition(
                json!({ "condition": "minecraft:match_tool", "predicate": { "enchantments": [{ "enchantment": "minecraft:silk_touch", "levels": { "min": 1 } }] } })
            ),
            json!({ "type": "minecraft:match_tool", "predicate": { "predicates": { "minecraft:enchantments": [{ "enchantments": "minecraft:silk_touch", "levels": { "min": 1 } }] } } })
        );
        assert_eq!(
            condition(
                json!({ "condition": "minecraft:block_state_property", "block": "lamps:lamp", "properties": { "half": "lower" } })
            ),
            json!({ "type": "minecraft:match_block", "blocks": "lamps:lamp", "state": { "half": "lower" } })
        );
        assert_eq!(
            condition(
                json!({ "condition": "forge:can_tool_perform_action", "action": "shears_dig" })
            ),
            json!({ "type": "minecraft:match_tool", "predicate": { "items": "minecraft:shears" } })
        );
        assert_eq!(
            condition(
                json!({ "condition": "minecraft:alternative", "terms": [{ "condition": "minecraft:reference", "name": "lamps:lit" }] })
            ),
            json!({ "type": "minecraft:any_of", "terms": ["lamps:lit"] })
        );
        let (_, notes) = table(entry(json!([{ "condition": "lamps:is_lit" }])));
        assert!(notes.iter().any(|n| n.contains("lamps:is_lit")));
    }

    #[test]
    fn functions_with_a_type_of_their_own_lose_it() {
        let mut all = json!([
            { "function": "minecraft:set_contents", "type": "minecraft:shulker_box", "entries": [] },
            { "function": "minecraft:set_nbt", "tag": "{Potion: \"minecraft:swiftness\"}" },
            { "function": "minecraft:set_attributes", "modifiers": [{ "name": "Lamp speed", "attribute": "minecraft:generic.movement_speed", "operation": "multiply_base", "amount": 0.1, "slot": "mainhand" }] }
        ]);
        Renewer::default().modifier(&mut all);
        assert_eq!(
            all,
            json!([
                { "type": "minecraft:set_contents", "component": "minecraft:container", "entries": [] },
                { "type": "minecraft:set_potion", "id": "minecraft:swiftness" },
                { "type": "minecraft:set_attributes", "modifiers": [{ "id": "minecraft:lamp_speed", "attribute": "minecraft:movement_speed", "operation": "add_multiplied_base", "amount": 0.1, "slot": "mainhand" }] }
            ])
        );
    }

    #[test]
    fn loot_modifiers_are_guessed_from_their_fields() {
        let change = |value: Value| Renewer::default().change(&value);
        let of_cows = json!([{ "condition": "forge:loot_table_id", "loot_table_id": "minecraft:entities/cow" }]);
        let cows =
            json!([{ "type": "forge:loot_table_id", "loot_table_id": "minecraft:entities/cow" }]);
        let new = change(
            json!({ "type": "lamps:add_item", "conditions": of_cows, "item": "lamps:lamp", "minItems": 1, "maxItems": 3, "probability": 0.5 }),
        );
        let new = new.unwrap();
        assert_eq!(new["type"], "neoforge:add_table");
        assert_eq!(new["conditions"][0], cows[0]);
        assert_eq!(new["conditions"][1]["chance"], 0.5);
        let entry = &new["table"]["pools"][0]["entries"][0];
        assert_eq!(entry["name"], "lamps:lamp");
        assert_eq!(entry["modifier"]["count"]["max"], 3);

        let new = change(
            json!({ "type": "lamps:more", "conditions": of_cows, "lootTable": "lamps:inject/cow" }),
        );
        assert_eq!(
            new,
            Ok(
                json!({ "type": "neoforge:add_table", "conditions": cows, "table": "lamps:inject/cow" })
            )
        );
        let new = change(
            json!({ "type": "lamps:swap", "conditions": of_cows, "removed_item": "minecraft:beef", "added_item": "lamps:lamp" }),
        );
        let new = new.unwrap();
        assert_eq!(new["type"], "tachyon:change_loot");
        assert_eq!(new["items"]["items"], "minecraft:beef");

        for own in [
            json!({ "type": "lamps:smelt", "conditions": [] }),
            json!({ "type": "lamps:roll", "item": "lamps:lamp", "weight": 4 }),
        ] {
            let problem = change(own).unwrap_err();
            assert!(problem.starts_with("lamps:"), "{problem}");
        }
    }
}
