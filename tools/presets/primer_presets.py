"""Generate the appearance presets from the official Primer primitives package (MIT).

Usage (from the workspace root):
    npm pack @primer/primitives@<version>
    python -I tools/presets/primer_presets.py primer-primitives-<version>.tgz

The script reads the npm tarball without extracting it, maps Primer's functional colour tokens of the
14 themes onto the library's semantic roles (crates/sync_labs_ui_tokens/tokens.json `color`), and writes
crates/sync_labs_ui_tokens/src/presets.rs. Nothing is fetched at run time; regenerate to update.
"""

import hashlib
import json
import pathlib
import sys
import tarfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "crates/sync_labs_ui_tokens/src/presets.rs"
TOKENS = ROOT / "crates/sync_labs_ui_tokens/tokens.json"
THEMES = "package/dist/docs/functional/themes/"

# Library role -> Primer functional token. Primer has no translucent glass or bar: they stay opaque,
# which is also the colour the C6 rule asks for when transparency is off.
ROLES = {
    "page": "bgColor-default",
    "side": "bgColor-default",
    "tile": "bgColor-muted",
    "card": "bgColor-default",
    "menu": "overlay-bgColor",
    "glass": "overlay-bgColor",
    "sep": "borderColor-default",
    "fill": "control-bgColor-rest",
    "text": "fgColor-default",
    "text2": "fgColor-muted",
    "green_text": "fgColor-success",
    "red_text": "fgColor-danger",
    "toast_bg": "bgColor-inverse",
    "toast_fg": "fgColor-onInverse",
    "toast_link": None,  # Primer has no link-on-inverse token; see toast_link() below.
    "live": "bgColor-success-emphasis",
    "orange": "bgColor-attention-emphasis",
    "red": "bgColor-danger-emphasis",
    "purple": "bgColor-done-emphasis",
    "gray": "bgColor-neutral-emphasis",
    "switch_off": "controlTrack-fgColor-rest",
    "on_accent": "fgColor-onEmphasis",
    "on_status": "fgColor-onEmphasis",
    "sheet": "overlay-bgColor",
    "bar": "bgColor-muted",
    "fill2": "control-bgColor-hover",
    "selected": "bgColor-accent-muted",
    "thumb": "controlKnob-bgColor-rest",
    "scrim": "overlay-backdrop-bgColor",
    "scrim_dialog": "overlay-backdrop-bgColor",
}
ACCENT = {"fill": "bgColor-accent-emphasis", "text": "fgColor-accent"}
AVATAR = [
    "bgColor-accent-emphasis",
    "bgColor-done-emphasis",
    "bgColor-severe-emphasis",
    "bgColor-success-emphasis",
    "bgColor-sponsors-emphasis",
]
AVATAR_ME = "bgColor-neutral-emphasis"

# Preset (Rust constant suffix) -> (light theme, dark theme). Dimmed has no light form in Primer: its
# light member repeats the matching light theme so every preset resolves in both modes.
PRESETS = [
    ("DEFAULT", "light", "dark"),
    ("HIGH_CONTRAST", "light-high-contrast", "dark-high-contrast"),
    ("PROTAN_DEUTAN", "light-colorblind", "dark-colorblind"),
    ("PROTAN_DEUTAN_HIGH_CONTRAST", "light-colorblind-high-contrast", "dark-colorblind-high-contrast"),
    ("TRITAN", "light-tritanopia", "dark-tritanopia"),
    ("TRITAN_HIGH_CONTRAST", "light-tritanopia-high-contrast", "dark-tritanopia-high-contrast"),
    ("DIMMED", "light", "dark-dimmed"),
    ("DIMMED_HIGH_CONTRAST", "light-high-contrast", "dark-dimmed-high-contrast"),
]


