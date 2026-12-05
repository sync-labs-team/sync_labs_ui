//! Real Cargo fingerprint regression: local checkout and git-install share a target.
//! The fixture has no external dependencies, and all Git/install state is task-owned.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Rig {
    root: PathBuf,
    repo: PathBuf,
    target: PathBuf,
    cargo_home: PathBuf,
}

impl Rig {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        // libgit2's Windows checkout path includes cargo-home/git/checkouts/<repo>/<rev>.
        // A nested worktree/target path can exceed MAX_PATH before the fixture even builds.
        let parent = std::env::temp_dir().join("trabalho/sync_labs_ui/revision-cache-tests");
        let root = parent.join(format!("{:x}-{nonce:x}", std::process::id()));
        fs::create_dir_all(&parent).unwrap();
        fs::create_dir(&root).unwrap();
        let repo = root.join("repo");
        let pkg = repo.join("crates/probe");
        fs::create_dir_all(pkg.join("src")).unwrap();
        let target = root.join("target");
        let cargo_home = root.join("cargo-home");
        fs::create_dir(&cargo_home).unwrap();
        let rig = Self {
            root,
            repo,
            target,
            cargo_home,
        };
        rig.git(&rig.repo, &["init", "--initial-branch=main"]);
        fs::write(rig.repo.join("Cargo.toml"), "[workspace]\nmembers=[\"crates/probe\"]\nresolver=\"3\"\n[workspace.metadata]\nrune = { rev = \"cb90d9e3a243fa0f8fe30c0d2792fa10e3351c73\" }\n").unwrap();
        fs::write(
            pkg.join("Cargo.toml"),
            "[package]\nname=\"revision_probe\"\nversion=\"0.0.0\"\nedition=\"2024\"\n",
        )
        .unwrap();
        fs::write(pkg.join("build.rs"), include_str!("../build.rs")).unwrap();
        fs::write(
            pkg.join("src/main.rs"),
            "fn main() { println!(\"{}\", env!(\"SYNC_LABS_UI_CHECK_REV\")); }\n",
        )
        .unwrap();
        fs::write(rig.repo.join("README.md"), "Synthetic A\n").unwrap();
        rig.cargo(&rig.repo, &["generate-lockfile", "--offline"]);
        rig
    }

    fn git(&self, cwd: &Path, args: &[&str]) -> String {
        let mut cmd = Command::new("git");
        cmd.current_dir(cwd)
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.root.join("no-global.gitconfig"));
        output(cmd)
    }

    fn cargo(&self, cwd: &Path, args: &[&str]) {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(cwd)
            .args(args)
            .env("CARGO_HOME", &self.cargo_home)
            .env("CARGO_TARGET_DIR", &self.target)
            .env("CARGO_BUILD_JOBS", "1")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.root.join("no-global.gitconfig"))
            // Only the dependency-free fixture's local file:// Git source needs acquisition.
            .env_remove("CARGO_NET_OFFLINE");
        output(cmd);
    }

    fn commit(&self, cwd: &Path, message: &str) -> String {
        self.git(cwd, &["add", "--all"]);
        self.git(
            cwd,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-m",
                message,
            ],
        );
        self.git(cwd, &["rev-parse", "HEAD"])
    }

    fn built_rev(&self, cwd: &Path) -> String {
        self.cargo(
            cwd,
            &[
                "build",
                "--offline",
                "--locked",
                "-j1",
                "-p",
                "revision_probe",
            ],
        );
        let mut cmd = Command::new(self.target.join("debug").join(binary()));
        cmd.current_dir(cwd);
        output(cmd)
    }

    fn install_rev(&self, url: &str, rev: &str, label: &str) -> String {
        let dest = self.root.join(label);
        self.cargo(
            &self.root,
            &[
                "install",
                "--git",
                url,
                "--rev",
                rev,
                "--root",
                dest.to_str().unwrap(),
                "--locked",
                "-j1",
                "revision_probe",
            ],
        );
        output(Command::new(dest.join("bin").join(binary())))
    }
}

