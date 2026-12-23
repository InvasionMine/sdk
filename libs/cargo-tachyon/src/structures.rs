//! Structures of other mods: the types of libraries that are the game's jigsaw with more options,
//! and ids inside templates. Templates of older versions need nothing: the game renews them.

use std::collections::BTreeSet;
use std::io::{Read as _, Write as _};

use serde_json::{Value, json};
use tachyon_engine::nbt::{self, Compound, Tag};

/// What the game's jigsaw reads.
const JIGSAW: &[&str] = &[
    "biomes",
    "dimension_padding",
    "liquid_settings",
    "max_distance_from_center",
    "pool_aliases",
    "project_start_to_heightmap",
    "size",
    "spawn_overrides",
    "start_height",
    "start_jigsaw_name",
    "start_pool",
    "step",
    "terrain_adaptation",
    "use_expansion_hack",
];

/// Unpacked bytes of one template, at most.
const MAX_SIZE: u64 = 256 << 20;

fn is_own(kind: &str) -> bool {
    kind.contains(':') && !kind.starts_with("minecraft:")
}

/// `worldgen/structure`: a type that has a start pool and a size is the game's jigsaw as well.
pub fn structure(value: &mut Value, notes: &mut BTreeSet<String>) {
    let Some(fields) = value.as_object_mut() else {
        return;
    };
    let kind = fields
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !is_own(kind) {
        return;
    }
    let kind = kind.to_owned();
    if !(fields.contains_key("start_pool") && fields.contains_key("size")) {
        notes.insert(format!(
            "structures of type {kind} are built by code of the original and do not generate: make them of minecraft:jigsaw"
        ));
        return;
    }
    let mut lost = Vec::new();
    fields.retain(|key, _| {
        let keep = key == "type" || JIGSAW.contains(&key.as_str());
        if !keep {
            lost.push(key.clone());
        }
        keep
    });
    // Libraries allow more than the game does.
    if let Some(size) = fields.get("size").and_then(Value::as_i64) {
        if size > 20 {
            lost.push(format!("size {size} (20 at most)"));
            fields.insert("size".into(), 20.into());
        }
    }
    if let Some(reach) = fields
        .get("max_distance_from_center")
        .and_then(Value::as_i64)
    {
        if reach > 128 {
            lost.push(format!("max_distance_from_center {reach} (128 at most)"));
            fields.insert("max_distance_from_center".into(), 128.into());
        }
    }
    fields.insert("type".into(), "minecraft:jigsaw".into());
    let start = fields.entry("start_height");
    start.or_insert_with(|| json!({ "absolute": 0 }));
    let hack = fields.entry("use_expansion_hack");
    hack.or_insert(Value::Bool(false));
    let without = match lost.is_empty() {
        true => String::new(),
        false => format!(", without {}", lost.join(", ")),
    };
    notes.insert(format!(
        "structures of type {kind} became minecraft:jigsaw{without}"
    ));
}

/// `worldgen/structure_set`: placements with a spacing are the game's random spread.
pub fn set(value: &mut Value, notes: &mut BTreeSet<String>) {
    let Some(placement) = value.get_mut("placement").and_then(Value::as_object_mut) else {
        return;
    };
    let kind = placement
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if !is_own(kind) {
        return;
    }
    let kind = kind.to_owned();
    if placement.contains_key("spacing") && placement.contains_key("separation") {
        placement.insert("type".into(), "minecraft:random_spread".into());
        notes.insert(format!(
            "structure sets placed by {kind} are placed by minecraft:random_spread; what else it looked at is gone"
        ));
    } else {
        notes.insert(format!(
            "structure sets placed by {kind} do not generate: give them a minecraft:random_spread"
        ));
    }
}

/// Processors and pool elements of the original's own, which are passed over or not read.
pub fn own_parts(value: &Value, notes: &mut BTreeSet<String>) {
    match value {
        Value::Array(all) => all.iter().for_each(|v| own_parts(v, notes)),
        Value::Object(fields) => {
            for (key, what) in [
                ("processor_type", "structure processors"),
                ("element_type", "pool elements"),
            ] {
                if let Some(kind) = fields.get(key).and_then(Value::as_str) {
                    if is_own(kind) {
                        notes.insert(format!(
                            "{what} of type {kind} are code of the original: the structure is built without them"
                        ));
                    }
                }
            }
            fields.values().for_each(|v| own_parts(v, notes));
        }
        _ => {}
    }
}

