//! Candidate scenes for batch E. Integration adds these to the existing showcase router.
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;
use ui::{
    Accent, Button, CodeBlock, Ctx, Dialog, LineMark, Markdown, Node, OrgConnector, Swatches,
    Theme, TreeBranch, col, layers, text,
};

#[derive(Clone, Copy, Default)]
pub(crate) enum Section {
    #[default]
    Swatches,
    TreeBranch,
    Markdown,
    Dialog,
    Code(Code),
    /// OrgConnector (ID 88): `true` is the left line working.
    Org(bool),
}

/// CodeBlock (ID 85) states; each one is a scene.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Code {
    Rust,
    Plain,
    Diff,
    Long,
    Virtual,
    Wrap,
    Empty,
    Copied,
}

pub(crate) struct SampleState {
    pub section: Section,
    accent: Accent,
    expanded: bool,
    selected: usize,
    dialog: bool,
    preference_compact: bool,
    copied: bool,
}
impl Default for SampleState {
    fn default() -> Self {
        Self {
            section: Section::Swatches,
            accent: Accent::Blue,
            expanded: true,
            selected: 1,
            dialog: true,
            preference_compact: false,
            copied: false,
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
            let source = r#"# Planejar uma tarefa

Esta é uma descrição **fictícia** da organização Alfa.

## Etapas

1. Revisar o material local.
2. Conferir o exemplo.
3. Registrar dúvidas.

> Uma boa tarefa tem nome, estado e critério observável.

## Exemplo de código (texto)

```text
let item = "DEMO";
let status = "local";
```

| Item | Estado |
| --- | --- |
| Alfa | Em revisão |
| Beta | Pendente |
"#;
            base = base.child(title("Texto de leitura")).child(
                col()
                    .w_full()
                    .grow(1.)
                    .shrink()
                    .scroll_y()
                    .child(Markdown::new("notes", source).build(&t).max_w(720.)),
            );
        }
        Section::Code(code) => {
            base = base
                .child(title("Code block"))
                .child(code_scene(code, sample.copied, &t));
        }
        Section::Org(working) => {
            base = base.child(title("Org chart")).child(org_scene(working, &t));
        }
        Section::Dialog => {
            base = base
                .child(title("Project dialog"))
                .child(
                    Button::primary_row("open-dialog", "Review preference")
                        .on_press(|s: &mut super::State, _| s.p2_new.dialog = true)
                        .build(&t)
                        .max_w(220.),
                )
                .child(
                    text(if sample.preference_compact {
                        "Current preference: Compact"
                    } else {
                        "Current preference: Standard"
                    })
                    .key("dialog-preference")
                    .color(q.text2)
                    .wrap(),
                );
            if sample.dialog {
                Dialog::new("detail-dialog", "Confirm sample preference")
                    .opener("open-dialog")
                    .max_height(322.)
                    .initial_focus("cancel-dialog")
                    .body(
                        col()
                            .w_full()
                            .gap(tok::SPACE.s)
                            .child(
                                text("Changes apply only to this sample and are not persisted.")
                                    .wrap()
                                    .color(q.text),
                            )
                            .child(
                                col()
                                    .w_full()
                                    .radius(tok::RADIUS.card)
                                    .fill(q.fill)
                                    .pad(tok::SPACE.m)
                                    .gap(tok::SPACE.s)
                                    .child(
                                        text("Example value")
                                            .style(tok::TYPE.body_strong)
                                            .color(q.text),
                                    )
                                    .child(text("Compact mode").color(q.text)),
                            )
                            .child(
                                text("Cancel to retain the current preference.")
                                    .style(tok::TYPE.caption)
                                    .color(q.text2)
                                    .wrap(),
                            ),
                    )
                    .footer(
                        col().w_full().align(ui::Align::End).child(
                            ui::row()
                                .gap(tok::SPACE.s)
                                .wrap_children()
                                .child(
                                    Button::row("cancel-dialog", "Cancel")
                                        .on_press(|s: &mut super::State, tx| {
                                            s.p2_new.dialog = false;
                                            tx.focus("open-dialog");
                                        })
                                        .build(&t)
                                        .w(84.)
                                        .fill(q.card)
                                        .border(1., q.sep),
                                )
                                .child(
                                    Button::primary_row("done-dialog", "Confirm")
                                        .on_press(|s: &mut super::State, tx| {
                                            s.p2_new.dialog = false;
                                            s.p2_new.preference_compact = true;
                                            tx.focus("open-dialog");
                                        })
                                        .build(&t)
                                        .w(94.),
                                ),
                        ),
                    )
                    .reduced_motion(cx.reduced_motion)
                    .on_close(|s: &mut super::State, _| s.p2_new.dialog = false)
                    .build(&t, &mut layer);
            }
        }
    }
    ui::root(base, layer)
}

