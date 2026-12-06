//! The SVG subset the icon catalogue accepts, shared by the generator (`cargo xtask icons`) and
//! the catalogue tests, so both refuse the same input.
//!
//! The subset is what the pinned Rune rasterizer paints: `path`, `rect`, `circle`, `ellipse`,
//! `line`, `polyline`, `polygon` and `g`, painted only with `none` or `currentColor`. Anything
//! that would not paint (`defs`, `clipPath`, `mask`, `use`, gradients) or that would fix a colour
//! is refused, so the theme always owns the ink.
//!
//! ```
//! use sync_labs_ui_core::icon_svg;
//! let file = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"
//!   fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
//!   <path d="M12 5v14" />
//! </svg>"#;
//! let body = icon_svg::normalize(file, 1.8).unwrap();
//! assert_eq!(body, r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14"/></g>"#);
//! assert!(icon_svg::validate(&body).is_ok());
//! assert!(icon_svg::validate(r##"<path fill="#f00" d="M0 0h1"/>"##).is_err());
//! ```

/// Elements that paint in the pinned Rune rasterizer.
pub const ELEMENTS: &[&str] = &[
    "g", "path", "rect", "circle", "ellipse", "line", "polyline", "polygon",
];

const ATTRIBUTES: &[&str] = &[
    "d",
    "x",
    "y",
    "width",
    "height",
    "rx",
    "ry",
    "cx",
    "cy",
    "r",
    "x1",
    "y1",
    "x2",
    "y2",
    "points",
    "fill",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "fill-rule",
    "opacity",
    "fill-opacity",
    "stroke-opacity",
    "transform",
];

const ROOT_ATTRIBUTES: &[&str] = &[
    "xmlns",
    "width",
    "height",
    "viewBox",
    "fill",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
];

/// One parsed tag: its name, attributes in source order, and whether it opens, closes or both.
struct Tag<'a> {
    name: &'a str,
    attrs: Vec<(&'a str, &'a str)>,
    closing: bool,
    self_closing: bool,
}

fn tags(src: &str) -> Result<Vec<Tag<'_>>, String> {
    let mut out = Vec::new();
    let mut rest = src;
    loop {
        let Some(open) = rest.find('<') else {
            if !rest.trim().is_empty() {
                return Err(format!("text outside a tag: {:?}", rest.trim()));
            }
            return Ok(out);
        };
        if !rest[..open].trim().is_empty() {
            return Err(format!("text outside a tag: {:?}", rest[..open].trim()));
        }
        let close = rest[open..].find('>').ok_or("unterminated tag")? + open;
        out.push(tag(&rest[open + 1..close])?);
        rest = &rest[close + 1..];
    }
}

fn tag(inner: &str) -> Result<Tag<'_>, String> {
    if inner.starts_with('!') || inner.starts_with('?') {
        return Err(format!(
            "comments, declarations and instructions are refused: <{inner}>"
        ));
    }
    let closing = inner.starts_with('/');
    let inner = inner.trim_start_matches('/');
    let self_closing = inner.trim_end().ends_with('/');
    let inner = inner.trim_end().trim_end_matches('/');
    let name_end = inner.find(char::is_whitespace).unwrap_or(inner.len());
    let name = &inner[..name_end];
    let mut attrs = Vec::new();
    let mut rest = inner[name_end..].trim_start();
    while !rest.is_empty() {
        let eq = rest
            .find('=')
            .ok_or_else(|| format!("attribute without value in <{name}>"))?;
        let key = rest[..eq].trim();
        let after = rest[eq + 1..].trim_start();
        let quote = after
            .chars()
            .next()
            .filter(|c| *c == '"' || *c == '\'')
            .ok_or_else(|| format!("unquoted attribute {key} in <{name}>"))?;
        let end = after[1..]
            .find(quote)
            .ok_or_else(|| format!("unterminated attribute {key} in <{name}>"))?
            + 1;
        attrs.push((key, &after[1..end]));
        rest = after[end + 1..].trim_start();
    }
    Ok(Tag {
        name,
        attrs,
        closing,
        self_closing,
    })
}

fn paint(key: &str, value: &str, element: &str) -> Result<(), String> {
    if matches!(key, "fill" | "stroke") && !matches!(value, "none" | "currentColor") {
        return Err(format!(
            "{element}: {key}=\"{value}\" fixes a colour; use none or currentColor"
        ));
    }
    Ok(())
}

fn num(value: &str) -> Option<f32> {
    value.trim().parse::<f32>().ok().filter(|n| n.is_finite())
}

