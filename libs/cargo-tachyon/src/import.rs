//! Carries `assets/` and `data/` of a Minecraft mod over into a mod for tachyon: folders and
//! recipes of older versions are put into the form of today, and the authors are written down.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use serde_json::{Value, json};

use crate::jar::{Mod, lenient_json};
use crate::loot::Renewer;
use crate::structures;
use crate::unzip::is_safe_name;

/// Folders of data packs that had other names before 1.21. Below `tags/` the same.
const RENAMED: &[(&str, &str)] = &[
    ("advancements", "advancement"),
    ("functions", "function"),
    ("item_modifiers", "item_modifier"),
    ("loot_tables", "loot_table"),
    ("predicates", "predicate"),
    ("recipes", "recipe"),
    ("structures", "structure"),
    ("tags/blocks", "tags/block"),
    ("tags/entity_types", "tags/entity_type"),
    ("tags/fluids", "tags/fluid"),
    ("tags/functions", "tags/function"),
    ("tags/game_events", "tags/game_event"),
    ("tags/items", "tags/item"),
];

/// What lay in `assets/` up to 1.12 and belongs to the data pack since.
const WAS_IN_ASSETS: &[&str] = &[
    "advancements/",
    "functions/",
    "loot_tables/",
    "recipes/",
    "structures/",
];

/// What to carry over, and where.
pub struct Wanted<'a> {
    /// Beginnings of paths, such as `assets/lamps/textures`. Empty: all of `assets/` and `data/`.
    pub only: Vec<String>,
    /// Who allowed it, where and when. Needed if the licence does not.
    pub permission: Option<&'a str>,
    /// Replace files that are there.
    pub overwrite: bool,
    /// Makes the models of Java code into files, if there is something that can.
    pub models: Option<Models<'a>>,
}

/// The mod that files are carried into.
pub struct Port<'a> {
    pub root: &'a Path,
    pub id: &'a str,
}

/// How many files of each kind were written.
pub type Done = BTreeMap<String, usize>;

/// Writes the models that the original builds in Java code, over those that are there if the flag says so;
/// a report of them. The engine's closed tool has one.
pub type Models<'a> = &'a dyn Fn(&Mod, &Port, bool, &mut Done) -> Result<String, String>;

