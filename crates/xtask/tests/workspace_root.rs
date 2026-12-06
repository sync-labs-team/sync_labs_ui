use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let mut random = [0; 16];
        getrandom::fill(&mut random).unwrap();
        let name: String = random.iter().map(|b| format!("{b:02x}")).collect();
        let root = env::temp_dir().join(format!("sync-ui-xtask-root-{name}"));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn workspace(&self, name: &str, source: &Path) -> PathBuf {
        let root = self.0.join(name);
        // Copy only marker and catalogue inputs into a disposable workspace. No real data.
        for file in [
            "Cargo.toml",
            "Cargo.lock",
            "crates/xtask/Cargo.toml",
            "crates/xtask/catalog.tsv",
            "crates/xtask/catalog-last-id.txt",
            "crates/sync_labs_ui/Cargo.toml",
            "crates/sync_labs_ui_tokens/tokens.json",
            "crates/sync_labs_ui_rune/examples/vitrine.rs",
            "components.json",
            "llms.txt",
        ] {
            let dest = root.join(file);
            fs::create_dir_all(dest.parent().unwrap()).unwrap();
            fs::copy(source.join(file), dest).unwrap();
        }
        let components: Value =
            serde_json::from_str(&fs::read_to_string(root.join("components.json")).unwrap())
                .unwrap();
        for item in components["components"].as_array().unwrap() {
            for file in item["paths"].as_array().unwrap() {
                let relative = Path::new(file.as_str().unwrap());
                assert!(
                    relative
                        .components()
                        .all(|part| matches!(part, std::path::Component::Normal(_)))
                );
                let dest = root.join(relative);
                fs::create_dir_all(dest.parent().unwrap()).unwrap();
                if !dest.is_file() {
                    // The generator checks source existence, not these implementation bodies.
                    fs::write(dest, b"fixture source marker").unwrap();
                }
            }
        }
        root
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn xtask(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn one_cached_binary_uses_each_runtime_workspace_and_catalog() {
    let here = env::current_dir().unwrap();
    let source = here
        .ancestors()
        .find(|p| p.join("crates/xtask/catalog.tsv").is_file())
        .unwrap();
    let fixture = Fixture::new();
    let a = fixture.workspace("a", source);
    let b = fixture.workspace("b", source);
    let a_json = fs::read(a.join("components.json")).unwrap();
    let real_json = fs::read(source.join("components.json")).unwrap();

    let out = xtask(&a.join("crates/xtask"), &["catalog", "--check"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // A corrupt inventory in B must be detected even when compiling in another
    // workspace with identical generated files. The original binary ignores B.
    let catalog = b.join("crates/xtask/catalog.tsv");
    let valid = fs::read_to_string(&catalog).unwrap();
    fs::write(&catalog, "wrong header\n").unwrap();
    let out = xtask(&b, &["catalog", "--check"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid catalogue header"));

    let changed = valid.replacen("\tButton\tButton\t", "\tFixture Button\tButton\t", 1);
    assert_ne!(changed, valid);
    fs::write(&catalog, changed).unwrap();
    assert!(xtask(&b, &["catalog"]).status.success());
    assert!(xtask(&b, &["catalog", "--check"]).status.success());
    assert!(
        String::from_utf8(fs::read(b.join("components.json")).unwrap())
            .unwrap()
            .contains("Fixture Button")
    );
    assert_eq!(fs::read(a.join("components.json")).unwrap(), a_json);
    assert_eq!(fs::read(source.join("components.json")).unwrap(), real_json);
}

#[test]
fn root_dependent_commands_refuse_outside_and_foreign_nested_workspace() {
    let here = env::current_dir().unwrap();
    let source = here
        .ancestors()
        .find(|p| p.join("crates/xtask/catalog.tsv").is_file())
        .unwrap();
    let fixture = Fixture::new();
    let a = fixture.workspace("a", source);
    let nested = a.join("foreign");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("Cargo.toml"), "[workspace]\n").unwrap();

    for cwd in [&fixture.0, &nested] {
        let out = xtask(cwd, &["catalog", "--check"]);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("workspace"));
    }
}