const RUST: &str = "/// Soma os itens de um pedido fictício.
fn total(itens: &[u32]) -> u32 {
    let base = 10; // taxa fixa
    itens.iter().sum::<u32>() + base
}
";
const DIFF: &str = "fn saudacao(nome: &str) -> String {
    format!(\"Olá {nome}\")
    format!(\"Olá, {nome}!\")
}
";
const LONG: &str = "let mensagem = \"Uma linha muito longa de exemplo que passa da largura do bloco e precisa rolar para o lado ou quebrar\";
let curta = 1;
";

fn code_scene(code: Code, copied: bool, t: &Theme) -> Node {
    let copy = |b: CodeBlock| b.on_copy(|s: &mut super::State, _code, _| s.p2_new.copied = true);
    match code {
        Code::Rust | Code::Copied => copy(
            CodeBlock::new("code", "Exemplo em Rust", RUST)
                .title("pedido.rs")
                .language(Some("rust"))
                .line_numbers(1)
                .line_marks(&[(3, LineMark::Highlighted)])
                .copied(copied || code == Code::Copied),
        )
        .build(t),
        Code::Plain => col()
            .w_full()
            .gap(tok::SPACE.m)
            .child(
                copy(CodeBlock::new(
                    "code",
                    "Saída do comando",
                    "build ok\n3 avisos\n",
                ))
                .build(t),
            )
            .child(
                copy(
                    CodeBlock::new("code-unknown", "Linguagem desconhecida", "+[->+<]>.\n")
                        .language(Some("brainfuck")),
                )
                .build(t),
            ),
        Code::Diff => copy(
            CodeBlock::new("code", "Alteração proposta", DIFF)
                .title("saudacao.rs")
                .language(Some("rust"))
                .line_numbers(1)
                .line_marks(&[(2, LineMark::Removed), (3, LineMark::Added)]),
        )
        .build(t),
        Code::Long | Code::Wrap => copy(
            CodeBlock::new("code", "Linha longa", LONG)
                .language(Some("rust"))
                .line_numbers(1)
                .wrap(code == Code::Wrap),
        )
        .build(t),
        Code::Virtual => {
            let code = (1..=1200)
                .map(|i| match i {
                    1196 => "/* Comenta o valor".into(),
                    1197 => "   em mais de uma linha */".into(),
                    1199 => format!("let texto = \"{}\";", "amostra ".repeat(24)),
                    _ => format!("let item_{i} = {i};"),
                })
                .collect::<Vec<String>>()
                .join("\n");
            col()
                .w_full()
                .gap(tok::SPACE.s)
                .child(
                    text("1200 linhas. Use a rolagem ou Tab, End e setas.")
                        .color(t.tone().text2)
                        .wrap(),
                )
                .child(
                    copy(
                        CodeBlock::new("code", "Arquivo de exemplo", code)
                            .title("amostra.rs")
                            .language(Some("rust"))
                            .line_numbers(1)
                            .line_marks(&[(1196, LineMark::Highlighted), (1200, LineMark::Added)])
                            .copied(copied),
                    )
                    .build(t),
                )
        }
        Code::Empty => {
            copy(CodeBlock::new("code", "Sem conteúdo", "").language(Some("rust"))).build(t)
        }
    }
}

/// Parent and two children, fictional; the connectors run from the middle of the parent's bottom
/// edge to the middle of each child's top edge, in this area's points.
fn org_scene(left_working: bool, t: &Theme) -> Node {
    const BOX: [f32; 2] = [160., 60.];
    let q = t.tone();
    let agent = ui::avatar_color(t, "alfa");
    let boxed = |key: &str, label: &str, status: Option<&str>, x: f32, y: f32| {
        let mut card = col()
            .key(key)
            .w(BOX[0])
            .h(BOX[1])
            .fill(q.card)
            .radius(tok::RADIUS.card)
            .border(1., q.sep)
            .center()
            .child(text(label).style(tok::TYPE.body).color(q.text));
        if let Some(status) = status {
            card = card
                .role(ui::Role::Group)
                .label(format!("{label}: {status}"))
                .child(
                    text(status)
                        .key(format!("{key}-status"))
                        .style(tok::TYPE.caption)
                        .color(q.text2),
                );
        }
        ui::bridge::node(ui::bridge::el(card).absolute(x, y))
    };
    let from = [240., 70.];
    let chart = layers()
        .w(460.)
        .min_w(460.)
        .h(210.)
        .child(boxed("org-parent", "Studio", None, 160., 10.))
        .child(boxed(
            "org-left",
            "Agent Alfa",
            Some(if left_working {
                "Trabalhando"
            } else {
                "Parado"
            }),
            20.,
            140.,
        ))
        .child(boxed("org-right", "Agent Beta", Some("Parado"), 300., 140.))
        .child(
            OrgConnector::new(
                "org-ln-left",
                from,
                [100., 140.],
                left_working.then_some(agent),
            )
            .build(t),
        )
        .child(OrgConnector::new("org-ln-right", from, [380., 140.], None).build(t));
    ui::row()
        .key("org-scroll")
        .role(ui::Role::Group)
        .label("Organograma rolável")
        .w_full()
        .scroll_x()
        .child(chart)
}
#[cfg(test)]
mod dialog_scene_tests {
    use super::*;
    use ui::testing::{Harness, Key};

    #[test]
    fn dialog_scene_is_compact_with_explicit_actions() {
        let mut state = super::super::State::default();
        state.p2_new.section = Section::Dialog;
        let mut h = Harness::new(state, view, (1280., 800.), false);
        let panel = h.find("detail-dialog").unwrap().rect;
        assert!(panel.h <= 322.5, "compact dialog height: {}", panel.h);
        assert!((panel.y + panel.h / 2. - 400.).abs() < 0.5);
        assert!(h.find("cancel-dialog").is_some());
        assert!(h.find("done-dialog").is_some());
        h.key(Key::Escape);
        h.frame(1.);
        assert!(h.find("detail-dialog").is_none());
        assert!(h.find("open-dialog").unwrap().focused);
        assert_eq!(
            h.find("dialog-preference").unwrap().text,
            "Current preference: Standard"
        );
        h.press("open-dialog");
        h.frame(1.);
        h.press("cancel-dialog");
        h.frame(1.);
        assert_eq!(
            h.find("dialog-preference").unwrap().text,
            "Current preference: Standard"
        );
        h.press("open-dialog");
        h.frame(1.);
        h.press("done-dialog");
        h.frame(1.);
        assert!(h.find("detail-dialog").is_none());
        assert_eq!(
            h.find("dialog-preference").unwrap().text,
            "Current preference: Compact"
        );
        assert!(h.find("open-dialog").unwrap().focused);
    }
}

#[cfg(test)]
mod markdown_tests {
    use super::*;
    use ui::testing::Harness;

    #[test]
    fn markdown_scene_renders_numbered_steps_quote_code_and_table() {
        let mut s = super::super::State::default();
        s.p2_new.section = Section::Markdown;
        let h = Harness::new(s, view, (360., 800.), false);
        let items = h.all();
        let words: String = items.iter().map(|e| e.text.as_str()).collect();
        for expected in [
            "Revisar o material local.",
            "Uma boa tarefa tem nome",
            "let item",
            "Estado",
            "Pendente",
        ] {
            assert!(words.contains(expected), "missing {expected}");
        }
        assert!(items.iter().any(|e| e.role == "blockquote"));
        assert!(items.iter().any(|e| e.role == "table"));
        assert!(items.iter().any(|e| e.text == "1."));
        assert_eq!(h.find("notes").unwrap().role, "group");
        assert!(!items.iter().any(|e| e.role == "button" || e.role == "link"));
    }
}

#[cfg(test)]
mod org_scene_tests {
    use super::*;
    use ui::testing::Harness;

    #[test]
    fn org_scene_exposes_agent_state_and_scrolls_to_right_agent() {
        for dark in [false, true] {
            for working in [false, true] {
                let mut state = super::super::State::default();
                state.p2_new.section = Section::Org(working);
                let mut h = Harness::new(state, view, (360., 800.), dark);
                assert_eq!(
                    h.find("org-left-status").unwrap().text,
                    if working { "Trabalhando" } else { "Parado" }
                );
                assert_eq!(h.find("org-right-status").unwrap().text, "Parado");
                let scroll = h.find("org-scroll").unwrap().rect;
                assert!(scroll.w <= 360.);
                let before = h.find("org-right").unwrap().rect.x;
                h.wheel_at(scroll.x + 100., scroll.y + 50., -500., 0.);
                for _ in 0..30 {
                    h.frame(1. / 60.);
                }
                let after = h.find("org-right").unwrap().rect;
                assert!(after.x < before && after.x + after.w <= scroll.x + scroll.w + 1.);
            }
        }
    }
}