/// Copies from `of` into the mod `to`; a report of what was done.
pub fn import(of: &Mod, to: &Port, wanted: &Wanted) -> Result<String, String> {
    let Port { root, id: new } = *to;
    let permission = wanted.permission.map(str::trim).filter(|p| !p.is_empty());
    let licences = of.all_licences();
    let free = !licences.is_empty() && licences.iter().all(|l| l.lets_copy());
    if !free && permission.is_none() {
        return Err(format!(
            "nothing was copied. {}\nIf the authors allowed it, give `permission` (`--permission` on the command line): who, where and when. If you read the licence and it allows this, quote its sentence there. Ask the person you work for; do not make it up. It is written into CREDITS.md.",
            crate::licence::verdict(&licences)
        ));
    }

    let old = &of.about.id;
    let mut done = Done::new();
    let mut left: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut changed = 0;
    let mut renewer = Renewer::default();
    let mut guessed: BTreeMap<String, usize> = BTreeMap::new();
    for (path, data) in &of.files {
        let picked = wanted.only.is_empty() || wanted.only.iter().any(|o| path.starts_with(o));
        if !picked || !(path.starts_with("assets/") || path.starts_with("data/")) {
            continue;
        }
        if path.starts_with("assets/minecraft/") {
            let why = "files in the game's own namespace: often made from Mojang's pictures, which the authors cannot give away. Look at each one";
            left.entry(why).or_default().push(path);
            continue;
        }
        if path.contains("/worldgen/configured_feature/") {
            let why = "features of older versions. 26.3 reads worldgen/feature, written another way: the example minerals has one";
            left.entry(why).or_default().push(path);
            continue;
        }
        let (name, mut data) = carried(path, data, old, new, &mut renewer.notes);
        if !is_safe_name(&name) {
            left.entry("names a mod's file may not have")
                .or_default()
                .push(path);
            continue;
        }
        let target = root.join(&name);
        if target.exists() && !wanted.overwrite {
            left.entry("files the mod has already")
                .or_default()
                .push(path);
            continue;
        }
        if is_loot(&name) {
            match new_loot(&name, &data.bytes, &mut renewer) {
                Ok(None) => {}
                Ok(Some(bytes)) => {
                    data.bytes = bytes;
                    data.changed = true;
                }
                Err(problem) => {
                    *guessed.entry(problem).or_default() += 1;
                    left.entry("loot modifiers that are classes of the original; write them as neoforge:add_table or tachyon:change_loot")
                        .or_default()
                        .push(path);
                    continue;
                }
            }
        }
        if name.ends_with(".json") && inside(&name).starts_with("advancement/") {
            let was_old = path.contains("/advancements/");
            if let Some(bytes) = new_advancement(&data.bytes, was_old, &mut renewer) {
                data.bytes = bytes;
                data.changed = true;
            }
        }
        let failed = |e: std::io::Error| format!("{}: {e}", target.display());
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir).map_err(failed)?;
        }
        std::fs::write(&target, &data.bytes).map_err(failed)?;
        changed += usize::from(data.changed);
        let kind: Vec<&str> = name.split('/').take(3).collect();
        *done.entry(kind.join("/")).or_default() += 1;
    }

    let models = match wanted.models {
        Some(write) => write(of, to, wanted.overwrite, &mut done)?,
        None => String::new(),
    };
    let mut out = String::new();
    let total: usize = done.values().sum();
    let _ = writeln!(out, "{total} files copied into {}:", root.display());
    for (kind, count) in &done {
        let _ = writeln!(out, "- {kind}: {count}");
    }
    if changed > 0 {
        let _ = writeln!(
            out,
            "{changed} of them were put into today's form (names, recipes, loot, advancements, structures)."
        );
    }
    if !renewer.notes.is_empty() {
        let _ = writeln!(out, "To look at by hand:");
        for note in &renewer.notes {
            let _ = writeln!(out, "- {note}");
        }
    }
    if !guessed.is_empty() {
        let _ = writeln!(out, "Types of the loot modifiers left out:");
        for (problem, count) in &guessed {
            let _ = writeln!(out, "- {count} of {problem}");
        }
    }
    for (why, files) in &left {
        let shown: Vec<&str> = files.iter().take(10).copied().collect();
        let _ = writeln!(
            out,
            "Left out, {}: {} ({})",
            files.len(),
            why,
            shown.join(", ")
        );
    }
    out.push_str(&models);
    // The engine reads `forge:conditional` itself (API 0.4.179).
    let types = crate::inspect::own_recipe_types(of).into_keys();
    let types = types.filter(|kind| kind != "forge:conditional");
    let of_loader = |kind: &String| {
        ["forge:", "neoforge:", "fabric:"]
            .iter()
            .any(|l| kind.starts_with(l))
    };
    let (loaders, types): (Vec<String>, Vec<String>) = types.partition(of_loader);
    if !loaders.is_empty() {
        let _ = writeln!(
            out,
            "Recipes of these types are the loader's; write them anew as plain ones: {}",
            loaders.join(", ")
        );
    }
    if !types.is_empty() {
        let _ = writeln!(
            out,
            "Recipes of these types need a [[recipe_types]] entry and a machine that makes them, or `like` and `assembled` there when a crafting grid does: {}",
            types.join(", ")
        );
    }
    if total > 0 {
        let credited = credit(of, root, &done.into_keys().collect(), permission)?;
        out.push_str(&credited);
    }
    out.push_str("Look over what was copied: the server's log names files it cannot read.\n");
    Ok(out)
}

struct Carried {
    bytes: Vec<u8>,
    changed: bool,
}

