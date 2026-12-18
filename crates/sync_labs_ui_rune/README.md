# sync_labs_ui_rune

The internal Rune implementation of sync_labs_ui: the approved colour themes, typography,
fonts and icons, then components. App screens import the facade instead of this crate.
This package is not published to crates.io while rune-kit requires a Git revision; use the
repository dependency through the facade. The tokens and core crates have independent registry releases.

The example renders the real Rune tokens without exposing Rune types in the public API:

```sh
cargo run -p sync_labs_ui_rune --example vitrine -- --scene tema --size 900x700 --theme light --snap tema.png
```

The detailed proof scenes are `paleta`, `tema-sync-labs`, `tipografia`, `molas`, `forma` and `icones`.
Use `--theme dark` for the second appearance mode.

### Icons

`icons` keeps the ten R0 glyphs (`icons::HOJE`...) and adds the generated catalogue `Ic`: 51
icons imported from Lucide 1.88.0 and 20 trading icons drawn for this library on the same
24-point grid, 1.8 stroke, round caps and joins. Use semantic names and tokens, never numbers or
colours:

```rust
use sync_labs_ui::icons::{Ic, IconRole, IconSize, IconState, by_name, role_for};
use sync_labs_ui::{Accent, Node, Theme};
let t = Theme::new(false, Accent::Blue);
let tool = Node::icon(Ic::Pitchfork, IconSize::Md) // tok::ICON: xs 12, sm 14, md 16, lg 20, xl 24
    .color(role_for(IconState::Hover, IconRole::Text2).color(t.tone()))
    .decorative();
assert_eq!(by_name("price_ladder"), Some(Ic::PriceLadder));
let _ = tool;
```

- Roles: `Text`, `Text2`, `Muted`, `Accent`, `Positive`, `Negative`, `Warning`, `Disabled`, read
  from `Tone`, so any preset an app maps onto `Tone` inks the icons. Bodies only use `currentColor`.
- States: `role_for(state, base)` is a pure map: Hover lifts `Text2`/`Muted` to `Text`, Active
  selects `Accent`, Disabled uses `Text2` at `DISABLED_OPACITY` (0.55, as a disabled button).
  Rest, Hover and Active keep 3:1 on page, side and card in every theme (test `tests_icons`).
- Accessibility: an icon inside a named control is `.decorative()`; an icon alone in a control
  gives the control `Ic::label()` (English default, localize it) as its name.
- Adding an icon: draw a 24x24 SVG with the root attributes of the existing files
  (`fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"`, elements
  `path rect circle ellipse line polyline polygon g`, no `defs`, `clipPath`, `mask` or fixed
  colour) in `assets/icons/trading/`, add a row to `assets/icons/catalog.tsv` and run
  `cargo xtask icons` (`--check` verifies the committed catalogue). Lucide files are copied
  unmodified into `assets/icons/lucide/` with their `LICENSE`; see `THIRD_PARTY.md`.
- The sheet of every icon by category, with the token sizes and the four states, is the
  `v2-theme-icons` scene:

```sh
cargo run -p sync_labs_ui_rune --example vitrine -- --scene v2-theme-icons --size 1280x800 --theme dark --snap icons.png
```

### Optional column layout

DataTable defaults to the schema's declared order. To preview an independent layout, pass
`ColumnLayout` through `DataTable::column_layout(&layout, Some(viewport_width))` instead of
reordering the schema or row cells. An explicit order is a complete permutation of schema IDs,
including hidden columns; there is at most one visible pin, always first. The width is the
actual instance viewport in logical points (not the window width). A pin is suspended, without
changing the preference, when the viewport does not leave 48 points for another visible column
(or cannot fit the sole pinned column itself).

When presentation controls are enabled with `on_presentation`, attach `on_column_layout_edit`
for move and pin intentions. The host owns the draft and validates it together with each
presentation edit before applying. Apply, Cancel and Reset remain host-owned transactions
covering both settings. No automatic persistence or row sorting occurs.

The neutral `measurement_table` example demonstrates the same schema with and without a
layout, a pin, its narrow suspension and the editing controls:

```sh
cargo run -p sync_labs_ui_rune --example measurement_table -- --scene edit --size 720x900 --theme dark --snap table.png --tree table.json
```

### Workspace bounds

`DockableWorkspace::new` uses a 900 × 480 point canvas when `.bounds(...)` is omitted.
If the supplied layout would change when fitted to this default, the workspace displays an
accessible alert requesting explicit bounds. For a larger or responsive workspace, the host
should pass `.bounds(WorkspaceRect { x: 0., y: 0., w: 1800., h: 900. })` using its actual
container dimensions. Explicit bounds allow fitting without mutating the host's layout.

### Optional compact workspace toolbar and plot height

`DockableWorkspace::build_condensed_toolbar` moves the same panel, dock, split, group,
hide/close and preset actions into the existing scrolling `Dialog`, leaving a compact
summary, lock and named overflow button. It does **not** activate single-panel `compact`
mode. The host supplies the open state and callback, composes the returned overlays
with its normal `root` layers, and closes/invalidates the dialog when replacing the
workspace. A press requests one existing layout proposal; no preset is automatically
saved, restored or applied. Escape and outside press dismiss via the dialog's standard
focus-return behavior. Legacy `build` is unchanged.

`InteractiveSeriesChart::plot_height(250.)` selects only the main plot height in logical
points, bounded 96-640; non-finite input falls back to the original 180. Volume remains
64 points, axes/layers/crosshair and normalized pointer coordinates share the resolved
plot geometry. Height changes invalidate pending annotation gestures rather than reinterpret
the old coordinate frame. The host keeps bounds, data and layout ownership.

The `compact_workbench` neutral example shows two sensor panels and the overflow dialog:

```sh
cargo run -p sync_labs_ui_rune --example compact_workbench -- --scene compact --size 1280x720 --theme dark --snap workbench.png --tree workbench.json
```
