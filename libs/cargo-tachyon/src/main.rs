//! `cargo tachyon`: starts a mod for the Tachyon engine, packs it into one file, builds it again after
//! every change, says what a Minecraft mod does before it is ported, and carries its files over.

// The engine's closed tool compiles these files too and asks more of them.
#[allow(dead_code)]
mod class;
mod import;
mod inspect;
mod jar;
mod licence;
mod loot;
mod names;
mod pack;
mod structures;
mod template;
mod unzip;
mod work;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const USAGE: &str = "usage:
  cargo tachyon new <id> [--client | --server | --both] [--dir <folder>]
      makes a mod from the template
  cargo tachyon build [<mod folder>] [--install <mods folder>]
      builds the mod and packs it into dist/<id>-<version>.tachyonmod
  cargo tachyon dev [<mod folder>] --install <mods folder>
      builds and installs it again after every change of its files
  cargo tachyon update [<mod folder>]
      takes the newest tachyon-sdk that its Cargo.toml allows
  cargo tachyon inspect <Minecraft mod, jar or folder> [--names <version or file>]...
      says what the mod does, its licence, and what stands for it here
  cargo tachyon import <Minecraft mod, jar or folder> [--to <mod folder>] [--only <path>]...
                       [--permission <who, where, when>] [--overwrite]
      copies its assets/ and data/ into the mod, put into today's form";

/// Where the documents are that `inspect` speaks of.
const DOCUMENTS: &str = "The documents: mods is MODS.md, api MOD_API.md, porting PORTING.md and modding MODDING.md in https://gitlab.com/invasion-mc/sdk/-/tree/master/docs";

/// The target components are built for.
const TARGET: &str = "wasm32-wasip2";

/// How cargo builds a mod for players, and for its author: then a crash names files and lines.
const RELEASE: &[&str] = &["--release"];
/// A profile of its own: the two builds do not throw away each other's work.
const DEV: &[&str] = &[
    "--profile",
    "tachyon-dev",
    "--config",
    "profile.tachyon-dev.inherits='release'",
    "--config",
    "profile.tachyon-dev.debug='line-tables-only'",
    "--config",
    "profile.tachyon-dev.strip='none'",
];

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
        "build" | "dev" => &["--install"],
        "update" => &[],
        "inspect" => &["--names"],
        "import" => &["--to", "--only", "--permission", "--overwrite"],
        other => return Err(format!("unknown command {other}\n{USAGE}")),
    };
    let (mut subject, mut side, mut folder) = (None, "both", None);
    let mut tables = Vec::new();
    let (mut only, mut permission, mut overwrite) = (Vec::new(), None, false);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            option if option.starts_with('-') && !known.contains(&option) => {
                return Err(format!("{command} has no option {option}\n{USAGE}"));
            }
            "--client" => side = "client",
            "--server" => side = "server",
            "--both" => side = "both",
            "--dir" | "--install" | "--to" => {
                let next = args.next().ok_or_else(|| format!("{arg} needs a folder"))?;
                folder = Some(PathBuf::from(next));
            }
            "--only" => {
                let next = args.next();
                only.push(next.ok_or("--only needs the beginning of a path")?);
            }
            "--permission" => {
                let next = args.next();
                permission = Some(next.ok_or("--permission needs who allowed it, where and when")?);
            }
            "--overwrite" => overwrite = true,
            "--names" => {
                let next = args.next();
                tables.push(next.ok_or("--names needs a version of the game or a file")?);
            }
            _ if subject.is_some() => return Err(format!("what is {arg}?\n{USAGE}")),
            _ => subject = Some(arg),
        }
    }
    if command == "inspect" {
        let path = subject.ok_or("give the mod's jar")?;
        let names = names::Names::open(&tables)?;
        let of = jar::Mod::open(Path::new(&path))?;
        println!("{}\n{DOCUMENTS}", inspect::report(&of, &names));
        return Ok(());
    }
    if command == "import" {
        let path = subject.ok_or("give the mod's jar")?;
        let root = folder.unwrap_or_else(|| ".".into());
        let manifest = pack::Manifest::read(&root)
            .map_err(|e| format!("{e}; make the mod first: cargo tachyon new"))?;
        let to = import::Port {
            root: &root,
            id: &manifest.id,
        };
        let wanted = import::Wanted {
            only,
            permission: permission.as_deref(),
            overwrite,
            models: None,
        };
        let of = jar::Mod::open(Path::new(&path))?;
        print!("{}", import::import(&of, &to, &wanted)?);
        println!(
            "Models that the original builds in Java code are not carried over; inspect says whether it has any."
        );
        return Ok(());
    }
    if command == "new" {
        let id = subject.ok_or("give the mod's id")?;
        let root = template::create(&folder.unwrap_or_else(|| ".".into()), &id, side)?;
        println!("created {}", root.display());
        println!("build it: cargo tachyon build {}", root.display());
        return Ok(());
    }
    let root = Path::new(subject.as_deref().unwrap_or("."));
    match command.as_str() {
        "update" => work::update(root),
        "dev" => dev(
            root,
            &folder.ok_or("dev needs --install <mods folder of the game>")?,
        ),
        _ => build(root, folder.as_deref()),
    }
}

