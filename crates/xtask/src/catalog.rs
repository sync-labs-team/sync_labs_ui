//! One inventory drives both the machine-readable catalogue and the agent guide.

use serde::Serialize;
use std::{collections::BTreeSet, fmt::Write as _, fs, path::Path};

const CATALOG: &str = "crates/xtask/catalog.tsv";
const CATALOG_LAST_ID: &str = "crates/xtask/catalog-last-id.txt";
const VITRINE: &str = "crates/sync_labs_ui_rune/examples/vitrine.rs";

#[derive(Serialize, Debug)]
struct Entry<'a> {
    id: &'a str,
    family: &'a str,
    name: &'a str,
    symbols: Vec<&'a str>,
    aliases: Vec<&'a str>,
    paths: Vec<String>,
    scene: &'a str,
    scene_declared: bool,
    scenes: Vec<String>,
    implementation: &'a str,
    runtime_proof: &'a str,
    approval: &'static str,
    example: String,
}

fn path(value: &str) -> Result<String, String> {
    let (prefix, suffix) = value
        .split_once(':')
        .ok_or_else(|| format!("invalid source path: {value}"))?;
    let base = match prefix {
        "r" => "crates/sync_labs_ui_rune/src",
        "c" => "crates/sync_labs_ui_core/src",
        "t" => "crates/sync_labs_ui_tokens/src",
        "e" => "crates/sync_labs_ui_rune/examples",
        _ => return Err(format!("unknown source prefix: {prefix}")),
    };
    if suffix.split('/').any(|s| {
        s.is_empty()
            || matches!(s, "." | "..")
            || !s
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    }) {
        return Err(format!("invalid relative source path: {value}"));
    }
    Ok(format!("{base}/{suffix}"))
}

fn list(value: &str) -> Vec<&str> {
    value.split(',').filter(|s| !s.is_empty()).collect()
}

/// Recognize tuples in the existing AppSpec scene declaration, ignoring formatting whitespace.
fn scenes(source: &str) -> Result<BTreeSet<String>, String> {
    let (_, body) = source
        .split_once("scenes: &[")
        .ok_or("vitrine AppSpec scenes missing")?;
    let (body, _) = body
        .split_once("fonts: &FONTS")
        .ok_or("vitrine AppSpec boundary missing")?;
    let compact: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let mut rest = compact.as_str();
    let mut out = BTreeSet::new();
    while let Some((_, after)) = rest.split_once("(\"") {
        let Some((name, tail)) = after.split_once("\",") else {
            break;
        };
        if !name.is_empty()
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && !out.insert(name.to_string())
        {
            return Err(format!("duplicate scene: {name}"));
        }
        rest = tail;
    }
    Ok(out)
}

fn entries<'a>(
    source: &'a str,
    declared: &BTreeSet<String>,
    root: &Path,
) -> Result<Vec<Entry<'a>>, String> {
    let mut out = Vec::new();
    let mut ids = BTreeSet::new();
    let mut aliases = BTreeSet::new();
    let mut primary_scenes = BTreeSet::new();
    let mut lines = source.lines();
    if lines.next()
        != Some("id\tfamily\tname\tsymbols\taliases\tpaths\tscene\timplementation\truntime_proof")
    {
        return Err("invalid catalogue header".into());
    }
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let [
            id,
            family,
            name,
            symbols,
            alias_field,
            paths,
            scene,
            implementation,
            runtime_proof,
        ] = fields.as_slice()
        else {
            return Err(format!("invalid catalogue row: {line}"));
        };
        if !ids.insert(*id) {
            return Err(format!("duplicate catalogue ID: {id}"));
        }
        if !primary_scenes.insert(*scene) || !scene.starts_with("v2-") {
            return Err(format!("invalid or duplicate primary scene: {scene}"));
        }
        let symbols = list(symbols);
        let paths = list(paths)
            .into_iter()
            .map(path)
            .collect::<Result<Vec<_>, _>>()?;
        let row_aliases = list(alias_field);
        if symbols.is_empty() || paths.is_empty() || family.is_empty() || name.is_empty() {
            return Err(format!("incomplete catalogue entry: {id}"));
        }
        for alias in &row_aliases {
            if !aliases.insert(*alias) {
                return Err(format!("duplicate alias: {alias}"));
            }
        }
        if !matches!(*implementation, "planned" | "candidate")
            || !matches!(*runtime_proof, "pending" | "verified")
            || (*implementation == "planned" && *runtime_proof != "pending")
        {
            return Err(format!("invalid proof status for {id}"));
        }
        let scene_declared = declared.contains(*scene);
        if *implementation == "candidate" {
            if !scene_declared {
                return Err(format!("candidate {id} scene not declared: {scene}"));
            }
            if let Some(missing) = paths.iter().find(|p| !root.join(p).is_file()) {
                return Err(format!("candidate {id} source missing: {missing}"));
            }
        }
        let prefix = format!("{scene}-");
        let scenes = declared
            .iter()
            .filter(|name| name.as_str() == *scene || name.starts_with(&prefix))
            .cloned()
            .collect();
        let command = format!(
            "cargo run -p sync_labs_ui_rune --example vitrine -- --scene {scene} --theme light"
        );
        out.push(Entry {
            id,
            family,
            name,
            symbols,
            aliases: row_aliases,
            paths,
            scene,
            scene_declared,
            scenes,
            implementation,
            runtime_proof,
            approval: "pending",
            example: if *implementation == "planned" {
                format!("planned: {command}")
            } else {
                command
            },
        });
    }
    let last = fs::read_to_string(root.join(CATALOG_LAST_ID)).map_err(|e| e.to_string())?;
    let last = last.trim();
    if last.is_empty()
        || last.len() > 4
        || last.starts_with('0')
        || !last.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("invalid declared last catalogue ID".into());
    }
    let last: usize = last
        .parse()
        .map_err(|_| "invalid declared last catalogue ID")?;
    validate_ids(&ids, last)?;
    Ok(out)
}

