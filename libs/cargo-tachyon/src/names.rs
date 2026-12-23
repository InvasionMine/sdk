//! Readable names for the game's classes, methods and fields in mods up to 1.21.11, which call them
//! `class_1799` and `method_7960` (Fabric) or `m_41619_` (Forge). The tables that tell what is what
//! are not ours: a person who plays or makes mods has them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::jar;

/// What a table calls the classes and their members, by the names in the game's own jar.
#[derive(Default)]
struct Table {
    classes: HashMap<String, String>,
    /// By class, name and, for methods, types.
    members: HashMap<(String, String, String), String>,
}

#[derive(Default)]
struct Tables {
    /// The names mods use.
    coded: Vec<Table>,
    /// Mojang's own.
    official: Vec<Table>,
    /// From one to the other at once.
    direct: Names,
}

/// Readable names by the coded ones.
#[derive(Default)]
pub struct Names {
    classes: HashMap<String, String>,
    /// The last parts of the classes' names, and members, whose numbers are never used twice.
    others: HashMap<String, String>,
}

/// Whether a name is one of those that stand for another.
pub fn is_coded(name: &str) -> bool {
    let last = name.rsplit(['/', '$']).next().unwrap_or(name);
    let starts = [
        "class_", "method_", "field_", "comp_", "func_", "m_", "f_", "C_",
    ];
    let mut rest = starts.iter().filter_map(|start| last.strip_prefix(start));
    rest.any(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

fn last(class: &str) -> &str {
    class.rsplit('/').next().unwrap_or(class)
}

impl Names {
    pub fn is_empty(&self) -> bool {
        self.others.is_empty()
    }

    /// Reads the tables a person named: files, jars with such files, or a version of the game whose
    /// tables a launcher on this computer keeps.
    pub fn open(given: &[String]) -> Result<Self, String> {
        let mut tables = Tables::default();
        for given in given {
            let path = Path::new(given);
            if path.exists() {
                tables.read_file(path)?;
                continue;
            }
            let is_version = given.starts_with(|c: char| c.is_ascii_digit());
            let found = match is_version {
                true => kept(given),
                false => return Err(format!("names: no file {given}")),
            };
            if found.is_empty() {
                return Err(format!(
                    "names: no launcher here keeps tables for {given}. Give files: the mappings of Yarn (Fabric), or mcp_config or intermediary together with Mojang's client mappings"
                ));
            }
            for path in found {
                tables.read_file(&path)?;
            }
        }
        let names = tables.join();
        match names.is_empty() && !given.is_empty() {
            true => Err("names: these files lead from no coded name to a readable one. Mojang's client mappings need the table of the loader beside them (mcp_config or intermediary)".to_owned()),
            false => Ok(names),
        }
    }

    fn add_class(&mut self, coded: &str, readable: &str) {
        if is_coded(coded) {
            self.classes.insert(coded.to_owned(), readable.to_owned());
            let (coded, readable) = (last(coded), last(readable));
            self.others.insert(coded.to_owned(), readable.to_owned());
        }
    }

    fn add_member(&mut self, coded: &str, readable: &str) {
        if is_coded(coded) && coded != readable {
            self.others.insert(coded.to_owned(), readable.to_owned());
        }
    }

    /// The whole name of a class.
    pub fn class<'a>(&'a self, name: &'a str) -> &'a str {
        self.classes.get(name).map_or(name, String::as_str)
    }

    /// The text with readable names.
    pub fn translate(&self, text: &str) -> String {
        if self.is_empty() {
            return text.to_owned();
        }
        let is_part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '/');
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find(is_part) {
            out.push_str(&rest[..start]);
            rest = &rest[start..];
            let end = rest.find(|c| !is_part(c)).unwrap_or(rest.len());
            let word = &rest[..end];
            rest = &rest[end..];
            let known = |word: &str| self.classes.get(word).or_else(|| self.others.get(word));
            if let Some(name) = known(word) {
                out.push_str(name);
            } else if let Some(name) = word.strip_prefix('L').and_then(known) {
                // A class among the types of a method.
                out.push('L');
                out.push_str(name);
            } else {
                out.push_str(word);
            }
        }
        out.push_str(rest);
        out
    }
}

impl Tables {
    fn read_file(&mut self, path: &Path) -> Result<(), String> {
        let is_packed = path
            .extension()
            .is_some_and(|end| end == "jar" || end == "zip");
        let before = self.size();
        if is_packed {
            for (name, data) in jar::files(path)? {
                let ends = [".tiny", ".csv", ".tsrg", ".srg", ".txt"];
                if ends.iter().any(|end| name.ends_with(end)) {
                    self.read(&String::from_utf8_lossy(&data));
                }
            }
        } else {
            let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
            self.read(&String::from_utf8_lossy(&data));
        }
        match self.size() == before {
            true => Err(format!(
                "{}: no table of names this tool knows (Tiny, TSRG, CSV of MCP, Mojang's mappings)",
                path.display()
            )),
            false => Ok(()),
        }
    }

    fn size(&self) -> usize {
        self.coded.len() + self.official.len() + self.direct.others.len()
    }

    /// Reads a table of any kind; a text that is none changes nothing.
    fn read(&mut self, text: &str) {
        let first = text.lines().next().unwrap_or_default();
        if first.starts_with("tiny\t2") || first.starts_with("v1\t") {
            self.read_tiny(text);
        } else if first.starts_with("searge,name") {
            for line in text.lines() {
                let mut parts = line.split(',');
                if let (Some(coded), Some(name)) = (parts.next(), parts.next()) {
                    self.direct.add_member(coded, name);
                }
            }
        } else if text.lines().take(20).any(|line| line.contains(" -> ")) {
            self.official.push(mojang(text));
        } else if let Some(table) = tsrg(text) {
            self.coded.push(table);
        }
    }

    /// Tiny files have a column for each kind of names.
    fn read_tiny(&mut self, text: &str) {
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
        let kinds = if head[0] == "tiny" {
            head.get(3..)
        } else {
            head.get(1..)
        };
        let kinds = kinds.unwrap_or_default();
        let column = |kind: &str| kinds.iter().position(|k| *k == kind);
        let (official, coded) = (column("official"), column("intermediary"));
        let named = column("named");
        let mut table = Table::default();
        let mut class = "";
        for line in lines {
            let parts: Vec<&str> = line.split('\t').collect();
            // What it is, its class, its types, its names.
            let (is_class, types, names) = match parts[..] {
                ["c" | "CLASS", ..] => (true, "", &parts[1..]),
                ["", "m", types, ..] => (false, types, &parts[3..]),
                ["", "f", _, ..] => (false, "", &parts[3..]),
                ["METHOD", of, types, ..] => {
                    class = of;
                    (false, types, &parts[3..])
                }
                ["FIELD", of, _, ..] => {
                    class = of;
                    (false, "", &parts[3..])
                }
                _ => continue,
            };
            let name = |column: Option<usize>| {
                let name = column.and_then(|at| names.get(at)).copied();
                name.filter(|name| !name.is_empty())
            };
            if is_class {
                class = names.first().copied().unwrap_or_default();
            }
            match (name(official), name(coded), name(named)) {
                (_, Some(coded), Some(named)) if is_class => self.direct.add_class(coded, named),
                (_, Some(coded), Some(named)) => self.direct.add_member(coded, named),
                (Some(own), Some(coded), None) if is_class => {
                    table.classes.insert(own.to_owned(), coded.to_owned());
                }
                (Some(own), Some(coded), None) => {
                    let key = (class.to_owned(), own.to_owned(), types.to_owned());
                    table.members.insert(key, coded.to_owned());
                }
                _ => {}
            }
        }
        if !table.classes.is_empty() {
            self.coded.push(table);
        }
    }

    /// Goes from the coded names through those in the game's jar to Mojang's.
    fn join(self) -> Names {
        let mut names = self.direct;
        for coded in &self.coded {
            for official in &self.official {
                for (own, name) in &coded.classes {
                    if let Some(readable) = official.classes.get(own) {
                        names.add_class(name, readable);
                    }
                }
                for (own, name) in &coded.members {
                    if let Some(readable) = official.members.get(own) {
                        names.add_member(name, readable);
                    }
                }
            }
        }
        names
    }
}

/// Forge's tables: a class in a line, its members in lines with a tab.
fn tsrg(text: &str) -> Option<Table> {
    let mut table = Table::default();
    let mut class = String::new();
    for line in text.lines().filter(|line| !line.starts_with("tsrg2 ")) {
        if line.starts_with("\t\t") {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if let Some(member) = line.strip_prefix('\t') {
            let parts: Vec<&str> = member.split(' ').collect();
            let (own, types, name) = match parts[..] {
                [own, types, name, ..] if types.starts_with('(') => (own, types, name),
                [own, name, ..] => (own, "", name),
                _ => return None,
            };
            let key = (class.clone(), own.to_owned(), types.to_owned());
            table.members.insert(key, name.to_owned());
        } else if let [own, name, ..] = parts[..] {
            class = own.to_owned();
            table.classes.insert(class.clone(), name.to_owned());
        }
    }
    (!table.members.is_empty()).then_some(table)
}

/// Mojang's mappings, as ProGuard writes them: readable names on the left.
fn mojang(text: &str) -> Table {
    let lines = || {
        text.lines()
            .filter(|line| !line.trim_start().starts_with('#'))
    };
    let mut own: HashMap<&str, &str> = HashMap::new();
    for line in lines().filter(|line| !line.starts_with(' ')) {
        if let Some((name, short)) = line.trim_end_matches(':').split_once(" -> ") {
            own.insert(name, short);
        }
    }
    // A type of a source as the file format has it, with the names in the jar.
    let kind = |name: &str| {
        let inner = name.trim_end_matches("[]");
        let letter = match inner {
            "byte" => "B".to_owned(),
            "char" => "C".to_owned(),
            "double" => "D".to_owned(),
            "float" => "F".to_owned(),
            "int" => "I".to_owned(),
            "long" => "J".to_owned(),
            "short" => "S".to_owned(),
            "boolean" => "Z".to_owned(),
            "void" => "V".to_owned(),
            class => {
                let class = own.get(class).copied().unwrap_or(class);
                format!("L{};", class.replace('.', "/"))
            }
        };
        let arrays = (name.len() - inner.len()) / 2;
        format!("{}{letter}", "[".repeat(arrays))
    };
    let mut table = Table::default();
    let mut class = "";
    for line in lines() {
        let Some((left, short)) = line.trim_end_matches(':').split_once(" -> ") else {
            continue;
        };
        if !line.starts_with(' ') {
            class = short;
            table
                .classes
                .insert(class.to_owned(), left.replace('.', "/"));
            continue;
        }
        // "    10:12:void run(int) -> a": lines of the source stand first.
        let left = left.trim_start().rsplit(':').next().unwrap_or(left);
        let Some((gives, rest)) = left.split_once(' ') else {
            continue;
        };
        let (name, types) = match rest.split_once('(') {
            Some((name, takes)) => {
                let takes = takes.trim_end_matches(')').split(',');
                let takes: String = takes.filter(|t| !t.is_empty()).map(kind).collect();
                (name, format!("({takes}){}", kind(gives)))
            }
            None => (rest, String::new()),
        };
        let key = (class.to_owned(), short.to_owned(), types);
        table.members.insert(key, name.to_owned());
    }
    table
}

/// Tables for a version of the game that launchers on this computer keep for the loaders.
fn kept(version: &str) -> Vec<PathBuf> {
    let Some(roaming) = std::env::var_os("APPDATA").map(PathBuf::from) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let launchers = [
        "PrismLauncher",
        "MultiMC",
        "PolyMC",
        ".minecraft",
        "ModrinthApp/meta",
    ];
    for launcher in launchers {
        let libraries = roaming.join(launcher).join("libraries");
        for library in [
            "net/minecraft/client",
            "de/oceanlabs/mcp/mcp_config",
            "net/neoforged/neoform",
            "net/fabricmc/intermediary",
        ] {
            found.extend(kept_in(&libraries.join(library), version));
        }
    }
    found
}

/// The tables in the folders of one library. Only the game's own fit any other.
fn kept_in(library: &Path, version: &str) -> Option<PathBuf> {
    let list = |folder: &Path| {
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let mut all: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
        all.sort();
        all
    };
    let name = |path: &Path| {
        let name = path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    };
    let folders = list(library).into_iter().rev().filter(|folder| {
        let name = name(folder);
        name == version || name.starts_with(&format!("{version}-"))
    });
    let mut files = folders.flat_map(|folder| list(&folder));
    let is_table = |path: &PathBuf| {
        let name = name(path);
        name.ends_with("-mappings.txt") || name.starts_with("intermediary-")
    };
    files.find(is_table)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOJANG: &str = "# (c)\na.b.Stack -> cfz:\n# {\"id\":\"x\"}\n    int count -> k\n    12:13:boolean isEmpty() -> b\n    15:16:void with(a.b.Stack,int[]) -> b\na.b.Stack$Kind -> cfz$a:\n";

    fn names(tables: &[&str]) -> Names {
        let mut all = Tables::default();
        tables.iter().for_each(|table| all.read(table));
        all.join()
    }

    #[test]
    fn forge_and_fabric_lead_to_mojangs_names() {
        let forge = "tsrg2 obf srg id\ncfz net/minecraft/src/C_41_ 41\n\tk f_7_ 7\n\tb ()Z m_8_ 8\n\t\tstatic\n\tb (Lcfz;[I)V m_9_ 9\n";
        let forge = names(&[forge, MOJANG]);
        assert_eq!(
            forge.translate("if (x.m_8_()) { y.m_9_(x, f_7_); } m_99_"),
            "if (x.isEmpty()) { y.with(x, count); } m_99_"
        );
        let fabric = "v1\tofficial\tintermediary\nCLASS\tcfz\tnet/minecraft/class_5\nCLASS\tcfz$a\tnet/minecraft/class_5$class_6\nFIELD\tcfz\tI\tk\tfield_7\nMETHOD\tcfz\t()Z\tb\tmethod_8\n";
        let fabric = names(&[MOJANG, fabric]);
        assert_eq!(fabric.class("net/minecraft/class_5"), "a/b/Stack");
        assert_eq!(
            fabric.translate("class_5$class_6 x = Lnet/minecraft/class_5;method_8()Z"),
            "Stack$Kind x = La/b/Stack;isEmpty()Z"
        );
        assert!(names(&[MOJANG]).is_empty() && names(&["hello"]).is_empty());
    }

    #[test]
    fn yarn_and_mcp_need_no_other_table() {
        let yarn = "tiny\t2\t0\tintermediary\tnamed\nc\tnet/minecraft/class_5\tnet/minecraft/item/ItemStack\n\tf\tI\tfield_7\tcount\n\tm\t()Z\tmethod_8\tisEmpty\n\t\tp\t0\t\tx\n";
        let yarn = names(&[yarn]);
        assert_eq!(
            yarn.translate("class_5.method_8() + field_7"),
            "ItemStack.isEmpty() + count"
        );
        let mcp = names(&["searge,name,side,desc\nfunc_12_a,getItem,2,\"x, y\"\n"]);
        assert_eq!(mcp.translate("x.func_12_a()"), "x.getItem()");
        assert!(Names::open(&["no/such/file".to_owned()]).is_err());
        assert!(Names::open(&[]).is_ok_and(|names| names.is_empty()));
        assert!(is_coded("net/minecraft/class_5$class_6") && is_coded("m_41619_"));
        assert!(!is_coded("method_name") && !is_coded("a/b/Stack"));
    }
}
