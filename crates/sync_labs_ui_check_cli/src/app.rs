//! Command line, `ui_check.toml` loading and the rev check of the screen judge.

use std::path::{Path, PathBuf};
use sync_labs_ui_check::{Config, Limits, Report, Theme};

#[derive(Debug, Clone, PartialEq)]
pub struct AppArgs {
    pub app: PathBuf,
    pub bin: Option<String>,
    pub example: Option<String>,
    pub package: Option<String>,
    pub config: Option<PathBuf>,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunRequest {
    pub scenes: Option<Vec<String>>,
    pub themes: Option<Vec<Theme>>,
    pub widths: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewRequest {
    pub scene: String,
    pub theme: Option<Theme>,
    pub width: Option<String>,
    /// 1 or 2.
    pub scale: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cli {
    Run(AppArgs, RunRequest),
    Scenes(AppArgs),
    View(AppArgs, ViewRequest),
    Mcp(AppArgs),
}

/// Every variant ends in exit code 2.
#[derive(Debug, Clone, PartialEq)]
pub enum Fatal {
    Usage(String),
    Config(String),
    RevMismatch { app_rev: String, hint: String },
    Build { stderr_tail: String },
    NoAdapter { hint: String },
    NotInMatrix { asked: String, valid: Vec<String> },
    Io(String),
}

impl std::fmt::Display for Fatal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Usage(m) | Self::Config(m) | Self::Io(m) => write!(f, "{m}"),
            Self::RevMismatch { app_rev, hint } => write!(
                f,
                "the app pins sync_labs_ui {app_rev}, which is not this judge's rev. Install the matching judge:
{hint}"
            ),
            Self::Build { stderr_tail } => write!(f, "the app did not build:
{stderr_tail}"),
            Self::NoAdapter { hint } => write!(f, "{hint}"),
            Self::NotInMatrix { asked, valid } => {
                write!(f, "`{asked}` is not in the matrix (valid: {})", valid.join(", "))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LibrarySource {
    Git(String),
    Path,
    Missing,
}

fn theme(s: &str) -> Result<Theme, String> {
    match s {
        "light" => Ok(Theme::Light),
        "dark" => Ok(Theme::Dark),
        _ => Err(format!("unknown theme `{s}` (light or dark)")),
    }
}

fn list(s: &str) -> Vec<String> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

pub fn parse(args: &[&str]) -> Result<Cli, String> {
    let (sub, rest) = args
        .split_first()
        .ok_or("missing subcommand (run, scenes, view, mcp)")?;
    let mut app = AppArgs {
        app: ".".into(),
        bin: None,
        example: None,
        package: None,
        config: None,
        locked: false,
    };
    let (mut run, mut scene, mut vtheme, mut width, mut scale) =
        (RunRequest::default(), None, None, None, 1u8);
    let mut it = rest.iter();
    while let Some(&flag) = it.next() {
        if flag == "--locked" {
            app.locked = true;
            continue;
        }
        let v = *it.next().ok_or(format!("`{flag}` needs a value"))?;
        let only = |name: &str| {
            if *sub == name {
                Ok(())
            } else {
                Err(format!("`{flag}` is not valid for `{sub}`"))
            }
        };
        match flag {
            "--app" => app.app = v.into(),
            "--bin" => app.bin = Some(v.into()),
            "--example" => app.example = Some(v.into()),
            "-p" | "--package" => app.package = Some(v.into()),
            "--config" => app.config = Some(v.into()),
            "--scenes" => {
                only("run")?;
                run.scenes = Some(list(v))
            }
            "--themes" => {
                only("run")?;
                run.themes = Some(list(v).iter().map(|t| theme(t)).collect::<Result<_, _>>()?)
            }
            "--widths" => {
                only("run")?;
                run.widths = Some(list(v))
            }
            "--scene" => {
                only("view")?;
                scene = Some(v.to_string())
            }
            "--theme" => {
                only("view")?;
                vtheme = Some(theme(v)?)
            }
            "--width" => {
                only("view")?;
                width = Some(v.to_string())
            }
            "--scale" => {
                only("view")?;
                scale = match v {
                    "1" => 1,
                    "2" => 2,
                    _ => return Err(format!("--scale must be 1 or 2, got `{v}`")),
                }
            }
            _ => return Err(format!("unknown argument `{flag}`")),
        }
    }
    if app.bin.is_some() && app.example.is_some() {
        return Err("--bin and --example cannot be used together".into());
    }
    Ok(match *sub {
        "run" => Cli::Run(app, run),
        "scenes" => Cli::Scenes(app),
        "mcp" => Cli::Mcp(app),
        "view" => Cli::View(
            app,
            ViewRequest {
                scene: scene.ok_or("view needs --scene")?,
                theme: vtheme,
                width,
                scale,
            },
        ),
        other => {
            return Err(format!(
                "unknown subcommand `{other}` (run, scenes, view, mcp)"
            ));
        }
    })
}

/// Missing file means the default configuration.
pub fn load_config(path: &Path) -> Result<(Config, Limits), Fatal> {
    let config = match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str::<Config>(&text)
            .map_err(|e| Fatal::Config(format!("{}: {e}", path.display())))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
        Err(e) => return Err(Fatal::Io(format!("{}: {e}", path.display()))),
    };
    let limits = config
        .validate()
        .map_err(|e| Fatal::Config(e.to_string()))?;
    Ok((config, limits))
}

/// Reads how the app's `Cargo.lock` pulls the `sync_labs_ui` package.
pub fn library_source(lock: &str) -> LibrarySource {
    let Ok(doc) = lock.parse::<toml::Table>() else {
        return LibrarySource::Missing;
    };
    let pkg = doc.get("package").and_then(|p| p.as_array()).and_then(|a| {
        a.iter()
            .find(|p| p.get("name").and_then(|n| n.as_str()) == Some("sync_labs_ui"))
    });
    match pkg {
        None => LibrarySource::Missing,
        Some(p) => match p.get("source").and_then(|s| s.as_str()) {
            None => LibrarySource::Path,
            Some(src) => match src.split("?rev=").nth(1).and_then(|r| r.split('#').next()) {
                Some(rev) => LibrarySource::Git(rev.to_string()),
                None => LibrarySource::Missing,
            },
        },
    }
}

pub fn check_rev(own: Option<&str>, app: &LibrarySource) -> Result<Option<String>, Fatal> {
    match app {
        LibrarySource::Path => Ok(Some("rev not checked: local path dependency".into())),
        LibrarySource::Missing => Err(Fatal::Config(
            "the app's Cargo.lock has no sync_labs_ui package with a pinned rev".into(),
        )),
        LibrarySource::Git(r) if Some(r.as_str()) == own => Ok(None),
        // a short rev never equals the judge's 40 hex, and an install hint with it would mismatch again
        LibrarySource::Git(r) if r.len() != 40 || !r.bytes().all(|b| b.is_ascii_hexdigit()) => {
            Err(Fatal::Config(format!(
                "the app pins sync_labs_ui at `{r}`: use the full 40-character rev in Cargo.toml"
            )))
        }
        LibrarySource::Git(r) => Err(Fatal::RevMismatch {
            app_rev: r.clone(),
            hint: format!(
                "cargo install --git https://github.com/sync-labs-team/sync_labs_ui --rev {r} --locked --root target/ui-check sync_labs_ui_check_cli"
            ),
        }),
    }
}

pub fn exit_code(r: &Result<Report, Fatal>) -> u8 {
    match r {
        Err(_) => 2,
        Ok(rep) if rep.summary.blocking => 1,
        Ok(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sync_labs_ui_check::{AppInfo, CheckerInfo, HostInfo, Meta, judge};

    fn report(blocking: bool) -> Report {
        let meta = Meta {
            checker: CheckerInfo {
                rev: None,
                rune_rev: None,
            },
            app: AppInfo {
                path: ".".into(),
                library_rev: None,
                exe: "app".into(),
            },
            host: HostInfo {
                os: "test".into(),
                gpu: None,
            },
            seconds: 0,
            status: "done".into(),
            scenes_declared: false,
        };
        let cfg = Config::default();
        let limits = cfg.validate().unwrap();
        let mut r = judge(&[], &cfg, &limits, meta);
        r.summary.blocking = blocking;
        r
    }

    #[test]
    fn parse_reads_subcommands_and_refuses_the_rest() {
        match parse(&[
            "run",
            "--example",
            "vitrine",
            "-p",
            "sync_labs_ui_rune",
            "--locked",
        ])
        .unwrap()
        {
            Cli::Run(a, _) => {
                assert_eq!(a.example.as_deref(), Some("vitrine"));
                assert_eq!(a.package.as_deref(), Some("sync_labs_ui_rune"));
                assert!(a.locked);
                assert_eq!(a.app, PathBuf::from("."));
            }
            _ => panic!(),
        }
        match parse(&["view", "--scene", "painel", "--scale", "2"]).unwrap() {
            Cli::View(_, v) => assert_eq!((v.scene.as_str(), v.scale), ("painel", 2)),
            _ => panic!(),
        }
        match parse(&["mcp", "--bin", "app"]).unwrap() {
            Cli::Mcp(a) => assert_eq!(a.bin.as_deref(), Some("app")),
            _ => panic!(),
        }
        assert!(matches!(
            parse(&["run", "--scenes", "a,b", "--themes", "dark", "--widths", "1280x800"]).unwrap(),
            Cli::Run(_, r) if r.scenes == Some(vec!["a".into(), "b".into()])
                && r.themes == Some(vec![Theme::Dark])
                && r.widths == Some(vec!["1280x800".into()])
        ));
        assert!(parse(&["run", "--bin", "a", "--example", "b"]).is_err());
        assert!(parse(&["view", "--scene", "x", "--scale", "3"]).is_err());
        assert!(parse(&["frobnicate"]).is_err());
        assert!(parse(&[]).is_err());
    }

    const REV_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const REV_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    const LOCK: &str = r#"
[[package]]
name = "other"
version = "1.0.0"

[[package]]
name = "sync_labs_ui"
version = "0.0.0"
source = "git+https://github.com/sync-labs-team/sync_labs_ui?rev=abc123#abc123"
"#;

    #[test]
    fn library_source_reads_git_path_and_missing() {
        assert_eq!(library_source(LOCK), LibrarySource::Git("abc123".into()));
        assert_eq!(
            library_source("[[package]]\nname = \"sync_labs_ui\"\nversion = \"0.0.0\"\n"),
            LibrarySource::Path
        );
        assert_eq!(
            library_source("[[package]]\nname = \"x\"\nversion = \"1\"\n"),
            LibrarySource::Missing
        );
        assert_eq!(library_source("not toml ["), LibrarySource::Missing);
    }

    #[test]
    fn rev_mismatch_is_fatal_with_install_hint() {
        let err = check_rev(Some(REV_B), &LibrarySource::Git(REV_A.into())).unwrap_err();
        match err {
            Fatal::RevMismatch { app_rev, hint } => {
                assert_eq!(app_rev, REV_A);
                assert_eq!(
                    hint,
                    format!(
                        "cargo install --git https://github.com/sync-labs-team/sync_labs_ui --rev {REV_A} --locked --root target/ui-check sync_labs_ui_check_cli"
                    )
                );
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            check_rev(None, &LibrarySource::Git(REV_A.into())),
            Err(Fatal::RevMismatch { .. })
        ));
        assert_eq!(
            check_rev(Some(REV_A), &LibrarySource::Git(REV_A.into())),
            Ok(None)
        );
    }

    #[test]
    fn short_rev_is_a_config_error_and_never_in_a_hint() {
        match check_rev(Some(REV_A), &LibrarySource::Git("3e2f036".into())) {
            Err(Fatal::Config(m)) => assert!(
                m.contains("full 40-character rev") && m.contains("3e2f036"),
                "{m}"
            ),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn path_dependency_skips_with_warning() {
        assert_eq!(
            check_rev(Some("def"), &LibrarySource::Path),
            Ok(Some("rev not checked: local path dependency".to_string()))
        );
    }

    #[test]
    fn exit_codes() {
        assert_eq!(exit_code(&Err(Fatal::Usage("x".into()))), 2);
        assert_eq!(exit_code(&Ok(report(true))), 1);
        assert_eq!(exit_code(&Ok(report(false))), 0);
    }

    #[test]
    fn load_config_missing_file_is_default_and_bad_toml_is_config_error() {
        let dir = std::env::temp_dir().join(format!("juiz-f2-1-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(load_config(&dir.join("nope.toml")).is_ok());
        let bad = dir.join("bad.toml");
        std::fs::write(&bad, "[thresholds]\ntarget_size = 10\n").unwrap();
        assert!(matches!(load_config(&bad), Err(Fatal::Config(_))));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
