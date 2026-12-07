# sync_labs_ui_tokens

Framework-neutral design data. This crate has no dependencies and can be used on desktop or wasm32.

## Rust

The default theme uses `PALETTE`, `ACCENTS` and `AVATAR`. The Sync Labs theme uses
`SYNC_LABS_PALETTE`, `SYNC_LABS_ACCENTS` and `SYNC_LABS_AVATAR`. Resolve the `light` or
`dark` member of each pair and select one of the five accents independently
(`blue`, `indigo`, `ember`, `forest`, `sync_labs`). This crate supplies the data;
the application controls theme, mode and accent selection.

### High contrast of the own bases

Each own base has its own high-contrast form, designed with the library's identity rather than
copied from a preset: `STANDARD_HIGH_CONTRAST_*` and `SYNC_LABS_HIGH_CONTRAST_*`
(`ColorTheme::StandardHighContrast` and `ColorTheme::SyncLabsHighContrast`). Both keep the five
accents and their base's hues: cool slate neutrals and blue for Standard; warm neutrals, the brand
red `#8E1B12` and the orange-red accent for Sync Labs. The surfaces go to white and near black,
separators become solid enough to read as edges, and glass and bars are opaque. The tests ask for
more than the library's criterion: text at 7:1 (AAA) on every surface, accent and status fills at
4.5:1, labels on fills and avatar initials at 7:1, and separators at 3:1. In dark mode the fills are
bright and carry a near-black label, as the Sync Labs dark base already does.

### Appearance presets

`theme::Preset` adds eight more bases with a palette based on Primer (MIT): `Default`,
`HighContrast`, `ProtanDeutan` (protanopia and deuteranopia), `Tritan` (tritanopia) and `Dimmed`
(a softer dark), plus the high-contrast forms of the last three. Select one with
`ColorTheme::Preset(..)`; the mode still comes from `Theme::dark`. A preset carries its own accent,
so the five accents only recolour the own bases. `Dimmed` has no light form and resolves to
`Default` in light mode. `Theme::with_increased_contrast` moves any base to its high-contrast form
(each own base moves to its own high-contrast form, above).

`theme::Appearance` holds the theme preferences an app keeps in its state: `ThemeMode::Single` or
`ThemeMode::System`, the single, light and dark themes (any theme fits any slot) and a contrast
switch per mode. `resolve(SystemAppearance { dark, increased_contrast })` returns the theme to
build with; `active` says which preference is showing.

The values are generated constants (`src/presets.rs`) from the npm package; nothing is fetched
at run time. To update, run `npm pack @primer/primitives@<version>` and
`python -I tools/presets/primer_presets.py <tarball>`, then run the tests. Every preset passes the
library's contrast criterion in both modes, like the own bases.

Where a mapped Primer token fell below that criterion, the preset uses another token of the same
Primer theme file (`SWAPS` in the script; Kayo, 06/12/2026). The pick is the token closest to the
original in CIEDE2000 that passes every pair the role takes part in, keeping the label colour when
any candidate allows it. In the dark high-contrast themes only the fills change and white labels
stay. Dimmed and Dimmed high contrast have no fill that clears 3:1 on their page and still carries
a light label, so their fills get brighter and their labels take the theme's `fgColor-onInverse`.
The generator measures each swap and refuses one that is not needed or not enough. Ratios are the
worst pair of the role, truncated to two decimals:

