use serde::de::{DeserializeSeed, Error as _, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use std::fmt::Write as _;
use std::path::Path;

#[derive(Clone, Copy)]
enum Target {
    Rust,
    Css,
    Ts,
}

const COLORS: &[&str] = &[
    "page",
    "side",
    "tile",
    "card",
    "menu",
    "glass",
    "sep",
    "fill",
    "text",
    "text2",
    "green_text",
    "red_text",
    "toast_bg",
    "toast_fg",
    "toast_link",
    "live",
    "orange",
    "red",
    "purple",
    "gray",
    "switch_off",
    "on_accent",
    "on_status",
    "sheet",
    "bar",
    "fill2",
    "selected",
    "thumb",
    "scrim",
    "scrim_dialog",
];
const ACCENT_NAMES: &[&str] = &["blue", "indigo", "ember", "forest", "sync_labs"];
/// Named palettes under `themes`, besides the default one at the root.
const THEMES: &[&str] = &[
    "sync_labs",
    "standard_high_contrast",
    "sync_labs_high_contrast",
];
const TEXT_NAMES: &[&str] = &[
    "large_title",
    "number",
    "sheet_title",
    "dialog_title",
    "clock_l",
    "section",
    "palette_input",
    "project",
    "headline",
    "body",
    "body_emph",
    "body_strong",
    "ui",
    "ui_strong",
    "callout",
    "callout_strong",
    "clock",
    "caption",
    "caption_strong",
    "badge",
];
const SPACE_NAMES: &[&str] = &[
    "xxs", "xs", "s", "m", "l", "xl", "xxl", "x3", "x4", "block", "section",
];
const RADIUS_NAMES: &[&str] = &[
    "check", "control", "row", "field", "card", "menu", "tile", "group", "sheet", "column",
    "dialog", "chart", "pill",
];
const SHADOW_NAMES: &[&str] = &[
    "card",
    "lift",
    "menu",
    "sheet",
    "dialog",
    "toast",
    "banner",
    "accent_button",
    "thumb",
    "status_thumb",
    "knob",
];
const SPRING_NAMES: &[&str] = &[
    "press", "pop", "toggle", "slide", "glide", "sheet", "banner", "fill",
];
const SIZE_NAMES: &[&str] = &[
    "sidebar",
    "top_bar",
    "round_button",
    "sheet",
    "sheet_gap",
    "sheet_pad",
    "sheet_gap_inner",
    "palette",
    "palette_top",
    "dialog",
    "menu",
    "switch",
    "knob",
    "check_circle",
    "check_box",
    "ring_large",
    "ring_small",
    "toast_bottom",
    "banner",
    "banner_inset",
    "avatar",
];
const VERSION_KEYS: &[&str] = &[
    "version", "font", "color", "accent", "avatar", "themes", "type", "space", "margin", "radius",
    "shadow", "spring", "tween", "loop", "size", "icon",
];
const ICON_NAMES: &[&str] = &["xs", "sm", "md", "lg", "xl", "stroke"];

fn fail(path: &str, reason: &str) -> String {
    format!("{path}: {reason}")
}

fn field(path: &str, name: &str) -> String {
    if path.is_empty() {
        name.into()
    } else {
        format!("{path}.{name}")
    }
}

fn exact(value: &Value, path: &str, keys: &[&str]) -> Result<(), String> {
    let map = value
        .as_object()
        .ok_or_else(|| fail(path, "expected object"))?;
    for key in map.keys() {
        if !keys.contains(&key.as_str()) {
            return Err(fail(&field(path, key), "unknown key"));
        }
    }
    for key in keys {
        if !map.contains_key(*key) {
            return Err(fail(&field(path, key), "missing key"));
        }
    }
    Ok(())
}

fn array<'a>(v: &'a Value, path: &str, len: usize) -> Result<&'a [Value], String> {
    let a = v
        .as_array()
        .filter(|a| a.len() == len)
        .ok_or_else(|| fail(path, &format!("expected array of {len} values")))?;
    Ok(a)
}

fn number(v: &Value, path: &str, low: f64, high: f64) -> Result<(), String> {
    if v.as_f64()
        .is_some_and(|x| x.is_finite() && x >= low && x <= high)
    {
        Ok(())
    } else {
        Err(fail(path, "number out of range"))
    }
}

fn point(v: &Value, path: &str) -> Result<(), String> {
    number(v, path, -f64::from(f32::MAX), f64::from(f32::MAX))
}

fn positive(v: &Value, path: &str) -> Result<(), String> {
    number(v, path, 0., f64::from(f32::MAX))
}

fn weight(v: &Value, path: &str) -> Result<(), String> {
    if v.as_u64().is_some_and(|n| (100..=900).contains(&n)) {
        Ok(())
    } else {
        Err(fail(path, "expected integer font weight in 100..=900"))
    }
}

fn colour(v: &Value, path: &str) -> Result<(), String> {
    let valid = v
        .as_str()
        .and_then(|s| s.strip_prefix('#'))
        .is_some_and(|s| matches!(s.len(), 6 | 8) && s.bytes().all(|x| x.is_ascii_hexdigit()));
    if valid {
        Ok(())
    } else {
        Err(fail(path, "expected #RRGGBB or #RRGGBBAA"))
    }
}

fn colour_pair(v: &Value, path: &str) -> Result<(), String> {
    exact(v, path, &["light", "dark"])?;
    for mode in ["light", "dark"] {
        colour(&v[mode], &field(path, mode))?;
    }
    Ok(())
}

