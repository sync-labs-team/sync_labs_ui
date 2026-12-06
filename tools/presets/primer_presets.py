"""Generate the appearance presets from the official Primer primitives package (MIT).

Usage (from the workspace root):
    npm pack @primer/primitives@<version>
    python -I tools/presets/primer_presets.py primer-primitives-<version>.tgz

The script reads the npm tarball without extracting it, maps Primer's functional colour tokens of the
14 themes onto the library's semantic roles (crates/sync_labs_ui_tokens/tokens.json `color`), and writes
crates/sync_labs_ui_tokens/src/presets.rs. Nothing is fetched at run time; regenerate to update.

Where a mapped Primer token falls below the library's contrast criterion, SWAPS picks another token
of the same theme file (see the comment above SWAPS); the generator measures both and refuses a swap
that is not needed or not enough.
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

# Swaps, decided by Kayo on 06/12/2026: a mapped token below the library's criterion (the one in
# crates/sync_labs_ui_tokens/src/tests.rs, unchanged) is replaced by another token of the SAME theme
# file of the same package. Rule for the pick: among the theme's tokens that pass every pair the
# role takes part in, keeping the counterpart token when some candidate allows it, the closest one
# to the original in CIEDE2000 (least visible change); syntax-highlighting, terminal (ansi),
# contribution-graph, avatar-stack and disabled-state tokens are left out of the pool.
# - Dark high contrast (HC, protan-deutan HC, tritan HC): the emphasis fills sit at ~2.73:1 on the
#   near-black page; the `display-*-scale-4` steps (or control-danger-bgColor-active) clear 3:1 and
#   keep white labels above 5.5:1.
# - Dimmed and Dimmed HC: no token of these themes clears 3:1 on the page and still carries the
#   light fgColor-onEmphasis label at 4.5:1, so the fills move to brighter steps and the labels
#   (on_accent, on_status) to the theme's fgColor-onInverse; Dimmed's muted, accent and danger
#   texts move to the nearest steps that clear 4.5:1 on every surface.
# Theme file -> {role: token}; "accent.fill" and "accent.text" name the accent pair.
SWAPS = {
    "dark-high-contrast": {
        "accent.fill": "display-blue-scale-4",
        "live": "display-green-scale-4",
        "orange": "display-yellow-scale-4",
        "red": "control-danger-bgColor-active",
        "purple": "display-purple-scale-4",
        "gray": "display-gray-scale-4",
    },
    "dark-colorblind-high-contrast": {
        "accent.fill": "display-blue-scale-4",
        "live": "display-blue-scale-4",
        "orange": "display-yellow-scale-4",
        "red": "display-orange-scale-4",
        "purple": "display-purple-scale-4",
        "gray": "display-gray-scale-4",
    },
    "dark-tritanopia-high-contrast": {
        "accent.fill": "display-blue-scale-4",
        "live": "display-blue-scale-4",
        "orange": "display-yellow-scale-4",
        "red": "control-danger-bgColor-active",
        "purple": "display-purple-scale-4",
        "gray": "display-gray-scale-4",
    },
    "dark-dimmed": {
        "text2": "display-gray-fgColor",
        "accent.text": "button-outline-fgColor-hover",
        "red_text": "control-danger-fgColor-hover",
        "accent.fill": "control-checked-bgColor-hover",
        "live": "button-primary-bgColor-hover",
        "orange": "display-yellow-scale-5",
        "red": "display-red-scale-5",
        "purple": "display-purple-scale-5",
        "gray": "display-gray-scale-5",
        "on_accent": "fgColor-onInverse",
        "on_status": "fgColor-onInverse",
    },
    "dark-dimmed-high-contrast": {
        "accent.fill": "control-checked-bgColor-active",
        "live": "display-green-scale-5",
        "orange": "display-yellow-scale-5",
        "red": "display-red-scale-5",
        "purple": "display-purple-scale-5",
        "gray": "display-gray-scale-5",
        "on_accent": "fgColor-onInverse",
        "on_status": "fgColor-onInverse",
    },
}

# The library's criterion for the swappable roles: (surfaces, minimum ratio).
FILLS = ("page", "side", "card")
CRITERION = {
    "text2": (("page", "side", "tile", "card", "menu"), 4.5),
    "accent.text": (("page", "card", "side", "menu"), 4.5),
    "red_text": (("page",), 4.5),
    "accent.fill": (FILLS, 3.0),
    **{s: (FILLS, 3.0) for s in ("live", "orange", "red", "purple", "gray")},
    "on_accent": (("accent.fill",), 4.5),
    "on_status": (("live", "orange", "red", "purple", "gray"), 4.5),
}


def channels(value):
    v = value.lstrip("#")
    return tuple(int(v[i : i + 2], 16) for i in range(0, len(v), 2)) + ((255,) if len(v) == 6 else ())


def contrast(fg, bg):
    """Same formula as tests.rs: a translucent background composites on white first."""

    def over(f, b):
        a = f[3] / 255
        return tuple(round(f[i] * a + b[i] * (1 - a)) for i in range(3)) + (255,)

    def lum(c):
        lin = [(v / 255 / 12.92) if v / 255 <= 0.04045 else ((v / 255 + 0.055) / 1.055) ** 2.4 for v in c[:3]]
        return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]

    f, b = channels(fg), channels(bg)
    if b[3] != 255:
        b = over(b, (255, 255, 255, 255))
    x, y = lum(over(f, b)), lum(b)
    return (max(x, y) + 0.05) / (min(x, y) + 0.05)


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

    def hexval(theme, name):
        if name not in themes[theme]:
            raise SystemExit(f"{theme}: missing {name}")
        return themes[theme][name]

    def token(theme, name):
        return rgba(hexval(theme, name))

    def source(role):
        return ACCENT[role[7:]] if role.startswith("accent.") else ROLES[role]

    def mapped(theme, role):
        """The token a role uses in a theme: the swap if there is one, else the mapping."""
        return SWAPS.get(theme, {}).get(role, source(role))

    # Measure every swap against the swapped surfaces: it must be needed and it must be enough.
    swap_notes = []
    for theme, swaps in SWAPS.items():
        for role, new in swaps.items():
            surfaces, minimum = CRITERION[role]
            old = source(role)

            def worst(name):
                return min(contrast(hexval(theme, name), hexval(theme, mapped(theme, b))) for b in surfaces)

            before, after = worst(old), worst(new)
            if not before < minimum <= after:
                raise SystemExit(f"{theme} {role}: {old} {before:.2f} -> {new} {after:.2f} (min {minimum})")
            # Ratios truncated to two decimals, so 4.4977 reads 4.49 and never looks like a pass.
            before, after = (int(x * 100) / 100 for x in (before, after))
            swap_notes.append(
                f"//   {theme} {role}: {old} {hexval(theme, old)} {before:.2f}:1"
                f" -> {new} {hexval(theme, new)} {after:.2f}:1 (min {minimum:g})"
            )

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
        "// Tokens swapped because the mapped one is below the library's criterion (worst pair, before ->",
        "// after; see SWAPS in the script):",
        *swap_notes,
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
                lines.append(f"            {role}: {pair(light, dark, lambda t: token(t, mapped(t, role)))},")
        lines.append("        },")
        lines.append("        accent: Accent {")
        for k, v in ACCENT.items():
            lines.append(f"            {k}: {pair(light, dark, lambda t: token(t, mapped(t, 'accent.' + k)))},")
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
