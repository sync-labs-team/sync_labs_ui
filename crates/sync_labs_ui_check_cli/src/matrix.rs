//! The capture matrix (scenes x themes x widths), the exact flags of one capture and safe file names.

use crate::app::{Fatal, RunRequest};
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::io;
use std::path::Path;
use sync_labs_ui_check::{Config, Pass, Theme, Tree};

#[derive(Debug, Clone, PartialEq)]
pub enum Width {
    Default,
    Size(u32, u32),
}

impl Width {
    /// `default` or `1280x800`.
    pub fn label(&self) -> String {
        match self {
            Self::Default => "default".into(),
            Self::Size(w, h) => format!("{w}x{h}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaptureSpec {
    pub scene: Option<String>,
    pub theme: Theme,
    pub width: Width,
    pub scale: u8,
    pub pass: Pass,
}

impl CaptureSpec {
    pub fn args(&self, png: &Path, tree: &Path, script: Option<&Path>) -> Vec<OsString> {
        let mut a: Vec<OsString> = Vec::new();
        if let Some(s) = &self.scene {
            a.extend(["--scene".into(), s.into()]);
        }
        a.extend(["--theme".into(), self.theme.as_str().into()]);
        if let Width::Size(w, h) = self.width {
            a.extend(["--size".into(), format!("{w}x{h}").into()]);
        }
        a.extend(["--scale".into(), self.scale.to_string().into()]);
        a.extend(["--settle", "--at", "1", "--snap"].map(OsString::from));
        a.extend([png.into(), "--tree".into(), tree.into()]);
        if let Some(k) = script {
            a.extend(["--script".into(), k.into()]);
        }
        a
    }

    pub fn env(&self) -> Vec<(&'static str, &'static str)> {
        let mut e = vec![("RUNE_SYSTEM_FONTS", "off")];
        if self.pass == Pass::ReducedTransparency {
            e.push(("RUNE_REDUCE_TRANSPARENCY", "1"));
        }
        e
    }

    pub fn scene_label(&self) -> &str {
        self.scene.as_deref().unwrap_or("initial")
    }

    /// `{scene}-{theme}-{width}` plus `-{pass}` off the normal pass and `-x2` at scale 2, so a
    /// `view` at scale 2 never overwrites the PNG the report cites.
    pub fn stem(&self) -> String {
        let mut s = format!(
            "{}-{}-{}",
            safe_name(self.scene_label()),
            self.theme.as_str(),
            safe_name(&self.width.label())
        );
        if self.pass != Pass::Normal {
            s.push('-');
            s.push_str(self.pass.as_str());
        }
        if self.scale != 1 {
            s.push_str(&format!("-x{}", self.scale));
        }
        s
    }
}

const NAME_MAX: usize = 80;

/// Characters outside `[A-Za-z0-9._-]` become `-`; a changed name gets `-` and 8 hex of the sha256
/// of the original, so two different names never share a file.
// shortcut: X and x do not change and collide on NTFS/APFS if both keys exist; rare, raise if it shows up.
pub fn safe_name(name: &str) -> String {
    let mut out: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "._-".contains(c) {
                c
            } else {
                '-'
            }
        })
        .collect();
    let mut changed = out != name || matches!(name, "" | "." | "..");
    if out.len() > NAME_MAX {
        out.truncate(NAME_MAX);
        changed = true;
    }
    if changed {
        let hash = Sha256::digest(name.as_bytes());
        out.push('-');
        out.extend(hash[..4].iter().map(|b| format!("{b:02x}")));
    }
    out
}

/// Temporary neighbour plus `rename`: a reader never sees a half-written file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = std::path::PathBuf::from(tmp);
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub scenes: Vec<Option<String>>,
    pub themes: Vec<Theme>,
    pub widths: Vec<Width>,
}

fn parse_width(w: &str) -> Option<Width> {
    let (a, b) = w.split_once('x')?;
    Some(Width::Size(a.parse().ok()?, b.parse().ok()?))
}