/// A file under its new name and with its contents as the game of today reads them.
fn carried(
    path: &str,
    data: &[u8],
    old: &str,
    new: &str,
    notes: &mut BTreeSet<String>,
) -> (String, Carried) {
    let mut parts = path.splitn(3, '/');
    let (root, namespace, rest) = (parts.next(), parts.next(), parts.next());
    let (mut root, namespace) = (root.unwrap_or_default(), namespace.unwrap_or_default());
    let rest = rest.unwrap_or_default();
    if WAS_IN_ASSETS.iter().any(|folder| rest.starts_with(folder)) {
        root = "data";
    }
    let namespace = if namespace == old { new } else { namespace };
    let mut rest = rest.to_owned();
    if root == "data" {
        let renamed = RENAMED.iter().find_map(|(from, to)| {
            let below = rest.strip_prefix(from)?.strip_prefix('/')?;
            Some(format!("{to}/{below}"))
        });
        rest = renamed.unwrap_or(rest);
    } else {
        // Since 1.19.3 only these two folders become textures of blocks and items.
        for (from, to) in [
            ("textures/blocks/", "textures/block/"),
            ("textures/items/", "textures/item/"),
        ] {
            if let Some(below) = rest.strip_prefix(from) {
                rest = format!("{to}{below}");
            }
        }
        if rest.starts_with("lang/") {
            rest = rest.to_lowercase();
        }
    }
    let same = |name: String| {
        let bytes = data.to_vec();
        let changed = name != path;
        (name, Carried { bytes, changed })
    };
    if let Some(name) = rest.strip_suffix(".lang") {
        let bytes = old_words(data);
        let name = format!("{root}/{namespace}/{name}.json");
        return (
            name,
            Carried {
                bytes,
                changed: true,
            },
        );
    }
    let name = format!("{root}/{namespace}/{rest}");
    if root == "data" && rest.starts_with("structure/") && rest.ends_with(".nbt") && old != new {
        return match structures::renamed(data, &|text| renamed(text, old, new)) {
            Some(bytes) => {
                let changed = true;
                (name, Carried { bytes, changed })
            }
            None => same(name),
        };
    }
    if !rest.ends_with(".json") {
        return same(name);
    }
    let Some(mut value) = lenient_json(data) else {
        return same(name);
    };
    // Comments, stray commas and the like, which the game read once.
    let loose = serde_json::from_slice::<Value>(data).is_err();
    let before = value.clone();
    if old != new {
        rename(&mut value, old, new);
    }
    if root == "assets" && rest.starts_with("models/") {
        new_textures(&mut value);
    }
    if root == "data" && rest.starts_with("recipe/") {
        new_recipe(&mut value);
    }
    if root == "data" {
        load_conditions(&mut value, old, new, notes);
    }
    if root == "data" {
        if rest.starts_with("worldgen/structure/") {
            structures::structure(&mut value, notes);
        } else if rest.starts_with("worldgen/structure_set/") {
            structures::set(&mut value, notes);
        } else if ["worldgen/processor_list/", "worldgen/template_pool/"]
            .iter()
            .any(|folder| rest.starts_with(folder))
        {
            structures::own_parts(&value, notes);
        } else if rest.starts_with("tags/") && optional_entries(&mut value) {
            notes.insert("tags: what is not the game's own became optional (\"required\": false). One block that is not there yet would empty the whole tag, such as minecraft:dirt, and all that contain it".to_owned());
        }
    }
    if value == before && !loose {
        return same(name);
    }
    let bytes = serde_json::to_vec_pretty(&value).unwrap_or_else(|_| data.to_vec());
    (
        name,
        Carried {
            bytes,
            changed: true,
        },
    )
}

/// Types of load conditions of Forge 1.20.1 that NeoForge has under its own name.
const FORGE_CONDITIONS: &[&str] = &[
    "true",
    "false",
    "not",
    "and",
    "or",
    "mod_loaded",
    "item_exists",
    "tag_empty",
];

/// Whether a list is one of load conditions (`{"type": ...}` each), not of loot conditions
/// (`{"condition": ...}`).
fn is_load_list(list: &Value) -> bool {
    let all = list.as_array().filter(|all| !all.is_empty());
    all.is_some_and(|all| {
        all.iter().all(|c| {
            let kind = c.get("type").and_then(Value::as_str).unwrap_or_default();
            c.get("condition").is_none()
                && (kind.starts_with("forge:")
                    || kind.starts_with("neoforge:")
                    || kind.starts_with("mantle:"))
                || kind.ends_with(":config") && c.get("prop").is_some()
        })
    })
}

