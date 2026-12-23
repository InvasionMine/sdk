//! A Minecraft mod as its file tells it: who made it, for which game and loader, what it needs.
//! Fabric, Quilt, NeoForge and Forge, the old `mcmod.info` too, and mods that say it in code only.

use std::path::Path;

use serde_json::Value;

use crate::class;
use crate::licence::{self, Licence};
use crate::unzip::{self, Files, unzip};

/// The most a folder may hold to be read as a mod.
const MAX_FOLDER_BYTES: u64 = 512 << 20;

/// What the metadata of a mod says. Empty where it says nothing.
#[derive(Debug, Default)]
pub struct About {
    pub loaders: Vec<&'static str>,
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub authors: Vec<String>,
    /// The game's versions it runs on.
    pub game: String,
    /// `client`, `server` or both, as the loader calls it.
    pub side: String,
    /// Other mods it needs, with versions.
    pub needs: Vec<String>,
    /// Where it can be found: sources, home page, issues.
    pub links: Vec<String>,
    /// The classes the loader starts.
    pub starts: Vec<String>,
    /// The licence the metadata names.
    pub licence: String,
}

pub struct Mod {
    pub files: Files,
    pub about: About,
    pub licences: Vec<LicenceFile>,
}

/// A file about the licence, anywhere in the mod.
pub struct LicenceFile {
    pub path: String,
    pub licence: Licence,
}

impl Mod {
    /// Reads a jar, or a folder with what a jar holds.
    pub fn open(path: &Path) -> Result<Self, String> {
        Self::of(files(path)?).ok_or_else(|| {
            format!("{}: not a mod: neither metadata in it (fabric.mod.json, quilt.mod.json, META-INF/neoforge.mods.toml, META-INF/mods.toml, mcmod.info) nor a class with @Mod. For sources, give the folder src/main/resources", path.display())
        })
    }

    pub fn of(files: Files) -> Option<Self> {
        let about = About::read(&files)?;
        let licences = files.iter().filter(|(path, _)| licence::is_about(path));
        let licences = licences.map(|(path, text)| LicenceFile {
            path: path.clone(),
            licence: Licence::of_text(&String::from_utf8_lossy(text)),
        });
        let licences = licences.collect();
        Some(Self {
            files,
            about,
            licences,
        })
    }

    /// Every licence the file speaks of: the metadata's first. If that names none and no file is
    /// about the mod itself, nothing is allowed, whatever the licences of its libraries say.
    pub fn all_licences(&self) -> Vec<Licence> {
        let About { id, licence, .. } = &self.about;
        let mut files = self.licences.iter();
        let mut all = Vec::new();
        if !licence.is_empty() || !files.any(|file| licence::is_of_mod(&file.path, id)) {
            all.push(Licence::of_name(licence));
        }
        for file in &self.licences {
            if !all.contains(&file.licence) {
                all.push(file.licence);
            }
        }
        all
    }
}

/// The files of a jar or a folder. `mod.jar!META-INF/jars/part.jar` is a jar inside of a jar.
pub fn files(path: &Path) -> Result<Files, String> {
    let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    if path.is_dir() {
        return folder(path);
    }
    if let Some((outer, inner)) = path.to_str().and_then(|path| path.rsplit_once('!'))
        && !path.exists()
    {
        let inner = inner.replace('\\', "/");
        let mut outside = files(Path::new(outer))?;
        let Some(jar) = outside.remove(inner.trim_start_matches('/')) else {
            let jars = outside.keys().filter(|name| name.ends_with(".jar"));
            let jars: Vec<&str> = jars.map(String::as_str).collect();
            return Err(failed(&format!(
                "no such file inside; jars: {}",
                jars.join(", ")
            )));
        };
        return unzip(&jar).map_err(|e| failed(&e));
    }
    let size = std::fs::metadata(path).map_err(|e| failed(&e))?.len();
    if size > unzip::MAX_PACKED {
        return Err(failed(&"over 128 MiB. Unpack it and give the folder"));
    }
    let bytes = std::fs::read(path).map_err(|e| failed(&e))?;
    unzip(&bytes).map_err(|e| failed(&e))
}

