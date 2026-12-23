//! Work on a mod that is there already: waiting for its files to change, and a newer SDK.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

/// Folders deeper than this are left out.
const MAX_DEPTH: u32 = 16;

/// Files with their sizes and times. Two different looks mean that somebody changed something.
pub type Looks = Vec<(PathBuf, u64, Option<SystemTime>)>;

/// What the files of a mod look like, without what a build writes.
pub fn look(root: &Path) -> Looks {
    let mut looks = Looks::new();
    walk(root, 0, &mut looks);
    looks.sort();
    looks
}

fn walk(dir: &Path, depth: u32, looks: &mut Looks) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        let name = name.to_string_lossy();
        let made = matches!(&*name, "target" | "dist" | "Cargo.lock")
            || [".wasm", ".tachyonmod", ".part"]
                .iter()
                .any(|end| name.ends_with(end));
        if made || name.starts_with('.') {
            continue;
        }
        let Ok(about) = std::fs::metadata(&path) else {
            continue;
        };
        if !about.is_dir() {
            looks.push((path, about.len(), about.modified().ok()));
        } else if depth < MAX_DEPTH {
            walk(&path, depth + 1, looks);
        }
    }
}

/// Waits until the mod's files differ from `before` and have settled.
pub fn wait_for_change(root: &Path, before: &Looks) {
    let mut last = before.clone();
    loop {
        std::thread::sleep(Duration::from_millis(400));
        let now = look(root);
        if now != *before && now == last {
            return;
        }
        last = now;
    }
}

/// Takes the newest `tachyon-sdk` that the mod's `Cargo.toml` allows; cargo says which one that is.
pub fn update(root: &Path) -> Result<(), String> {
    let path = root.join("Cargo.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    can_update(&text)?;
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let done = Command::new(cargo)
        .args(["update", "--package", "tachyon-sdk"])
        .current_dir(root)
        .status()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    match done.success() {
        true => Ok(()),
        false => Err("cargo could not update tachyon-sdk".to_owned()),
    }
}

/// Whether the SDK comes from crates.io, so that cargo can find a newer one.
fn can_update(cargo_toml: &str) -> Result<(), String> {
    let table: toml::Table = cargo_toml.parse().map_err(|e| format!("Cargo.toml: {e}"))?;
    let sdk = table.get("dependencies").and_then(|d| d.get("tachyon-sdk"));
    let sdk = sdk.ok_or("Cargo.toml has no tachyon-sdk among its [dependencies]")?;
    match ["path", "git"].iter().find(|from| sdk.get(from).is_some()) {
        Some(from) => Err(format!(
            "the SDK of this mod comes from a {from}; write tachyon-sdk = \"0.4\" in Cargo.toml to take it from crates.io"
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_changes_but_not_what_a_build_makes() {
        let root = std::env::temp_dir().join(format!("tachyon-look-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["src", "target", "dist", ".git"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join("src/lib.rs"), "//").unwrap();
        let before = look(&root);
        assert_eq!(before.len(), 1);
        for made in [
            "target/x",
            "dist/x",
            ".git/x",
            "Cargo.lock",
            "a.wasm",
            "a.tachyonmod",
        ] {
            std::fs::write(root.join(made), "x").unwrap();
        }
        assert_eq!(look(&root), before);
        std::fs::write(root.join("src/lib.rs"), "// more").unwrap();
        assert_ne!(look(&root), before);
        wait_for_change(&root, &before);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn only_an_sdk_of_crates_io_is_updated() {
        let of = |line: &str| can_update(&format!("[dependencies]\n{line}\n"));
        assert!(of("tachyon-sdk = \"0.4\"").is_ok());
        assert!(of("tachyon-sdk = { version = \"0.4\" }").is_ok());
        assert!(
            of("tachyon-sdk = { path = \"sdk\" }")
                .unwrap_err()
                .contains("path")
        );
        assert!(
            of("tachyon-sdk = { git = \"https://example.org\" }")
                .unwrap_err()
                .contains("git")
        );
        assert!(of("serde = \"1\"").is_err() && can_update("[").is_err());
    }
}
