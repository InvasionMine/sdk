//! A mod as one file: `<id>-<version>.tachyonmod` is a zip with `mod.toml` in its root, the component, `assets/`,
//! `data/` and the folders of its guides and resource packs. Only what packing needs is read from the manifest; the game checks the rest
//! when it loads the mod, and editors do with the schema of `mod.toml`.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;

/// Files by their paths in the mod, with `/`.
pub type Files = BTreeMap<String, Vec<u8>>;

const MANIFEST: &str = "mod.toml";
/// The game takes no larger files, and no more of them.
const MAX_PACKED: usize = 128 << 20;
const MAX_UNPACKED: usize = 512 << 20;
const MAX_FILES: usize = 65_000;
/// The terms of the SDK, whose code is in every component built with it.
const SDK_LICENSE: &str = include_str!("../LICENSE");

/// What packing needs to know of `mod.toml`.
#[derive(Debug, Default)]
pub struct Manifest {
    pub id: String,
    pub version: String,
    pub entry: Option<String>,
    /// More files of the manifest.
    included: Vec<String>,
    /// The folders of the guides and of the resource packs.
    folders: Vec<String>,
}

fn read(root: &Path, name: &str) -> Result<Vec<u8>, String> {
    let path = root.join(name);
    std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
}

fn table(root: &Path, name: &str) -> Result<toml::Table, String> {
    let text = String::from_utf8(read(root, name)?).map_err(|_| format!("{name} is not UTF-8"))?;
    text.parse().map_err(|e| format!("{name}: {e}"))
}

impl Manifest {
    pub fn read(root: &Path) -> Result<Self, String> {
        let main = table(root, MANIFEST)?;
        let info = main.get("mod").and_then(toml::Value::as_table);
        let info = info.ok_or("mod.toml has no [mod]")?;
        let text = |key: &str| info.get(key).and_then(toml::Value::as_str);
        let needed = |key: &str| text(key).ok_or_else(|| format!("[mod] has no {key}"));
        let mut manifest = Self {
            id: needed("id")?.to_owned(),
            version: needed("version")?.to_owned(),
            entry: text("entry").map(str::to_owned),
            ..Self::default()
        };
        if !valid_id(&manifest.id) {
            return Err(format!("`{}` is not a mod id: {ID_RULE}", manifest.id));
        }
        // It becomes part of a file's name.
        let plain = |c: char| c.is_ascii_alphanumeric() || ".-+".contains(c);
        if manifest.version.is_empty() || !manifest.version.chars().all(plain) {
            return Err(format!("`{}` is not a version", manifest.version));
        }
        let include = info.get("include").and_then(toml::Value::as_array);
        for pattern in include.into_iter().flatten() {
            let pattern = pattern.as_str().ok_or("include holds names of files")?;
            for name in matching(root, pattern)? {
                if !manifest.included.contains(&name) {
                    manifest.included.push(name);
                }
            }
        }
        manifest.add_folders(&main)?;
        for name in manifest.included.clone() {
            manifest.add_folders(&table(root, &name)?)?;
        }
        Ok(manifest)
    }

    fn add_folders(&mut self, from: &toml::Table) -> Result<(), String> {
        for list in ["guides", "packs"] {
            let entries = from.get(list).and_then(toml::Value::as_array);
            for entry in entries.into_iter().flatten() {
                let folder = entry.get("folder").and_then(toml::Value::as_str);
                let folder = folder.ok_or_else(|| format!("a [[{list}]] has no folder"))?;
                if !is_safe_name(folder) {
                    return Err(format!("`{folder}` is not a folder of the mod"));
                }
                self.folders.push(folder.to_owned());
            }
        }
        Ok(())
    }
}

pub const ID_RULE: &str =
    "a-z, 0-9 and _, 2 to 64 characters, a letter first, not minecraft or tachyon";

pub fn valid_id(id: &str) -> bool {
    (2..=64).contains(&id.len())
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !matches!(id, "minecraft" | "tachyon")
}

/// The files a pattern of `include` names, sorted: `*` in the file's name stands for any part of it.
fn matching(root: &Path, pattern: &str) -> Result<Vec<String>, String> {
    let wrong = |why: &str| format!("include `{pattern}`: {why}");
    if !is_safe_name(&pattern.replace('*', "x")) || !pattern.ends_with(".toml") {
        return Err(wrong("not the name of a .toml file in the mod"));
    }
    let (folder, name) = pattern.rsplit_once('/').unwrap_or(("", pattern));
    if folder.contains('*') {
        return Err(wrong("* may be in the file's name only"));
    }
    if !name.contains('*') {
        return match root.join(pattern).is_file() {
            true => Ok(vec![pattern.to_owned()]),
            false => Err(wrong("is not there")),
        };
    }
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root.join(folder)).into_iter().flatten() {
        let entry = entry.map_err(|e| wrong(&e.to_string()))?;
        let Ok(file) = entry.file_name().into_string() else {
            continue;
        };
        if entry.path().is_file() && fits(name, &file) {
            found.push(match folder {
                "" => file,
                folder => format!("{folder}/{file}"),
            });
        }
    }
    found.retain(|path| path != MANIFEST);
    found.sort();
    Ok(found)
}