/// Builds and installs until the program is stopped.
fn dev(root: &Path, mods: &Path) -> Result<(), String> {
    // These do not come right by themselves.
    pack::Manifest::read(root)?;
    is_folder(mods)?;
    loop {
        let before = work::look(root);
        // A mistake in the code is not the end: the next change may put it right.
        let built = pack::Manifest::read(root)
            .and_then(|manifest| Ok((packed(root, &manifest, DEV)?, manifest)));
        if let Err(problem) = built.and_then(|(packed, of)| put_into(mods, &of, &packed)) {
            eprintln!("error: {problem}");
        }
        println!("waiting for changes in {} (Ctrl+C ends)", root.display());
        work::wait_for_change(root, &before);
    }
}

fn is_folder(mods: &Path) -> Result<(), String> {
    match mods.is_dir() {
        true => Ok(()),
        false => Err(format!("{} is not a folder", mods.display())),
    }
}

fn put_into(mods: &Path, manifest: &pack::Manifest, packed: &[u8]) -> Result<(), String> {
    is_folder(mods)?;
    let path = mods.join(format!("{}.tachyonmod", manifest.id));
    put(&path, packed)?;
    println!("installed {}", path.display());
    Ok(())
}

/// The mod as one file, its component built as `how` says.
fn packed(root: &Path, manifest: &pack::Manifest, how: &[&str]) -> Result<Vec<u8>, String> {
    // Data alone, or a component somebody else has built, is packed as it is.
    let component = match manifest.entry.is_some() && root.join("Cargo.toml").is_file() {
        true => Some(compile(root, how)?),
        false => None,
    };
    pack::write(&pack::collect(root, manifest, component)?)
}

fn build(root: &Path, install: Option<&Path>) -> Result<(), String> {
    let manifest = pack::Manifest::read(root)?;
    let packed = packed(root, &manifest, RELEASE)?;
    let name = format!("{}-{}.tachyonmod", manifest.id, manifest.version);
    let path = root.join("dist").join(name);
    put(&path, &packed)?;
    println!(
        "packed {} ({} KiB)",
        path.display(),
        packed.len().div_ceil(1024)
    );
    match install {
        Some(mods) => put_into(mods, &manifest, &packed),
        None => Ok(()),
    }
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
fn compile(root: &Path, how: &[&str]) -> Result<Vec<u8>, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let built = Command::new(cargo)
        .args(["build", "--target", TARGET])
        .args(how)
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
        assert!(told("dev x").contains("dev needs --install"));
        assert!(told("dev no-such-mod --install .").contains("mod.toml"));
        assert!(told("update --install x").contains("no option --install"));
        assert!(told("inspect").contains("give the mod's jar"));
        assert!(told("inspect x.jar --names").contains("--names needs"));
        assert!(told("inspect no-such.jar").contains("no-such.jar"));
        assert!(told("import x.jar --to no-such-mod").contains("make the mod first"));
        assert!(told("import x.jar --only").contains("--only needs"));
        assert!(told("inspect x.jar --overwrite").contains("no option --overwrite"));
    }
}