fn palette(v: &Value, path: &str) -> Result<(), String> {
    let p = field(path, "color");
    let a = field(path, "accent");
    let av = field(path, "avatar");
    exact(&v["color"], &p, COLORS)?;
    for name in COLORS {
        colour_pair(&v["color"][name], &field(&p, name))?;
    }
    exact(&v["accent"], &a, ACCENT_NAMES)?;
    for name in ACCENT_NAMES {
        let key = field(&a, name);
        let accent = &v["accent"][name];
        exact(accent, &key, &["fill", "text"])?;
        for kind in ["fill", "text"] {
            colour_pair(&accent[kind], &field(&key, kind))?;
        }
    }
    exact(&v["avatar"], &av, &["colors", "me"])?;
    for (i, c) in array(&v["avatar"]["colors"], &field(&av, "colors"), 5)?
        .iter()
        .enumerate()
    {
        colour(c, &format!("{av}.colors.{i}"))?;
    }
    colour(&v["avatar"]["me"], &field(&av, "me"))
}

fn shadow_layer(v: &Value, path: &str) -> Result<(), String> {
    let paints = ["color", "color_token", "accent_alpha"];
    let options: Vec<_> = paints
        .into_iter()
        .filter(|name| v.get(name).is_some())
        .collect();
    if options.len() != 1 {
        return Err(fail(path, "one shadow colour source required"));
    }
    let paint = options[0];
    exact(v, path, &["x", "y", "blur", "spread", paint])?;
    for key in ["x", "y", "spread"] {
        point(&v[key], &field(path, key))?;
    }
    positive(&v["blur"], &field(path, "blur"))?;
    let p = field(path, paint);
    match paint {
        "color" => colour(&v[paint], &p),
        "color_token" if v[paint].as_str().is_some_and(|s| COLORS.contains(&s)) => Ok(()),
        "color_token" => Err(fail(&p, "unknown palette colour")),
        _ => number(&v[paint], &p, 0., 1.),
    }
}

fn shadow_layers(v: &Value, path: &str) -> Result<(), String> {
    for (i, layer) in array(v, path, 2)?.iter().enumerate() {
        shadow_layer(layer, &format!("{path}.{i}"))?;
    }
    Ok(())
}

fn validate(v: &Value) -> Result<(), String> {
    exact(v, "", VERSION_KEYS)?;
    if v["version"].as_u64() != Some(1) {
        return Err(fail("version", "unsupported token version"));
    }
    palette(v, "")?;
    exact(&v["themes"], "themes", THEMES)?;
    for name in THEMES {
        let path = field("themes", name);
        exact(&v["themes"][name], &path, &["color", "accent", "avatar"])?;
        palette(&v["themes"][name], &path)?;
    }
    exact(&v["font"], "font", &["family", "mono", "weights"])?;
    for key in ["family", "mono"] {
        if !v["font"][key]
            .as_str()
            .is_some_and(|s| !s.is_empty() && !s.chars().any(char::is_control))
        {
            return Err(fail(&field("font", key), "expected non-empty font family"));
        }
    }
    for (i, w) in array(&v["font"]["weights"], "font.weights", 4)?
        .iter()
        .enumerate()
    {
        weight(w, &format!("font.weights.{i}"))?;
    }
    exact(&v["type"], "type", TEXT_NAMES)?;
    for name in TEXT_NAMES {
        let p = field("type", name);
        let t = &v["type"][name];
        exact(t, &p, &["size", "weight", "line", "tracking", "tnum"])?;
        for key in ["size", "line"] {
            positive(&t[key], &field(&p, key))?;
        }
        weight(&t["weight"], &field(&p, "weight"))?;
        point(&t["tracking"], &field(&p, "tracking"))?;
        if !t["tnum"].is_boolean() {
            return Err(fail(&field(&p, "tnum"), "expected boolean"));
        }
    }
    for (group, names) in [
        ("space", SPACE_NAMES),
        ("margin", &["factor", "min", "max"][..]),
        ("radius", RADIUS_NAMES),
        ("tween", &["count", "ring"][..]),
        ("icon", ICON_NAMES),
    ] {
        exact(&v[group], group, names)?;
        for name in names {
            positive(&v[group][name], &field(group, name))?;
        }
    }
    exact(&v["shadow"], "shadow", SHADOW_NAMES)?;
    for name in SHADOW_NAMES {
        let p = field("shadow", name);
        let s = &v["shadow"][name];
        match *name {
            "card" => {
                exact(s, &p, &["light", "dark"])?;
                for mode in ["light", "dark"] {
                    shadow_layers(&s[mode], &field(&p, mode))?;
                }
            }
            "menu" | "sheet" | "dialog" | "banner" => shadow_layers(s, &p)?,
            _ => shadow_layer(s, &p)?,
        }
    }
    exact(&v["spring"], "spring", SPRING_NAMES)?;
    for name in SPRING_NAMES {
        let p = field("spring", name);
        let s = &v["spring"][name];
        exact(s, &p, &["duration", "bounce"])?;
        positive(&s["duration"], &field(&p, "duration"))?;
        point(&s["bounce"], &field(&p, "bounce"))?;
    }
    exact(&v["loop"], "loop", &["shimmer", "pulse", "flow"])?;
    for (name, kind, keys) in [
        (
            "shimmer",
            "slide",
            &["period", "kind", "from", "to", "width", "base_alpha"][..],
        ),
        ("pulse", "opacity", &["period", "kind", "low", "high"][..]),
        ("flow", "slide", &["period", "kind", "dash"][..]),
    ] {
        let p = field("loop", name);
        let l = &v["loop"][name];
        exact(l, &p, keys)?;
        if l["kind"].as_str() != Some(kind) {
            return Err(fail(&field(&p, "kind"), "unexpected loop kind"));
        }
        positive(&l["period"], &field(&p, "period"))?;
        for key in ["from", "to", "dash"] {
            if let Some(value) = l.get(key) {
                let k = field(&p, key);
                for (i, x) in array(value, &k, 2)?.iter().enumerate() {
                    point(x, &format!("{k}.{i}"))?;
                }
            }
        }
        if let Some(width) = l.get("width") {
            positive(width, &field(&p, "width"))?;
        }
        for key in ["base_alpha", "low", "high"] {
            if let Some(value) = l.get(key) {
                number(value, &field(&p, key), 0., 1.)?;
            }
        }
    }
    exact(&v["size"], "size", SIZE_NAMES)?;
    for name in SIZE_NAMES {
        let p = field("size", name);
        let s = &v["size"][name];
        let count = match *name {
            "switch" | "ring_large" | "ring_small" => 2,
            "avatar" => 8,
            _ => 0,
        };
        if count == 0 {
            positive(s, &p)?;
        } else {
            for (i, x) in array(s, &p, count)?.iter().enumerate() {
                positive(x, &format!("{p}.{i}"))?;
            }
        }
    }
    Ok(())
}