fn fits(pattern: &str, name: &str) -> bool {
    let Some((first, rest)) = pattern.split_once('*') else {
        return pattern == name;
    };
    let Some(name) = name.strip_prefix(first) else {
        return false;
    };
    let mut starts = name.char_indices().map(|(at, _)| at).chain([name.len()]);
    starts.any(|at| fits(rest, &name[at..]))
}

/// The files of the mod in `root` that go into its file. Sources and build folders stay out.
pub fn collect(root: &Path, of: &Manifest, component: Option<Vec<u8>>) -> Result<Files, String> {
    let mut files = Files::new();
    files.insert(MANIFEST.to_owned(), read(root, MANIFEST)?);
    for name in &of.included {
        files.insert(name.clone(), read(root, name)?);
    }
    if let Some(entry) = &of.entry {
        if component.is_some() {
            let terms = SDK_LICENSE.replace("\r\n", "\n");
            files.insert("LICENSE-tachyon-sdk".into(), terms.into());
        }
        let bytes = component.map_or_else(|| read(root, entry), Ok)?;
        files.insert(entry.clone(), bytes);
    }
    let folders = ["assets", "data"].into_iter();
    for folder in folders.chain(of.folders.iter().map(String::as_str)) {
        if root.join(folder).is_dir() {
            add_folder(&root.join(folder), folder, &mut files)?;
        }
    }
    let beside = std::fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))?;
    for entry in beside.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let upper = name.to_ascii_uppercase();
        let for_people = ["README", "LICENSE", "CREDITS"]
            .iter()
            .any(|start| upper.starts_with(start));
        if (for_people || name.ends_with(".example.toml")) && entry.path().is_file() {
            files.insert(name.clone(), read(root, &name)?);
        }
    }
    Ok(files)
}

fn add_folder(dir: &Path, prefix: &str, files: &mut Files) -> Result<(), String> {
    let failed = |e| format!("{}: {e}", dir.display());
    for entry in std::fs::read_dir(dir).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return Err(format!("{} is not a name in UTF-8", entry.path().display()));
        };
        let path = format!("{prefix}/{name}");
        // Links are left out: they may lead out of the mod.
        let kind = entry.file_type().map_err(failed)?;
        if kind.is_dir() {
            add_folder(&entry.path(), &path, files)?;
        } else if kind.is_file() {
            files.insert(path, read(dir, name)?);
        }
        if files.len() > MAX_FILES {
            return Err(format!("the mod has more than {MAX_FILES} files"));
        }
    }
    Ok(())
}

/// A name every system can keep: a plain relative path, without what Windows gives a meaning to.
fn is_safe_name(name: &str) -> bool {
    let device = |stem: &str| {
        let stem = stem.to_ascii_lowercase();
        let port = stem.strip_prefix("com").or(stem.strip_prefix("lpt"));
        matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
            || port.is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
    };
    name.len() <= 200
        && !name.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
        && !name.chars().any(char::is_control)
        && name.split('/').all(|part| {
            let stem = part.split('.').next().unwrap_or_default();
            !part.is_empty() && !part.ends_with(['.', ' ']) && !device(stem)
        })
}

fn check_names(files: &Files) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    let mut folders = BTreeSet::new();
    for name in files.keys() {
        if !is_safe_name(name) {
            return Err(format!("`{name}` is not a name a mod's file may have"));
        }
        // Two names that differ in case only are one file on Windows.
        let lower = name.to_lowercase();
        for (at, _) in lower.match_indices('/') {
            folders.insert(lower[..at].to_owned());
        }
        if !seen.insert(lower) {
            return Err(format!(
                "`{name}` is there twice, in capitals and in small letters"
            ));
        }
    }
    match seen.intersection(&folders).next() {
        Some(both) => Err(format!("`{both}` is a file and a folder")),
        None => Ok(()),
    }
}