/// One condition as the engine reads it (`neoforge:`, `tachyon:`); what it does not know stays.
fn load_condition(condition: &mut Value, old: &str, new: &str, notes: &mut BTreeSet<String>) {
    let Some(fields) = condition.as_object_mut() else {
        return;
    };
    let kind = fields
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    for inner in ["value", "values"] {
        match fields.get_mut(inner) {
            Some(Value::Array(all)) => {
                for one in all.iter_mut().filter(|one| one.is_object()) {
                    load_condition(one, old, new, notes);
                }
            }
            Some(one @ Value::Object(_)) => load_condition(one, old, new, notes),
            _ => {}
        }
    }
    let name = kind.split_once(':').map_or(kind.as_str(), |(_, name)| name);
    let texts = |value: Option<&Value>| match value {
        Some(Value::String(one)) => json!([one]),
        Some(list @ Value::Array(_)) => list.clone(),
        _ => json!([]),
    };
    let registry = fields.get("registry").cloned();
    let renewed = match kind.as_str() {
        _ if kind.starts_with("forge:") && FORGE_CONDITIONS.contains(&name) => {
            fields.insert("type".into(), json!(format!("neoforge:{name}")));
            return;
        }
        "mantle:tag_filled" => {
            json!({"type": "tachyon:tags_filled", "tags": texts(fields.get("tag"))})
        }
        "mantle:tag_combination_filled" => json!({
            "type": "tachyon:tags_filled",
            "tags": texts(fields.get("match")),
            "except": texts(fields.get("ignore")),
        }),
        _ if name == "config" && fields.get("prop").is_some() => {
            notes.insert(format!(
                "conditions {kind} became tachyon:setting of this mod: declare [[settings]] with their keys (prop), true or false"
            ));
            let space = kind.split(':').next().unwrap_or_default();
            let module = if space == old { new } else { space };
            json!({"type": "tachyon:setting", "mod": module, "key": fields.get("prop").cloned()})
        }
        _ if kind.starts_with("neoforge:") || kind.starts_with("tachyon:") => return,
        _ => {
            notes.insert(format!(
                "load conditions of type {kind} are not known to the engine: a file with one is left out; write them as neoforge: or tachyon: ones"
            ));
            return;
        }
    };
    *condition = renewed;
    if let (Some(registry), Some(fields)) = (registry, condition.as_object_mut()) {
        fields.insert("registry".into(), registry);
    }
}

/// Load conditions of Forge 1.20.1 and of Mantle in the form the engine reads (API 0.4.179):
/// `conditions` and `forge:conditions` at the top become `neoforge:conditions`, and the choices of
/// `forge:conditional` get conditions of known types.
fn load_conditions(value: &mut Value, old: &str, new: &str, notes: &mut BTreeSet<String>) {
    let Some(fields) = value.as_object_mut() else {
        return;
    };
    let top = match fields.get("conditions") {
        Some(list) if is_load_list(list) => fields.remove("conditions"),
        _ => fields.remove("forge:conditions"),
    };
    if let Some(mut list) = top {
        for condition in list.as_array_mut().into_iter().flatten() {
            load_condition(condition, old, new, notes);
        }
        fields.insert("neoforge:conditions".into(), list);
    }
    if fields.get("type").and_then(Value::as_str) == Some("forge:conditional") {
        let choices = fields.get_mut("recipes").and_then(Value::as_array_mut);
        for choice in choices.into_iter().flatten() {
            let conditions = choice.get_mut("conditions").and_then(Value::as_array_mut);
            for condition in conditions.into_iter().flatten() {
                load_condition(condition, old, new, notes);
            }
            if let Some(recipe) = choice.get_mut("recipe") {
                load_conditions(recipe, old, new, notes);
            }
        }
    }
}

/// Lets a tag load without the entries of mods: the port adds its own one by one, and other mods
/// may never be there. Whether something changed.
fn optional_entries(tag: &mut Value) -> bool {
    let mut changed = false;
    let values = tag.get_mut("values").and_then(Value::as_array_mut);
    for entry in values.into_iter().flatten() {
        let (id, says) = match &*entry {
            Value::String(id) => (id.clone(), false),
            Value::Object(fields) => match fields.get("id") {
                Some(Value::String(id)) => {
                    (id.clone(), fields.get("required") == Some(&json!(false)))
                }
                _ => continue,
            },
            _ => continue,
        };
        let namespace = id.trim_start_matches('#').split_once(':');
        if says || namespace.is_none_or(|(space, _)| space == "minecraft") {
            continue;
        }
        *entry = json!({ "id": id, "required": false });
        changed = true;
    }
    changed
}

/// What is below `data/<namespace>/` in a file's name.
fn inside(name: &str) -> &str {
    let rest = name.strip_prefix("data/").and_then(|n| n.split_once('/'));
    rest.map_or("", |(_, inside)| inside)
}

const LOOT: &[&str] = &[
    "item_modifier/",
    "loot_modifiers/",
    "loot_table/",
    "predicate/",
];

