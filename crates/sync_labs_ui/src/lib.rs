#![forbid(unsafe_code)]
//! The public component-library facade. App screens depend on this crate only.
//!
//! Keep the base, appearance and accent in application state, then build with the resolved theme.
//! ```
//! use sync_labs_ui::{Accent, ColorTheme, Theme, col, text, tokens};
//! let chosen = Theme::new(false, Accent::Forest).with_color_theme(ColorTheme::SyncLabs);
//! let page = col().fill(chosen.tone().page)
//!     .child(text("Workspace").style(tokens::TYPE.large_title).color(chosen.tone().text));
//! let _ = page;
//! assert_eq!(chosen.with_dark(true).accent(), Accent::Forest);
//! ```

pub use sync_labs_ui_core as behavior;
pub use sync_labs_ui_rune::*;
pub use sync_labs_ui_tokens as tokens;
