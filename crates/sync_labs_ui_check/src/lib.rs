#![forbid(unsafe_code)]

//! Pure engine of the screen judge: reads the `--tree` JSON of a captured scene and measures it.
//! No I/O, no processes and no async here; those live in the CLI crates.

pub mod color;
pub mod config;
pub mod image;
pub mod outline;
pub mod palette;
pub mod report;
pub mod rules;
pub mod tree;
pub mod visibility;

pub use color::{blend, contrast, parse_hex};
pub use config::{
    Config, ConfigError, Exception, FocusIndicator, Limits, MatrixConfig, Thresholds, glob_match,
};
pub use image::{
    BG_MIN_SHARE, Background, CHANNEL_TOL, Image, ImageError, background, crop_bounds, decode_png,
};
pub use outline::outline;
pub use palette::{preset_colors, token_colors};
pub use report::{
    AppInfo, AppliedException, Capture, CheckerInfo, Context, Finding, HostInfo, MatrixInfo, Meta,
    Pass, ProcessOutcome, Report, Summary, Theme, Verdict, Warning, judge,
    judge_with_exception_scope, summary_text,
};
pub use rules::{Group, RULES, Rule, RuleOutput, RuleStatus, rule};
pub use sync_labs_ui_tokens::Rgba;
pub use tree::{A11yNode, Element, Tree, TreeError, parse_tree};
pub use visibility::{VisibilityProof, enrich_visibility};
