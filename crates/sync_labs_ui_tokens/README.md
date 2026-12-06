# sync_labs_ui_tokens

Framework-neutral design data. This crate has no dependencies and can be used on desktop or wasm32.

## Rust

The default theme uses `PALETTE`, `ACCENTS` and `AVATAR`. The Sync Labs theme uses
`SYNC_LABS_PALETTE`, `SYNC_LABS_ACCENTS` and `SYNC_LABS_AVATAR`. Resolve the `light` or
`dark` member of each pair and select one of the five accents independently
(`blue`, `indigo`, `ember`, `forest`, `sync_labs`). This crate supplies the data;
the application controls theme, mode and accent selection.

### Appearance presets

`theme::Preset` adds eight more bases with a palette based on Primer (MIT): `Default`,
`HighContrast`, `ProtanDeutan` (protanopia and deuteranopia), `Tritan` (tritanopia) and `Dimmed`
(a softer dark), plus the high-contrast forms of the last three. Select one with
`ColorTheme::Preset(..)`; the mode still comes from `Theme::dark`. A preset carries its own accent,
so the five accents only recolour the own bases. `Dimmed` has no light form and resolves to
`Default` in light mode. `Theme::with_increased_contrast` moves any base to its high-contrast form
(the own bases move to `Preset::HighContrast`).

`theme::Appearance` holds the theme preferences an app keeps in its state: `ThemeMode::Single` or
`ThemeMode::System`, the single, light and dark themes (any theme fits any slot) and a contrast
switch per mode. `resolve(SystemAppearance { dark, increased_contrast })` returns the theme to
build with; `active` says which preference is showing.

The values are generated constants (`src/presets.rs`) from the npm package; nothing is fetched
at run time. To update, run `npm pack @primer/primitives@<version>` and
`python -I tools/presets/primer_presets.py <tarball>`, then run the tests. Some source pairs fall
below the library's contrast criterion (dark high-contrast fills and `Dimmed`); the tests keep them
in an exact ledger (`PRESETS_BELOW`) instead of relaxing the criterion.

Typography, spacing, shape, shadows, motion and sizes are shared across the themes:
`FONT`, `TYPE`, `SPACE`, `MARGIN`, `RADIUS`, `SHADOW`, `SPRING`, `TWEEN`, `LOOP` and `SIZE`.
Lengths are logical points and durations are seconds; `Rgba` channels are bytes.
`ShadowColor` explicitly distinguishes a fixed colour, a palette token and the
active accent's alpha, so consumers resolve colours without substituting defaults.

## Web

Use `web/tokens.css` and the `tokens` object/`Tokens` type in `web/tokens.ts`.
On the document root, the absence of a palette attribute selects the default theme;
`data-palette="sync-labs"` selects the brand theme. `data-theme="light"` or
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
