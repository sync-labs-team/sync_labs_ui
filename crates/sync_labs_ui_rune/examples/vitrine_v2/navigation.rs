use rune as r;
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;

struct TreeDemo {
    nodes: Vec<ui::TreeNode>,
    lazy: Option<ui::TreeLoadState>,
}
struct RenameDraft {
    id: String,
    value: ui::TextEdit,
    error: String,
}

struct TreeEdit {
    nodes: Vec<ui::TreeNode>,
    selected: String,
    expanded: Vec<String>,
    rename: Option<RenameDraft>,
    lazy: Option<ui::TreeLoadState>,
}

fn siblings<'a>(nodes: &'a [ui::TreeNode], id: &str) -> Option<&'a [ui::TreeNode]> {
    if nodes.iter().any(|node| node.id == id) {
        return Some(nodes);
    }
    nodes.iter().find_map(|node| siblings(&node.children, id))
}

fn siblings_mut<'a>(nodes: &'a mut [ui::TreeNode], id: &str) -> Option<&'a mut [ui::TreeNode]> {
    if nodes.iter().any(|node| node.id == id) {
        return Some(nodes);
    }
    nodes
        .iter_mut()
        .find_map(|node| siblings_mut(&mut node.children, id))
}

impl TreeEdit {
    fn new() -> Self {
        Self {
            nodes: vec![
                ui::TreeNode::new("projects", "Projetos").children(vec![
                    ui::TreeNode::new("alpha", "Alfa"),
                    ui::TreeNode::new("beta", "Beta")
                        .children(vec![ui::TreeNode::new("note", "Anota\u{e7}\u{f5}es")]),
                    ui::TreeNode::new("gamma", "Gama"),
                ]),
                ui::TreeNode::new("archive", "Arquivo"),
            ],
            selected: "beta".into(),
            expanded: vec!["projects".into()],
            rename: None,
            lazy: Some(ui::TreeLoadState::Unloaded),
        }
    }

    fn visible_selected(&self) -> Option<&ui::TreeNode> {
        sync_labs_ui_core::tree::visible_rows(&self.nodes, &self.expanded)
            .into_iter()
            .find(|row| row.node.id == self.selected)
            .map(|row| row.node)
    }

    fn begin_rename(&mut self, tx: &mut ui::Tx<'_>) {
        if self.rename.is_some() {
            return;
        }
        if let Some(node) = self.visible_selected() {
            self.rename = Some(RenameDraft {
                id: node.id.clone(),
                value: ui::TextEdit::new(&node.label),
                error: String::new(),
            });
            tx.focus_when_shown("tree-edit-name-input");
        }
    }

    fn save(&mut self, tx: &mut ui::Tx<'_>) {
        let Some(draft) = &mut self.rename else {
            return;
        };
        let value = draft.value.text();
        if value.trim().is_empty() {
            draft.error = "Informe um nome.".into();
            tx.focus("tree-edit-name-input");
            return;
        }
        let Some(node) = siblings_mut(&mut self.nodes, &draft.id)
            .and_then(|nodes| nodes.iter_mut().find(|node| node.id == draft.id))
        else {
            draft.error = "O item n\u{e3}o existe mais.".into();
            tx.focus("tree-edit-name-input");
            return;
        };
        node.label = value.into();
        self.rename = None;
        tx.focus("tree-edit");
    }

    fn cancel(&mut self, tx: &mut ui::Tx<'_>) {
        self.rename = None;
        tx.focus("tree-edit");
    }

    fn can_move(&self, direction: isize) -> bool {
        self.rename.is_none()
            && self.visible_selected().is_some()
            && siblings(&self.nodes, &self.selected).is_some_and(|nodes| {
                nodes
                    .iter()
                    .position(|node| node.id == self.selected)
                    .and_then(|i| i.checked_add_signed(direction))
                    .is_some_and(|destination| destination < nodes.len())
            })
    }

    fn reorder(&mut self, direction: isize, tx: &mut ui::Tx<'_>) {
        if !self.can_move(direction) {
            return;
        }
        let nodes = siblings_mut(&mut self.nodes, &self.selected).unwrap();
        let index = nodes
            .iter()
            .position(|node| node.id == self.selected)
            .unwrap();
        nodes.swap(index, index.checked_add_signed(direction).unwrap());
        tx.focus("tree-edit");
    }

