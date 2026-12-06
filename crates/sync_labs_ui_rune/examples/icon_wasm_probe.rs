//! wasm32 render proof for the icon catalogue, with no window and no network.
//!
//! Exports the coverage fingerprint of every catalogue icon rasterized by Rune at the five token
//! sizes, so a host can compare the wasm build with the native test
//! (`tests_icons::catalogue_rasterizes_identically_on_every_target`):
//!
//! ```text
//! cargo build -p sync_labs_ui_rune --example icon_wasm_probe --target wasm32-unknown-unknown --release
//! node crates/sync_labs_ui_rune/examples/icon_wasm_probe.mjs <path to icon_wasm_probe.wasm>
//! ```
use sync_labs_ui_rune::icons::{Ic, IconSize};

/// FNV-1a over the coverage masks of every catalogue icon at every token size.
pub fn fingerprint() -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for ic in Ic::ALL {
        let i = ic.icon();
        let icon = rune::Icon {
            name: i.name(),
            view: i.view(),
            body: i.body(),
        };
        for size in IconSize::ALL {
            for b in rune::text::icon_coverage(&icon, size.px() as u32) {
                h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
    h
}

/// The fingerprint, for the wasm host.
#[unsafe(no_mangle)]
pub extern "C" fn icon_fingerprint() -> u64 {
    fingerprint()
}

/// How many icons the fingerprint covers.
#[unsafe(no_mangle)]
pub extern "C" fn icon_count() -> u32 {
    Ic::ALL.len() as u32
}