/// Values the rasterizer would paint as nothing or misplace: opacity outside 0..=1, a stroke width
/// that is not positive, a percentage size, a transform that is unparseable or collapses an axis.
fn value(key: &str, value: &str, element: &str) -> Result<(), String> {
    let bad = |why: &str| Err(format!("{element}: {key}=\"{value}\" {why}"));
    match key {
        "opacity" | "fill-opacity" | "stroke-opacity" => {
            if !num(value).is_some_and(|n| (0.0..=1.0).contains(&n)) {
                return bad("must be a number in 0..=1");
            }
        }
        "stroke-width" => {
            if !num(value).is_some_and(|n| n > 0.0) {
                return bad("must be a positive number");
            }
        }
        "width" | "height" => {
            if !num(value).is_some_and(|n| n >= 0.0) {
                return bad("must be a plain non-negative number, not a percentage");
            }
        }
        "transform" => transform(value).or_else(|why| bad(&why))?,
        _ => {}
    }
    Ok(())
}

/// Accepts `translate`, `scale`, `rotate` and `matrix` with numeric arguments and no collapsed scale.
fn transform(value: &str) -> Result<(), String> {
    let mut rest = value.trim();
    while !rest.is_empty() {
        let (name, after) = rest.split_once('(').ok_or("expected name(args)")?;
        let (args, tail) = after.split_once(')').ok_or("unclosed (")?;
        let n: Vec<f32> = args
            .split([',', ' '])
            .filter(|a| !a.is_empty())
            .map(|a| num(a).ok_or("non-numeric argument"))
            .collect::<Result<_, _>>()?;
        let collapsed = match (name.trim(), n.len()) {
            ("translate", 1 | 2) | ("rotate", 1 | 3) => false,
            ("scale", 1) => n[0] == 0.0,
            ("scale", 2) => n[0] == 0.0 || n[1] == 0.0,
            ("matrix", 6) => n[0] * n[3] - n[1] * n[2] == 0.0,
            _ => return Err(format!("unsupported transform {}", name.trim())),
        };
        if collapsed {
            return Err("transform collapses the icon to nothing".into());
        }
        rest = tail.trim_start_matches([',', ' ']);
    }
    Ok(())
}

/// Checks a catalogue body (a fragment of painting elements, as embedded in an `Icon`).
///
/// Refuses any element outside [`ELEMENTS`], unknown attributes (`style`, `class`, `clip-path`,
/// `mask`, `href`...), fixed colours (`#...`, `rgb(...)`, named colours), text, comments and
/// unbalanced tags.
pub fn validate(body: &str) -> Result<(), String> {
    let lower = body.to_ascii_lowercase();
    if body.contains('#') || lower.contains("rgb(") || lower.contains("rgba(") {
        return Err("fixed colour (# or rgb()) in the body".into());
    }
    let mut open: Vec<&str> = Vec::new();
    for t in tags(body)? {
        if !ELEMENTS.contains(&t.name) {
            return Err(format!("element <{}> does not paint in Rune", t.name));
        }
        if t.closing {
            if open.pop() != Some(t.name) {
                return Err(format!("unbalanced </{}>", t.name));
            }
            continue;
        }
        for (key, value) in &t.attrs {
            if !ATTRIBUTES.contains(key) {
                return Err(format!(
                    "<{}>: attribute {key} is outside the subset",
                    t.name
                ));
            }
            paint(key, value, t.name)?;
            self::value(key, value, t.name)?;
        }
        if !t.self_closing {
            open.push(t.name);
        }
    }
    match open.pop() {
        Some(name) => Err(format!("unclosed <{name}>")),
        None => Ok(()),
    }
}

fn number(value: f32) -> String {
    // Shortest exact form: 1.8 stays "1.8", 2.0 becomes "2".
    let text = format!("{value}");
    text.strip_suffix(".0").map_or(text.clone(), str::to_owned)
}

