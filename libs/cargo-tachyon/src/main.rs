//! `cargo tachyon`: starts a mod for the Tachyon engine and packs it into one file.

mod pack;
mod template;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const USAGE: &str = "usage:
  cargo tachyon new <id> [--client | --server | --both] [--dir <folder>]
      makes a mod from the template
  cargo tachyon build [<mod folder>] [--install <mods folder>]
      builds the mod and packs it into dist/<id>-<version>.tachyonmod";

/// The target components are built for.
const TARGET: &str = "wasm32-wasip2";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // Cargo calls `cargo-tachyon tachyon ...`.
    if args.first().is_some_and(|first| first == "tachyon") {
        args.remove(0);
    }
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("error: {problem}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut args = args.into_iter();
    let command = args.next().unwrap_or_default();
    let known: &[&str] = match command.as_str() {
        "" | "-h" | "--help" | "help" => {
            println!("{USAGE}");
            return Ok(());
        }
        "-V" | "--version" => {
            println!("cargo-tachyon {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        "new" => &["--client", "--server", "--both", "--dir"],
        "build" => &["--install"],
        other => return Err(format!("unknown command {other}\n{USAGE}")),
    };
    let (mut subject, mut side, mut folder) = (None, "both", None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            option if option.starts_with('-') && !known.contains(&option) => {
                return Err(format!("{command} has no option {option}\n{USAGE}"));
            }
            "--client" => side = "client",
            "--server" => side = "server",
            "--both" => side = "both",
            "--dir" | "--install" => {
                let next = args.next().ok_or_else(|| format!("{arg} needs a folder"))?;
                folder = Some(PathBuf::from(next));
            }
            _ if subject.is_some() => return Err(format!("what is {arg}?\n{USAGE}")),
            _ => subject = Some(arg),
        }
    }
    if command == "new" {
        let id = subject.ok_or("give the mod's id")?;
        let root = template::create(&folder.unwrap_or_else(|| ".".into()), &id, side)?;
        println!("created {}", root.display());
        println!("build it: cargo tachyon build {}", root.display());
        return Ok(());
    }
    build(Path::new(subject.as_deref().unwrap_or(".")), folder)
}

fn build(root: &Path, install: Option<PathBuf>) -> Result<(), String> {
    let manifest = pack::Manifest::read(root)?;
    // Data alone, or a component somebody else has built, is packed as it is.
    let component = match manifest.entry.is_some() && root.join("Cargo.toml").is_file() {
        true => Some(compile(root)?),
        false => None,
    };
    let packed = pack::write(&pack::collect(root, &manifest, component)?)?;
    let name = format!("{}-{}.tachyonmod", manifest.id, manifest.version);
    let path = root.join("dist").join(name);
    put(&path, &packed)?;
    println!(
        "packed {} ({} KiB)",
        path.display(),
        packed.len().div_ceil(1024)
    );
    if let Some(mods) = install {
        if !mods.is_dir() {
            return Err(format!("{} is not a folder", mods.display()));
        }
        let path = mods.join(format!("{}.tachyonmod", manifest.id));
        put(&path, &packed)?;
        println!("installed {}", path.display());
    }
    Ok(())
}

/// Writes in one step: a game that looks at the folder never sees half a file.
fn put(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let failed = |e| format!("{}: {e}", path.display());
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(failed)?;
    let aside = path.with_extension("part");
    std::fs::write(&aside, bytes).map_err(failed)?;
    std::fs::rename(&aside, path).map_err(failed)
}

/// Runs `cargo build`; the component it made.
fn compile(root: &Path) -> Result<Vec<u8>, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let built = Command::new(cargo)
        .args(["build", "--release", "--target", TARGET])
        .args(["--message-format", "json-render-diagnostics"])
        .current_dir(root)
        // They would win over the flags of the mod's .cargo/config.toml.
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("RUSTFLAGS")
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !built.status.success() {
        return Err(format!(
            "the build failed; if the target is missing: rustup target add {TARGET}"
        ));
    }
    let messages = String::from_utf8_lossy(&built.stdout);
    let component = messages.lines().filter_map(made_component).next_back();
    let path = component
        .ok_or("the build made no .wasm file; Cargo.toml needs [lib] crate-type = [\"cdylib\"]")?;
    std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The `.wasm` file in a message of cargo. What a mod depends on makes none.
fn made_component(message: &str) -> Option<PathBuf> {
    let message: serde_json::Value = serde_json::from_str(message).ok()?;
    if message["reason"] != "compiler-artifact" {
        return None;
    }
    let files = message["filenames"].as_array()?;
    let mut files = files.iter().filter_map(serde_json::Value::as_str);
    files
        .find(|file| file.ends_with(".wasm"))
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_component_in_cargos_messages() {
        let message = r#"{"reason":"compiler-artifact","filenames":["/t/a.d","/t/a.wasm"]}"#;
        assert_eq!(made_component(message), Some("/t/a.wasm".into()));
        assert_eq!(made_component(r#"{"reason":"build-finished"}"#), None);
        assert_eq!(made_component("text"), None);
    }

    #[test]
    fn wrong_command_lines_are_told() {
        let told = |line: &str| run(line.split(' ').map(str::to_owned).collect()).unwrap_err();
        assert!(told("fly").contains("unknown command fly"));
        assert!(told("build --client").contains("no option --client"));
        assert!(told("new a b").contains("what is b?"));
        assert!(told("new x --dir").contains("--dir needs a folder"));
        assert!(told("new Bad").contains("not a mod id"));
    }
}
