//! Embeds the commit of this crate and the Rune rev of the workspace, so the judge can compare itself
//! with the `sync_labs_ui` rev an app locked.
use std::process::Command;

fn main() {
    // shortcut: o build.rs não reroda quando o HEAD muda; a rev embutida pode envelhecer no workspace,
    // onde a vitrine é dependência path e a conferência é pulada.
    let own = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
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
    println!("cargo:rerun-if-changed=../../Cargo.toml");
}