/// Keeps the asked items, in the asked order; one outside the declared list is an error.
fn narrow<T: Clone>(
    all: Vec<T>,
    asked: Option<&Vec<T>>,
    label: impl Fn(&T) -> String,
) -> Result<Vec<T>, Fatal> {
    let Some(asked) = asked else { return Ok(all) };
    let valid: Vec<String> = all.iter().map(&label).collect();
    asked
        .iter()
        .map(|a| match all.iter().find(|x| label(x) == label(a)) {
            Some(x) => Ok(x.clone()),
            None => Err(Fatal::NotInMatrix {
                asked: label(a),
                valid: valid.clone(),
            }),
        })
        .collect()
}

pub fn effective_matrix(
    scenes: Vec<String>,
    config: &Config,
    req: &RunRequest,
) -> Result<Matrix, Fatal> {
    // An empty list (`--scenes ""`, `themes = []`) would measure nothing and pass: refuse it (D-1, D-31).
    for (name, empty) in [
        ("--scenes", req.scenes.as_ref().is_some_and(Vec::is_empty)),
        ("--themes", req.themes.as_ref().is_some_and(Vec::is_empty)),
        ("--widths", req.widths.as_ref().is_some_and(Vec::is_empty)),
    ] {
        if empty {
            return Err(Fatal::Usage(format!(
                "{name} is empty: it would capture nothing"
            )));
        }
    }
    // No declared scene means the one initial state (`--scene` is not passed).
    let all: Vec<Option<String>> = if scenes.is_empty() {
        vec![None]
    } else {
        scenes.into_iter().map(Some).collect()
    };
    let label = |s: &Option<String>| s.clone().unwrap_or_else(|| "initial".into());
    let asked: Option<Vec<Option<String>>> = req
        .scenes
        .as_ref()
        .map(|v| v.iter().map(|s| Some(s.clone())).collect());
    let scenes = if all == [None] {
        narrow(vec![Some("initial".to_string())], asked.as_ref(), label)?;
        all
    } else {
        narrow(all, asked.as_ref(), label)?
    };
    let themes = narrow(
        config
            .matrix
            .themes
            .clone()
            .unwrap_or_else(|| vec![Theme::Light, Theme::Dark]),
        req.themes.as_ref(),
        |t| t.as_str().into(),
    )?;
    let declared: Vec<Width> = match &config.matrix.widths {
        Some(w) => w.iter().filter_map(|w| parse_width(w)).collect(),
        None => vec![Width::Default],
    };
    let widths = match &req.widths {
        None => declared,
        Some(asked) => asked
            .iter()
            .map(|a| {
                declared
                    .iter()
                    .find(|w| w.label() == *a)
                    .cloned()
                    .ok_or_else(|| Fatal::NotInMatrix {
                        asked: a.clone(),
                        valid: declared.iter().map(Width::label).collect(),
                    })
            })
            .collect::<Result<_, _>>()?,
    };
    for (name, empty) in [
        ("scenes", scenes.is_empty()),
        ("themes", themes.is_empty()),
        ("widths", widths.is_empty()),
    ] {
        if empty {
            return Err(Fatal::Config(format!(
                "the matrix has no {name} (check [matrix] in ui_check.toml): it would capture nothing"
            )));
        }
    }
    Ok(Matrix {
        scenes,
        themes,
        widths,
    })
}

pub fn normal_specs(m: &Matrix) -> Vec<CaptureSpec> {
    let mut out = Vec::new();
    for scene in &m.scenes {
        for &theme in &m.themes {
            for width in &m.widths {
                out.push(CaptureSpec {
                    scene: scene.clone(),
                    theme,
                    width: width.clone(),
                    scale: 1,
                    pass: Pass::Normal,
                });
            }
        }
    }
    out
}

/// A Tab compares with the dark capture at the first selected width; no dark reference, no Tab.
pub fn is_tab_reference(m: &Matrix, spec: &CaptureSpec) -> bool {
    spec.pass == Pass::Normal && spec.theme == Theme::Dark && m.widths.first() == Some(&spec.width)
}

