//! Local CI and material approval for the workspace.

mod catalog;
mod icons;
mod tokens;
mod verificar_exposicao;
mod vitrine;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
usage: cargo xtask ci [--parte puro|rune|check]
       cargo xtask tokens
       cargo xtask catalog [--check]
       cargo xtask icons [--check]
       cargo xtask vitrine --check <pasta>
       cargo xtask vitrine --rodada <pasta> [--porta <n>] [--registro <arquivo>] [--ate <minutos>]
           [--origem-publica <https://host> --host-esperado <autoridade>] [--sinal-parada <arquivo>] [--snapshot <pasta>]
       cargo xtask aprovado --item <id> --etapa <ideia|conferencia> --rodada <id> --material <sha256>
           [--revisao <commit> --snapshot <pasta>] [--registro <arquivo>]
       cargo xtask verificar-exposicao [--refs <inventario>] [--padroes <arquivo>]

  puro    rustfmt, clippy, tests and the wasm32 check for tokens and core
  rune    clippy and tests of the Rune shell and facade (one build job and one test thread)
  check   self-test of the checker: the showcase passes and the bad example fails exactly on its planted defects
  without --parte: puro, then rune";

const PURE_CRATES: &[&str] = &["sync_labs_ui_tokens", "sync_labs_ui_core"];
const RUNE_CRATES: &[&str] = &["sync_labs_ui_rune", "sync_labs_ui"];

#[derive(Debug, PartialEq, Eq)]
enum Parte {
    Tudo,
    Puro,
    Rune,
    Check,
}

fn parse(args: &[&str]) -> Result<Parte, String> {
    match args {
        ["ci"] => Ok(Parte::Tudo),
        ["ci", "--parte", "puro"] => Ok(Parte::Puro),
        ["ci", "--parte", "rune"] => Ok(Parte::Rune),
        ["ci", "--parte", "check"] => Ok(Parte::Check),
        _ => Err(format!("unknown arguments\n\n{USAGE}")),
    }
}

type Step = (String, Command);

fn cargo(args: &[&str]) -> Step {
    // Resolve Cargo through PATH so the machine's shims can queue heavy steps.
    let mut command = Command::new("cargo");
    command.args(args);
    (format!("cargo {}", args.join(" ")), command)
}

fn puro_steps() -> Vec<Step> {
    let mut scope = vec!["--workspace"];
    for &name in RUNE_CRATES {
        scope.extend(["--exclude", name]);
    }
    scope.extend(["--all-targets", "--locked"]);

    let mut clippy = vec!["clippy"];
    clippy.extend_from_slice(&scope);
    clippy.extend(["--", "-D", "warnings"]);

    let mut test = vec!["test"];
    test.extend(scope);

    let mut check = vec!["check"];
    for &name in PURE_CRATES {
        check.extend(["-p", name]);
    }
    check.extend(["--target", "wasm32-unknown-unknown", "--locked"]);

    vec![
        cargo(&["fmt", "--all", "--check"]),
        cargo(&clippy),
        cargo(&test),
        cargo(&check),
    ]
}

fn rune_steps() -> Vec<Step> {
    let mut packages = Vec::new();
    for &name in RUNE_CRATES {
        packages.extend(["-p", name]);
    }
    packages.push("--locked");

    let mut clippy = vec!["clippy"];
    clippy.extend_from_slice(&packages);
    clippy.extend(["--all-targets", "--", "-D", "warnings"]);

    let mut test = vec!["test"];
    test.extend(packages);
    test.extend(["--", "--test-threads=1"]);

    let mut steps = vec![cargo(&clippy), cargo(&test)];
    for (_, command) in &mut steps {
        command.env("CARGO_BUILD_JOBS", "1");
    }
    steps
}

fn check_steps() -> Vec<Step> {
    let mut step = cargo(&[
        "test",
        "-p",
        "sync_labs_ui_check_cli",
        "--locked",
        "--test",
        "self_test",
        "--",
        "--ignored",
        "--test-threads=1",
    ]);
    step.1.env("CARGO_BUILD_JOBS", "1");
    vec![step]
}

fn ci_steps(part: Parte) -> Vec<Step> {
    match part {
        Parte::Tudo => puro_steps().into_iter().chain(rune_steps()).collect(),
        Parte::Puro => puro_steps(),
        Parte::Rune => rune_steps(),
        Parte::Check => check_steps(),
    }
}

/// Cargo may reuse the xtask executable across checkouts with a shared target.
/// Never route a command by the compile-time manifest directory.
fn workspace_root() -> Result<PathBuf, String> {
    let cwd = env::current_dir().map_err(|error| format!("workspace cwd: {error}"))?;
    workspace_root_from(&cwd)
}

fn workspace_root_from(cwd: &Path) -> Result<PathBuf, String> {
    let cwd = cwd
        .canonicalize()
        .map_err(|error| format!("workspace cwd: {error}"))?;
    for root in cwd.ancestors() {
        let manifest = root.join("Cargo.toml");
        let contents = match fs::read_to_string(manifest) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("workspace manifest: {error}")),
        };
        if !contents
            .lines()
            .any(|line| line.split('#').next().unwrap_or("").trim() == "[workspace]")
        {
            continue;
        }
        let package = |path: &str, expected: &str| {
            fs::read_to_string(root.join(path))
                .ok()
                .is_some_and(|content| package_name(&content) == Some(expected))
        };
        if package("crates/xtask/Cargo.toml", "xtask")
            && package("crates/sync_labs_ui/Cargo.toml", "sync_labs_ui")
            && root.join("Cargo.lock").is_file()
            && root.join("crates/xtask/catalog.tsv").is_file()
            && root
                .join("crates/sync_labs_ui_tokens/tokens.json")
                .is_file()
        {
            return Ok(root.to_path_buf());
        }
        // A nested foreign workspace is a boundary, not permission to operate
        // on the enclosing library workspace.
        return Err("nearest workspace is not sync_labs_ui".into());
    }
    Err("run from the sync_labs_ui workspace or one of its subdirectories".into())
}