/// The zip. The same files always give the same bytes.
pub fn write(files: &Files) -> Result<Vec<u8>, String> {
    check_names(files)?;
    if files.len() > MAX_FILES || files.values().map(Vec::len).sum::<usize>() > MAX_UNPACKED {
        return Err("the mod is too large: 65000 files and 512 MiB at most".into());
    }
    let (mut out, mut directory) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let mut sum = flate2::Crc::new();
        sum.update(data);
        let level = flate2::Compression::best();
        let mut deflate = flate2::write::DeflateEncoder::new(Vec::new(), level);
        let deflated = deflate.write_all(data).and_then(|()| deflate.finish());
        let deflated = deflated.map_err(|e| format!("{name}: {e}"))?;
        let (method, body) = match deflated.len() < data.len() {
            true => (8u16, &deflated),
            false => (0, data),
        };
        // In the file's header and in the directory: version 2.0, names in UTF-8, the method, 1980-01-01.
        let mut common = Vec::new();
        for value in [20, 1 << 11, method, 0, 0x21] {
            common.extend(value.to_le_bytes());
        }
        for value in [sum.sum(), body.len() as u32, data.len() as u32] {
            common.extend(value.to_le_bytes());
        }
        common.extend((name.len() as u16).to_le_bytes());
        common.extend([0; 2]);
        let at = out.len() as u32;
        out.extend(b"PK\x03\x04");
        out.extend(&common);
        out.extend(name.as_bytes());
        out.extend(body);
        directory.extend(b"PK\x01\x02\x14\x00");
        directory.extend(&common);
        directory.extend([0; 10]);
        directory.extend(at.to_le_bytes());
        directory.extend(name.as_bytes());
    }
    let at = out.len() as u32;
    out.extend(&directory);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend((files.len() as u16).to_le_bytes());
    out.extend((files.len() as u16).to_le_bytes());
    out.extend((directory.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0; 2]);
    match out.len() > MAX_PACKED {
        true => Err("the mod is too large: 128 MiB packed at most".into()),
        false => Ok(out),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_what_belongs_in_a_mod() {
        let root = std::env::temp_dir().join(format!("tachyon-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let put = |name: &str, text: &str| {
            let path = root.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        let head = "[mod]\nid = \"gems\"\nversion = \"1.2.0\"\nentry = \"gems.wasm\"\n";
        put(
            "mod.toml",
            &format!("{head}include = [\"manifest/*.toml\"]\n"),
        );
        put(
            "manifest/b.toml",
            "[[guides]]\nid = \"book\"\nfolder = \"guide\"\n[[packs]]\nid = \"old\"\nfolder = \"packs/old\"\n",
        );
        put("manifest/a.toml", "");
        put("manifest/notes.txt", "");
        for name in [
            "guide/index.md",
            "packs/old/pack.mcmeta",
            "assets/gems/x.json",
            "README.md",
            "src/lib.rs",
            "target/x",
        ] {
            put(name, "{}");
        }
        let manifest = Manifest::read(&root).unwrap();
        assert_eq!(manifest.included, ["manifest/a.toml", "manifest/b.toml"]);
        let files = collect(&root, &manifest, Some(b"code".to_vec())).unwrap();
        let names: Vec<&str> = files.keys().map(String::as_str).collect();
        let expected = [
            "LICENSE-tachyon-sdk",
            "README.md",
            "assets/gems/x.json",
            "gems.wasm",
            "guide/index.md",
            "manifest/a.toml",
            "manifest/b.toml",
            "mod.toml",
            "packs/old/pack.mcmeta",
        ];
        assert_eq!(names, expected);
        assert_eq!(write(&files).unwrap(), write(&files).unwrap());
        // Without a Cargo.toml the component has to lie there.
        let missing = collect(&root, &manifest, None).unwrap_err();
        assert!(missing.contains("gems.wasm"), "{missing}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn patterns_and_names() {
        assert!(fits("*.toml", "a.toml") && fits("a*b*.toml", "axbx.toml"));
        assert!(!fits("a*.toml", "b.toml"));
        assert!(is_safe_name("data/a/b.json") && is_safe_name("com10.txt"));
        for bad in [
            "../x",
            "/x",
            "a//b",
            "a\\b",
            "c:x",
            "nul",
            "data/COM1.txt",
            "x.",
        ] {
            assert!(!is_safe_name(bad), "{bad}");
        }
        assert!(valid_id("ok_id") && !valid_id("Bad") && !valid_id("a"));
        assert!(!valid_id("minecraft"));
        let twice = Files::from([("a/X".into(), vec![]), ("a/x".into(), vec![])]);
        assert!(write(&twice).is_err());
        let both = Files::from([("a".into(), vec![]), ("a/x".into(), vec![])]);
        assert!(write(&both).is_err());
    }
}