fn is_loot(name: &str) -> bool {
    name.ends_with(".json") && LOOT.iter().any(|folder| inside(name).starts_with(folder))
}

/// A loot file in today's form, `None` when it is in it. An error is a loot modifier whose effect
/// cannot be told from the file.
fn new_loot(name: &str, bytes: &[u8], renewer: &mut Renewer) -> Result<Option<Vec<u8>>, String> {
    let Some(mut value) = lenient_json(bytes) else {
        return Ok(None);
    };
    let before = value.clone();
    let folder = inside(name).split('/').next().unwrap_or_default();
    match folder {
        "loot_table" => renewer.table(&mut value),
        "predicate" => renewer.predicate(&mut value),
        "item_modifier" => renewer.modifier(&mut value),
        _ if name.ends_with("/global_loot_modifiers.json") => {}
        _ => value = renewer.change(&value)?,
    }
    let new = (value != before).then(|| serde_json::to_vec_pretty(&value).ok());
    Ok(new.flatten())
}

/// An advancement in today's form, `None` when it is in it. `was_old` is one of 1.20.6 or before.
fn new_advancement(bytes: &[u8], was_old: bool, renewer: &mut Renewer) -> Option<Vec<u8>> {
    let mut value = lenient_json(bytes)?;
    let before = value.clone();
    renewer.advancement(&mut value, was_old);
    (value != before).then(|| serde_json::to_vec_pretty(&value).ok())?
}

/// `key=value` lines of the language files before 1.13, as JSON. The keys stay.
fn old_words(data: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(data);
    let lines = text.lines().filter(|line| !line.starts_with('#'));
    let words = lines.filter_map(|line| line.split_once('='));
    let words: serde_json::Map<String, Value> = words
        .map(|(key, value)| (key.trim().to_owned(), value.into()))
        .collect();
    serde_json::to_vec_pretty(&words).unwrap_or_default()
}

/// An id of the old namespace in the new one: `old:x`, `#old:x`, or a translation's key.
fn renamed(text: &str, old: &str, new: &str) -> Option<String> {
    let (mark, id) = match text.strip_prefix('#') {
        Some(id) => ("#", id),
        None => ("", text),
    };
    if let Some(id) = id.strip_prefix(old).and_then(|rest| rest.strip_prefix(':')) {
        return Some(format!("{mark}{new}:{id}"));
    }
    // `block.old.lamp` and `itemGroup.old.main`
    let mut parts = text.splitn(3, '.');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(kind), Some(namespace), rest) if namespace == old && !kind.contains(' ') => {
            let rest = rest.map(|rest| format!(".{rest}")).unwrap_or_default();
            Some(format!("{kind}.{new}{rest}"))
        }
        _ => None,
    }
}

/// Every id of the old namespace in a file.
fn rename(value: &mut Value, old: &str, new: &str) {
    let renamed = |text: &str| renamed(text, old, new);
    match value {
        Value::String(text) => {
            if let Some(new) = renamed(text) {
                *text = new;
            }
        }
        Value::Array(all) => all.iter_mut().for_each(|v| rename(v, old, new)),
        Value::Object(fields) => {
            let all = std::mem::take(fields);
            for (key, mut value) in all {
                rename(&mut value, old, new);
                fields.insert(renamed(&key).unwrap_or(key), value);
            }
        }
        _ => {}
    }
}

/// `lamps:blocks/lamp` in models becomes `lamps:block/lamp`.
fn new_textures(model: &mut Value) {
    let textures = model.get_mut("textures").and_then(Value::as_object_mut);
    for texture in textures.into_iter().flat_map(|all| all.values_mut()) {
        let Value::String(name) = texture else {
            continue;
        };
        let (namespace, path) = match name.split_once(':') {
            Some((namespace, path)) => (format!("{namespace}:"), path),
            None => (String::new(), name.as_str()),
        };
        let new = [("blocks/", "block/"), ("items/", "item/")];
        let new = new.iter().find_map(|(from, to)| {
            let path = path.strip_prefix(from)?;
            Some(format!("{namespace}{to}{path}"))
        });
        if let Some(new) = new {
            *name = new;
        }
    }
}

