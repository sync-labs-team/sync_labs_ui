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
            base = base.child(title("Project notes"))
                .child(Markdown::new("notes", "# Review\n\n**Fictional project** — draft only.\n\n- Prepare the layout\n- Verify the labels\n\n`sample.txt`\n\n[Reference](https://example.invalid)\n\nA longer paragraph wraps inside a small viewport.").build(&t));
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
    let boxed = |key: &str, label: &str, x: f32, y: f32| {
        ui::bridge::node(
            ui::bridge::el(
                col()
                    .key(key)
                    .w(BOX[0])
                    .h(BOX[1])
                    .fill(q.card)
                    .radius(tok::RADIUS.card)
                    .border(1., q.sep)
                    .center()
                    .child(text(label).style(tok::TYPE.body).color(q.text)),
            )
            .absolute(x, y),
        )
    };
    let from = [240., 70.];
    layers()
        .w(460.)
        .h(210.)
        .child(boxed("org-parent", "Studio", 160., 10.))
        .child(boxed("org-left", "Agent Alfa", 20., 140.))
        .child(boxed("org-right", "Agent Beta", 300., 140.))
        .child(
            OrgConnector::new(
                "org-ln-left",
                from,
                [100., 140.],
                left_working.then_some(agent),
            )
            .build(t),
        )
        .child(OrgConnector::new("org-ln-right", from, [380., 140.], None).build(t))
}