/// Extra passes read from the normal ones (C6 for blur, one Tab for each dark reference).
pub fn derived_specs(m: &Matrix, normals: &[(CaptureSpec, Option<Tree>)]) -> Vec<CaptureSpec> {
    let mut out: Vec<_> = normals
        .iter()
        .filter(|(_, t)| {
            t.as_ref().is_some_and(|t| {
                t.elements
                    .iter()
                    .any(|e| e.backdrop_blur.is_some_and(|b| b > 0.0))
            })
        })
        .map(|(s, _)| CaptureSpec {
            pass: Pass::ReducedTransparency,
            ..s.clone()
        })
        .collect();
    for (s, tree) in normals {
        if tree.is_some()
            && is_tab_reference(m, s)
            && !out
                .iter()
                .any(|d| d.pass == Pass::Tab && d.scene == s.scene)
        {
            out.push(CaptureSpec {
                pass: Pass::Tab,
                ..s.clone()
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn spec(scene: Option<&str>, width: Width, pass: Pass) -> CaptureSpec {
        CaptureSpec {
            scene: scene.map(String::from),
            theme: Theme::Dark,
            width,
            scale: 1,
            pass,
        }
    }

    #[test]
    fn capture_args_are_exact() {
        let s = spec(Some("painel"), Width::Size(1280, 800), Pass::Normal);
        let got = s.args(&PathBuf::from("a.png"), &PathBuf::from("a.json"), None);
        let want = [
            "--scene", "painel", "--theme", "dark", "--size", "1280x800", "--scale", "1",
            "--settle", "--at", "1", "--snap", "a.png", "--tree", "a.json",
        ];
        assert_eq!(got, want.map(OsString::from));
        assert_eq!(s.env(), vec![("RUNE_SYSTEM_FONTS", "off")]);
        let c6 = spec(Some("p"), Width::Default, Pass::ReducedTransparency).env();
        assert_eq!(
            c6,
            vec![
                ("RUNE_SYSTEM_FONTS", "off"),
                ("RUNE_REDUCE_TRANSPARENCY", "1")
            ]
        );
    }

    #[test]
    fn default_width_has_no_size_flag() {
        let s = spec(None, Width::Default, Pass::Normal);
        let got = s.args(
            Path::new("a.png"),
            Path::new("a.json"),
            Some(Path::new("k.txt")),
        );
        assert!(!got.iter().any(|a| a == "--size" || a == "--scene"));
        assert_eq!(
            got[got.len() - 2..],
            ["--script", "k.txt"].map(OsString::from)
        );
        assert_eq!(s.scene_label(), "initial");
    }

    #[test]
    fn stem_is_safe_and_unique() {
        let a = spec(Some("preferências/avançado"), Width::Default, Pass::Normal).stem();
        let b = spec(Some("preferências-avançado"), Width::Default, Pass::Normal).stem();
        assert_ne!(a, b);
        for s in [&a, &b] {
            assert!(!s.contains(['/', char::from(92), ':', ' ']), "{s}");
        }
        let c6 = spec(Some("p"), Width::Size(1, 2), Pass::ReducedTransparency).stem();
        assert_eq!(c6, "p-dark-1x2-reduced-transparency");
        let mut two = spec(Some("p"), Width::Default, Pass::Normal);
        two.scale = 2;
        assert_eq!(two.stem(), "p-dark-default-x2");
    }

    #[test]
    fn crop_name_is_safe() {
        let n = safe_name("a/../b:c*d");
        assert!(!n.contains(['/', char::from(92), ':', '*']), "{n}");
        assert_ne!(safe_name(".."), "..");
        assert_ne!(safe_name("."), ".");
        assert_ne!(safe_name(""), "");
        assert_ne!(safe_name("x y"), safe_name("x-y"));
        assert_eq!(safe_name("ok_name-1.2"), "ok_name-1.2");
        assert!(safe_name(&"a".repeat(300)).len() <= 80 + 9);
    }

    #[test]
    fn write_atomic_replaces_whole_file() {
        let dir = std::env::temp_dir().join(format!("sync_labs_ui_atomic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("r.json");
        std::fs::write(&f, "a long long long text").unwrap();
        write_atomic(&f, b"short").unwrap();
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "short");
        let names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, vec![OsString::from("r.json")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn scenes() -> Vec<String> {
        vec!["alpha".into(), "beta".into()]
    }

    #[test]
    fn declared_widths_replace_default() {
        let cfg: Config = toml::from_str("[matrix]\nwidths = [\"1280x800\", \"390x844\"]").unwrap();
        let m = effective_matrix(scenes(), &cfg, &RunRequest::default()).unwrap();
        assert_eq!(
            m.widths,
            vec![Width::Size(1280, 800), Width::Size(390, 844)]
        );
        assert_eq!(m.themes, vec![Theme::Light, Theme::Dark]);
        let plain = effective_matrix(scenes(), &Config::default(), &RunRequest::default()).unwrap();
        assert_eq!(plain.widths, vec![Width::Default]);
        assert_eq!(normal_specs(&plain).len(), 4);
        assert!(derived_specs(&plain, &[]).is_empty());
    }

    #[test]
    fn request_outside_matrix_is_refused() {
        let req = RunRequest {
            scenes: Some(vec!["nao-existe".into()]),
            ..Default::default()
        };
        let e = effective_matrix(scenes(), &Config::default(), &req).unwrap_err();
        assert!(
            matches!(e, Fatal::NotInMatrix { ref asked, .. } if asked == "nao-existe"),
            "{e:?}"
        );
        assert_eq!(crate::app::exit_code(&Err(e)), 2);
        let req = RunRequest {
            widths: Some(vec!["1x1".into()]),
            ..Default::default()
        };
        assert!(effective_matrix(scenes(), &Config::default(), &req).is_err());
        let ok = RunRequest {
            scenes: Some(vec!["beta".into()]),
            themes: Some(vec![Theme::Dark]),
            widths: None,
        };
        let m = effective_matrix(scenes(), &Config::default(), &ok).unwrap();
        assert_eq!(
            (m.scenes, m.themes),
            (vec![Some("beta".into())], vec![Theme::Dark])
        );
        let none = effective_matrix(vec![], &Config::default(), &RunRequest::default()).unwrap();
        assert_eq!(none.scenes, vec![None]);
    }

    #[test]
    fn c6_pass_only_where_blur() {
        let tree = |blur: f32| {
            let json =
                format!(r#"{{"elements":[{{"path":"r/a","key":"a","backdropBlur":{blur}}}]}}"#);
            Some(sync_labs_ui_check::parse_tree(&json).unwrap())
        };
        let m = effective_matrix(scenes(), &Config::default(), &RunRequest::default()).unwrap();
        let normals = [
            (
                spec(Some("alpha"), Width::Default, Pass::Normal),
                tree(24.0),
            ),
            (spec(Some("beta"), Width::Default, Pass::Normal), tree(0.0)),
            (spec(Some("gamma"), Width::Default, Pass::Normal), None),
        ];
        let got: Vec<_> = derived_specs(&m, &normals)
            .into_iter()
            .filter(|s| s.pass == Pass::ReducedTransparency)
            .collect();
        assert_eq!(
            got,
            vec![spec(
                Some("alpha"),
                Width::Default,
                Pass::ReducedTransparency
            )]
        );
    }

    #[test]
    fn tab_pass_once_per_scene_dark_first_width() {
        let cfg: Config = toml::from_str("[matrix]\nwidths = [\"1280x800\", \"390x844\"]").unwrap();
        let m = effective_matrix(scenes(), &cfg, &RunRequest::default()).unwrap();
        let normals = normal_specs(&m)
            .into_iter()
            .map(|s| (s, Some(Tree::default())))
            .collect::<Vec<_>>();
        let tabs: Vec<_> = derived_specs(&m, &normals)
            .into_iter()
            .filter(|s| s.pass == Pass::Tab)
            .collect();
        assert_eq!(
            tabs,
            vec![
                spec(Some("alpha"), Width::Size(1280, 800), Pass::Tab),
                spec(Some("beta"), Width::Size(1280, 800), Pass::Tab),
            ]
        );
    }

    #[test]
    fn tab_requires_a_successful_dark_reference() {
        let m = effective_matrix(scenes(), &Config::default(), &RunRequest::default()).unwrap();
        let mut light = spec(Some("alpha"), Width::Default, Pass::Normal);
        light.theme = Theme::Light;
        let normals = [
            (light, Some(Tree::default())),
            (spec(Some("beta"), Width::Default, Pass::Normal), None),
        ];
        assert!(derived_specs(&m, &normals).is_empty());
    }
}