    fn toggle(&mut self, id: String, open: bool) {
        if open {
            if !self.expanded.contains(&id) {
                if id == "archive"
                    && matches!(
                        self.lazy,
                        Some(ui::TreeLoadState::Unloaded | ui::TreeLoadState::Failed(_))
                    )
                {
                    self.lazy = Some(ui::TreeLoadState::Loading);
                }
                self.expanded.push(id);
            }
        } else {
            self.expanded.retain(|key| key != &id);
        }
    }

    fn complete_load(&mut self) {
        if self.lazy == Some(ui::TreeLoadState::Loading) {
            if let Some(archive) = self.nodes.iter_mut().find(|node| node.id == "archive") {
                archive.children = vec![ui::TreeNode::new("archived", "Registro local")];
                self.lazy = None;
            }
        }
    }
}

pub(crate) struct State {
    scene: u8,
    selected: usize,
    page: usize,
    total: usize,
    step: usize,
    validated: [bool; 4],
    crumbs_compact: bool,
    crumb_depth: usize,
    crumbs_open: bool,
    message: String,
    expanded: Vec<String>,
    tree_id: String,
    remove: bool,
    tree_demo: Option<TreeDemo>,
    menu_path: Vec<String>,
    popover_open: bool,
    popover_filter: bool,
    edit_demo: Option<TreeEdit>,
}
impl State {
    pub(crate) fn new(scene: u8) -> Self {
        Self {
            scene,
            selected: 0,
            page: 1,
            total: 12,
            step: 0,
            validated: [false; 4],
            crumbs_compact: false,
            crumb_depth: 4,
            crumbs_open: false,
            message: String::new(),
            expanded: vec!["projects".into()],
            tree_id: "alpha".into(),
            remove: false,
            tree_demo: None,
            edit_demo: None,
            menu_path: vec![],
            popover_open: false,
            popover_filter: false,
        }
    }
    pub(crate) fn menubar_open(nested: bool) -> Self {
        let mut state = Self::new(98);
        state.menu_path = if nested {
            vec!["arquivo".into(), "compartilhar".into(), "nuvem".into()]
        } else {
            vec!["arquivo".into()]
        };
        state
    }
    pub(crate) fn popover_open() -> Self {
        let mut state = Self::new(163);
        state.popover_open = true;
        state
    }
    pub(crate) fn tree_edit() -> Self {
        let mut s = Self::new(34);
        s.edit_demo = Some(TreeEdit::new());
        s
    }
    pub(crate) fn tree_virtual() -> Self {
        let mut s = Self::new(34);
        s.tree_id = "projects".into();
        s.tree_demo = Some(TreeDemo {
            nodes: vec![
                ui::TreeNode::new("projects", "Projetos").children(
                    (0..10_000)
                        .map(|i| {
                            ui::TreeNode::new(format!("record-{i:05}"), format!("Registro {i:05}"))
                        })
                        .collect(),
                ),
                ui::TreeNode::new("archive", "Arquivo"),
            ],
            lazy: None,
        });
        s
    }
    pub(crate) fn tree_lazy(state: ui::TreeLoadState) -> Self {
        let mut s = Self::new(34);
        s.expanded = vec!["archive".into()];
        s.tree_id = "archive".into();
        s.tree_demo = Some(TreeDemo {
            nodes: vec![
                ui::TreeNode::new("archive", "Arquivo"),
                ui::TreeNode::new("local", "Local"),
            ],
            lazy: Some(state),
        });
        s
    }
}
fn caption(t: &ui::Theme, words: impl Into<String>) -> ui::Node {
    ui::text(words).color(t.tone().text).wrap()
}
fn action(
    t: &ui::Theme,
    key: &str,
    label: &str,
    f: impl Fn(&mut State, &mut ui::Tx<'_>) + 'static,
) -> ui::Node {
    ui::Button::row(key, label)
        .on_press(move |s: &mut super::State, tx| f(&mut s.navigation, tx))
        .build(t)
}
fn tree_edit_view<S: 'static>(
    host: &TreeEdit,
    t: &ui::Theme,
    access: fn(&mut S) -> &mut TreeEdit,
) -> ui::Node {
    let mut tree = ui::Tree::new(
        "tree-edit",
        "Projetos edit\u{e1}veis fict\u{ed}cios",
        &host.nodes,
    )
    .expanded(&host.expanded)
    .selected(Some(&host.selected))
    .kind_badges(true)
    .virtual_rows::<S>(264.)
    .on_pick(move |s: &mut S, id, _| access(s).selected = id)
    .on_toggle(move |s: &mut S, id, open, _| access(s).toggle(id, open));
    if let Some(lazy) = &host.lazy {
        tree = tree.lazy_branch("archive", lazy.clone());
    }
    let mut body = ui::col()
        .w_full()
        .max_w(680.)
        .gap(tok::SPACE.s)
        .child(tree.build(t))
        .child(caption(
            t,
            host.visible_selected().map_or_else(
                || "Selecione um item vis\u{ed}vel".into(),
                |node| format!("Selecionado: {}", node.label),
            ),
        ))
        .child(
            ui::Button::row("tree-edit-rename", "Renomear")
                .disabled(host.rename.is_some() || host.visible_selected().is_none())
                .on_press(move |s: &mut S, tx| access(s).begin_rename(tx))
                .build(t),
        )
        .child(
            ui::Button::row("tree-edit-up", "Mover acima")
                .disabled(!host.can_move(-1))
                .on_press(move |s: &mut S, tx| access(s).reorder(-1, tx))
                .build(t),
        )
        .child(
            ui::Button::row("tree-edit-down", "Mover abaixo")
                .disabled(!host.can_move(1))
                .on_press(move |s: &mut S, tx| access(s).reorder(1, tx))
                .build(t),
        );
    if let Some(draft) = &host.rename {
        let mut field = ui::TextField::new("tree-edit-name", &draft.value, false)
            .label("Novo nome")
            .on_edit(move |s: &mut S| &mut access(s).rename.as_mut().unwrap().value)
            .on_submit(move |s: &mut S, tx| access(s).save(tx));
        if !draft.error.is_empty() {
            field = field.error(&draft.error);
        }
        let editor = ui::col()
            .w_full()
            .gap(tok::SPACE.s)
            .role(ui::Role::Group)
            .label("Editar nome")
            .child(caption(t, format!("Renomear item: {}", draft.id)))
            .child(field.build(t))
            .child(
                ui::Button::primary_row("tree-edit-save", "Salvar nome")
                    .on_press(move |s: &mut S, tx| access(s).save(tx))
                    .build(t),
            )
            .child(
                ui::Button::row("tree-edit-cancel", "Cancelar")
                    .on_press(move |s: &mut S, tx| access(s).cancel(tx))
                    .build(t),
            );
        // Preview is scoped to the editor, including its focused TextField. Rune guards IME first.
        body = body.child(ui::bridge::node(ui::bridge::el(editor).on_key_preview(
            move |s: &mut S, event, tx| {
                if event.key != r::Key::Escape {
                    return false;
                }
                access(s).cancel(&mut ui::bridge::tx(tx));
                true
            },
        )));
    }
    if host.lazy == Some(ui::TreeLoadState::Loading) {
        body = body.child(
            ui::Button::row("tree-edit-load", "Concluir carga fict\u{ed}cia")
                .on_press(move |s: &mut S, _| access(s).complete_load())
                .build(t),
        );
    }
    body
}

