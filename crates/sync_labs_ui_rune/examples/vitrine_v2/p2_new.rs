//! Candidate scenes for batch E. Integration adds these to the existing showcase router.
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;
use ui::{Accent, Button, Ctx, Dialog, Markdown, Node, Swatches, Theme, TreeBranch, col, text};

#[derive(Clone, Copy, Default)]
pub(crate) enum Section {
    #[default]
    Swatches,
    TreeBranch,
    Markdown,
    Dialog,
}

pub(crate) struct SampleState {
    pub section: Section,
    accent: Accent,
    expanded: bool,
    selected: usize,
    dialog: bool,
}
impl Default for SampleState {
    fn default() -> Self {
        Self {
            section: Section::Swatches,
            accent: Accent::Blue,
            expanded: true,
            selected: 1,
            dialog: true,
        }
    }
}

pub(crate) fn view(s: &super::State, cx: &Ctx) -> Node {
    let sample = &s.p2_new;
    let t = Theme::new(cx.system_dark, sample.accent);
    let q = t.tone();
    let title = |s: &str| text(s).style(tok::TYPE.large_title).color(q.text).wrap();
    let mut base = col()
        .w_full()
        .h_full()
        .fill(q.page)
        .pad(tok::SPACE.l)
        .gap(tok::SPACE.m);
    let mut layer = vec![];
    match sample.section {
        Section::Swatches => {
            base = base
                .child(title("Accent swatches"))
                .child(
                    Swatches::new("accent", "Accent")
                        .selected(sample.accent)
                        .on_pick(|s: &mut super::State, a, _| s.p2_new.accent = a)
                        .build(&t),
                )
                .child(
                    Swatches::new("locked", "Locked")
                        .selected(sample.accent)
                        .disabled(true)
                        .build(&t),
                );
        }
        Section::TreeBranch => {
            let mut rows = vec![
                TreeBranch::new("design", "Design Studio")
                    .expanded(Some(sample.expanded))
                    .selected(sample.selected == 0)
                    .on_pick(|s: &mut super::State, _| s.p2_new.selected = 0)
                    .on_toggle(|s: &mut super::State, b, _| {
                        s.p2_new.expanded = b;
                        if !b {
                            s.p2_new.selected = 0;
                        }
                    })
                    .build(&t),
            ];
            if sample.expanded {
                rows.push(
                    TreeBranch::new("boards", "Boards")
                        .depth(1)
                        .selected(sample.selected == 1)
                        .on_pick(|s: &mut super::State, _| s.p2_new.selected = 1)
                        .build(&t),
                );
                rows.push(
                    TreeBranch::new("archive", "Archive")
                        .depth(1)
                        .selected(sample.selected == 2)
                        .on_pick(|s: &mut super::State, _| s.p2_new.selected = 2)
                        .build(&t),
                );
            }
            base = base
                .child(title("Workspace hierarchy"))
                .child(ui::tree_group(
                    "workspace-tree",
                    "Workspace hierarchy",
                    rows,
                ));
        }
        Section::Markdown => {
            base = base.child(title("Project notes"))
                .child(Markdown::new("notes", "# Review\n\n**Fictional project** — draft only.\n\n- Prepare the layout\n- Verify the labels\n\n`sample.txt`\n\n[Reference](https://example.invalid)\n\nA longer paragraph wraps inside a small viewport.").build(&t));
        }
        Section::Dialog => {
            base = base.child(title("Project dialog")).child(
                Button::row("open-dialog", "Open details")
                    .on_press(|s: &mut super::State, _| s.p2_new.dialog = true)
                    .build(&t),
            );
            if sample.dialog {
                Dialog::new("detail-dialog", "Project details")
                    .opener("open-dialog")
                    .body(
                        text("Sample workspace. Changes are not persisted.")
                            .wrap()
                            .color(q.text),
                    )
                    .footer(
                        Button::row("done-dialog", "Done")
                            .on_press(|s: &mut super::State, tx| {
                                s.p2_new.dialog = false;
                                tx.focus("open-dialog");
                            })
                            .build(&t),
                    )
                    .reduced_motion(cx.reduced_motion)
                    .on_close(|s: &mut super::State, _| s.p2_new.dialog = false)
                    .build(&t, &mut layer);
            }
        }
    }
    ui::root(base, layer)
}
