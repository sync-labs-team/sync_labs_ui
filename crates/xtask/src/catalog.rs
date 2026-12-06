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

/// Skip a quoted string (including escapes) without interpreting its contents.
fn string_end(bytes: &[u8], mut i: usize) -> Result<usize, String> {
    while let Some(c) = bytes.get(i) {
        match c {
            b'"' => return Ok(i + 1),
            b'\\' => i += 2,
            _ => i += 1,
        }
    }
    Err("unterminated string in scene registry".into())
}

/// A Rust raw string starts with r, optional hashes and a quote. A plain r (or
/// raw identifier r#name) is not a string.
fn raw_string_end(bytes: &[u8], start: usize) -> Result<Option<usize>, String> {
    let mut quote = start + 1;
    while bytes.get(quote) == Some(&b'#') {
        quote += 1;
    }
    if bytes.get(quote) != Some(&b'"') {
        return Ok(None);
    }
    let hashes = quote - start - 1;
    let mut i = quote + 1;
    while let Some(c) = bytes.get(i) {
        if *c == b'"' && bytes.get(i + 1..i + 1 + hashes) == Some(&bytes[start + 1..quote]) {
            return Ok(Some(i + 1 + hashes));
        }
        i += 1;
    }
    Err("unterminated raw string in scene registry".into())
}

/// Distinguish a character literal (including escaped/Unicode characters) from
/// a lifetime or label, for which the apostrophe alone is not a delimiter.
fn char_end(source: &str, start: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let first = start + 1;
    let end = if bytes.get(first) == Some(&b'\\') {
        match bytes.get(first + 1)? {
            b'x' => first + 4,
            b'u' if bytes.get(first + 2) == Some(&b'{') => {
                first + 3 + bytes.get(first + 3..)?.iter().position(|&c| c == b'}')? + 1
            }
            _ => first + 2,
        }
    } else {
        first + source.get(first..)?.chars().next()?.len_utf8()
    };
    (bytes.get(end) == Some(&b'\'')).then_some(end + 1)
}

fn block_comment_end(bytes: &[u8], mut i: usize) -> Result<usize, String> {
    let mut depth = 1;
    while i < bytes.len() {
        match bytes.get(i..i + 2) {
            Some(b"/*") => {
                depth += 1;
                i += 2;
            }
            Some(b"*/") => {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return Ok(i);
                }
            }
            _ => i += 1,
        }
    }
    Err("unterminated comment in scene registry".into())
}

fn comment_end(bytes: &[u8], i: usize) -> Result<Option<usize>, String> {
    match bytes.get(i..i + 2) {
        Some(b"//") => {
            let end = bytes[i + 2..]
                .iter()
                .position(|&c| c == b'\n')
                .map_or(bytes.len(), |offset| i + 2 + offset);
            Ok(Some(end))
        }
        Some(b"/*") => block_comment_end(bytes, i + 2).map(Some),
        _ => Ok(None),
    }
}

/// The single textual marker must also occur in code, not in a comment or
/// literal. Reuse the scene lexeme skippers without parsing Rust expressions.
fn registry_body(source: &str) -> Result<&str, String> {
    const MARKER: &str = "scenes: &[";
    let mut markers = source.match_indices(MARKER);
    let (marker, _) = markers.next().ok_or("vitrine AppSpec scenes missing")?;
    if markers.next().is_some() {
        return Err("ambiguous vitrine AppSpec scenes marker".into());
    }
    let bytes = source.as_bytes();
    let mut i = 0;
    while i < marker {
        if let Some(end) = comment_end(bytes, i)? {
            i = end;
            continue;
        }
        i = match bytes[i] {
            b'"' => string_end(bytes, i + 1)?,
            b'r' => raw_string_end(bytes, i)?.unwrap_or(i + 1),
            b'\'' => char_end(source, i).unwrap_or(i + 1),
            _ => i + 1,
        };
    }
    if i != marker {
        return Err("vitrine AppSpec scenes marker is not code".into());
    }
    Ok(&source[marker + MARKER.len()..])
}

/// Only require a nonempty second field; Rust itself validates its expression.
fn has_second_field(tail: &str) -> Result<bool, String> {
    let mut rest = tail.trim_start().strip_prefix(',').unwrap_or("");
    loop {
        rest = rest.trim_start();
        if let Some(end) = comment_end(rest.as_bytes(), 0)? {
            rest = &rest[end..];
        } else {
            return Ok(!matches!(
                rest.as_bytes().first(),
                None | Some(b',' | b')' | b']' | b'}')
            ));
        }
    }
}