fn binary() -> String {
    format!("revision_probe{}", std::env::consts::EXE_SUFFIX)
}
fn output(mut cmd: Command) -> String {
    // A test launched from a Git hook may inherit the caller's Git context. Even a synthetic
    // command with current_dir alone could then write the wrong repository. Isolate every child.
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
    ] {
        cmd.env_remove(name);
    }
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{cmd:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}
fn local_url(path_from_git: &str) -> String {
    let mut url = if path_from_git.starts_with('/') {
        "file://".to_owned()
    } else {
        "file:///".to_owned()
    };
    for b in path_from_git.bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~:".contains(&b) {
            url.push(char::from(b));
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url
}

#[test]
fn actual_revision_survives_shared_target_and_git_metadata_changes() {
    let rig = Rig::new();
    let a = rig.commit(&rig.repo, "fixture A");
    assert_eq!(rig.built_rev(&rig.repo), a);
    // A docs-only revision: neither package sources nor root manifest change.
    std::thread::sleep(Duration::from_millis(1100));
    fs::write(rig.repo.join("README.md"), "Synthetic B\n").unwrap();
    let b = rig.commit(&rig.repo, "fixture B");
    assert_eq!(rig.built_rev(&rig.repo), b, "same checkout changes HEAD");
    rig.git(&rig.repo, &["checkout", "--detach", &a]);
    assert_eq!(rig.built_rev(&rig.repo), a, "detached HEAD transition");
    let linked = rig.root.join("linked");
    rig.git(
        &rig.repo,
        &[
            "worktree",
            "add",
            "-b",
            "linked-test",
            linked.to_str().unwrap(),
            &b,
        ],
    );
    assert_eq!(rig.built_rev(&linked), b);
    fs::write(linked.join("README.md"), "Synthetic C\n").unwrap();
    let c = rig.commit(&linked, "fixture C");
    assert_eq!(rig.built_rev(&linked), c, "linked worktree ref");
    rig.git(&linked, &["pack-refs", "--all", "--prune"]);
    assert_eq!(rig.built_rev(&linked), c, "packed ref");
    fs::write(linked.join("README.md"), "Synthetic D\n").unwrap();
    let d = rig.commit(&linked, "fixture D");
    assert_eq!(rig.built_rev(&linked), d, "packed-to-loose ref");

    let url = local_url(&rig.git(&rig.repo, &["rev-parse", "--show-toplevel"]));
    assert_eq!(rig.install_rev(&url, &a, "install-a"), a);
    assert_eq!(
        rig.install_rev(&url, &b, "install-b"),
        b,
        "git-install shared target"
    );
    assert_eq!(
        rig.install_rev(&url, &a, "install-a-again"),
        a,
        "cached older checkout"
    );
    assert_eq!(
        rig.install_rev(&url, &b, "install-b-again"),
        b,
        "cached newer checkout"
    );

    // A modified tracked tree cannot claim the HEAD commit as exact source provenance.
    fs::write(linked.join("README.md"), "Uncommitted synthetic change\n").unwrap();
    assert!(
        rig.built_rev(&linked).is_empty(),
        "dirty checkout must be unknown"
    );
    rig.git(&linked, &["restore", "README.md"]);
    assert_eq!(rig.built_rev(&linked), d, "clean state restored");

    // A nested source archive is not the enclosing Git repository's revision.
    let archive = rig.repo.join("source archive");
    let pkg = archive.join("crates/probe");
    fs::create_dir_all(pkg.join("src")).unwrap();
    for name in [
        "Cargo.toml",
        "Cargo.lock",
        "crates/probe/Cargo.toml",
        "crates/probe/build.rs",
        "crates/probe/src/main.rs",
    ] {
        fs::copy(rig.repo.join(name), archive.join(name)).unwrap();
    }
    assert!(
        rig.built_rev(&archive).is_empty(),
        "source archive revision unknown"
    );
    // Clean only the uniquely created fixture; failures retain their files for diagnosis.
    let parent = std::env::temp_dir()
        .join("trabalho/sync_labs_ui/revision-cache-tests")
        .canonicalize()
        .unwrap();
    let owned = rig.root.canonicalize().unwrap();
    assert_eq!(owned.parent(), Some(parent.as_path()));
    fs::remove_dir_all(owned).unwrap();
}