fn screen(s: &State, cx: &ui::Ctx) -> ui::Node {
    let t = ui::Theme::new(cx.system_dark, ui::Accent::Blue);
    let name = match s.scene {
        28 => "Tabs",
        29 => "BottomNav",
        30 => "Stepper",
        31 => "Pagination",
        32 => "Breadcrumbs",
        33 => "Link",
        34 => "Tree",
        98 => "Menubar",
        163 => "Popover",
        _ => "Navigation",
    };
    let mut body = ui::col().gap(tok::SPACE.m).w_full();
    let mut layer = Vec::new();
    match s.scene {
        28 => {
            let items = [
                ui::NavItem::new("overview", "Visão geral"),
                ui::NavItem::new("notes", "Anotações"),
                ui::NavItem::new("history", "Histórico completo de atividades"),
                ui::NavItem::new("off", "Indisponível").disabled(true),
            ];
            let mut tabs = ui::Tabs::new("g-tabs", "Seções", &items)
                .selected(Some(s.selected))
                .on_pick(|root: &mut super::State, i, _| {
                    let s = &mut root.navigation;
                    s.selected = i
                });
            for (i, item) in items.iter().enumerate() {
                tabs = tabs.panel(
                    i,
                    ui::col()
                        .gap(12.)
                        .pad(12.)
                        .fill(t.tone().card)
                        .radius(tok::RADIUS.card)
                        .child(caption(&t, format!("Painel fictício: {}", item.label)))
                        .child(action(
                            &t,
                            &format!("g-panel-{i}"),
                            "Selecionar contexto",
                            |s, _| s.message = "Contexto selecionado".into(),
                        )),
                );
            }
            body = body.child(tabs.build(&t));
        }
        29 => {
            let items = [
                ui::NavItem::new("today", "Hoje").icon(&ui::icons::HOJE),
                ui::NavItem::new("tasks", "Tarefas").icon(&ui::icons::TAREFAS),
                ui::NavItem::new("projects", "Projetos de exemplo").icon(&ui::icons::PROJETOS),
                ui::NavItem::new("agents", "Agentes")
                    .icon(&ui::icons::AGENTES)
                    .disabled(true),
            ];
            body = body
                .child(caption(
                    &t,
                    format!(
                        "Contexto fictício: {}",
                        items[s.selected.min(items.len() - 1)].label
                    ),
                ))
                .child(
                    ui::BottomNav::new("g-nav", "Navegação inferior", &items)
                        .selected(Some(s.selected))
                        .on_pick(|root: &mut super::State, i, _| {
                            let s = &mut root.navigation;
                            s.selected = i
                        })
                        .build(&t),
                );
        }
        30 => {
            let reachable = s
                .validated
                .iter()
                .take_while(|&&valid| valid)
                .count()
                .min(3);
            let steps: Vec<_> = ["Contexto", "Filtros", "Revisão", "Resumo"]
                .into_iter()
                .enumerate()
                .map(|(i, l)| {
                    ui::StepItem::new(
                        format!("{i}"),
                        l,
                        if i == s.step {
                            ui::StepStatus::Current
                        } else if s.validated[i] {
                            ui::StepStatus::Completed
                        } else {
                            ui::StepStatus::Pending
                        },
                    )
                    .disabled(i > reachable)
                })
                .collect();
            let next_disabled = !s.validated[s.step] || s.step >= 3;
            body = body
                .max_w(620.)
                .child(
                    ui::Stepper::new("g-steps", "Etapas", &steps, s.step)
                        .horizontal(true)
                        .on_pick(|root: &mut super::State, i, _| {
                            let s = &mut root.navigation;
                            s.step = i;
                        })
                        .build(&t),
                )
                .child(action(
                    &t,
                    "g-validate",
                    if s.validated[s.step] {
                        "Dados válidos ✓"
                    } else {
                        "Validar dados fictícios"
                    },
                    |s, _| s.validated[s.step] = !s.validated[s.step],
                ))
                .child(ui::bridge::node(
                    r::row()
                        .key("g-next")
                        .role("button")
                        .label("Avançar")
                        .w_fit()
                        .min_h(34.)
                        .padding(tok::SPACE.m)
                        .center()
                        .radius(tok::RADIUS.control)
                        .fill(ui::bridge::color(t.tone().accent))
                        .focusable(true)
                        .focus_ring(3., 2., ui::bridge::color(t.tone().accent_text))
                        .press_on_return()
                        .on_press(|root: &mut super::State| {
                            let s = &mut root.navigation;
                            if s.validated[s.step] && s.step < 3 {
                                s.step += 1;
                            }
                        })
                        .disabled(next_disabled)
                        .layer_opacity(if next_disabled { 0.55 } else { 1. })
                        .child(
                            r::text("Avançar")
                                .font(ui::bridge::text_style(tok::TYPE.ui_strong))
                                .color(ui::bridge::color(t.tone().on_accent))
                                .a11y_hidden(),
                        ),
                ));
        }
        31 => {
            body = body
                .child(caption(
                    &t,
                    if s.total == 0 {
                        "Sem itens".into()
                    } else {
                        format!("Página {} de {}", s.page, s.total)
                    },
                ))
                .child(
                    ui::Pagination::new("g-pages", "Páginas", s.page, s.total)
                        .on_pick(|root: &mut super::State, i, _| {
                            let s = &mut root.navigation;
                            s.page = i
                        })
                        .build(&t),
                )
                .child(action(&t, "g-empty", "Alternar lista vazia", |s, _| {
                    s.total = if s.total == 0 { 12 } else { 0 };
                    s.page = if s.total == 0 { 0 } else { 1 };
                }));
        }
        32 => {
            let crumbs = [
                ui::Crumb::new("home", "Início"),
                ui::Crumb::new("team", "Equipe de exemplo"),
                ui::Crumb::new("project", "Projeto fictício"),
                ui::Crumb::new("doc", "Revisão de material"),
            ];
            body = body
                .child(
                    ui::Breadcrumbs::new("g-path", &crumbs[..s.crumb_depth])
                        .compact(s.crumbs_compact)
                        .expanded(s.crumbs_open)
                        .on_expand(|root: &mut super::State, on, _| {
                            let s = &mut root.navigation;
                            s.crumbs_open = on
                        })
                        .on_pick(|root: &mut super::State, id, tx| {
                            let s = &mut root.navigation;
                            s.message = format!("Contexto: {id}");
                            s.crumb_depth = match id.as_str() {
                                "home" => 1,
                                "team" => 2,
                                "project" => 3,
                                _ => 4,
                            };
                            s.crumbs_open = false;
                            tx.focus("g-path-destination");
                        })
                        .build(&t),
                )
                .child(
                    ui::text(crumbs[s.crumb_depth - 1].label.clone())
                        .key("g-path-destination")
                        .role(ui::Role::Heading)
                        .focusable(true)
                        .style(tok::TYPE.headline)
                        .color(t.tone().text),
                )
                .on_layout(|root: &mut super::State, rect| {
                    let s = &mut root.navigation;
                    let compact = rect.w < 480.;
                    if compact != s.crumbs_compact {
                        s.crumbs_compact = compact;
                        s.crumbs_open = false;
                    }
                });
        }
        33 => {
            body = body
                .child(
                    ui::Link::new("g-link", "Abrir conteúdo local")
                        .on_activate(|root: &mut super::State, _| {
                            let s = &mut root.navigation;
                            s.message = "Conteúdo local selecionado".into()
                        })
                        .build(&t),
                )
                .child(
                    ui::Link::new("g-link-disabled", "Destino indisponível")
                        .disabled(true)
                        .on_activate(|root: &mut super::State, _| {
                            let s = &mut root.navigation;
                            s.message = "Não deveria abrir".into()
                        })
                        .build(&t),
                );
        }
        34 if s.edit_demo.is_some() => {
            body = body.child(tree_edit_view(
                s.edit_demo.as_ref().unwrap(),
                &t,
                |root: &mut super::State| root.navigation.edit_demo.as_mut().unwrap(),
            ));
        }
        34 if s.tree_demo.is_some() => {
            let demo = s.tree_demo.as_ref().expect("tree demo");
            let mut tree = ui::Tree::new("g-tree", "Projetos fictícios", &demo.nodes)
                .expanded(&s.expanded)
                .selected(Some(&s.tree_id))
                .virtual_rows::<super::State>(264.)
                .on_toggle(|root: &mut super::State, id, open, _| {
                    let s = &mut root.navigation;
                    if open {
                        if !s.expanded.contains(&id) {
                            s.expanded.push(id.clone());
                        }
                    } else {
                        s.expanded.retain(|v| v != &id);
                    }
                    if id == "archive"
                        && open
                        && let Some(demo) = &mut s.tree_demo
                        && demo.lazy.is_some()
                    {
                        // Synthetic host state only: no request or external operation.
                        demo.lazy = Some(ui::TreeLoadState::Loading);
                    }
                })
                .on_pick(|root: &mut super::State, id, _| root.navigation.tree_id = id);
            if let Some(state) = &demo.lazy {
                tree = tree.lazy_branch("archive", state.clone());
                body = body.child(caption(
                    &t,
                    "Estado local da amostra · feche e abra o ramo para tentar de novo.",
                ));
            } else if demo.nodes[0].id == "projects" {
                body = body.child(caption(
                    &t,
                    "10.000 registros fictícios · viewport virtual de altura limitada",
                ));
            }
            body = body.child(tree.build(&t));
            if matches!(&demo.lazy, Some(ui::TreeLoadState::Loading)) {
                body = body.child(action(&t, "g-load", "Concluir amostra", |s, _| {
                    if let Some(demo) = &mut s.tree_demo {
                        demo.lazy = None;
                        demo.nodes[0].children =
                            vec![ui::TreeNode::new("sample", "Registro carregado")];
                    }
                }));
            }
            body = body.child(caption(&t, format!("ID selecionado: {}", s.tree_id)));
        }
        34 => {
            let mut children = vec![
                ui::TreeNode::new("alpha", "Alfa"),
                ui::TreeNode::new("beta", "Beta")
                    .children(vec![ui::TreeNode::new("note", "Anotações")]),
            ];
            if s.remove {
                children.retain(|x| x.id != "alpha");
            }
            let nodes = [
                ui::TreeNode::new("projects", "Projetos").children(children),
                ui::TreeNode::new("archive", "Arquivo"),
            ];
            body = body
                .child(
                    ui::Tree::new("g-tree", "Projetos fictícios", &nodes)
                        .expanded(&s.expanded)
                        .selected(Some(&s.tree_id))
                        .kind_badges(true)
                        .on_toggle(|root: &mut super::State, id, on, _| {
                            let s = &mut root.navigation;
                            if on {
                                s.expanded.push(id)
                            } else {
                                s.expanded.retain(|v| v != &id)
                            }
                        })
                        .on_pick(|root: &mut super::State, id, _| {
                            let s = &mut root.navigation;
                            s.tree_id = id
                        })
                        .build(&t),
                )
                .child(action(&t, "g-remove", "Alternar nó Alfa", |s, tx| {
                    s.remove = !s.remove;
                    if s.remove && s.tree_id == "alpha" {
                        s.tree_id = "projects".into();
                        tx.focus("g-tree-row-8-projects");
                    }
                }))
                .child(caption(&t, format!("ID selecionado: {}", s.tree_id)));
        }
        98 => {
            use ui::MenuTreeItem as Item;
            let menu = ui::Menubar::new(
                "g-menubar",
                "Menu do projeto",
                vec![
                    Item::new("arquivo", "Arquivo").submenu(vec![
                        Item::new("novo", "Novo"),
                        Item::new("indisponivel", "Indispon\u{ed}vel").disabled(true),
                        Item::new("compartilhar", "Compartilhar").submenu(vec![
                            Item::new("email", "E-mail"),
                            Item::new("nuvem", "Nuvem").submenu(vec![Item::new("drive", "Drive")]),
                        ]),
                        Item::new("salvar", "Salvar"),
                    ]),
                    Item::new("editar", "Editar").submenu(vec![Item::new("desfazer", "Desfazer")]),
                    Item::new("ajuda", "Ajuda")
                        .disabled(true)
                        .submenu(vec![Item::new("sobre", "Sobre")]),
                ],
            )
            .open_path(&s.menu_path)
            .on_root_change(|root: &mut super::State, id, _| {
                root.navigation.menu_path = id.into_iter().map(str::to_owned).collect();
            })
            .on_submenu_change(|root: &mut super::State, path, open| {
                let state = &mut root.navigation;
                if open {
                    state.menu_path = path.to_vec();
                } else if state.menu_path.starts_with(path) {
                    state.menu_path.truncate(path.len().saturating_sub(1));
                }
            })
            .on_pick(|root: &mut super::State, id, _| {
                root.navigation.message = format!("A\u{e7}\u{e3}o local: {id}");
                root.navigation.menu_path.clear();
            })
            .build(&t, &mut layer);
            body = body
                .child(caption(
                    &t,
                    "Use as setas para navegar e Escape para voltar.",
                ))
                .child(menu);
        }
        163 => {
            let trigger = action(&t, "g-popover-open", "Filtros", |s, _| {
                s.popover_open = !s.popover_open
            })
            .w(120.);
            let content = ui::col()
                .gap(tok::SPACE.s)
                .w_full()
                .child(caption(&t, "Prefer\u{ea}ncia de exemplo"))
                .child(action(
                    &t,
                    "g-popover-filter",
                    if s.popover_filter { "Ativo" } else { "Inativo" },
                    |s, _| s.popover_filter = !s.popover_filter,
                ))
                .child(action(&t, "g-popover-apply", "Aplicar", |s, _| {
                    s.message = format!(
                        "Filtro aplicado: {}",
                        if s.popover_filter { "ativo" } else { "inativo" }
                    );
                    s.popover_open = false;
                }));
            let popover = ui::Popover::new("g-popover", "Filtros locais", trigger, content)
                .open(s.popover_open)
                .on_close(|root: &mut super::State, _| root.navigation.popover_open = false)
                .build(&t, &mut layer);
            body = body
                .child(caption(&t, "Abra os filtros e teste a prefer\u{ea}ncia."))
                .child(popover);
        }
        _ => {}
    }
    let base = ui::col()
        .w_full()
        .h_full()
        .fill(t.tone().page)
        .pad(tok::SPACE.l)
        .gap(tok::SPACE.l)
        .child(
            ui::text(format!(
                "{} · {name}",
                if s.scene == 163 { 63 } else { s.scene }
            ))
            .style(tok::TYPE.headline)
            .role(ui::Role::Heading)
            .color(t.tone().text),
        )
        .child(caption(
            &t,
            "Sync Labs UI · Candidata provisória · Sem voto",
        ))
        .child(body)
        .child(caption(&t, s.message.clone()));
    if matches!(s.scene, 98 | 163) {
        ui::root(base, layer)
    } else {
        base
    }
}
pub(crate) fn view(s: &super::State, cx: &mut r::Cx<super::State>) -> r::El {
    let s = &s.navigation;
    ui::bridge::el(screen(s, &ui::bridge::ctx(cx)))
}