/// Recipes of the game's own types as they are written since 1.21.2: an ingredient is an id or a
/// `#tag`, a result has `id`.
fn new_recipe(recipe: &mut Value) {
    let kind = recipe["type"].as_str().unwrap_or_default().to_owned();
    let kind = kind.strip_prefix("minecraft:").unwrap_or(&kind);
    let known = [
        "crafting_",
        "smelting",
        "blasting",
        "smoking",
        "campfire_",
        "stonecutting",
        "smithing_",
    ];
    let Some(fields) = recipe.as_object_mut() else {
        return;
    };
    if kind.contains(':') || !known.iter().any(|k| kind.starts_with(k)) {
        return;
    }
    let fields_with_one = ["ingredient", "base", "addition", "template"];
    for (key, value) in fields.iter_mut() {
        match (key.as_str(), value) {
            (key, value) if fields_with_one.contains(&key) => new_ingredient(value),
            ("ingredients", Value::Array(all)) => all.iter_mut().for_each(new_ingredient),
            ("key", Value::Object(all)) => all.values_mut().for_each(new_ingredient),
            _ => {}
        }
    }
    let count = fields.get("count").cloned();
    let mut uses_count = false;
    match fields.get_mut("result") {
        // Furnaces and the stonecutter had the bare id, the second with a count beside it.
        Some(Value::String(id)) if kind != "crafting_transmute" => {
            let id = std::mem::take(id);
            let mut result = json!({ "id": id });
            if let Some(count) = count {
                result["count"] = count;
                uses_count = true;
            }
            fields.insert("result".to_owned(), result);
        }
        Some(Value::Object(result)) => {
            if let Some(id) = result.remove("item") {
                result.insert("id".to_owned(), id);
            }
        }
        _ => {}
    }
    if uses_count {
        fields.remove("count");
    }
}

fn new_ingredient(value: &mut Value) {
    let new = match value {
        Value::Object(fields) if fields.len() == 1 => match (fields.get("item"), fields.get("tag"))
        {
            (Some(Value::String(id)), _) => Value::String(id.clone()),
            (_, Some(Value::String(tag))) => Value::String(format!("#{tag}")),
            _ => return,
        },
        Value::Array(all) => {
            all.iter_mut().for_each(new_ingredient);
            match &all[..] {
                // A tag cannot stand in a list.
                [Value::String(only)] => Value::String(only.clone()),
                _ => return,
            }
        }
        _ => return,
    };
    *value = new;
}