| Primer theme | Role | Original token | Used token | Before | After | Minimum |
|---|---|---|---|---|---|---|
| `dark-high-contrast` | accent.fill | `bgColor-accent-emphasis` #194fb1 | `display-blue-scale-4` #005bd1 | 2.73:1 | 3.34:1 | 3:1 |
| `dark-high-contrast` | live | `bgColor-success-emphasis` #006222 | `display-green-scale-4` #2f6f37 | 2.70:1 | 3.37:1 | 3:1 |
| `dark-high-contrast` | orange | `bgColor-attention-emphasis` #7b4900 | `display-yellow-scale-4` #895906 | 2.73:1 | 3.41:1 | 3:1 |
| `dark-high-contrast` | red | `bgColor-danger-emphasis` #ad0116 | `control-danger-bgColor-active` #c51120 | 2.73:1 | 3.39:1 | 3:1 |
| `dark-high-contrast` | purple | `bgColor-done-emphasis` #6921d7 | `display-purple-scale-4` #7730e8 | 2.73:1 | 3.29:1 | 3:1 |
| `dark-high-contrast` | gray | `bgColor-neutral-emphasis` #3d444d | `display-gray-scale-4` #576270 | 2.08:1 | 3.31:1 | 3:1 |
| `dark-colorblind-high-contrast` | accent.fill | `bgColor-accent-emphasis` #194fb1 | `display-blue-scale-4` #005bd1 | 2.73:1 | 3.34:1 | 3:1 |
| `dark-colorblind-high-contrast` | live | `bgColor-success-emphasis` #194fb1 | `display-blue-scale-4` #005bd1 | 2.73:1 | 3.34:1 | 3:1 |
| `dark-colorblind-high-contrast` | orange | `bgColor-attention-emphasis` #7b4900 | `display-yellow-scale-4` #895906 | 2.73:1 | 3.41:1 | 3:1 |
| `dark-colorblind-high-contrast` | red | `bgColor-danger-emphasis` #8f3c00 | `display-orange-scale-4` #984b10 | 2.75:1 | 3.27:1 | 3:1 |
| `dark-colorblind-high-contrast` | purple | `bgColor-done-emphasis` #6921d7 | `display-purple-scale-4` #7730e8 | 2.73:1 | 3.29:1 | 3:1 |
| `dark-colorblind-high-contrast` | gray | `bgColor-neutral-emphasis` #3d444d | `display-gray-scale-4` #576270 | 2.08:1 | 3.31:1 | 3:1 |
| `dark-tritanopia-high-contrast` | accent.fill | `bgColor-accent-emphasis` #194fb1 | `display-blue-scale-4` #005bd1 | 2.73:1 | 3.34:1 | 3:1 |
| `dark-tritanopia-high-contrast` | live | `bgColor-success-emphasis` #194fb1 | `display-blue-scale-4` #005bd1 | 2.73:1 | 3.34:1 | 3:1 |
| `dark-tritanopia-high-contrast` | orange | `bgColor-attention-emphasis` #7b4900 | `display-yellow-scale-4` #895906 | 2.73:1 | 3.41:1 | 3:1 |
| `dark-tritanopia-high-contrast` | red | `bgColor-danger-emphasis` #ad0116 | `control-danger-bgColor-active` #c51120 | 2.73:1 | 3.39:1 | 3:1 |
| `dark-tritanopia-high-contrast` | purple | `bgColor-done-emphasis` #6921d7 | `display-purple-scale-4` #7730e8 | 2.73:1 | 3.29:1 | 3:1 |
| `dark-tritanopia-high-contrast` | gray | `bgColor-neutral-emphasis` #3d444d | `display-gray-scale-4` #576270 | 2.08:1 | 3.31:1 | 3:1 |
| `dark-dimmed` | text2 | `fgColor-muted` #9198a1 | `display-gray-fgColor` #92a1b5 | 4.49:1 | 4.98:1 | 4.5:1 |
| `dark-dimmed` | accent.text | `fgColor-accent` #478be6 | `button-outline-fgColor-hover` #539bf5 | 3.80:1 | 4.60:1 | 4.5:1 |
| `dark-dimmed` | red_text | `fgColor-danger` #e5534b | `control-danger-fgColor-hover` #f47067 | 4.01:1 | 5.21:1 | 4.5:1 |
| `dark-dimmed` | accent.fill | `bgColor-accent-emphasis` #316dca | `control-checked-bgColor-hover` #3876d3 | 2.95:1 | 3.33:1 | 3:1 |
| `dark-dimmed` | live | `bgColor-success-emphasis` #347d39 | `button-primary-bgColor-hover` #3b8640 | 2.93:1 | 3.31:1 | 3:1 |
| `dark-dimmed` | orange | `bgColor-attention-emphasis` #966600 | `display-yellow-scale-5` #aa7109 | 2.97:1 | 3.59:1 | 3:1 |
| `dark-dimmed` | red | `bgColor-danger-emphasis` #c93c37 | `display-red-scale-5` #eb3342 | 2.96:1 | 3.60:1 | 3:1 |
| `dark-dimmed` | purple | `bgColor-done-emphasis` #8256d0 | `display-purple-scale-5` #975bf1 | 2.97:1 | 3.60:1 | 3:1 |
| `dark-dimmed` | gray | `bgColor-neutral-emphasis` #656c76 | `display-gray-scale-5` #6e7f96 | 2.80:1 | 3.64:1 | 3:1 |
| `dark-dimmed` | on_accent | `fgColor-onEmphasis` #f0f6fc | `fgColor-onInverse` #010409 | 4.10:1 | 4.59:1 | 4.5:1 |
| `dark-dimmed` | on_status | `fgColor-onEmphasis` #f0f6fc | `fgColor-onInverse` #010409 | 3.75:1 | 4.56:1 | 4.5:1 |
| `dark-dimmed-high-contrast` | accent.fill | `bgColor-accent-emphasis` #1b4b91 | `control-checked-bgColor-active` #3c79d0 | 1.74:1 | 3.42:1 | 3:1 |
| `dark-dimmed-high-contrast` | live | `bgColor-success-emphasis` #245829 | `display-green-scale-5` #388f3f | 1.77:1 | 3.66:1 | 3:1 |
| `dark-dimmed-high-contrast` | orange | `bgColor-attention-emphasis` #6c4400 | `display-yellow-scale-5` #aa7109 | 1.74:1 | 3.59:1 | 3:1 |
| `dark-dimmed-high-contrast` | red | `bgColor-danger-emphasis` #922323 | `display-red-scale-5` #eb3342 | 1.76:1 | 3.60:1 | 3:1 |
| `dark-dimmed-high-contrast` | purple | `bgColor-done-emphasis` #5936a2 | `display-purple-scale-5` #975bf1 | 1.75:1 | 3.60:1 | 3:1 |
| `dark-dimmed-high-contrast` | gray | `bgColor-neutral-emphasis` #3d444d | `display-gray-scale-5` #6e7f96 | 1.51:1 | 3.64:1 | 3:1 |
| `dark-dimmed-high-contrast` | on_accent | `fgColor-onEmphasis` #ffffff | `fgColor-onInverse` #010409 | 4.34:1 | 4.73:1 | 4.5:1 |
| `dark-dimmed-high-contrast` | on_status | `fgColor-onEmphasis` #ffffff | `fgColor-onInverse` #010409 | 4.06:1 | 4.96:1 | 4.5:1 |