impl Default for State {
    fn default() -> Self {
        Self::new(28)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui::testing::Harness;

    #[test]
    fn n01_menu_and_popover_scenes_drive_host_state() {
        let mut state = super::super::State::default();
        state.navigation = State::new(98);
        let mut h = Harness::new(
            state,
            |s, cx| screen(&s.navigation, cx),
            (800., 600.),
            false,
        );
        h.press("g-menubar-root-6172717569766f-trigger");
        h.frame(1.);
        h.press("g-menubar-item-6e6f766f");
        h.frame(1.);
        assert_eq!(h.state().navigation.message, "A\u{e7}\u{e3}o local: novo");
        assert!(h.state().navigation.menu_path.is_empty());
        h.update(|s, _| s.navigation = State::new(163));
        h.frame(1.);
        h.press("g-popover-open");
        h.frame(1.);
        h.press("g-popover-filter");
        h.frame(1.);
        h.press("g-popover-apply");
        h.frame(1.);
        assert_eq!(h.state().navigation.message, "Filtro aplicado: ativo");
        assert!(!h.state().navigation.popover_open);
    }

    #[test]
    fn tree_scene_shows_right_aligned_node_kinds() {
        let mut state = super::super::State::default();
        state.navigation = State::new(34);
        let mut h = Harness::new(
            state,
            |s, cx| screen(&s.navigation, cx),
            (360., 800.),
            false,
        );
        let group = h
            .find("g-tree-row-8-projects-kind")
            .expect("group kind label");
        let leaf = h.find("g-tree-row-5-alpha-kind").expect("leaf kind label");
        assert_eq!(group.text, "Grupo");
        assert_eq!(leaf.text, "Item");
        assert!((group.rect.x + group.rect.w - leaf.rect.x - leaf.rect.w).abs() < 0.5);
        assert!(h.find("g-tree-row-5-alpha-leaf-marker").is_some());
        h.press("g-tree-row-4-beta-toggle");
        h.frame(1.);
        assert!(h.state().navigation.expanded.contains(&"beta".to_owned()));
        assert_eq!(h.find("g-tree-row-4-note-kind").unwrap().text, "Item");
        h.press("g-tree-row-4-note");
        assert_eq!(h.state().navigation.tree_id, "note");
    }
}

#[cfg(test)]
mod tree_edit_tests {
    use super::*;
    use ui::testing::{Harness, Key};

