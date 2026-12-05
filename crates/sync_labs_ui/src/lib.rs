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
//!
//! Workspace command names can be supplied by the app without changing the layout or shortcuts.
//! ```
//! use sync_labs_ui::{Accent, DockableWorkspace, Theme, WorkspaceLabels, WorkspaceLayout};
//! let layout = WorkspaceLayout::default();
//! let _ = DockableWorkspace::new("layout", "Painéis", &layout)
//!     .labels(WorkspaceLabels {
//!         lock: "Bloquear".into(),
//!         unlock: "Desbloquear".into(),
//!         ..Default::default()
//!     })
//!     .fit_toolbar(true)
//!     .target_splits(true) // optional explicit target splits and non-overlapping ungroup
//!     .build(&Theme::new(false, Accent::Blue));
//! ```

pub use sync_labs_ui_core as behavior;
pub use sync_labs_ui_rune::*;
pub use sync_labs_ui_tokens as tokens;