fn package_name(manifest: &str) -> Option<&str> {
    manifest
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "[package]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "name")
        .map(|(_, value)| {
            value
                .split('#')
                .next()
                .unwrap()
                .trim()
                .trim_matches(['"', '\''])
        })
}

fn with_workspace_root(action: impl FnOnce(&Path) -> ExitCode) -> ExitCode {
    match workspace_root() {
        Ok(root) => action(&root),
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(steps: Vec<Step>, root: &Path) -> Result<(), String> {
    println!("workspace: {}", root.display());
    for (name, mut command) in steps {
        println!("\n==> {name}");
        match command.current_dir(root).status() {
            Ok(status) if status.success() => {}
            Ok(status) => return Err(format!("failed ({status}): {name}")),
            Err(error) => return Err(format!("could not start {name}: {error}")),
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["catalog"] | ["catalog", "--check"] => {
            return with_workspace_root(|root| match catalog::command(root, args.len() == 2) {
                Ok(()) => {
                    println!("catalog: components.json and llms.txt are current");
                    ExitCode::SUCCESS
                }
                Err(message) => {
                    eprintln!("catalog: {message}");
                    ExitCode::FAILURE
                }
            });
        }
        ["icons"] | ["icons", "--check"] => {
            return with_workspace_root(|root| match icons::command(root, args.len() == 2) {
                Ok(()) => {
                    println!("icons: icon_catalog.rs and SHA256SUMS are current");
                    ExitCode::SUCCESS
                }
                Err(message) => {
                    eprintln!("icons: {message}");
                    ExitCode::FAILURE
                }
            });
        }
        ["tokens"] => {
            return with_workspace_root(|root| match tokens::command(root) {
                Ok(()) => {
                    println!("tokens: generated Rust, CSS and TypeScript");
                    ExitCode::SUCCESS
                }
                Err(message) => {
                    eprintln!("tokens: {message}");
                    ExitCode::FAILURE
                }
            });
        }
        ["vitrine", rest @ ..] => {
            let root = workspace_root().ok();
            return ExitCode::from(vitrine::command(rest, root.as_deref()));
        }
        ["aprovado", rest @ ..] => {
            return with_workspace_root(|root| ExitCode::from(vitrine::approved(rest, root)));
        }
        ["verificar-exposicao", rest @ ..] => {
            return ExitCode::from(verificar_exposicao::command(rest));
        }
        _ => {}
    }
    let steps = match parse(&args) {
        Ok(part) => ci_steps(part),
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    with_workspace_root(|root| match run(steps, root) {
        Ok(()) => {
            println!("\nci: passed");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("\nci: {message}");
            ExitCode::FAILURE
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ci_child_uses_the_selected_runtime_directory() {
        let directory = env::temp_dir().canonicalize().unwrap();
        let mut command = Command::new(env::current_exe().unwrap());
        command
            .args(["--exact", "tests::ci_child_directory_probe"])
            .env("SYNC_UI_XTASK_TEST_CWD", &directory);
        run(vec![("cwd probe".into(), command)], &directory).unwrap();
    }

    #[test]
    fn ci_child_directory_probe() {
        if let Some(expected) = env::var_os("SYNC_UI_XTASK_TEST_CWD") {
            assert_eq!(
                env::current_dir().unwrap().canonicalize().unwrap(),
                PathBuf::from(expected)
            );
        }
    }

    #[test]
    fn parse_reads_parts_and_refuses_the_rest() {
        assert_eq!(parse(&["ci"]), Ok(Parte::Tudo));
        assert_eq!(parse(&["ci", "--parte", "puro"]), Ok(Parte::Puro));
        assert_eq!(parse(&["ci", "--parte", "rune"]), Ok(Parte::Rune));
        assert_eq!(parse(&["ci", "--parte", "check"]), Ok(Parte::Check));
        for args in [
            &["ci", "--parte", "x"][..],
            &["ci", "--parte"][..],
            &["deploy"][..],
            &[][..],
        ] {
            assert!(parse(args).is_err(), "accepted {args:?}");
        }
    }

    #[test]
    fn check_part_runs_only_the_self_test() {
        let steps = ci_steps(Parte::Check);
        assert_eq!(steps.len(), 1);
        let command = &steps[0].1;
        assert_eq!(command.get_program(), "cargo");
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [
                "test",
                "-p",
                "sync_labs_ui_check_cli",
                "--locked",
                "--test",
                "self_test",
                "--",
                "--ignored",
                "--test-threads=1",
            ]
        );
        assert_eq!(
            command.get_envs().collect::<Vec<_>>(),
            [("CARGO_BUILD_JOBS".as_ref(), Some("1".as_ref()))]
        );
    }

    #[test]
    fn whole_ci_leaves_check_out() {
        let whole = ci_steps(Parte::Tudo);
        let expected = puro_steps()
            .into_iter()
            .chain(rune_steps())
            .map(|(name, _)| name)
            .collect::<Vec<_>>();
        assert_eq!(
            whole
                .iter()
                .map(|(name, _)| name.clone())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(
            whole
                .iter()
                .all(|(_, command)| !command.get_args().any(|arg| arg == "self_test"))
        );
    }

    #[test]
    fn rune_crates_stay_out_of_puro() {
        let root = workspace_root().unwrap();
        let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
        for dir in fs::read_dir(root.join("crates")).unwrap() {
            let manifest = dir.unwrap().path().join("Cargo.toml");
            if !manifest.is_file() {
                continue;
            }
            let contents = fs::read_to_string(&manifest).unwrap();
            let name = package_name(&contents).unwrap_or_else(|| panic!("{manifest:?}"));
            let depends_on_rune = locked_dependencies(&lock, name).any(|dependency| {
                matches!(dependency, "rune" | "rune-kit") || RUNE_CRATES.contains(&dependency)
            });
            assert!(
                !depends_on_rune || RUNE_CRATES.contains(&name),
                "{name} depends on Rune"
            );
        }

        let puro = puro_steps();
        let rune = rune_steps();
        for subcommand in ["clippy", "test"] {
            let puro_args = command_args(&puro, subcommand);
            let rune_args = command_args(&rune, subcommand);
            for &name in RUNE_CRATES {
                assert!(puro_args.windows(2).any(|pair| pair == ["--exclude", name]));
                assert!(rune_args.windows(2).any(|pair| pair == ["-p", name]));
            }
        }
        for (_, command) in &rune {
            let jobs = command
                .get_envs()
                .find(|(key, _)| *key == "CARGO_BUILD_JOBS");
            assert_eq!(jobs.and_then(|(_, value)| value), Some("1".as_ref()));
        }
        assert!(
            command_args(&rune, "test")
                .windows(2)
                .any(|pair| pair == ["--", "--test-threads=1"])
        );

        let wasm = command_args(&puro, "check");
        for pair in [
            ["--target", "wasm32-unknown-unknown"],
            ["-p", "sync_labs_ui_tokens"],
            ["-p", "sync_labs_ui_core"],
        ] {
            assert!(wasm.windows(2).any(|actual| actual == pair));
        }
    }

    #[test]
    fn check_engine_stays_pure() {
        let root = workspace_root().unwrap();
        let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
        for dependency in locked_dependencies(&lock, "sync_labs_ui_check") {
            assert!(
                !matches!(dependency, "rune" | "rune-kit" | "rmcp" | "tokio")
                    && !RUNE_CRATES.contains(&dependency),
                "sync_labs_ui_check depends on {dependency}"
            );
        }
        check_rust_sources(&root.join("crates/sync_labs_ui_check/src"));

        let puro = puro_steps();
        for subcommand in ["clippy", "test"] {
            let args = command_args(&puro, subcommand);
            for name in ["sync_labs_ui_check", "sync_labs_ui_check_cli"] {
                assert!(!args.windows(2).any(|pair| pair == ["--exclude", name]));
            }
        }
    }

    #[test]
    fn pure_crates_stay_portable() {
        let root = workspace_root().unwrap();
        let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
        for name in ["sync_labs_ui_tokens", "sync_labs_ui_core"] {
            let path = root.join("crates").join(name);
            let manifest = fs::read_to_string(path.join("Cargo.toml")).unwrap();
            assert!(
                !manifest
                    .lines()
                    .any(|line| line.trim_start().starts_with("[target.")),
                "{name} has a target-specific table"
            );
            assert!(
                locked_dependencies(&lock, name).next().is_none(),
                "{name} has a dependency"
            );

            check_rust_sources(&path.join("src"));
        }

        assert_eq!(
            forbidden_source("fn read() { std::fs::read(\"file\"); }"),
            Some("std::fs")
        );
        assert_eq!(
            forbidden_source("fn now() { std::time::Instant::now(); }"),
            Some("std::time")
        );
    }

    // Read the name table from the static OpenType/TrueType faces; no font parsing dependency.
    fn font_names(font: &[u8]) -> Option<Vec<(u16, String)>> {
        fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
            Some(u16::from_be_bytes(
                bytes.get(offset..offset + 2)?.try_into().ok()?,
            ))
        }
        fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
            Some(u32::from_be_bytes(
                bytes.get(offset..offset + 4)?.try_into().ok()?,
            ))
        }
        let count = usize::from(u16_at(font, 4)?);
        let records = font.get(12..12 + count * 16)?;
        let record = records
            .as_chunks::<16>()
            .0
            .iter()
            .find(|entry| &entry[..4] == b"name")?;
        let offset = usize::try_from(u32_at(record, 8)?).ok()?;
        let length = usize::try_from(u32_at(record, 12)?).ok()?;
        let table = font.get(offset..offset.checked_add(length)?)?;
        let count = usize::from(u16_at(table, 2)?);
        let strings = usize::from(u16_at(table, 4)?);
        let records = table.get(6..6 + count * 12)?;
        let mut names = Vec::new();
        for record in records.as_chunks::<12>().0 {
            let platform = u16_at(record, 0)?;
            if !matches!(platform, 0 | 3) {
                continue;
            }
            let id = u16_at(record, 6)?;
            if !matches!(id, 1 | 2 | 5 | 17) {
                continue;
            }
            let length = usize::from(u16_at(record, 8)?);
            let offset = strings + usize::from(u16_at(record, 10)?);
            let bytes = table.get(offset..offset.checked_add(length)?)?;
            if !bytes.len().is_multiple_of(2) {
                return None;
            }
            let text = String::from_utf16(
                &bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|x| u16::from_be_bytes(*x))
                    .collect::<Vec<_>>(),
            )
            .ok()?;
            names.push((id, text));
        }
        Some(names)
    }

    #[test]
    fn fonts_are_inter_4_001_with_bold() {
        let root = workspace_root()
            .unwrap()
            .join("crates/sync_labs_ui_rune/assets/fonts");
        for face in ["Regular", "Medium", "SemiBold", "Bold"] {
            let data = fs::read(root.join(format!("Inter-{face}.ttf"))).unwrap();
            let names = font_names(&data).expect("valid name table");
            assert!(
                names
                    .iter()
                    .any(|(id, text)| *id == 5 && text.starts_with("Version 4.001")),
                "{face}: wrong font version"
            );
            assert!(
                names
                    .iter()
                    .any(|(id, text)| matches!(id, 2 | 17) && text == face),
                "{face}: wrong subfamily"
            );
        }
    }

    #[test]
    fn mono_font_is_jetbrains_mono_2_304_regular() {
        let root = workspace_root()
            .unwrap()
            .join("crates/sync_labs_ui_rune/assets/fonts");
        let data = fs::read(root.join("JetBrainsMono-Regular.ttf")).unwrap();
        let names = font_names(&data).expect("valid name table");
        for (id, want) in [(1, "JetBrains Mono"), (2, "Regular")] {
            assert!(
                names.iter().any(|(i, text)| *i == id && text == want),
                "name {id} is not {want}: {names:?}"
            );
        }
        assert!(
            names
                .iter()
                .any(|(id, text)| *id == 5 && text.starts_with("Version 2.304")),
            "wrong JetBrains Mono version: {names:?}"
        );
    }

    #[test]
    fn one_rune_rev() {
        let manifest = fs::read_to_string(workspace_root().unwrap().join("Cargo.toml")).unwrap();
        let lines = manifest
            .lines()
            .filter(|line| line.contains("anomalyco/rune"))
            .collect::<Vec<_>>();
        assert_eq!(lines.len(), 11, "two Rune dependencies and nine patches");
        let mut revision = None;
        let mut package_names = Vec::new();
        for line in lines {
            let value = |name: &str| {
                line.split_once(&format!("{name} = \""))
                    .unwrap()
                    .1
                    .split('"')
                    .next()
                    .unwrap()
            };
            assert_eq!(value("git"), "https://github.com/anomalyco/rune");
            let rev = value("rev");
            assert_eq!(rev.len(), 40);
            assert!(rev.bytes().all(|c| c.is_ascii_hexdigit()));
            if let Some(previous) = revision {
                assert_eq!(rev, previous);
            }
            revision = Some(rev);
            package_names.push(line.split_once('=').unwrap().0.trim());
        }
        package_names.sort_unstable();
        assert_eq!(
            package_names,
            [
                "accesskit_atspi_common",
                "accesskit_macos",
                "accesskit_unix",
                "accesskit_windows",
                "naga",
                "parley_engine",
                "rune",
                "rune-kit",
                "sctk-adwaita",
                "wgpu-hal",
                "winit"
            ]
        );
        assert_eq!(revision, Some("a498c07e3aeb65e6c87ef7d656567aa9ada9ef72"));
    }

    #[test]
    fn facade_only_reexports() {
        let source = fs::read_to_string(
            workspace_root()
                .unwrap()
                .join("crates/sync_labs_ui/src/lib.rs"),
        )
        .unwrap();
        assert!(source.lines().map(str::trim).all(|line| line.is_empty()
            || line.starts_with("//")
            || line.starts_with("#!")
            || line.starts_with("pub use ")));
        for export in [
            "pub use sync_labs_ui_rune::*;",
            "pub use sync_labs_ui_core as behavior;",
            "pub use sync_labs_ui_tokens as tokens;",
        ] {
            assert!(
                source.lines().any(|line| line.trim() == export),
                "missing {export}"
            );
        }
    }

    // Cargo writes real package names here, including aliased and inherited dependencies.
    fn locked_dependencies<'a>(lock: &'a str, name: &str) -> impl Iterator<Item = &'a str> {
        let entry = lock
            .split("[[package]]")
            .find(|entry| {
                package_name_from_lock(entry) == Some(name) && !entry.contains("\nsource = ")
            })
            .unwrap_or_else(|| panic!("{name} is missing from Cargo.lock"));
        entry
            .lines()
            .map(str::trim)
            .skip_while(|line| *line != "dependencies = [")
            .skip(1)
            .take_while(|line| *line != "]")
            .filter_map(|line| line.strip_prefix('"'))
            .filter_map(|line| line.split([' ', '"']).next())
    }

    fn package_name_from_lock(entry: &str) -> Option<&str> {
        entry
            .lines()
            .find_map(|line| line.strip_prefix("name = \"")?.strip_suffix('"'))
    }

    fn command_args<'a>(steps: &'a [Step], subcommand: &str) -> Vec<&'a str> {
        steps
            .iter()
            .find(|(_, command)| command.get_args().next() == Some(subcommand.as_ref()))
            .unwrap_or_else(|| panic!("missing cargo {subcommand}"))
            .1
            .get_args()
            .map(|arg| arg.to_str().unwrap())
            .collect()
    }

    fn check_rust_sources(path: &Path) {
        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            let kind = entry.file_type().unwrap();
            let path = entry.path();
            if kind.is_dir() {
                check_rust_sources(&path);
            } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
                let source = fs::read_to_string(&path).unwrap();
                if let Some(pattern) = forbidden_source(&source) {
                    panic!("{} contains {pattern}", path.display());
                }
            }
        }
    }

    fn forbidden_source(source: &str) -> Option<&'static str> {
        // shortcut: this is a source-text check; use a Rust parser if comments or literals need exceptions.
        let compact: String = source.split_whitespace().collect();
        [
            "std::fs",
            "std::process",
            "std::net",
            "std::thread",
            "std::env",
            "std::time",
            "target_os",
            "cfg(windows)",
            "cfg(unix)",
            "extern \"C\"",
            "unsafe {",
            "unsafe fn",
            "unsafe impl",
        ]
        .into_iter()
        .find(|pattern| compact.contains(&pattern.replace(' ', "")))
    }
}