/// Recognize the first (plain ASCII name) field of each top-level scene tuple
/// in the AppSpec array. Skip closure contents, strings and comments, and stop
/// at the actual matching array bracket rather than a textual field marker.
fn scenes(source: &str) -> Result<BTreeSet<String>, String> {
    let body = registry_body(source)?;
    let bytes = body.as_bytes();
    let mut stack = vec![b']'];
    let mut expect_tuple = true;
    let mut i = 0;
    let mut out = BTreeSet::new();
    while let Some(&c) = bytes.get(i) {
        if stack.len() == 1 {
            if let Some(space) = body[i..].chars().next().filter(|c| c.is_whitespace()) {
                i += space.len_utf8();
                continue;
            }
            match c {
                b',' if !expect_tuple => {
                    expect_tuple = true;
                    i += 1;
                    continue;
                }
                b'(' if expect_tuple => expect_tuple = false,
                b']' => {}
                b'/' if matches!(bytes.get(i + 1), Some(b'/') | Some(b'*')) => {}
                _ => return Err("scene registry expects comma-separated literal tuples".into()),
            }
        }
        if let Some(end) = comment_end(bytes, i)? {
            i = end;
            continue;
        }
        match c {
            b'"' => {
                if stack.len() == 1 {
                    return Err("scene registry expects tuples".into());
                }
                i = string_end(bytes, i + 1)?;
                continue;
            }
            b'r' => {
                if let Some(end) = raw_string_end(bytes, i)? {
                    if stack.len() == 1 {
                        return Err("scene registry expects tuples".into());
                    }
                    i = end;
                    continue;
                }
            }
            b'\'' => {
                if let Some(end) = char_end(body, i) {
                    i = end;
                    continue;
                }
            }
            b'(' | b'[' | b'{' => {
                if stack.len() == 1 {
                    let (name, tail) = body[i + 1..]
                        .trim_start()
                        .strip_prefix('"')
                        .and_then(|s| s.split_once('"'))
                        .filter(|(name, tail)| {
                            c == b'('
                                && !name.is_empty()
                                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                                && tail.trim_start().starts_with(',')
                        })
                        .ok_or("invalid scene tuple name")?;
                    if !has_second_field(tail)? {
                        return Err(format!("scene tuple missing second field: {name}"));
                    }
                    if !out.insert(name.to_string()) {
                        return Err(format!("duplicate scene: {name}"));
                    }
                }
                stack.push(match c {
                    b'(' => b')',
                    b'[' => b']',
                    _ => b'}',
                });
            }
            b')' | b']' | b'}' => {
                if stack.pop() != Some(c) {
                    return Err("unbalanced scene registry".into());
                }
                if stack.is_empty() {
                    return Ok(out);
                }
            }
            _ => {}
        }
        i += 1;
    }
    Err("unterminated scene registry".into())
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

    #[test]
    fn scene_registry_uses_top_level_tuples_not_nested_literals() {
        let source = r###"
            scenes: &[
                ("v2-a", |s| {
                    let _ = Failed("Amostra".into());
                    let _ = ("v2-nested", |s| {});
                    let _ = "escaped \" quote and )] }";
                    let _ = r#"("v2-raw", |s| {})"#;
                    let _ = '(';
                    // ("v2-comment", |s| {})
                    /* outer /* nested */ ("v2-block", |s| {}) */
                }),
                (
                    "v2-b",
                    |s| {}
                ),
                ("legacy", |s| {}),
            ],
            fonts: &FONTS,
        "###;
        assert_eq!(
            scenes(source).unwrap(),
            BTreeSet::from(["v2-a".into(), "v2-b".into(), "legacy".into()])
        );
        let duplicate = r#"scenes: &[("v2-a", |s| {}), ("v2-a", |s| {})], fonts: &FONTS"#;
        assert!(scenes(duplicate).is_err());
        let marker_in_text = r#"scenes: &[("v2-a", |s| { let _ = "fonts: &FONTS"; }), ("v2-b", |s| {})], fonts: &FONTS"#;
        assert_eq!(
            scenes(marker_in_text).unwrap(),
            BTreeSet::from(["v2-a".into(), "v2-b".into()])
        );
        let unbalanced = r#"scenes: &[("v2-a", |s| { let _ = (1, 2; }),], fonts: &FONTS"#;
        assert!(scenes(unbalanced).is_err());
    }

    #[test]
    fn scene_registry_rejects_ambiguous_marker() {
        let source = r#"
            // scenes: &[("v2-comment", |s| {})]
            scenes: &[("v2-a", |s| {})], fonts: &FONTS
        "#;
        assert!(scenes(source).is_err());
    }

    #[test]
    fn scene_registry_rejects_root_tokens_and_missing_separator() {
        for source in [
            r#"scenes: &[junk, ("v2-a", |s| {})], fonts: &FONTS"#,
            r#"scenes: &[constructor("v2-a", |s| {})], fonts: &FONTS"#,
            r#"scenes: &[("v2-a", |s| {}) ("v2-b", |s| {})], fonts: &FONTS"#,
            r#"scenes: &[("v2-a", |s| {}),, ("v2-b", |s| {})], fonts: &FONTS"#,
            r#"scenes: &[, ("v2-a", |s| {})], fonts: &FONTS"#,
        ] {
            assert!(scenes(source).is_err(), "accepted: {source}");
        }
    }

    #[test]
    fn scene_registry_marker_must_be_code() {
        for source in [
            r#"// scenes: &[("v2-a", |s| {})]"#,
            r#"/* scenes: &[("v2-a", |s| {})] */"#,
            r#"let text = "scenes: &[]";"#,
            r##"let text = r#"scenes: &[("v2-a", |s| {})]"#;"##,
        ] {
            assert!(scenes(source).is_err(), "accepted: {source}");
        }
    }

    #[test]
    fn scene_registry_rejects_missing_second_field() {
        for source in [
            r#"scenes: &[("v2-a",)]"#,
            r#"scenes: &[("v2-a", /* missing */)]"#,
            r#"scenes: &[("v2-a", ,)]"#,
        ] {
            assert!(scenes(source).is_err(), "accepted: {source}");
        }
    }
}
