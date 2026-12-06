//! Shape of `ui_check.toml`, its validation, the exception globs and the numeric limits the rules read.

use crate::report::{Finding, Theme};
use crate::rules::rule;
use serde::Deserialize;

#[derive(Deserialize, Default, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Request Rune's same-frame visibility trace. Legacy apps retain tree-only behaviour.
    #[serde(default)]
    pub visibility_trace: bool,
    #[serde(default)]
    pub matrix: MatrixConfig,
    #[serde(default)]
    pub thresholds: Thresholds,
    #[serde(default, rename = "exception")]
    pub exceptions: Vec<Exception>,
    #[serde(default, rename = "focus_indicator")]
    pub focus_indicators: Vec<FocusIndicator>,
}

#[derive(Deserialize, Default, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MatrixConfig {
    pub widths: Option<Vec<String>>,
    pub themes: Option<Vec<Theme>>,
}

#[derive(Deserialize, Default, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Thresholds {
    pub target_size: Option<f32>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Exception {
    pub rule: String,
    pub scene: String,
    pub key: Option<String>,
    pub path: Option<String>,
    pub reason: String,
}

/// Explicit visual owner for one focused control in a scene. This does not exempt
/// the control from measurement; the checker validates the relation on both trees.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FocusIndicator {
    pub scene: String,
    pub focused_key: String,
    pub owner_key: String,
}

/// Validated numeric limits handed to every rule.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    pub target_size: f32,
}

impl Default for Limits {
    fn default() -> Self {
        Self { target_size: 24.0 }
    }
}

/// Floor of `target_size` (WCAG 2.5.8): a limit can only rise (D-4).
const TARGET_SIZE_FLOOR: f32 = 24.0;

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigError {
    EmptyReason { rule: String, scene: String },
    KeyAndPath { rule: String, scene: String },
    UnknownRule(String),
    TargetSizeBelowFloor(f32),
    BadWidth(String),
    BadFocusIndicator(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyReason { rule, scene } => {
                write!(f, "exception {rule} in {scene}: `reason` is required")
            }
            Self::KeyAndPath { rule, scene } => {
                write!(
                    f,
                    "exception {rule} in {scene}: give exactly one of `key` and `path`"
                )
            }
            Self::UnknownRule(r) => write!(f, "exception for unknown rule `{r}`"),
            Self::TargetSizeBelowFloor(v) => {
                write!(
                    f,
                    "thresholds.target_size = {v} is below the floor of {TARGET_SIZE_FLOOR}"
                )
            }
            Self::BadWidth(w) => write!(f, "matrix width `{w}` is not <W>x<H>"),
            Self::BadFocusIndicator(scene) => write!(
                f,
                "invalid or duplicate exact focus_indicator binding in `{scene}`"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Checks what the types cannot say and returns the limits the rules will read.
    pub fn validate(&self) -> Result<Limits, ConfigError> {
        for w in self.matrix.widths.iter().flatten() {
            let dim = |d: &str| {
                d.bytes().all(|b| b.is_ascii_digit()) && d.parse::<u32>().is_ok_and(|n| n > 0)
            };
            let ok = w.split_once('x').is_some_and(|(a, b)| dim(a) && dim(b));
            if !ok {
                return Err(ConfigError::BadWidth(w.clone()));
            }
        }
        for e in &self.exceptions {
            let (rule, scene) = (e.rule.clone(), e.scene.clone());
            if rule_missing(&e.rule) {
                return Err(ConfigError::UnknownRule(rule));
            }
            if e.reason.trim().is_empty() {
                return Err(ConfigError::EmptyReason { rule, scene });
            }
            if e.key.is_some() == e.path.is_some() {
                return Err(ConfigError::KeyAndPath { rule, scene });
            }
        }
        let mut seen = std::collections::HashSet::new();
        for binding in &self.focus_indicators {
            let exact = |s: &str| !s.trim().is_empty() && !s.contains('*');
            if !exact(&binding.scene)
                || !exact(&binding.focused_key)
                || !exact(&binding.owner_key)
                || binding.focused_key == binding.owner_key
                || !seen.insert((&binding.scene, &binding.focused_key))
            {
                return Err(ConfigError::BadFocusIndicator(binding.scene.clone()));
            }
        }
        let target_size = self.thresholds.target_size.unwrap_or(TARGET_SIZE_FLOOR);
        // `!(>=)` also rejects NaN, which a plain `<` would let through (it would switch target-size off).
        if !(target_size.is_finite() && target_size >= TARGET_SIZE_FLOOR) {
            return Err(ConfigError::TargetSizeBelowFloor(target_size));
        }
        Ok(Limits { target_size })
    }
}

fn rule_missing(id: &str) -> bool {
    rule(id).is_none()
}

/// `*` matches any run without `/`, `**` any run with `/`; the rest is literal.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    fn go(p: &[u8], t: &[u8]) -> bool {
        match p.split_first() {
            None => t.is_empty(),
            Some((b'*', rest)) => {
                let (deep, rest) = match rest.split_first() {
                    Some((b'*', r)) => (true, r),
                    _ => (false, rest),
                };
                (0..=t.len()).any(|i| (deep || !t[..i].contains(&b'/')) && go(rest, &t[i..]))
            }
            Some((c, rest)) => t.first() == Some(c) && go(rest, &t[1..]),
        }
    }
    go(pattern.as_bytes(), text.as_bytes())
}

impl Exception {
    /// A curinga on the key or path: `*` or `**`.
    pub fn is_wildcard(&self) -> bool {
        matches!(
            self.key.as_deref().or(self.path.as_deref()),
            Some("*" | "**")
        )
    }

    pub fn matches(&self, f: &Finding) -> bool {
        if self.rule != f.rule || !glob_match(&self.scene, &f.scene) {
            return false;
        }
        match (&self.key, &self.path) {
            // a wildcard also covers findings without a key or path
            _ if self.is_wildcard() => true,
            (Some(k), _) => f.key.as_deref().is_some_and(|x| glob_match(k, x)),
            (_, Some(p)) => f.path.as_deref().is_some_and(|x| glob_match(p, x)),
            _ => false,
        }
    }
}