/// Writes who made the original into CREDITS.md and puts its licence beside it.
fn credit(
    of: &Mod,
    root: &Path,
    kinds: &BTreeSet<String>,
    permission: Option<&str>,
) -> Result<String, String> {
    let about = &of.about;
    let path = root.join("CREDITS.md");
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    let heading = format!("## {} {}", about.title(), about.version);
    if !text.contains(&heading) {
        if !text.is_empty() && !text.ends_with("\n\n") {
            text.push('\n');
        }
        let _ = writeln!(text, "{heading}\n");
        let authors = match about.authors.is_empty() {
            true => "(find out and write them down)".to_owned(),
            false => about.authors.join(", "),
        };
        let _ = writeln!(text, "- Authors: {authors}");
        for link in &about.links {
            let _ = writeln!(text, "- {link}");
        }
        let licence = match about.licence.as_str() {
            "" => "none named",
            licence => licence,
        };
        let _ = writeln!(text, "- Licence: {licence}");
        if let Some(permission) = permission {
            let _ = writeln!(text, "- Permission: {permission}");
        }
        let kinds: Vec<&str> = kinds.iter().map(String::as_str).collect();
        let _ = writeln!(text, "- Carried over: {}", kinds.join(", "));
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let mut out = format!("{} names the authors; check it.\n", path.display());
    for file in &of.licences {
        // Only the mod's own, not those of what it has inside.
        let name = file.path.strip_prefix("META-INF/").unwrap_or(&file.path);
        if name.contains('/') || !is_safe_name(name) {
            continue;
        }
        let to = root.join(format!("LICENSE-original-{name}"));
        if !to.exists() {
            let data = of.files.get(&file.path).cloned().unwrap_or_default();
            std::fs::write(&to, data).map_err(|e| format!("{}: {e}", to.display()))?;
            let _ = writeln!(out, "{} is the original's licence.", to.display());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jar::tests::files;

    fn new_mod(name: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("tachyon-import-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn lamps(licence: &str) -> Mod {
        let about = format!(
            r#"{{"id":"my-lamps","name":"Lamps","version":"2","license":"{licence}","authors":["Ann"]}}"#
        );
        let recipe = br##"{"type":"minecraft:crafting_shaped","key":{"#":{"item":"my-lamps:rod"},
            "x":[{"tag":"c:glass"}]},"pattern":["#x"],"result":{"item":"my-lamps:lamp","count":2}}"##;
        let mut all = files(&[
            ("LICENSE", b"Permission is hereby granted, free of charge"),
            ("assets/minecraft/textures/entity/pig.png", b"png"),
            ("assets/my-lamps/textures/blocks/lamp.png", b"png"),
            (
                "assets/my-lamps/lang/en_US.lang",
                b"# x\ntile.lamp.name=Lamp\n",
            ),
            (
                "assets/my-lamps/lang/de_de.json",
                br#"{"block.my-lamps.lamp":"Lampe"}"#,
            ),
            (
                "assets/my-lamps/models/block/lamp.json",
                br#"{"textures":{"all":"my-lamps:blocks/lamp"}}"#,
            ),
            ("data/my-lamps/recipes/lamp.json", recipe),
            ("assets/my-lamps/loot_tables/blocks/lamp.json", b"{}"),
            (
                "data/my-lamps/loot_modifiers/cow.json",
                br#"{"type":"my-lamps:add","conditions":[{"condition":"forge:loot_table_id",
                    "loot_table_id":"minecraft:entities/cow"}],"item":"my-lamps:lamp"}"#,
            ),
            (
                "data/my-lamps/loot_modifiers/smelt.json",
                br#"{"type":"my-lamps:smelt","conditions":[]}"#,
            ),
            (
                "data/minecraft/tags/blocks/wool.json",
                br##"{"values":["#my-lamps:soft","stone",{"id":"other:x","required":false}]}"##,
            ),
            (
                "data/minecraft/tags/blocks/dirt.json",
                b"{\n  // the game read this once\n  \"values\": [\"minecraft:stone\"]\n}",
            ),
            ("data/my-lamps/worldgen/configured_feature/ore.json", b"{}"),
            ("a/B.class", b""),
        ]);
        all.insert("fabric.mod.json".into(), about.into_bytes());
        Mod::of(all).unwrap()
    }

    fn my_lamps(root: &Path) -> Port<'_> {
        let id = "my_lamps";
        Port { root, id }
    }

    const ALL: Wanted = Wanted {
        only: Vec::new(),
        permission: None,
        overwrite: false,
        models: None,
    };

    #[test]
    fn carries_over_and_renews() {
        let root = new_mod("renews");
        let report = import(&lamps("MIT"), &my_lamps(&root), &ALL).unwrap();
        let json = |path: &str| -> Value {
            let text = std::fs::read(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
            serde_json::from_slice(&text).unwrap()
        };
        assert!(
            root.join("assets/my_lamps/textures/block/lamp.png")
                .is_file()
        );
        assert!(!root.join("assets/minecraft").exists() && !root.join("a").exists());
        assert!(!root.join("data/my_lamps/worldgen").exists());
        let model = json("assets/my_lamps/models/block/lamp.json");
        assert_eq!(model["textures"]["all"], "my_lamps:block/lamp");
        assert_eq!(
            json("assets/my_lamps/lang/en_us.json")["tile.lamp.name"],
            "Lamp"
        );
        assert_eq!(
            json("assets/my_lamps/lang/de_de.json")["block.my_lamps.lamp"],
            "Lampe"
        );
        assert_eq!(json("data/my_lamps/loot_table/blocks/lamp.json"), json!({}));
        let cow = json("data/my_lamps/loot_modifiers/cow.json");
        assert_eq!(cow["type"], "neoforge:add_table");
        assert_eq!(
            cow["table"]["pools"][0]["entries"][0]["name"],
            "my_lamps:lamp"
        );
        assert!(
            !root
                .join("data/my_lamps/loot_modifiers/smelt.json")
                .exists()
        );
        assert!(report.contains("1 of my_lamps:smelt"), "{report}");
        let recipe = json("data/my_lamps/recipe/lamp.json");
        assert_eq!(recipe["key"]["#"], "my_lamps:rod");
        assert_eq!(recipe["key"]["x"], "#c:glass");
        assert_eq!(
            recipe["result"],
            json!({ "id": "my_lamps:lamp", "count": 2 })
        );
        assert_eq!(
            json("data/minecraft/tags/block/wool.json")["values"],
            json!([{ "id": "#my_lamps:soft", "required": false }, "stone",
                { "id": "other:x", "required": false }])
        );
        assert_eq!(
            json("data/minecraft/tags/block/dirt.json")["values"][0],
            "minecraft:stone"
        );
        let credits = std::fs::read_to_string(root.join("CREDITS.md")).unwrap();
        assert!(credits.contains("Authors: Ann") && credits.contains("Licence: MIT"));
        assert!(root.join("LICENSE-original-LICENSE").is_file());
        assert!(report.contains("pig.png"), "{report}");

        // A second time nothing is replaced or written twice.
        let again = import(&lamps("MIT"), &my_lamps(&root), &ALL).unwrap();
        assert!(
            again.starts_with("0 files") && again.contains("has already"),
            "{again}"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn reserved_rights_need_a_permission() {
        let root = new_mod("rights");
        let problem = import(&lamps("ARR"), &my_lamps(&root), &ALL).unwrap_err();
        assert!(problem.starts_with("nothing was copied"), "{problem}");
        assert!(!root.join("assets").exists());
        let wanted = Wanted {
            only: vec!["assets/my-lamps/textures".into()],
            permission: Some("Ann, by mail, 2026-12-08"),
            overwrite: false,
            models: None,
        };
        import(&lamps("ARR"), &my_lamps(&root), &wanted).unwrap();
        let credits = std::fs::read_to_string(root.join("CREDITS.md")).unwrap();
        assert!(credits.contains("Permission: Ann, by mail"));
        assert!(!root.join("data").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn old_furnace_recipes_get_a_result_with_an_id() {
        let mut recipe = json!({ "type": "minecraft:stonecutting", "ingredient": [{ "item": "a:b" }, { "item": "a:c" }], "result": "a:d", "count": 4 });
        new_recipe(&mut recipe);
        assert_eq!(
            recipe,
            json!({ "type": "minecraft:stonecutting", "ingredient": ["a:b", "a:c"], "result": { "id": "a:d", "count": 4 } })
        );
        let mut other = json!({ "type": "lamps:melting", "result": "a:d" });
        let before = other.clone();
        new_recipe(&mut other);
        assert_eq!(other, before);
    }

    #[test]
    fn load_conditions_of_forge_and_mantle_get_the_engines_form() {
        let mut notes = BTreeSet::new();
        let mut recipe = json!({"type": "tc:melting", "conditions": [
            {"type": "forge:mod_loaded", "modid": "create"},
            {"type": "forge:not", "value": {"type": "forge:item_exists", "item": "a:b"}},
            {"type": "mantle:tag_filled", "registry": "minecraft:fluid", "tag": "forge:tin"},
            {"type": "mantle:tag_combination_filled", "match": ["forge:ores/tin", "forge:ore_rates/dense"]},
            {"type": "tc:config", "prop": "cheap"}
        ]});
        load_conditions(&mut recipe, "tc", "tinkers", &mut notes);
        assert_eq!(
            recipe,
            json!({"type": "tc:melting", "neoforge:conditions": [
                {"type": "neoforge:mod_loaded", "modid": "create"},
                {"type": "neoforge:not", "value": {"type": "neoforge:item_exists", "item": "a:b"}},
                {"type": "tachyon:tags_filled", "tags": ["forge:tin"], "registry": "minecraft:fluid"},
                {"type": "tachyon:tags_filled", "tags": ["forge:ores/tin", "forge:ore_rates/dense"], "except": []},
                {"type": "tachyon:setting", "mod": "tinkers", "key": "cheap"}
            ]})
        );
        // Conditions of loot are not those of loading.
        let mut modifier = json!({"conditions": [{"condition": "minecraft:killed_by_player"}]});
        let before = modifier.clone();
        load_conditions(&mut modifier, "tc", "tinkers", &mut notes);
        assert_eq!(modifier, before);
        let mut chosen = json!({"type": "forge:conditional", "recipes": [
            {"conditions": [{"type": "forge:true"}], "recipe": {"type": "x"}}
        ]});
        load_conditions(&mut chosen, "tc", "tinkers", &mut notes);
        assert_eq!(
            chosen["recipes"][0]["conditions"][0],
            json!({"type": "neoforge:true"})
        );
    }
}