fn folder(root: &Path) -> Result<Files, String> {
    let mut files = Files::new();
    let mut left = MAX_FOLDER_BYTES;
    let mut open = vec![(root.to_owned(), String::new())];
    while let Some((dir, prefix)) = open.pop() {
        let failed = |e: std::io::Error| format!("{}: {e}", dir.display());
        for entry in std::fs::read_dir(&dir).map_err(failed)? {
            let entry = entry.map_err(failed)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type().map_err(failed)?;
            let path = format!("{prefix}{name}");
            if kind.is_dir() {
                if !name.starts_with('.') {
                    open.push((entry.path(), format!("{path}/")));
                }
            } else if kind.is_file() {
                let size = entry.metadata().map_err(failed)?.len();
                let rest = left.checked_sub(size);
                left = rest.ok_or_else(|| format!("{}: over 512 MiB", root.display()))?;
                files.insert(path, std::fs::read(entry.path()).map_err(failed)?);
            }
        }
    }
    Ok(files)
}

/// JSON as loaders take it: some mods have line breaks inside their texts, comments, or a comma
/// after the last entry.
pub fn lenient_json(text: &[u8]) -> Option<Value> {
    let text = String::from_utf8_lossy(text);
    let text = text.trim_start_matches('\u{feff}');
    serde_json::from_str(text).ok().or_else(|| {
        let one_line: String = plain(text)
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        serde_json::from_str(&one_line).ok()
    })
}

/// The text without comments and without commas before a closing bracket.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // Where a comma stands after which nothing has come yet.
    let mut comma = None;
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            out.push(c);
            match c {
                '\\' => out.extend(chars.next()),
                '"' => quoted = false,
                _ => {}
            }
            continue;
        }
        match (c, chars.peek()) {
            ('#', _) | ('/', Some('/')) => {
                while chars.next_if(|c| *c != '\n').is_some() {}
                continue;
            }
            ('/', Some('*')) => {
                chars.next();
                let mut before = ' ';
                for c in chars.by_ref() {
                    if before == '*' && c == '/' {
                        break;
                    }
                    before = c;
                }
                continue;
            }
            (']' | '}', _) => {
                if let Some(at) = comma.take() {
                    out.remove(at);
                }
            }
            (',', _) => comma = Some(out.len()),
            (c, _) if !c.is_whitespace() => comma = None,
            _ => {}
        }
        quoted = c == '"';
        out.push(c);
    }
    out
}

