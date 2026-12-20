#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! sync_labs_ui component behaviour in plain Rust, with no UI dependency, testable without a window.
//!
//! Part of sync_labs_ui, in early development. See the repository for status.

pub mod autosave;
pub mod avatar;
pub mod choice;
pub mod connector;
pub mod delayed;
pub mod display_list;
pub mod drag;
pub mod fit;
pub mod graph_geometry;
pub mod icon_svg;
pub mod list_nav;
pub mod mmss;
pub mod notice;
pub mod one_open;
pub mod pagination;
pub mod preview;
pub mod search;
pub mod sheet;
pub mod submit;
pub mod table;
pub mod tree;
pub mod tween;

pub mod chart;
pub mod date;
pub mod fields;
#[cfg(test)]
mod tests_chart;
#[cfg(test)]
mod tests_form;

pub mod series_view;
#[cfg(test)]
mod tests_market_ui;
pub mod workspace_layout;

pub mod render_policy;

#[cfg(test)]
mod tests_sankey;

pub mod sankey;