fn as_str(v: &Value) -> &str {
    v.as_str().expect("validated string")
}
fn fields(v: &Value) -> impl Iterator<Item = (&str, &Value)> {
    v.as_object()
        .expect("validated object")
        .iter()
        .map(|(k, v)| (k.as_str(), v))
}
fn array_values(v: &Value) -> &[Value] {
    v.as_array().expect("validated array")
}
fn f32_literal(v: &Value) -> String {
    let s = v.to_string();
    if s.contains(['.', 'e', 'E']) {
        s
    } else {
        format!("{s}.0")
    }
}

fn rust_array(v: &Value, render: impl Fn(&Value) -> String) -> String {
    format!(
        "[{}]",
        array_values(v)
            .iter()
            .map(render)
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn rust_colour(v: &Value) -> String {
    let s = &as_str(v)[1..];
    let channel = |offset| u8::from_str_radix(&s[offset..offset + 2], 16).expect("validated hex");
    format!(
        "Rgba({}, {}, {}, {})",
        channel(0),
        channel(2),
        channel(4),
        if s.len() == 8 { channel(6) } else { 255 }
    )
}

fn rust_pair(v: &Value, render: impl Fn(&Value) -> String) -> String {
    format!(
        "Pair {{ light: {}, dark: {} }}",
        render(&v["light"]),
        render(&v["dark"])
    )
}

fn rust_shadow(v: &Value) -> String {
    let paint = if let Some(c) = v.get("color") {
        format!("ShadowColor::Color({})", rust_colour(c))
    } else if let Some(t) = v.get("color_token") {
        format!("ShadowColor::Token({:?})", as_str(t))
    } else {
        format!(
            "ShadowColor::AccentAlpha({})",
            f32_literal(&v["accent_alpha"])
        )
    };
    format!(
        "ShadowLayer {{ x: {}, y: {}, blur: {}, spread: {}, color: {paint} }}",
        f32_literal(&v["x"]),
        f32_literal(&v["y"]),
        f32_literal(&v["blur"]),
        f32_literal(&v["spread"])
    )
}

fn struct_type(out: &mut String, name: &str, keys: &[&str], ty: impl Fn(&str) -> &'static str) {
    writeln!(out,"/// {name} design-token group.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct {name} {{").unwrap();
    for key in keys {
        writeln!(out, "    pub {key}: {},", ty(key)).unwrap();
    }
    out.push_str("}\n\n");
}

fn group_const(
    out: &mut String,
    name: &str,
    ty: &str,
    v: &Value,
    render: impl Fn(&str, &Value) -> String,
) {
    writeln!(
        out,
        "/// {name} token values.\npub const {name}: {ty} = {ty} {{"
    )
    .unwrap();
    for (key, value) in fields(v) {
        writeln!(out, "    {key}: {},", render(key, value)).unwrap();
    }
    out.push_str("};\n\n");
}

fn rust(v: &Value) -> String {
    let mut out = String::from(
        "// Generated by cargo xtask tokens; edit tokens.json instead.\nuse super::{Accent, LoopKind, Pair, Rgba, ShadowColor, ShadowLayer, SpringSpec, Text};\n\n",
    );
    struct_type(&mut out, "Font", &["family", "mono", "weights"], |k| {
        if k == "family" || k == "mono" {
            "&'static str"
        } else {
            "[u16; 4]"
        }
    });
    struct_type(&mut out, "Palette", COLORS, |_| "Pair");
    struct_type(&mut out, "Accents", ACCENT_NAMES, |_| "Accent");
    struct_type(&mut out, "Avatar", &["colors", "me"], |k| {
        if k == "colors" { "[Rgba; 5]" } else { "Rgba" }
    });
    struct_type(&mut out, "Typography", TEXT_NAMES, |_| "Text");
    struct_type(&mut out, "Space", SPACE_NAMES, |_| "f32");
    struct_type(&mut out, "Margin", &["factor", "min", "max"], |_| "f32");
    struct_type(&mut out, "Radius", RADIUS_NAMES, |_| "f32");
    struct_type(&mut out, "Shadows", SHADOW_NAMES, |k| match k {
        "card" => "Pair<[ShadowLayer; 2]>",
        "menu" | "sheet" | "dialog" | "banner" => "[ShadowLayer; 2]",
        _ => "ShadowLayer",
    });
    struct_type(&mut out, "Springs", SPRING_NAMES, |_| "SpringSpec");
    struct_type(&mut out, "Tweens", &["count", "ring"], |_| "f32");
    struct_type(&mut out, "Icons", ICON_NAMES, |_| "f32");
    let loop_ty = |key: &str| match key {
        "kind" => "LoopKind",
        "from" | "to" | "dash" => "[f32; 2]",
        _ => "f32",
    };
    struct_type(
        &mut out,
        "Shimmer",
        &["period", "kind", "from", "to", "width", "base_alpha"],
        loop_ty,
    );
    struct_type(
        &mut out,
        "Pulse",
        &["period", "kind", "low", "high"],
        loop_ty,
    );
    struct_type(&mut out, "Flow", &["period", "kind", "dash"], loop_ty);
    struct_type(
        &mut out,
        "Loops",
        &["shimmer", "pulse", "flow"],
        |k| match k {
            "shimmer" => "Shimmer",
            "pulse" => "Pulse",
            _ => "Flow",
        },
    );
    struct_type(&mut out, "Sizes", SIZE_NAMES, |k| match k {
        "switch" | "ring_large" | "ring_small" => "[f32; 2]",
        "avatar" => "[f32; 8]",
        _ => "f32",
    });
    group_const(&mut out, "FONT", "Font", &v["font"], |k, x| {
        if k == "family" || k == "mono" {
            format!("{:?}", as_str(x))
        } else {
            rust_array(x, Value::to_string)
        }
    });
    let named = THEMES
        .iter()
        .map(|name| (format!("{}_", name.to_uppercase()), &v["themes"][name]));
    for (prefix, t) in [(String::new(), v)].into_iter().chain(named) {
        group_const(
            &mut out,
            &format!("{prefix}PALETTE"),
            "Palette",
            &t["color"],
            |_, x| rust_pair(x, rust_colour),
        );
        group_const(
            &mut out,
            &format!("{prefix}ACCENTS"),
            "Accents",
            &t["accent"],
            |_, x| {
                format!(
                    "Accent {{ fill: {}, text: {} }}",
                    rust_pair(&x["fill"], rust_colour),
                    rust_pair(&x["text"], rust_colour)
                )
            },
        );
        group_const(
            &mut out,
            &format!("{prefix}AVATAR"),
            "Avatar",
            &t["avatar"],
            |k, x| {
                if k == "colors" {
                    rust_array(x, rust_colour)
                } else {
                    rust_colour(x)
                }
            },
        );
    }
    group_const(&mut out, "TYPE", "Typography", &v["type"], |_, x| {
        format!(
            "Text {{ size: {}, weight: {}, line: {}, tracking: {}, tnum: {} }}",
            f32_literal(&x["size"]),
            x["weight"],
            f32_literal(&x["line"]),
            f32_literal(&x["tracking"]),
            x["tnum"]
        )
    });
    for (name, ty, group) in [
        ("SPACE", "Space", "space"),
        ("MARGIN", "Margin", "margin"),
        ("RADIUS", "Radius", "radius"),
        ("TWEEN", "Tweens", "tween"),
        ("ICON", "Icons", "icon"),
    ] {
        group_const(&mut out, name, ty, &v[group], |_, x| f32_literal(x));
    }
    group_const(
        &mut out,
        "SHADOW",
        "Shadows",
        &v["shadow"],
        |k, x| match k {
            "card" => rust_pair(x, |layers| rust_array(layers, rust_shadow)),
            "menu" | "sheet" | "dialog" | "banner" => rust_array(x, rust_shadow),
            _ => rust_shadow(x),
        },
    );
    group_const(&mut out, "SPRING", "Springs", &v["spring"], |_, x| {
        format!(
            "SpringSpec {{ duration: {}, bounce: {} }}",
            f32_literal(&x["duration"]),
            f32_literal(&x["bounce"])
        )
    });
    group_const(&mut out, "LOOP", "Loops", &v["loop"], |key, x| {
        let kind = match key {
            "shimmer" => "Shimmer",
            "pulse" => "Pulse",
            _ => "Flow",
        };
        let body = fields(x)
            .map(|(k, v)| {
                format!(
                    "{k}: {}",
                    match k {
                        "kind" =>
                            if as_str(v) == "slide" {
                                "LoopKind::Slide".into()
                            } else {
                                "LoopKind::Opacity".into()
                            },
                        "from" | "to" | "dash" => rust_array(v, f32_literal),
                        _ => f32_literal(v),
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!("{kind} {{ {body} }}")
    });
    group_const(&mut out, "SIZE", "Sizes", &v["size"], |_, x| {
        if x.is_array() {
            rust_array(x, f32_literal)
        } else {
            f32_literal(x)
        }
    });
    out.pop(); // keep exactly one final newline
    out
}

type Props = Vec<(String, String)>;
fn prop(p: &mut Props, key: &str, value: String) {
    p.push((format!("--sl-{}", key.replace('_', "-")), value));
}
fn css_value(v: &Value, unit: &str) -> String {
    if let Some(a) = v.as_array() {
        return a
            .iter()
            .map(|x| css_value(x, unit))
            .collect::<Vec<_>>()
            .join(" ");
    }
    if let Some(s) = v.as_str() {
        return s.into();
    }
    format!("{v}{unit}")
}
fn css_shadow(v: &Value) -> String {
    if let Some(a) = v.as_array() {
        return a.iter().map(css_shadow).collect::<Vec<_>>().join(", ");
    }
    let paint = if let Some(c) = v.get("color") {
        as_str(c).into()
    } else if let Some(t) = v.get("color_token") {
        format!("var(--sl-color-{})", as_str(t).replace('_', "-"))
    } else {
        format!(
            "color-mix(in srgb, var(--sl-accent-fill) {}%, transparent)",
            v["accent_alpha"].as_f64().unwrap() * 100.
        )
    };
    format!(
        "{}px {}px {}px {}px {paint}",
        v["x"], v["y"], v["blur"], v["spread"]
    )
}

fn common_css(v: &Value) -> Props {
    let mut p = Vec::new();
    prop(&mut p, "font-family", v["font"]["family"].to_string());
    prop(&mut p, "font-mono", v["font"]["mono"].to_string());
    prop(&mut p, "font-weights", css_value(&v["font"]["weights"], ""));
    for group in ["space", "margin", "radius", "size", "tween", "icon"] {
        for (k, x) in fields(&v[group]) {
            let unit = match (group, k) {
                ("margin", "factor") => "",
                ("tween", _) => "s",
                _ => "px",
            };
            prop(&mut p, &format!("{group}-{k}"), css_value(x, unit));
        }
    }
    for group in ["type", "spring", "loop"] {
        for (k, x) in fields(&v[group]) {
            for (sub, y) in fields(x) {
                let unit = match sub {
                    "size" | "line" | "tracking" | "width" | "dash" => "px",
                    "duration" | "period" => "s",
                    _ => "",
                };
                prop(&mut p, &format!("{group}-{k}-{sub}"), css_value(y, unit));
            }
        }
    }
    for (k, x) in fields(&v["shadow"]) {
        if k != "card" {
            prop(&mut p, &format!("shadow-{k}"), css_shadow(x));
        }
    }
    p
}

fn css_block(out: &mut String, selector: &str, p: &Props, indent: &str) {
    writeln!(out, "{indent}{selector} {{").unwrap();
    for (key, value) in p {
        writeln!(out, "{indent}  {key}: {value};").unwrap();
    }
    writeln!(out, "{indent}}}").unwrap();
}

fn css_mode(out: &mut String, v: &Value, selector: &str, mode: &str, indent: &str, common: bool) {
    let named = THEMES.iter().map(|name| (Some(*name), &v["themes"][name]));
    for (name, t) in [(None, v)].into_iter().chain(named) {
        let sel = match name {
            Some(name) => format!("{selector}[data-palette=\"{}\"]", name.replace('_', "-")),
            None => selector.to_owned(),
        };
        let mut p = if common && name.is_none() {
            common_css(v)
        } else {
            Vec::new()
        };
        for (k, x) in fields(&t["color"]) {
            prop(&mut p, &format!("color-{k}"), as_str(&x[mode]).into());
        }
        for (k, x) in fields(&t["accent"]) {
            for kind in ["fill", "text"] {
                prop(
                    &mut p,
                    &format!("accent-{k}-{kind}"),
                    as_str(&x[kind][mode]).into(),
                );
            }
        }
        for (i, c) in array_values(&t["avatar"]["colors"]).iter().enumerate() {
            prop(&mut p, &format!("avatar-colors-{i}"), as_str(c).into());
        }
        prop(&mut p, "avatar-me", as_str(&t["avatar"]["me"]).into());
        prop(
            &mut p,
            "shadow-card",
            css_shadow(&v["shadow"]["card"][mode]),
        );
        for kind in ["fill", "text"] {
            prop(
                &mut p,
                &format!("accent-{kind}"),
                as_str(&t["accent"]["blue"][kind][mode]).into(),
            );
        }
        css_block(out, &sel, &p, indent);
        for accent in ACCENT_NAMES {
            let mut p = Vec::new();
            for kind in ["fill", "text"] {
                prop(
                    &mut p,
                    &format!("accent-{kind}"),
                    as_str(&t["accent"][accent][kind][mode]).into(),
                );
            }
            css_block(
                out,
                &format!("{sel}[data-accent=\"{}\"]", accent.replace('_', "-")),
                &p,
                indent,
            );
        }
    }
}
fn css(v: &Value) -> String {
    let mut out =
        String::from("/* Generated by cargo xtask tokens; edit tokens.json instead. */\n");
    css_mode(&mut out, v, ":root", "light", "", true);
    out.push_str("@media (prefers-color-scheme: dark) {\n");
    css_mode(
        &mut out,
        v,
        ":root:not([data-theme=\"light\"])",
        "dark",
        "  ",
        false,
    );
    out.push_str("}\n");
    css_mode(&mut out, v, ":root[data-theme=\"dark\"]", "dark", "", false);
    out
}

// serde_json::Value alone silently keeps the last occurrence of each object
// key. Keep the same JSON representation, but reject ambiguous source data.
struct UniqueValue(String);

impl<'de> DeserializeSeed<'de> for UniqueValue {
    type Value = Value;

    fn deserialize<D: serde::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for UniqueValue {
    type Value = Value;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a JSON value with unique object keys")
    }

    fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Value, E> {
        serde_json::Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom(fail(&self.0, "invalid number")))
    }

    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Value, E> {
        Ok(Value::String(value))
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut sequence: S) -> Result<Value, S::Error> {
        let mut values = Vec::new();
        while let Some(value) =
            sequence.next_element_seed(UniqueValue(field(&self.0, &values.len().to_string())))?
        {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Value, M::Error> {
        let mut entries = serde_json::Map::new();
        while let Some(key) = map.next_key::<String>()? {
            let path = field(&self.0, &key);
            if entries.contains_key(&key) {
                return Err(M::Error::custom(fail(&path, "duplicate key")));
            }
            entries.insert(key, map.next_value_seed(UniqueValue(path))?);
        }
        Ok(Value::Object(entries))
    }
}

fn parse_unique(json: &str) -> Result<Value, serde_json::Error> {
    let mut deserializer = serde_json::Deserializer::from_str(json);
    let data = UniqueValue(String::new()).deserialize(&mut deserializer)?;
    deserializer.end()?;
    Ok(data)
}

fn generate(json: &str, target: Target) -> Result<String, String> {
    let data = parse_unique(json).map_err(|e| format!("tokens.json: {e}"))?;
    validate(&data)?;
    Ok(match target {
        Target::Rust => rust(&data),
        Target::Css => css(&data),
        Target::Ts => format!(
            "export const tokens = {} as const;\nexport type Tokens = typeof tokens;\n",
            serde_json::to_string_pretty(&data).expect("validated JSON")
        ),
    })
}

pub(super) fn command(root: &Path) -> Result<(), String> {
    let dir = root.join("crates/sync_labs_ui_tokens");
    let json = std::fs::read_to_string(dir.join("tokens.json"))
        .map_err(|e| format!("tokens.json: {e}"))?;
    // Validate and render all targets before changing the generated files.
    let outputs = [
        ("src/generated.rs", generate(&json, Target::Rust)?),
        ("web/tokens.css", generate(&json, Target::Css)?),
        ("web/tokens.ts", generate(&json, Target::Ts)?),
    ];
    std::fs::create_dir_all(dir.join("web")).map_err(|e| format!("web: {e}"))?;
    for (file, contents) in outputs {
        std::fs::write(dir.join(file), contents).map_err(|e| format!("{file}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::collections::BTreeMap;

    fn input() -> String {
        std::fs::read_to_string(
            crate::workspace_root()
                .unwrap()
                .join("crates/sync_labs_ui_tokens/tokens.json"),
        )
        .unwrap()
    }

    #[test]
    fn generated_tokens_are_current() {
        let source = input();
        let root = crate::workspace_root()
            .unwrap()
            .join("crates/sync_labs_ui_tokens");
        for (target, file) in [
            (Target::Rust, "src/generated.rs"),
            (Target::Css, "web/tokens.css"),
            (Target::Ts, "web/tokens.ts"),
        ] {
            let generated = generate(&source, target).unwrap();
            assert_eq!(
                generated.as_bytes(),
                std::fs::read(root.join(file)).unwrap(),
                "{file} stale"
            );
        }
    }

    #[test]
    fn generator_rejects_malformed_tokens() {
        let original: Value = serde_json::from_str(&input()).unwrap();
        type Edit = (&'static str, fn(&mut Value));
        let edits: &[Edit] = &[
            ("color.page.extra", |v| {
                v["color"]["page"]["extra"] = json!(true)
            }),
            ("color.page.dark", |v| {
                v["color"]["page"]["dark"] = json!("#12345")
            }),
            ("color.page.dark", |v| {
                v["color"]["page"].as_object_mut().unwrap().remove("dark");
            }),
            ("type.body.weight", |v| {
                v["type"]["body"]["weight"] = json!(950)
            }),
            ("type.body.weight", |v| {
                v["type"]["body"]["weight"] = json!(450.5)
            }),
            ("themes", |v| {
                v.as_object_mut().unwrap().remove("themes");
            }),
            ("themes.sync_labs", |v| {
                v["themes"].as_object_mut().unwrap().remove("sync_labs");
            }),
            ("themes.standard_high_contrast", |v| {
                v["themes"]
                    .as_object_mut()
                    .unwrap()
                    .remove("standard_high_contrast");
            }),
            ("themes.sync_labs_high_contrast.color.text.dark", |v| {
                v["themes"]["sync_labs_high_contrast"]["color"]["text"]
                    .as_object_mut()
                    .unwrap()
                    .remove("dark");
            }),
            ("accent.sync_labs", |v| {
                v["accent"].as_object_mut().unwrap().remove("sync_labs");
            }),
            ("themes.sync_labs.accent.forest", |v| {
                v["themes"]["sync_labs"]["accent"]
                    .as_object_mut()
                    .unwrap()
                    .remove("forest");
            }),
            ("shadow.lift.color", |v| {
                v["shadow"]["lift"]["color"] = json!("red")
            }),
            ("shadow.accent_button.accent_alpha", |v| {
                v["shadow"]["accent_button"]["accent_alpha"] = json!(1.2)
            }),
            ("avatar.colors", |v| v["avatar"]["colors"] = json!([])),
        ];
        for (path, edit) in edits {
            let mut bad = original.clone();
            edit(&mut bad);
            for target in [Target::Rust, Target::Css, Target::Ts] {
                let err = generate(&bad.to_string(), target).unwrap_err();
                assert!(err.contains(path), "expected {path}, got {err}");
            }
        }
    }

    #[test]
    fn generator_rejects_duplicate_keys_at_any_depth() {
        let source = input();
        // Anchor needles to keys so theme value changes do not shift the target.
        for (needle, replacement, path) in [
            (
                "\"version\": 1,",
                "\"version\": 999, \"version\": 1,",
                "version",
            ),
            (
                "\"version\": 1,",
                "\"version\": 1, \"version\": 999,",
                "version",
            ),
            (
                "\"light\": ",
                "\"light\": \"#000000\", \"light\": ",
                "color.page.light",
            ),
            ("\"x\": ", "\"x\": 7, \"x\": ", "shadow.card.light.0.x"),
        ] {
            let bad = source.replacen(needle, replacement, 1);
            assert_ne!(bad, source, "{path}: test input must contain duplicate");
            for target in [Target::Rust, Target::Css, Target::Ts] {
                let error = generate(&bad, target).unwrap_err();
                assert!(
                    error.contains(path) && error.contains("duplicate"),
                    "{path}: expected duplicate-key diagnostic, got {error}"
                );
            }
        }
    }

    type Blocks<'a> = BTreeMap<(bool, &'a str), BTreeMap<&'a str, &'a str>>;

    fn parse_blocks(css: &str) -> Option<Blocks<'_>> {
        let mut blocks = Blocks::new();
        let mut media = false;
        let mut current: Option<(bool, &str)> = None;
        for raw in css.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("/*") {
                continue;
            }
            if line == "@media (prefers-color-scheme: dark) {" {
                if media || current.is_some() {
                    return None;
                }
                media = true;
            } else if let Some(selector) = line.strip_suffix(" {") {
                if current.is_some() || blocks.insert((media, selector), BTreeMap::new()).is_some()
                {
                    return None;
                }
                current = Some((media, selector));
            } else if line == "}" {
                if current.take().is_none() {
                    if !media {
                        return None;
                    }
                    media = false;
                }
            } else {
                let (name, val) = line.strip_suffix(';')?.split_once(": ")?;
                if blocks.get_mut(&current?)?.insert(name, val).is_some() {
                    return None;
                }
            }
        }
        if current.is_some() || media {
            return None;
        }
        Some(blocks)
    }

    fn covers_css(css: &str, data: &Value) -> bool {
        let Some(blocks) = parse_blocks(css) else {
            return false;
        };
        let accents = ["blue", "indigo", "ember", "forest", "sync_labs"];
        let get = |media, selector: &str, key: &str| {
            blocks
                .get(&(media, selector))
                .and_then(|b| b.get(key).copied())
        };
        let mut combos = 0;
        for palette in PALETTES {
            let theme = palette.map_or(data, |p| &data["themes"][p]);
            for (media, mode, m) in [
                (false, "", "light"),
                (true, ":not([data-theme=\"light\"])", "dark"),
                (false, "[data-theme=\"dark\"]", "dark"),
            ] {
                let base = format!(":root{mode}{}", palette_attr(palette));
                for (key, pair) in theme["color"].as_object().unwrap() {
                    let prop = format!("--sl-color-{}", key.replace('_', "-"));
                    if get(media, &base, &prop) != pair[m].as_str() {
                        return false;
                    }
                }
                for (key, value) in theme["avatar"]["colors"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .enumerate()
                {
                    if get(media, &base, &format!("--sl-avatar-colors-{key}")) != value.as_str() {
                        return false;
                    }
                }
                if get(media, &base, "--sl-avatar-me") != theme["avatar"]["me"].as_str() {
                    return false;
                }
                for a in accents {
                    let key = a.replace('_', "-");
                    let selector = format!("{base}[data-accent=\"{key}\"]");
                    for kind in ["fill", "text"] {
                        let expect = theme["accent"][a][kind][m].as_str();
                        if get(media, &base, &format!("--sl-accent-{key}-{kind}")) != expect
                            || get(media, &selector, &format!("--sl-accent-{kind}")) != expect
                        {
                            return false;
                        }
                        if a == "blue"
                            && get(media, &base, &format!("--sl-accent-{kind}")) != expect
                        {
                            return false;
                        }
                    }
                    combos += 1;
                }
                if get(media, &base, "--sl-shadow-card").is_none() {
                    return false;
                }
            }
        }
        let root = |name: &str| get(false, ":root", name);
        if root("--sl-font-family") != Some(data["font"]["family"].to_string().as_str())
            || root("--sl-font-mono") != Some(data["font"]["mono"].to_string().as_str())
            || root("--sl-font-weights")
                != Some(expected_css_value(&data["font"]["weights"], "").as_str())
        {
            return false;
        }
        for group in ["space", "margin", "radius", "size", "tween", "icon"] {
            for (key, value) in data[group].as_object().unwrap() {
                let unit = match (group, key.as_str()) {
                    ("margin", "factor") => "",
                    ("tween", _) => "s",
                    _ => "px",
                };
                if root(&format!("--sl-{group}-{}", key.replace('_', "-")))
                    != Some(expected_css_value(value, unit).as_str())
                {
                    return false;
                }
            }
        }
        for group in ["type", "spring", "loop"] {
            for (key, fields) in data[group].as_object().unwrap() {
                for (sub, value) in fields.as_object().unwrap() {
                    let unit = match sub.as_str() {
                        "size" | "line" | "tracking" | "width" | "dash" => "px",
                        "duration" | "period" => "s",
                        _ => "",
                    };
                    if root(&format!(
                        "--sl-{group}-{}-{}",
                        key.replace('_', "-"),
                        sub.replace('_', "-")
                    )) != Some(expected_css_value(value, unit).as_str())
                    {
                        return false;
                    }
                }
            }
        }
        for (key, value) in data["shadow"].as_object().unwrap() {
            let value = if key == "card" {
                &value["light"]
            } else {
                value
            };
            if root(&format!("--sl-shadow-{}", key.replace('_', "-")))
                != Some(expected_shadow(value).as_str())
            {
                return false;
            }
        }
        combos == 15 * PALETTES.len() && cascade_covers(css, &blocks, data)
    }

    // The default palette (no attribute) and each named one, transcribed independently.
    const PALETTES: [Option<&str>; 4] = [
        None,
        Some("sync_labs"),
        Some("standard_high_contrast"),
        Some("sync_labs_high_contrast"),
    ];

    fn palette_attr(palette: Option<&str>) -> String {
        palette.map_or(String::new(), |p| {
            format!("[data-palette=\"{}\"]", p.replace('_', "-"))
        })
    }

    // Independent transcription of the CSS contract, not a call to the renderer.
    fn expected_css_value(value: &Value, unit: &str) -> String {
        match value {
            Value::Array(values) => values
                .iter()
                .map(|x| format!("{x}{unit}"))
                .collect::<Vec<_>>()
                .join(" "),
            Value::String(text) => text.clone(),
            _ => format!("{value}{unit}"),
        }
    }

    fn expected_shadow(value: &Value) -> String {
        let layers = match value {
            Value::Array(values) => values.as_slice(),
            layer => std::slice::from_ref(layer),
        };
        layers
            .iter()
            .map(|layer| {
                let color = match (
                    layer.get("color"),
                    layer.get("color_token"),
                    layer.get("accent_alpha"),
                ) {
                    (Some(fixed), None, None) => fixed.as_str().unwrap().to_owned(),
                    (None, Some(role), None) => format!(
                        "var(--sl-color-{})",
                        role.as_str().unwrap().replace('_', "-")
                    ),
                    (None, None, Some(alpha)) => format!(
                        "color-mix(in srgb, var(--sl-accent-fill) {}%, transparent)",
                        alpha.as_f64().unwrap() * 100.
                    ),
                    _ => panic!("invalid approved shadow"),
                };
                ["x", "y", "blur", "spread"]
                    .iter()
                    .map(|key| format!("{}px", layer[*key]))
                    .chain([color])
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    // Evaluate the generated root selectors with CSS precedence: matching media,
    // attribute predicates, specificity, then source order. This catches blocks
    // with correct individual values but an incorrect effective cascade.
    fn cascade_covers(css: &str, blocks: &Blocks<'_>, data: &Value) -> bool {
        for palette in PALETTES {
            let theme = palette.map_or(data, |p| &data["themes"][p]);
            for (explicit, system_dark, mode) in [
                (None, false, "light"),
                (None, true, "dark"),
                (Some("light"), true, "light"),
                (Some("dark"), false, "dark"),
                (Some("dark"), true, "dark"),
            ] {
                for selected in [
                    None,
                    Some("blue"),
                    Some("indigo"),
                    Some("ember"),
                    Some("forest"),
                    Some("sync-labs"),
                ] {
                    let mut effective = BTreeMap::<&str, (usize, usize, &str)>::new();
                    for (&(media, selector), declarations) in blocks {
                        // A palette block applies only to its own palette.
                        let other_palette = selector.contains("[data-palette=")
                            && (palette.is_none() || !selector.contains(&palette_attr(palette)));
                        if (media && !system_dark)
                            || other_palette
                            || (selector.contains("[data-theme=\"dark\"]")
                                && explicit != Some("dark"))
                            || (selector.contains(":not([data-theme=\"light\"])")
                                && explicit == Some("light"))
                        {
                            continue;
                        }
                        if let Some((_, rest)) = selector.split_once("[data-accent=\"") {
                            let actual = rest.split_once("\"]").unwrap().0;
                            if selected != Some(actual) {
                                continue;
                            }
                        }
                        let rank = (
                            selector.matches('[').count(),
                            css.find(&format!("{selector} {{")).unwrap(),
                        );
                        for (&key, &value) in declarations {
                            if effective.get(key).is_none_or(|(specificity, order, _)| {
                                rank >= (*specificity, *order)
                            }) {
                                effective.insert(key, (rank.0, rank.1, value));
                            }
                        }
                    }
                    let get = |key: &str| effective.get(key).map(|(_, _, v)| *v);
                    for (key, pair) in theme["color"].as_object().unwrap() {
                        if get(&format!("--sl-color-{}", key.replace('_', "-")))
                            != pair[mode].as_str()
                        {
                            return false;
                        }
                    }
                    let accent = selected.unwrap_or("blue").replace('-', "_");
                    for kind in ["fill", "text"] {
                        if get(&format!("--sl-accent-{kind}"))
                            != theme["accent"][&accent][kind][mode].as_str()
                        {
                            return false;
                        }
                    }
                    if get("--sl-shadow-card")
                        != Some(expected_shadow(&data["shadow"]["card"][mode]).as_str())
                    {
                        return false;
                    }
                }
            }
        }
        true
    }

    #[test]
    fn css_and_ts_cover_every_token() {
        let source = input();
        let data: Value = serde_json::from_str(&source).unwrap();
        let css = generate(&source, Target::Css).unwrap();
        assert!(covers_css(&css, &data));
        for (before, after) in [
            (
                ":root[data-theme=\"dark\"][data-accent=\"indigo\"] {",
                ":root[data-theme=\"dark\"][data-accent=\"missing\"] {",
            ),
            (
                ":root[data-accent=\"sync-labs\"] {",
                ":root[data-accent=\"missing\"] {",
            ),
            (
                ":root[data-palette=\"sync-labs\"] {",
                ":root[data-palette=\"missing\"] {",
            ),
            (
                ":root[data-theme=\"dark\"][data-palette=\"sync-labs-high-contrast\"] {",
                ":root[data-theme=\"dark\"][data-palette=\"missing\"] {",
            ),
        ] {
            let broken = css.replacen(before, after, 1);
            assert_ne!(css, broken);
            assert!(
                !covers_css(&broken, &data),
                "missing variant must be caught"
            );
        }
        let ts = generate(&source, Target::Ts).unwrap();
        let encoded = ts
            .strip_prefix("export const tokens = ")
            .unwrap()
            .strip_suffix(" as const;\nexport type Tokens = typeof tokens;\n")
            .unwrap();
        assert_eq!(serde_json::from_str::<Value>(encoded).unwrap(), data);
    }
}