/// A text, or the texts of a list, or what stands under `name` in them.
fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::String(text) => vec![text.clone()],
        Value::Array(all) => all.iter().flat_map(texts).collect(),
        Value::Object(fields) => {
            let named = ["name", "value", "id"].iter().find_map(|k| fields.get(*k));
            named.map(texts).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

fn text(value: &Value) -> String {
    texts(value).join(", ")
}

impl About {
    fn read(files: &Files) -> Option<Self> {
        let json = |name: &str| files.get(name).and_then(|f| lenient_json(f));
        let toml = |name: &str| {
            let text = String::from_utf8_lossy(files.get(name)?).into_owned();
            toml::from_str::<toml::Table>(&text).ok()
        };
        let mut found: Vec<Self> = Vec::new();
        found.extend(json("fabric.mod.json").map(|v| Self::fabric(&v)));
        found.extend(json("quilt.mod.json").map(|v| Self::quilt(&v)));
        let jar_version = jar_version(files);
        for (file, loader) in [
            ("META-INF/neoforge.mods.toml", "NeoForge"),
            ("META-INF/mods.toml", "Forge"),
        ] {
            found.extend(toml(file).map(|t| Self::forge(&t, loader, &jar_version)));
        }
        found.extend(json("mcmod.info").map(|v| Self::old_forge(&v)));
        if found.is_empty() {
            found.extend(Self::in_code(files));
        }
        let mut all = found.into_iter();
        let mut about = all.next()?;
        for other in all {
            about.loaders.extend(other.loaders);
            // What the first file does not say, another one may.
            for (own, other) in [
                (&mut about.licence, other.licence),
                (&mut about.description, other.description),
                (&mut about.game, other.game),
            ] {
                if own.is_empty() {
                    *own = other;
                }
            }
        }
        Some(about)
    }

    fn fabric(value: &Value) -> Self {
        let mut about = Self {
            loaders: vec!["Fabric"],
            id: text(&value["id"]),
            name: text(&value["name"]),
            version: text(&value["version"]),
            description: text(&value["description"]),
            authors: texts(&value["authors"]),
            side: match value["environment"].as_str() {
                Some(side @ ("client" | "server")) => side.to_owned(),
                _ => "client and server".to_owned(),
            },
            licence: text(&value["license"]),
            ..Self::default()
        };
        for (id, versions) in value["depends"].as_object().into_iter().flatten() {
            about.need(id, &text(versions));
        }
        for (what, link) in value["contact"].as_object().into_iter().flatten() {
            about.links.push(format!("{what}: {}", text(link)));
        }
        for (what, classes) in value["entrypoints"].as_object().into_iter().flatten() {
            about.starts.push(format!("{what}: {}", text(classes)));
        }
        about
    }

    fn quilt(value: &Value) -> Self {
        let loader = &value["quilt_loader"];
        let metadata = &loader["metadata"];
        let mut about = Self {
            loaders: vec!["Quilt"],
            id: text(&loader["id"]),
            name: text(&metadata["name"]),
            version: text(&loader["version"]),
            description: text(&metadata["description"]),
            licence: text(&metadata["license"]),
            side: "client and server".to_owned(),
            ..Self::default()
        };
        if let Some(people) = metadata["contributors"].as_object() {
            about.authors = people.keys().cloned().collect();
        }
        for needed in loader["depends"].as_array().into_iter().flatten() {
            about.need(&text(needed), &text(&needed["versions"]));
        }
        for (what, link) in metadata["contact"].as_object().into_iter().flatten() {
            about.links.push(format!("{what}: {}", text(link)));
        }
        about
    }

    fn forge(table: &toml::Table, loader: &'static str, jar_version: &str) -> Self {
        // The same shape as the JSON of the others from here on.
        let value = serde_json::to_value(table).unwrap_or_default();
        let first = &value["mods"][0];
        let mut about = Self {
            loaders: vec![loader],
            id: text(&first["modId"]),
            name: text(&first["displayName"]),
            version: text(&first["version"]).replace("${file.jarVersion}", jar_version),
            description: text(&first["description"]),
            licence: text(&value["license"]),
            side: match value["clientSideOnly"].as_bool() {
                Some(true) => "client".to_owned(),
                _ => "client and server".to_owned(),
            },
            ..Self::default()
        };
        let authors = &first["authors"];
        let authors = if authors.is_null() {
            &value["authors"]
        } else {
            authors
        };
        about.authors = texts(authors);
        for needed in value["dependencies"][&about.id]
            .as_array()
            .into_iter()
            .flatten()
        {
            let wanted = needed["mandatory"] == true || needed["type"] == "required";
            if wanted {
                about.need(&text(&needed["modId"]), &text(&needed["versionRange"]));
            }
        }
        for (what, link) in [
            ("home", &first["displayURL"]),
            ("issues", &value["issueTrackerURL"]),
        ] {
            if let Some(link) = link.as_str() {
                about.links.push(format!("{what}: {link}"));
            }
        }
        about
    }

    fn old_forge(value: &Value) -> Self {
        let list = if value.is_array() {
            value
        } else {
            &value["modList"]
        };
        let first = &list[0];
        let mut about = Self {
            loaders: vec!["Forge (mcmod.info)"],
            id: text(&first["modid"]),
            name: text(&first["name"]),
            version: text(&first["version"]),
            description: text(&first["description"]),
            authors: texts(&first["authorList"]),
            game: text(&first["mcversion"]),
            needs: texts(&first["requiredMods"]),
            ..Self::default()
        };
        if let Some(link) = first["url"].as_str().filter(|link| !link.is_empty()) {
            about.links.push(format!("home: {link}"));
        }
        about
    }

    /// Forge starts every class with `@Mod`, with or without metadata beside it.
    fn in_code(files: &Files) -> Option<Self> {
        let classes = files.iter().filter(|(path, _)| path.ends_with(".class"));
        let mut classes = classes.filter_map(|(_, data)| class::read(data));
        classes.find_map(|class| {
            let is_mod = |kind: &str| kind.ends_with("fml/common/Mod");
            let says = class.annotations.iter().find(|a| is_mod(&a.kind))?;
            let text = |key| says.texts(key).join(", ");
            let id = [text("modid"), text("value")];
            Some(Self {
                loaders: vec!["Forge (no metadata, only @Mod)"],
                id: id.into_iter().find(|id| !id.is_empty())?,
                name: text("name"),
                version: text("version"),
                needs: says
                    .texts("dependencies")
                    .into_iter()
                    .map(Into::into)
                    .collect(),
                game: text("acceptedMinecraftVersions"),
                starts: vec![class.name.clone()],
                ..Self::default()
            })
        })
    }

    fn need(&mut self, id: &str, versions: &str) {
        match id {
            "minecraft" => self.game = versions.to_owned(),
            "java" | "fabricloader" | "quilt_loader" | "forge" | "neoforge" => {}
            _ => self
                .needs
                .push(format!("{id} {versions}").trim().to_owned()),
        }
    }

    /// Its name, or its id when it has none.
    pub fn title(&self) -> &str {
        match self.name.is_empty() {
            true => &self.id,
            false => &self.name,
        }
    }
}

/// The version in the jar's manifest, which Forge's metadata may point to.
fn jar_version(files: &Files) -> String {
    let manifest = files.get("META-INF/MANIFEST.MF");
    let text = manifest.map(|m| String::from_utf8_lossy(m).into_owned());
    let text = text.unwrap_or_default();
    let mut lines = text.lines();
    let version = lines.find_map(|l| l.strip_prefix("Implementation-Version:"));
    version.unwrap_or("unknown").trim().to_owned()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn files(all: &[(&str, &[u8])]) -> Files {
        let all = all.iter();
        all.map(|(name, data)| ((*name).to_owned(), data.to_vec()))
            .collect()
    }

    #[test]
    fn reads_json_with_comments_and_spare_commas() {
        let text = br##"{ // of the author
  "link": "https://example.org/#a", /* two
  lines, */ "said": "\"//\"",
  # old
  "all": [1, 2, // the last
  ],
}"##;
        let read = lenient_json(text).unwrap();
        let wanted =
            serde_json::json!({"link": "https://example.org/#a", "said": "\"//\"", "all": [1, 2]});
        assert_eq!(read, wanted);
        assert!(lenient_json(b"{\"a\": }").is_none());
    }

    #[test]
    fn reads_fabric_with_a_broken_line() {
        let json = br#"{"id":"lamps","name":"Lamps","version":"1.2","description":"Two
lines","authors":["Ann",{"name":"Bo"}],"license":["MIT"],"environment":"client",
"contact":{"sources":"https://example.org/lamps"},"entrypoints":{"client":["a.Lamps"]},
"depends":{"minecraft":">=26.3","fabricloader":"*","cloth-config":">=1"}}"#;
        let about = Mod::of(files(&[("fabric.mod.json", json)])).unwrap().about;
        assert_eq!(
            (about.id.as_str(), about.game.as_str()),
            ("lamps", ">=26.3")
        );
        assert_eq!(about.description, "Two lines");
        assert_eq!(about.authors, ["Ann", "Bo"]);
        assert_eq!(about.needs, ["cloth-config >=1"]);
        assert_eq!(about.side, "client");
        assert_eq!(about.starts, ["client: a.Lamps"]);
        assert_eq!(about.licence, "MIT");
    }

    #[test]
    fn reads_forge_of_both_ages() {
        let toml = br#"license = "All Rights Reserved"
[[mods]]
modId = "lamps"
version = "${file.jarVersion}"
authors = "Ann"
[[dependencies.lamps]]
modId = "minecraft"
mandatory = true
versionRange = "[1.20.1,)"
[[dependencies.lamps]]
modId = "jei"
mandatory = false
versionRange = "*"
"#;
        let manifest = b"Manifest-Version: 1.0\r\nImplementation-Version: 3.1\r\n";
        let about = Mod::of(files(&[
            ("META-INF/mods.toml", toml),
            ("META-INF/MANIFEST.MF", manifest),
        ]));
        let about = about.unwrap().about;
        assert_eq!((about.version.as_str(), about.title()), ("3.1", "lamps"));
        assert_eq!(about.game, "[1.20.1,)");
        assert!(about.needs.is_empty());

        let info = br#"[{"modid":"old","name":"Old","mcversion":"1.12.2","authorList":["Cy"]}]"#;
        let about = Mod::of(files(&[("mcmod.info", info)])).unwrap().about;
        assert_eq!((about.id.as_str(), about.game.as_str()), ("old", "1.12.2"));
        assert!(Mod::of(files(&[("a.txt", b"")])).is_none());
    }

    #[test]
    fn licences_of_libraries_allow_nothing() {
        let info: &[u8] = br#"[{"modid":"old"}]"#;
        let apache: &[u8] = b"Apache License";
        let free = |path: &str| {
            let of = Mod::of(files(&[("mcmod.info", info), (path, apache)]));
            of.unwrap().all_licences().iter().all(|l| l.lets_copy())
        };
        assert!(free("LICENSE.txt") && free("LICENSE_old"));
        assert!(!free("META-INF/LICENSE.txt") && !free("LICENSE-gson") && !free("x.txt"));
    }
}