def rgba(value):
    v = value.lstrip("#")
    if len(v) == 6:
        v += "ff"
    if len(v) != 8 or any(c not in "0123456789abcdefABCDEF" for c in v):
        raise SystemExit(f"unexpected colour {value!r}")
    r, g, b, a = (int(v[i : i + 2], 16) for i in range(0, 8, 2))
    return f"Rgba({r}, {g}, {b}, {a})"


def counterpart(theme):
    """The same family in the other mode; Dimmed's light counterpart is the plain light theme."""
    other = theme.replace("light", "DARK").replace("dark", "light").replace("DARK", "dark")
    return other.replace("light-dimmed", "light")


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    tgz = pathlib.Path(sys.argv[1])
    digest = hashlib.sha256(tgz.read_bytes()).hexdigest()
    themes = {}
    with tarfile.open(tgz, "r:gz") as tar:
        meta = json.load(tar.extractfile("package/package.json"))
        if meta.get("name") != "@primer/primitives" or meta.get("license") != "MIT":
            raise SystemExit(f"not the MIT @primer/primitives package: {meta.get('name')} {meta.get('license')}")
        for _, light, dark in PRESETS:
            for name in (light, dark):
                if name not in themes:
                    data = json.load(tar.extractfile(f"{THEMES}{name}.json"))
                    themes[name] = {k: v["value"] for k, v in data.items() if isinstance(v.get("value"), str)}
    roles = list(json.loads(TOKENS.read_text(encoding="utf-8"))["color"])
    if set(roles) != set(ROLES):
        raise SystemExit(f"role map out of date: {sorted(set(roles) ^ set(ROLES))}")

    def token(theme, name):
        if name not in themes[theme]:
            raise SystemExit(f"{theme}: missing {name}")
        return rgba(themes[theme][name])

    def toast_link(theme):
        # The inverse surface is the other mode's page, so its link is the other mode's accent text,
        # taken from its high-contrast form so it clears 4.5:1 on every inverse surface.
        other = counterpart(theme)
        if not other.endswith("high-contrast"):
            other += "-high-contrast"
        return token(other, "fgColor-accent")

    def pair(light, dark, f):
        return f"Pair {{ light: {f(light)}, dark: {f(dark)} }}"

    version = meta["version"]
    lines = [
        f"// Generated by tools/presets/primer_presets.py from @primer/primitives {version}",
        f"// (npm tarball SHA-256 {digest}). Edit the script, not this file.",
        "// Colour values: Copyright (c) 2018 GitHub Inc., MIT License (see THIRD_PARTY.md).",
        "use super::{Accent, Avatar, Pair, Palette, PresetTokens, Rgba};",
        "",
        "/// Version of the Primer primitives package the presets were generated from.",
        f'pub const PRESET_SOURCE_VERSION: &str = "{version}";',
        "",
        "/// Preset data in `theme::Preset::ALL` order.",
        "pub const PRESETS: [PresetTokens; 8] = [",
    ]
    for label, light, dark in PRESETS:
        lines.append(f"    // {label}: {light} / {dark}")
        lines.append("    PresetTokens {")
        lines.append("        palette: Palette {")
        for role in roles:
            if role == "toast_link":
                lines.append(f"            {role}: {pair(light, dark, toast_link)},")
            else:
                lines.append(f"            {role}: {pair(light, dark, lambda t: token(t, ROLES[role]))},")
        lines.append("        },")
        lines.append("        accent: Accent {")
        for k, v in ACCENT.items():
            lines.append(f"            {k}: {pair(light, dark, lambda t: token(t, v))},")
        lines.append("        },")
        lines.append("        avatar: Pair {")
        for mode, theme in (("light", light), ("dark", dark)):
            colors = ", ".join(token(theme, n) for n in AVATAR)
            lines.append(f"            {mode}: Avatar {{ colors: [{colors}], me: {token(theme, AVATAR_ME)} }},")
        lines.append("        },")
        lines.append("    },")
    lines.append("];")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {OUT.relative_to(ROOT)} from @primer/primitives {version} ({digest})")


if __name__ == "__main__":
    main()