/// Turns a source SVG file (Lucide layout: a 24x24 `<svg>` root carrying the stroke style) into a
/// catalogue body: the root becomes the R0 `<g>` wrapper with `stroke_width`, every child is kept
/// with its attributes in source order and whitespace collapsed, and the result passes
/// [`validate`].
pub fn normalize(file: &str, stroke_width: f32) -> Result<String, String> {
    if !(stroke_width.is_finite() && stroke_width > 0.0) {
        return Err(format!("invalid stroke width {stroke_width}"));
    }
    let all = tags(file)?;
    let (root, children) = all.split_first().ok_or("empty file")?;
    let (last, children) = children.split_last().ok_or("missing </svg>")?;
    if root.name != "svg"
        || root.closing
        || root.self_closing
        || last.name != "svg"
        || !last.closing
    {
        return Err("expected one <svg> root".into());
    }
    let get = |key: &str| root.attrs.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    for (key, _) in &root.attrs {
        if !ROOT_ATTRIBUTES.contains(key) {
            return Err(format!("<svg>: attribute {key} is outside the subset"));
        }
    }
    for (key, want) in [
        ("viewBox", "0 0 24 24"),
        ("fill", "none"),
        ("stroke", "currentColor"),
        ("stroke-linecap", "round"),
        ("stroke-linejoin", "round"),
    ] {
        if get(key) != Some(want) {
            return Err(format!("<svg>: expected {key}=\"{want}\""));
        }
    }
    let mut body = format!(
        r#"<g fill="none" stroke="currentColor" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round">"#,
        number(stroke_width)
    );
    for t in children {
        body.push('<');
        if t.closing {
            body.push('/');
        }
        body.push_str(t.name);
        for (key, value) in &t.attrs {
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            body.push_str(&format!(r#" {key}="{value}""#));
        }
        if t.self_closing {
            body.push('/');
        }
        body.push('>');
    }
    body.push_str("</g>");
    validate(&body)?;
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#;

    fn file(children: &str) -> String {
        format!("{ROOT}\n  {children}\n</svg>\n")
    }

    #[test]
    fn normalize_rewraps_with_the_token_stroke_and_keeps_children_in_order() {
        let body = normalize(
            &file(
                r#"<rect width="4" height="6"
                x="7" y="9" rx="1" />  <circle cx="12" cy="12" r="2"/>"#,
            ),
            1.8,
        )
        .unwrap();
        assert_eq!(
            body,
            r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="4" height="6" x="7" y="9" rx="1"/><circle cx="12" cy="12" r="2"/></g>"#
        );
        assert!(
            normalize(&file(r#"<path d="M0 0h1"/>"#), 2.0)
                .unwrap()
                .contains(r#"stroke-width="2""#)
        );
    }

    #[test]
    fn validate_accepts_every_r0_shape_and_a_filled_current_colour() {
        validate(r#"<g fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="3.5" width="17" height="17" rx="7"/><path d="m8.5 12.5 2.5 2.5"/><ellipse cx="1" cy="1" rx="1" ry="2"/><line x1="0" y1="0" x2="1" y2="1"/><polyline points="0 0 1 1"/><polygon points="0 0 1 1 2 0" fill="currentColor"/></g>"#).unwrap();
    }

    #[test]
    fn validate_refuses_what_rune_does_not_paint_or_what_fixes_a_colour() {
        for bad in [
            r#"<defs><path d="M0 0"/></defs>"#,
            r#"<clipPath><rect width="1" height="1"/></clipPath>"#,
            r#"<mask><rect width="1" height="1"/></mask>"#,
            r#"<use href="a"/>"#,
            r#"<linearGradient></linearGradient>"#,
            r#"<path d="M0 0" clip-path="url(a)"/>"#,
            r#"<path d="M0 0" style="fill:red"/>"#,
            r#"<path d="M0 0" class="a"/>"#,
            r##"<path d="M0 0" stroke="#000"/>"##,
            r#"<path d="M0 0" fill="rgb(1,2,3)"/>"#,
            r#"<path d="M0 0" fill="red"/>"#,
            r#"<g><path d="M0 0"/>"#,
            r#"<path d="M0 0"/></g>"#,
            r#"<!-- note --><path d="M0 0"/>"#,
            r#"text<path d="M0 0"/>"#,
            r#"<path d=M0/>"#,
        ] {
            assert!(validate(bad).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn validate_refuses_values_the_rasterizer_would_paint_as_nothing_or_misplace() {
        for bad in [
            r#"<path d="M0 0" fill-opacity="abc"/>"#,
            r#"<path d="M0 0" opacity="2"/>"#,
            r#"<path d="M0 0" opacity="-0.1"/>"#,
            r#"<path d="M0 0" stroke-opacity="1.5"/>"#,
            r#"<path d="M0 0" stroke-width="-3"/>"#,
            r#"<path d="M0 0" stroke-width="0"/>"#,
            r#"<rect width="50%" height="4"/>"#,
            r#"<rect width="4" height="10%"/>"#,
            r#"<path d="M0 0" transform="scale(0)"/>"#,
            r#"<path d="M0 0" transform="scale(0 2)"/>"#,
            r#"<path d="M0 0" transform="scale(2,0)"/>"#,
            r#"<path d="M0 0" transform="matrix(0 0 0 0 1 1)"/>"#,
            r#"<path d="M0 0" transform="translate(a)"/>"#,
        ] {
            assert!(validate(bad).is_err(), "accepted {bad}");
        }
        for good in [
            r#"<path d="M0 0" opacity="0" fill-opacity="0.5" stroke-opacity="1"/>"#,
            r#"<path d="M0 0" stroke-width="1.8" transform="translate(1 2) scale(0.5) rotate(45)"/>"#,
            r#"<rect width="4" height="6"/>"#,
        ] {
            validate(good).unwrap_or_else(|e| panic!("refused {good}: {e}"));
        }
    }

    #[test]
    fn normalize_refuses_a_foreign_root() {
        for bad in [
            r#"<g><path d="M0 0"/></g>"#.to_owned(),
            ROOT.replace("0 0 24 24", "0 0 16 16") + "</svg>",
            ROOT.replace("currentColor", "#000") + "</svg>",
            ROOT.replace("round\" stroke-linejoin", "butt\" stroke-linejoin") + "</svg>",
            ROOT.replace("<svg ", "<svg class=\"lucide\" ") + "</svg>",
            file(r#"<defs/>"#),
        ] {
            assert!(normalize(&bad, 1.8).is_err(), "accepted {bad}");
        }
        assert!(normalize(&file(r#"<path d="M0 0"/>"#), 0.0).is_err());
    }
}