fn validate_ids(ids: &BTreeSet<&str>, last: usize) -> Result<(), String> {
    let expected: BTreeSet<_> = std::iter::once("theme".to_string())
        .chain((1..=last).map(|n| format!("{n:02}")))
        .collect();
    if ids.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>() != expected {
        return Err(format!(
            "catalogue must contain Theme and exactly 01..{last:02}"
        ));
    }
    Ok(())
}

fn generated(root: &Path) -> Result<[(String, String); 2], String> {
    let source = fs::read_to_string(root.join(VITRINE)).map_err(|e| e.to_string())?;
    let catalog = fs::read_to_string(root.join(CATALOG)).map_err(|e| e.to_string())?;
    let components = entries(&catalog, &scenes(&source)?, root)?;
    let json =
        serde_json::to_string_pretty(&serde_json::json!({"version":2,"components":components}))
            .map_err(|e| e.to_string())?;
    let mut llms = String::from(
        "# sync_labs_ui\n\n> Candidate catalogue. Inventory is not evidence of implementation, runtime verification or approval.\n\n- [components.json](components.json): canonical generated inventory, stable IDs, public symbols, aliases, source paths, scene and separate implementation/proof/approval status.\n- [README.md](README.md): facade usage. Portable screens import only `sync_labs_ui`; explicit Rune compositions may combine raw elements through its bridge. State and callbacks belong to the app.\n- [AGENTS.md](AGENTS.md): Ready for AI, accessibility and verification contract.\n- [docs/qualification.md](docs/qualification.md): revision-bound per-component/state evidence and machine-readable registry; scoped runtime observations do not promote catalog maturity.\n- [docs/roadmap-components.md](docs/roadmap-components.md): functional reference and acceptance criteria; planned gaps are not implemented components.\n\n## Entries\n\n",
    );
    for e in &components {
        writeln!(
            &mut llms,
            "- {} · {} — {} (runtime {}, approval pending); `{}` · `{}`",
            e.id,
            e.name,
            e.implementation,
            e.runtime_proof,
            e.symbols.join(", "),
            e.scene
        )
        .unwrap();
        if e.implementation == "candidate" {
            writeln!(&mut llms, "  - Example: `{}`", e.example).unwrap();
        }
    }
    Ok([
        ("components.json".into(), format!("{json}\n")),
        ("llms.txt".into(), llms),
    ])
}

pub fn command(root: &Path, check: bool) -> Result<(), String> {
    for (name, content) in generated(root)? {
        let dest = root.join(&name);
        if check {
            if fs::read_to_string(&dest).ok().as_deref() != Some(content.as_str()) {
                return Err(format!(
                    "{name} is stale or missing; run cargo xtask catalog"
                ));
            }
        } else {
            fs::write(dest, content).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod completeness_tests {
    use super::*;
    #[test]
    fn declared_tail_and_contiguous_ids_are_required() {
        assert!(validate_ids(&BTreeSet::from(["theme", "01", "02"]), 2).is_ok());
        assert!(validate_ids(&BTreeSet::from(["theme", "01", "02"]), 3).is_err());
        assert!(validate_ids(&BTreeSet::from(["theme", "01", "03"]), 3).is_err());
    }
}
