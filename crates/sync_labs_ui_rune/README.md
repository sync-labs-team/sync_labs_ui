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
