//! Report model (design 6.8) and the `judge` that runs the rules over a set of captures.

use crate::config::{Config, Limits};
use crate::image::Image;
use crate::rules::{Group, RULES, RuleStatus};
use crate::tree::Tree;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Pass {
    Normal,
    ReducedTransparency,
    Tab,
}

impl Pass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::ReducedTransparency => "reduced-transparency",
            Self::Tab => "tab",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Context {
    pub scene: String,
    pub theme: Theme,
    pub width: String,
    pub pass: Pass,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProcessOutcome {
    pub code: Option<i32>,
    pub timed_out: bool,
    pub stderr_tail: String,
}

#[derive(Debug)]
pub struct Capture {
    pub context: Context,
    pub tree: Option<Tree>,
    pub image: Option<Image>,
    pub outcome: ProcessOutcome,
    pub png_path: Option<String>,
    pub tree_path: Option<String>,
    pub motion: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Fail,
    Indeterminate,
    Warn,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Finding {
    pub id: String,
    pub rule: String,
    pub verdict: Verdict,
    pub blocking: bool,
    pub scene: String,
    pub theme: Theme,
    pub width: String,
    pub pass: Pass,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Two dialects, by where the rule read the item: accessibility nodes use roles with the index
    /// among all siblings (`window/group[2]/button[0]`, root without index); elements use the
    /// `path` of `--tree` (`kit-root/.../#3/pn-chk-0`). An exception `path` is a glob over this
    /// string as is, so it must be written in the dialect of the rule it targets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rect: Option<[f32; 4]>,
    pub measured: serde_json::Value,
    pub limit: String,
    pub hint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crop: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tree: Option<String>,
}

impl Finding {
    /// `{rule}:{scene}:{theme}:{width}:{pass}:{tail}` (design 6.8).
    pub fn make_id(&self, tail: &str) -> String {
        format!(
            "{}:{}:{}:{}:{}:{tail}",
            self.rule,
            self.scene,
            self.theme.as_str(),
            self.width,
            self.pass.as_str()
        )
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Warning {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<Theme>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AppliedException {
    pub rule: String,
    pub scene: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub reason: String,
    pub matched: usize,
    pub wildcard: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CheckerInfo {
    pub rev: Option<String>,
    pub rune_rev: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AppInfo {
    pub path: String,
    pub library_rev: Option<String>,
    pub exe: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct HostInfo {
    pub os: String,
    pub gpu: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MatrixInfo {
    pub scenes: usize,
    pub captures: usize,
    pub seconds: u64,
    pub coverage_warning: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Summary {
    pub failures: usize,
    pub indeterminate: usize,
    pub warnings: usize,
    pub exceptions_applied: usize,
    pub blocking: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Report {
    pub version: u32,
    pub checker: CheckerInfo,
    pub app: AppInfo,
    pub host: HostInfo,
    /// `"done"` or `"in_progress"`.
    pub status: String,
    pub matrix: MatrixInfo,
    pub summary: Summary,
    pub failures: Vec<Finding>,
    pub indeterminate: Vec<Finding>,
    pub warnings: Vec<Warning>,
    pub observing: Vec<Finding>,
    pub exceptions: Vec<AppliedException>,
}

/// What the caller knows and the engine does not.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Meta {
    pub checker: CheckerInfo,
    pub app: AppInfo,
    pub host: HostInfo,
    pub seconds: u64,
    pub status: String,
    pub scenes_declared: bool,
}

/// Runs every rule over every group of captures, then applies the exceptions and the coverage check.
pub fn judge(captures: &[Capture], config: &Config, limits: &Limits, meta: Meta) -> Report {
    judge_with_exception_scope(captures, config, limits, meta, |_| true)
}

/// Judge a selected matrix, retaining unmatched exceptions whose scope was not assessed.
/// The predicate determines whether an unmatched exception can be reported as dead.
pub fn judge_with_exception_scope(
    captures: &[Capture],
    config: &Config,
    limits: &Limits,
    meta: Meta,
    assessed: impl Fn(&AppliedException) -> bool,
) -> Report {
    let mut found: Vec<(Finding, RuleStatus)> = Vec::new();
    // (scene, rule) -> (measured, indeterminate seen), for the low-coverage warning (D-31, P-13)
    let mut coverage: BTreeMap<(String, &str), (usize, bool)> = BTreeMap::new();
    for normal in captures
        .iter()
        .filter(|c| c.context.pass == Pass::Normal && c.tree.is_some())
    {
        let same = |c: &&Capture, pass: Pass| {
            c.context.pass == pass
                && c.context.scene == normal.context.scene
                && c.context.theme == normal.context.theme
                && c.context.width == normal.context.width
        };
        let group = Group {
            normal,
            reduced_transparency: captures.iter().find(|c| same(c, Pass::ReducedTransparency)),
            tab: captures.iter().find(|c| same(c, Pass::Tab)),
        };
        for rule in RULES {
            let out = if rule.id == "focus-visible" {
                crate::rules::focus_visible_with_bindings(&group, limits, &config.focus_indicators)
            } else {
                (rule.check)(&group, limits)
            };
            let cell = coverage
                .entry((normal.context.scene.clone(), rule.id))
                .or_default();
            cell.0 += out.measured;
            cell.1 |= out
                .findings
                .iter()
                .any(|f| f.verdict == Verdict::Indeterminate);
            for mut f in out.findings {
                f.blocking = rule.status == RuleStatus::Blocking && f.verdict == Verdict::Fail;
                found.push((f, rule.status));
            }
        }
    }
    for c in captures {
        if c.tree.is_none() || c.outcome.timed_out || c.outcome.code != Some(0) {
            found.push((crashed(c), RuleStatus::Blocking));
        }
    }
    make_ids_unique(&mut found);
    found.sort_by(|(a, _), (b, _)| {
        let k = |f: &Finding| (f.scene.clone(), f.theme, f.width.clone(), f.pass);
        (k(a), &a.rule, &a.id).cmp(&(k(b), &b.rule, &b.id))
    });

    let mut matched = vec![0usize; config.exceptions.len()];
    found.retain(|(f, _)| {
        // The first exception that matches takes the finding; later ones do not count it again.
        match config.exceptions.iter().position(|e| e.matches(f)) {
            Some(i) => {
                matched[i] += 1;
                false
            }
            None => true,
        }
    });
    let (mut failures, mut indeterminate, mut observing) = (vec![], vec![], vec![]);
    let mut warned: Vec<Warning> = Vec::new();
    for (f, status) in found {
        match (status, f.verdict) {
            (RuleStatus::Observing, _) => observing.push(f),
            (RuleStatus::Blocking, Verdict::Fail) => failures.push(f),
            (RuleStatus::Blocking, Verdict::Indeterminate) => indeterminate.push(f),
            (RuleStatus::Blocking, Verdict::Warn) => warned.push(warning_from(&f)),
        }
    }
    let scenes: BTreeSet<&str> = captures.iter().map(|c| c.context.scene.as_str()).collect();
    let mut warnings = warned;
    for c in captures.iter().filter(|c| c.context.pass == Pass::Normal) {
        let count = c
            .tree
            .as_ref()
            .map_or(0, |t| t.elements.iter().filter(|e| e.is_unstable()).count());
        if count > 0 {
            warnings.push(Warning {
                kind: "unstable".into(),
                scene: Some(c.context.scene.clone()),
                theme: Some(c.context.theme),
                width: Some(c.context.width.clone()),
                count: Some(count),
                message: Some(format!(
                    "{count} element(s) in motion were left out of the geometry and colour rules"
                )),
            });
        }
    }
    let exceptions: Vec<AppliedException> = config
        .exceptions
        .iter()
        .zip(&matched)
        .map(|(e, &matched)| AppliedException {
            rule: e.rule.clone(),
            scene: e.scene.clone(),
            key: e.key.clone(),
            path: e.path.clone(),
            reason: e.reason.clone(),
            matched,
            wildcard: e.is_wildcard(),
        })
        .collect();
    for e in exceptions.iter().filter(|e| e.matched == 0 && assessed(e)) {
        warnings.push(Warning {
            kind: "dead-exception".into(),
            scene: Some(e.scene.clone()),
            theme: None,
            width: None,
            count: None,
            message: Some(format!(
                "exception for {} in {} matched nothing: remove it",
                e.rule, e.scene
            )),
        });
    }
    let mut cover: Vec<String> = Vec::new();
    if !meta.scenes_declared {
        cover.push("coverage: 1 state (the app declares no scenes)".into());
    }
    let empty: BTreeSet<&str> = captures
        .iter()
        .filter(|c| c.context.pass == Pass::Normal)
        .filter(|c| {
            c.tree
                .as_ref()
                .is_some_and(|t| t.a11y.is_empty() || t.elements.is_empty())
        })
        .map(|c| c.context.scene.as_str())
        .collect();
    if !empty.is_empty() {
        cover.push(format!(
            "empty tree (no accessibility or no elements): {}",
            empty.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    let low: BTreeSet<&str> = coverage
        .iter()
        .filter(|&(_, &(measured, indet))| indet && measured == 0)
        .map(|((scene, _), _)| scene.as_str())
        .collect();
    if !low.is_empty() {
        cover.push(format!(
            "low coverage: {}",
            low.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    Report {
        version: 1,
        checker: meta.checker,
        app: meta.app,
        host: meta.host,
        status: meta.status,
        matrix: MatrixInfo {
            scenes: scenes.len(),
            captures: captures.len(),
            seconds: meta.seconds,
            coverage_warning: (!cover.is_empty()).then(|| cover.join("; ")),
        },
        summary: Summary {
            failures: failures.len(),
            indeterminate: indeterminate.len(),
            warnings: warnings.len(),
            exceptions_applied: matched.iter().sum(),
            blocking: !failures.is_empty(),
        },
        failures,
        indeterminate,
        warnings,
        observing,
        exceptions,
    }
}

/// A `warn` from a blocking rule is kept as a warning, never dropped.
fn warning_from(f: &Finding) -> Warning {
    Warning {
        kind: f.rule.clone(),
        scene: Some(f.scene.clone()),
        theme: Some(f.theme),
        width: Some(f.width.clone()),
        count: None,
        message: Some(f.hint.clone()),
    }
}

/// The process of a capture failed or left no tree (`app-crashed`, design 6.5): nothing was judged.
fn crashed(c: &Capture) -> Finding {
    let ctx = &c.context;
    let mut f = Finding {
        id: String::new(),
        rule: "app-crashed".into(),
        verdict: Verdict::Fail,
        blocking: true,
        scene: ctx.scene.clone(),
        theme: ctx.theme,
        width: ctx.width.clone(),
        pass: ctx.pass,
        key: None,
        path: None,
        role: None,
        name: None,
        rect: None,
        measured: serde_json::json!({
            "exit_code": c.outcome.code,
            "timed_out": c.outcome.timed_out,
            "tree_written": c.tree.is_some(),
            "stderr_tail": c.outcome.stderr_tail,
        }),
        limit: "exit code 0 and a tree written".into(),
        hint: if c.outcome.timed_out {
            "The capture ran out of time: the app did not exit within the capture time limit (time the process tree spent suspended does not count). The app hung or the machine was too slow: run it again, and if it repeats, read stderr_tail."
        } else {
            "The app capture failed: read stderr_tail and fix the app or its scene."
        }
        .into(),
        reason: None,
        crop: None,
        capture: c.png_path.clone(),
        tree: c.tree_path.clone(),
    };
    f.id = f.make_id("process");
    f
}

/// P-27: a repeated id swaps its key for the `path`; what still repeats gets `#2`, `#3`...
fn make_ids_unique(found: &mut [(Finding, RuleStatus)]) {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (f, _) in found.iter() {
        *seen.entry(f.id.clone()).or_default() += 1;
    }
    for (f, _) in found.iter_mut() {
        if seen[&f.id] > 1
            && let Some(path) = f.path.clone()
        {
            // Keep a rule suffix after the key (`off-token-color` ends in `:{field}`).
            let tail = f.id[f.make_id("").len()..].to_string();
            let rest = f
                .key
                .as_deref()
                .and_then(|k| tail.strip_prefix(k))
                .unwrap_or("");
            f.id = f.make_id(&format!("{path}{rest}"));
        }
    }
    let mut used: HashMap<String, usize> = HashMap::new();
    for (f, _) in found.iter_mut() {
        let n = used.entry(f.id.clone()).or_default();
        *n += 1;
        if *n > 1 {
            f.id = format!("{}#{n}", f.id);
        }
    }
}

/// Log/MCP text: one line per failure, then the totals.
pub fn summary_text(report: &Report) -> String {
    let mut out = String::new();
    for e in report.exceptions.iter().filter(|e| e.wildcard) {
        out.push_str(&format!(
            "WILDCARD {} in {}: {}
",
            e.rule, e.scene, e.reason
        ));
    }
    if let Some(c) = &report.matrix.coverage_warning {
        out.push_str(&format!(
            "{c}
"
        ));
    }
    for f in &report.failures {
        let who = f.key.as_deref().or(f.path.as_deref()).unwrap_or("-");
        let pass = if f.pass == Pass::Normal {
            String::new()
        } else {
            format!("/{}", f.pass.as_str())
        };
        out.push_str(&format!(
            "FAIL {} {}/{}/{}{pass} {who}: {} (limit {}). Hint: {}\n",
            f.rule,
            f.scene,
            f.theme.as_str(),
            f.width,
            f.measured,
            f.limit,
            f.hint
        ));
    }
    let s = &report.summary;
    let wild: Vec<String> = report
        .exceptions
        .iter()
        .filter(|e| e.wildcard)
        .map(|e| format!("{} in {}", e.rule, e.scene))
        .collect();
    let wild = if wild.is_empty() {
        "0 wildcard".to_string()
    } else {
        format!("{} wildcard: {}", wild.len(), wild.join(", "))
    };
    let blocking = report.failures.iter().filter(|f| f.blocking).count();
    out.push_str(&format!(
        "{blocking} blocking failure(s) | {} indeterminate | {} warnings | {} exceptions ({wild})",
        s.indeterminate, s.warnings, s.exceptions_applied,
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cap(code: Option<i32>, timed_out: bool) -> Capture {
        Capture {
            context: Context {
                scene: "s".into(),
                theme: Theme::Dark,
                width: "1x1".into(),
                pass: Pass::Normal,
            },
            tree: None,
            image: None,
            outcome: ProcessOutcome {
                code,
                timed_out,
                stderr_tail: String::new(),
            },
            png_path: None,
            tree_path: None,
            motion: None,
        }
    }

    #[test]
    fn a_timed_out_capture_says_it_ran_out_of_time() {
        let f = crashed(&cap(None, true));
        assert!(f.hint.contains("ran out of time"));
        assert!(!f.hint.contains("fix the app"));
        assert_eq!(f.rule, "app-crashed");
    }

    #[test]
    fn a_crashed_capture_keeps_the_fix_the_app_hint() {
        let f = crashed(&cap(Some(101), false));
        assert_eq!(
            f.hint,
            "The app capture failed: read stderr_tail and fix the app or its scene."
        );
    }

    #[test]
    fn a_warn_from_a_blocking_rule_is_kept_as_a_warning() {
        let mut f = crashed(&cap(None, true));
        f.verdict = Verdict::Warn;
        let w = warning_from(&f);
        assert_eq!(
            (w.kind.as_str(), w.scene.as_deref()),
            ("app-crashed", Some("s"))
        );
    }
}