    fn tree_harness() -> Harness<TreeEdit> {
        Harness::new(
            TreeEdit::new(),
            |s, cx| tree_edit_view(s, &ui::Theme::new(cx.system_dark, ui::Accent::Blue), |s| s),
            (360., 1000.),
            false,
        )
    }

    #[test]
    fn tree_edit_rename_and_sibling_reorder_preserve_identity_and_focus() {
        let mut h = tree_harness();
        assert_eq!(h.find("tree-edit").unwrap().role, "tree");
        assert_eq!(h.state().selected, "beta");
        h.press("tree-edit-rename");
        h.frame(0.);
        assert!(h.find("tree-edit-name-input").unwrap().focused);
        h.key(Key::Ctrl('a'));
        h.paste("   ");
        h.press("tree-edit-save");
        assert_eq!(h.state().nodes[0].children[1].label, "Beta");
        assert!(h.find("tree-edit-name-error").is_some());
        h.key(Key::Ctrl('a'));
        h.paste("  Beta revisado  ");
        h.key(Key::Enter);
        h.frame(0.);
        assert_eq!(h.state().nodes[0].children[1].id, "beta");
        assert_eq!(h.state().nodes[0].children[1].label, "  Beta revisado  ");
        assert!(h.state().rename.is_none());
        assert!(h.find("tree-edit").unwrap().focused);
        h.press("tree-edit-up");
        h.frame(0.);
        assert_eq!(
            h.state().nodes[0]
                .children
                .iter()
                .map(|n| n.id.as_str())
                .collect::<Vec<_>>(),
            ["beta", "alpha", "gamma"]
        );
        assert_eq!(h.state().selected, "beta");
        assert_eq!(h.state().nodes[0].children[0].children[0].id, "note");
        assert!(h.find("tree-edit").unwrap().focused);
        h.press("tree-edit-up");
        assert_eq!(h.state().nodes[0].children[0].id, "beta");
        h.update(|_, tx| tx.focus("tree-edit"));
        h.key(Key::Down);
        h.frame(0.);
        assert_eq!(h.state().selected, "alpha");
        h.update(|_, tx| tx.focus("tree-edit-down"));
        h.key(Key::Space);
        h.frame(0.);
        assert_eq!(
            h.state().nodes[0]
                .children
                .iter()
                .map(|n| n.id.as_str())
                .collect::<Vec<_>>(),
            ["beta", "gamma", "alpha"]
        );
        assert_eq!(h.state().selected, "alpha");
        h.update(|s, _| s.expanded.clear());
        h.frame(0.);
        h.press("tree-edit-rename");
        assert!(h.state().rename.is_none());
        assert_eq!(h.state().selected, "alpha");
    }

