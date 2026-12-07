# sync_labs_ui_core

Framework-neutral component behavior in plain Rust, without dependencies.

- `choice`: discrete selection with wrapping and shared indicator geometry.
- `connector`: the org chart line, an S curve from a box to its child, and the dashes a working line runs.
- `delayed`: keyed deferred actions, fired once on the caller's clock.
- `avatar`: stable palette indexing and Unicode initials.
- `one_open`: exclusive keyed popover state.
- `submit`: text submission lock with success and failure handling.
- `autosave`: keyed drafts, debounce, immediate submission and saved feedback.
- `fit`: column count and cell widths for a grid that fits its width; the last row stretches to the edge.
- `tween`: a number that eases out to its target on the caller's clock and continues from the shown value.
- `mmss`: elapsed seconds as `mm:ss`, minutes going on past 59.
- `notice`: timed notices with undo, stacked up to three, paused while held; errors that never expire; the one-at-a-time notification feed with "+N" and "+N erro".
- `list_nav`: arrow keys over a list that wraps round its ends (or stops there, for a palette); a row turned off is reached but not chosen.
- `drag`: the slot under a dragged card, where it lands among the others, and whether a drop sends it.
- `search`: what a query finds, in order, up to a limit, with the comparison from the app.
- `sheet`: the detail panel's task and whether its card became the panel.