Typography, spacing, shape, shadows, motion and sizes are shared across the themes:
`FONT`, `TYPE`, `SPACE`, `MARGIN`, `RADIUS`, `SHADOW`, `SPRING`, `TWEEN`, `LOOP` and `SIZE`.
`FONT` names two families: `family` (Inter) and `mono` (JetBrains Mono 2.304, SIL OFL 1.1, embedded by
`sync_labs_ui_rune` for code).
Lengths are logical points and durations are seconds; `Rgba` channels are bytes.
`ShadowColor` explicitly distinguishes a fixed colour, a palette token and the
active accent's alpha, so consumers resolve colours without substituting defaults.

## Web

Use `web/tokens.css` and the `tokens` object/`Tokens` type in `web/tokens.ts`.
On the document root, the absence of a palette attribute selects the default theme;
`data-palette="sync-labs"` selects the brand theme, and `data-palette="standard-high-contrast"` or
`data-palette="sync-labs-high-contrast"` their high-contrast forms (the page chooses; the CSS does
not follow `prefers-contrast` by itself). `data-theme="light"` or
`data-theme="dark"` selects a mode explicitly; without it the system's preference applies.
`data-accent` accepts `blue`, `indigo`, `ember`, `forest`, or `sync-labs` (blue is
the default). These three choices are independent.

For example, `<html data-palette="sync-labs" data-theme="dark" data-accent="forest">`
selects the independent brand theme, dark mode and forest accent. Use
`--sl-color-page`, `--sl-color-text`, `--sl-accent-fill` and `--sl-accent-text`
in styles. Other named variables follow `--sl-<group>-<field>` with hyphens.
Dimensions use px, spring and tween/loop durations use s, and weights, bounce and
opacity are unitless. List-valued properties have space-separated members.

## Regeneration

`tokens.json` is the canonical, versioned composition of the accepted design materials.
Run `cargo xtask tokens` at the workspace root to validate it and regenerate the
Rust, CSS and TypeScript files. Do not edit generated files directly. Changes to
approved values require the approval workflow; run `cargo xtask ci --parte puro`
before merging. The tests verify contrast, the accepted scale/motion, generated
file freshness and coverage of the independent theme/mode/accent combinations.
