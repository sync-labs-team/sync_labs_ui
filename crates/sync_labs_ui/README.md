# sync_labs_ui

The public facade of the platform-neutral component API. App screens import this crate only,
rather than Rune or internal crates. The facade is not published to crates.io while rune-kit
depends on a Git revision. Use a pinned Git dependency as described in the workspace README;
tokens and core have separate registry release paths.

```rust
use sync_labs_ui::{Accent, ColorTheme, Theme};

let theme = Theme::new(false, Accent::Forest).with_color_theme(ColorTheme::SyncLabs);
let tone = theme.tone();
assert_eq!(theme.accent(), Accent::Forest);
```