    #[test]
    fn tree_edit_cancel_stale_target_and_lazy_branch_are_host_owned() {
        let mut h = tree_harness();
        h.press("tree-edit-rename");
        h.key(Key::Ctrl('a'));
        h.paste("discard");
        h.press("tree-edit-row-5-alpha");
        assert_eq!(h.state().selected, "alpha");
        assert_eq!(h.state().rename.as_ref().unwrap().id, "beta");
        h.update(|_, tx| tx.focus("tree-edit-name-input"));
        h.key(Key::Escape);
        h.frame(0.);
        assert!(h.find("tree-edit").unwrap().focused);
        assert_eq!(h.state().nodes[0].children[1].label, "Beta");
        assert!(h.state().rename.is_none());
        h.press("tree-edit-rename");
        h.key(Key::Ctrl('a'));
        h.paste("Alpha updated");
        h.press("tree-edit-row-4-beta");
        h.press("tree-edit-save");
        assert_eq!(h.state().nodes[0].children[0].label, "Alpha updated");
        assert_eq!(h.state().nodes[0].children[1].label, "Beta");
        assert_eq!(h.state().selected, "beta");
        h.press("tree-edit-row-5-alpha");
        h.press("tree-edit-rename");
        h.update(|s, _| s.nodes[0].children.retain(|n| n.id != "alpha"));
        h.frame(0.);
        h.press("tree-edit-save");
        assert!(h.state().rename.is_some());
        assert!(h.find("tree-edit-name-error").is_some());
        h.press("tree-edit-cancel");

        h.update(|s, tx| {
            s.selected = "archive".into();
            tx.focus("tree-edit");
        });
        h.key(Key::Right);
        h.frame(0.);
        assert_eq!(h.state().lazy, Some(ui::TreeLoadState::Loading));
        h.press("tree-edit-load");
        h.frame(1.);
        assert!(h.state().lazy.is_none());
        assert_eq!(h.state().nodes[1].children[0].id, "archived");
        assert!(h.find("tree-edit-row-8-archived").is_some());
    }
}
