//! Embeds the commit of this crate and the Rune rev of the workspace, so the judge can compare itself
//! with the `sync_labs_ui` rev an app locked.
use std::path::{Path, PathBuf};
use std::process::Command;

fn git_command(root: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(root)
        // Resolve the source checkout, not a Git context inherited from a caller's hook.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_OPTIONAL_LOCKS", "0");
    cmd
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let out = git_command(root).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let value = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    if value.is_empty() || value.contains(['\n', '\r']) {
        return None;
    }
    Some(value)
}

fn watch_git_path(root: &Path, name: &str) {
    if let Some(path) = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-path", name],
    ) {
        println!("cargo:rerun-if-changed={path}");
    }
}

fn workspace_rev(root: &Path) -> Option<String> {
    // An archive or source nested in an unrelated Git repository is not this checkout.
    let marker = root.join(".git");
    if marker.is_file() {
        println!("cargo:rerun-if-changed=../../.git");
    } else if marker.is_dir() {
        println!("cargo:rerun-if-changed=../../.git/HEAD");
    } else {
        return None;
    }
    let top = PathBuf::from(git(root, &["rev-parse", "--show-toplevel"])?)
        .canonicalize()
        .ok()?;
    if top != root {
        return None;
    }
    // In linked worktrees HEAD lives in the gitdir; refs/packed-refs may live in the common dir.
    // Git resolves them, including currently missing loose refs that may appear later.
    watch_git_path(root, "HEAD");
    if let Some(reference) = git(root, &["symbolic-ref", "-q", "HEAD"]) {
        watch_git_path(root, &reference);
    }
    watch_git_path(root, "packed-refs");
    // A modified tracked checkout cannot claim exact commit provenance. Path consumers can
    // still use the judge (with their existing revision-not-checked warning).
    let clean = git_command(root)
        .args(["status", "--porcelain=v1", "--untracked-files=no"])
        .output()
        .ok()
        .is_some_and(|out| out.status.success() && out.stdout.is_empty());
    if !clean {
        return None;
    }
    git(root, &["rev-parse", "--verify", "HEAD^{commit}"])
        .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn main() {
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    // Cargo can reuse a build-script fingerprint across two Git-install source checkouts with
    // an identical manifest and shared target. Watching HEAD/ref mtimes alone did not fix this:
    // the previous checkout's watched files can remain unchanged. The deliberately absent path
    // in Cargo's own OUT_DIR keeps this cheap metadata probe dirty on every Cargo invocation.
    // Never write the marker; fail closed if it unexpectedly exists rather than trust stale rev.
    let marker = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo OUT_DIR"))
        .join("revision-probe-always-missing");
    assert!(!marker.exists(), "revision probe marker must stay absent");
    let marker = marker.to_str().expect("UTF-8 Cargo OUT_DIR");
    assert!(!marker.contains(['\n', '\r']), "invalid Cargo OUT_DIR");
    println!("cargo:rerun-if-changed={marker}");

    let own = Path::new("../..")
        .canonicalize()
        .ok()
        .and_then(|root| workspace_rev(&root))
        .unwrap_or_default();
    println!("cargo:rustc-env=SYNC_LABS_UI_CHECK_REV={own}");

    let manifest = std::fs::read_to_string("../../Cargo.toml").unwrap_or_default();
    let rune = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("rune = "))
        .and_then(|l| l.split("rev = \"").nth(1))
        .and_then(|s| s.split('"').next())
        .unwrap_or_default();
    println!("cargo:rustc-env=SYNC_LABS_UI_RUNE_REV={rune}");
}