/// A template with the ids of one namespace in another; `None` when there are none or it cannot be
/// read.
pub fn renamed(bytes: &[u8], rename: &dyn Fn(&str) -> Option<String>) -> Option<Vec<u8>> {
    fn tag(value: &mut Tag, rename: &dyn Fn(&str) -> Option<String>) -> bool {
        match value {
            Tag::String(text) => match rename(text) {
                Some(new) => {
                    *text = new;
                    true
                }
                None => false,
            },
            // All of them: `any` would stop at the first.
            Tag::List(all) => all.iter_mut().fold(false, |d, v| tag(v, rename) | d),
            Tag::Compound(fields) => fields.values_mut().fold(false, |d, v| tag(v, rename) | d),
            _ => false,
        }
    }
    let mut raw = Vec::new();
    let unpacked = flate2::read::GzDecoder::new(bytes);
    unpacked.take(MAX_SIZE).read_to_end(&mut raw).ok()?;
    let (name, root): (String, Compound) = nbt::from_bytes(&raw).ok()?;
    let mut root = Tag::Compound(root);
    if !tag(&mut root, rename) {
        return None;
    }
    let raw = nbt::to_bytes(&name, root.as_compound()?).ok()?;
    let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    packed.write_all(&raw).ok()?;
    packed.finish().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_of_libraries_become_the_games() {
        let mut notes = BTreeSet::new();
        let mut value = json!({
            "type": "yungsapi:yung_jigsaw", "biomes": "#lamps:has_tower", "size": 30,
            "start_pool": "lamps:tower", "step": "surface_structures", "enhanced_terrain": {}
        });
        structure(&mut value, &mut notes);
        assert_eq!(
            value,
            json!({
                "type": "minecraft:jigsaw", "biomes": "#lamps:has_tower", "size": 20,
                "start_pool": "lamps:tower", "step": "surface_structures",
                "start_height": { "absolute": 0 }, "use_expansion_hack": false
            })
        );
        let said = notes.pop_first().unwrap();
        assert!(
            said.contains("enhanced_terrain") && said.contains("size 30"),
            "{said}"
        );

        let mut own = json!({ "type": "lamps:tower", "biomes": [] });
        let before = own.clone();
        structure(&mut own, &mut notes);
        assert_eq!(own, before);
        assert!(notes.pop_first().unwrap().contains("lamps:tower"));

        let mut placed = json!({ "structures": [], "placement": { "type": "lamps:far", "spacing": 9, "separation": 3, "salt": 1 } });
        set(&mut placed, &mut notes);
        assert_eq!(placed["placement"]["type"], "minecraft:random_spread");

        notes.clear();
        own_parts(
            &json!({ "processors": [{ "processor_type": "lamps:light" }, { "processor_type": "minecraft:nop" }] }),
            &mut notes,
        );
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn templates_name_the_new_namespace() {
        let text = |text: &str| Tag::String(text.to_owned());
        let of = |key: &str, value: Tag| Tag::Compound([(key.to_owned(), value)].into());
        let root: Compound = [
            (
                "palette".to_owned(),
                Tag::List(vec![of("Name", text("a:x")), of("Name", text("b:y"))]),
            ),
            ("pool".to_owned(), text("a:tower")),
        ]
        .into();
        let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        packed
            .write_all(&nbt::to_bytes("", &root).unwrap())
            .unwrap();
        let packed = packed.finish().unwrap();
        let rename = |id: &str| id.strip_prefix("a:").map(|rest| format!("c:{rest}"));
        let new = renamed(&packed, &rename).unwrap();
        let mut raw = Vec::new();
        flate2::read::GzDecoder::new(&new[..])
            .read_to_end(&mut raw)
            .unwrap();
        let (_, root) = nbt::from_bytes(&raw).unwrap();
        assert_eq!(root["pool"], text("c:tower"));
        let palette = root["palette"].as_list().unwrap();
        assert_eq!(palette[0], of("Name", text("c:x")));
        assert_eq!(palette[1], of("Name", text("b:y")));
        assert_eq!(renamed(&new, &rename), None);
        assert_eq!(renamed(b"no", &rename), None);
    }
}
