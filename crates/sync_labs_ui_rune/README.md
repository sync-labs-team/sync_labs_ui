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
