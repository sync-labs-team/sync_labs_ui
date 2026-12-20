use crate::button::{Act, act, ring};
use crate::theme::{colour, spring, text_style};
use crate::{BarSize, Button, DropZone, Node, ProgressBar, Theme, Tx};
use rune as r;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    rc::Rc,
};
use sync_labs_ui_core::chart::unit;
use sync_labs_ui_tokens as tok;
/// Application-owned transfer display state, not a running transfer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UploadStatus {
    Queued,
    Uploading,
    Completed,
    Cancelled,
    Error(String),
}
impl UploadStatus {
    fn label(&self) -> &str {
        match self {
            Self::Queued => "Aguardando",
            Self::Uploading => "Enviando",
            Self::Completed => "Conclu\u{ed}do",
            Self::Cancelled => "Cancelado",
            Self::Error(_) => "Erro",
        }
    }
}
/// Display metadata only; name and size are provided by the app, never read from disk.
#[derive(Clone, Debug, PartialEq)]
pub struct UploadFile {
    pub id: String,
    pub name: String,
    pub size_bytes: Option<u64>,
    pub status: UploadStatus,
    pub progress: Option<f64>,
}
impl UploadFile {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        size_bytes: Option<u64>,
        status: UploadStatus,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            size_bytes,
            status,
            progress: None,
        }
    }
    pub fn progress(mut self, p: Option<f64>) -> Self {
        self.progress = p;
        self
    }
}
/// File selection and transfer *UI*. Native drop forwards paths to the host without reading them;
/// the library neither chooses files itself nor uploads them. The host owns validation and I/O.
/// ```
/// use sync_labs_ui_rune::{Upload,UploadFile,UploadStatus,Theme,Accent};
/// let files=[UploadFile::new("demo","sample.txt",Some(100),UploadStatus::Queued)];
/// let _=Upload::new("files","Attach files",&files).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct Upload<'a> {
    key: String,
    label: String,
    files: &'a [UploadFile],
    disabled: bool,
    reduced: bool,
    hover: bool,
    choose: Option<Act>,
    drop: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    cancel: Option<Rc<dyn Fn(Button, String) -> Button>>,
    retry: Option<Rc<dyn Fn(Button, String) -> Button>>,
    previews: HashMap<String, Node>,
    remove: Option<Rc<dyn Fn(Button, String) -> Button>>,
    drop_hover: Option<Box<dyn FnOnce(r::El) -> r::El>>,
}
impl<'a> Upload<'a> {
    pub fn new(key: impl Into<String>, label: impl Into<String>, files: &'a [UploadFile]) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            files,
            disabled: false,
            reduced: false,
            hover: false,
            choose: None,
            drop: None,
            cancel: None,
            retry: None,
            previews: HashMap::new(),
            remove: None,
            drop_hover: None,
        }
    }
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    pub fn reduced_motion(mut self, on: bool) -> Self {
        self.reduced = on;
        self
    }
    pub fn drag_hovered(mut self, on: bool) -> Self {
        self.hover = on;
        self
    }
    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.choose = Some(act(f));
        self
    }
    pub fn on_drop<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<PathBuf>, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.drop = Some(Box::new(move |el| {
            el.on_drop_files(move |s: &mut S, paths, tx| {
                if !paths.is_empty() {
                    f(s, paths.to_vec(), &mut Tx::new(tx))
                }
            })
        }));
        self
    }
    pub fn on_drag_hover<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        self.drop_hover = Some(Box::new(move |el| {
            el.on_drop_hover(move |s: &mut S, on, tx| f(s, on, &mut Tx::new(tx)))
        }));
        self
    }
    pub fn on_cancel<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.cancel = Some(Rc::new(move |button, id| {
            let f = f.clone();
            button.on_press(move |s: &mut S, tx| f(s, id.clone(), tx))
        }));
        self
    }
    pub fn on_retry<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.retry = Some(Rc::new(move |button, id| {
            let f = f.clone();
            button.on_press(move |s: &mut S, tx| f(s, id.clone(), tx))
        }));
        self
    }
    /// Attach a presentation-only, host-rendered preview to a stable file ID.
    /// Its dimensions and content belong to the host; no file is read by this widget.
    /// The host must supply a noninteractive node (decorative accessibility alone does not remove handlers).
    /// For repeated preview IDs the first preview wins. Unmatched IDs are ignored.
    pub fn preview(mut self, id: impl Into<String>, node: Node) -> Self {
        self.previews.entry(id.into()).or_insert(node);
        self
    }
    /// Request removal by host ID for any displayed file state.
    /// The host decides whether to remove the entry; this does not cancel or delete a file.
    pub fn on_remove<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.remove = Some(Rc::new(move |button, id| {
            let f = f.clone();
            button.on_press(move |s: &mut S, tx| f(s, id.clone(), tx))
        }));
        self
    }
    pub fn build(self, t: &Theme) -> Node {
        let key = self.key;
        let mut previews = self.previews;
        let q = t.tone();
        let can_choose = !self.disabled && self.choose.is_some();
        let can_drop = !self.disabled && self.drop.is_some();
        let prompt = match (can_choose, can_drop) {
            (true, true) => "Arraste arquivos ou escolha",
            (true, false) => "Escolha arquivos",
            (false, true) => "Arraste arquivos para esta área",
            (false, false) => "Seleção indisponível",
        };
        let mut choose = r::row()
            .key(format!("{key}-choose"))
            .role("button")
            .label("Escolher arquivos")
            .min_h(34.)
            .min_w(0.)
            .shrink()
            .padding(tok::SPACE.s)
            .center()
            .radius(tok::RADIUS.control)
            .fill(colour(q.accent))
            .hover(r::Color::BLACK.alpha(0.15))
            .child(
                r::text("Escolher arquivos")
                    .font(text_style(tok::TYPE.ui_strong))
                    .color(colour(q.on_accent))
                    .wrap_anywhere()
                    .shrink()
                    .a11y_hidden(),
            );
        if can_choose {
            if let Some(f) = self.choose {
                let calm = spring(tok::SPRING.press);
                choose = f.apply(
                    ring(choose, t, 2.)
                        .press_scale(0.95)
                        .press_motion(calm, calm),
                );
            }
        } else {
            choose = choose.disabled(true).layer_opacity(0.55);
        }
        let mut zone = r::col()
            .key(format!("{key}-zone"))
            .role("group")
            .label(prompt)
            .min_h(130.)
            .w_full()
            .padding(tok::SPACE.m)
            .gap(tok::SPACE.s)
            .items_center()
            .justify_center()
            .radius(tok::RADIUS.card)
            .border(
                2.,
                colour(if self.hover && can_drop {
                    q.accent_text
                } else {
                    q.text2
                }),
            )
            .border_dash(6., 4.)
            .fill(colour(if self.hover && can_drop {
                q.fill2
            } else {
                q.side
            }))
            .child(
                r::text(prompt)
                    .key(format!("{key}-prompt"))
                    .font(text_style(tok::TYPE.callout_strong))
                    .color(colour(q.text))
                    .wrap_anywhere()
                    .min_w(0.)
                    .shrink(),
            )
            .child(choose);
        if !self.disabled
            && let Some(bind) = self.drop
        {
            zone = bind(zone);
            if let Some(bind) = self.drop_hover {
                zone = bind(zone)
            }
        }
        let mut root = r::col()
            .key(key.clone())
            .role("group")
            .label(self.label.clone())
            .w_full()
            .gap(tok::SPACE.m)
            .child(
                r::text(self.label)
                    .font(text_style(tok::TYPE.section))
                    .color(colour(q.text))
                    .wrap_anywhere()
                    .shrink(),
            )
            .child(zone);
        // Reuse DropZone's static card list. It installs no drag/mount handler unless a host supplies release state.
        let mut list = DropZone::new(format!("{key}-list")).reduced_motion(self.reduced);
        let mut seen = HashSet::new();
        for file in self.files {
            if file.id.trim().is_empty() || !seen.insert(&file.id) {
                continue;
            }
            let id = &file.id;
            let prefix = format!("{key}-file-{id}");
            let status = file.status.label();
            let progress = unit(file.progress);
            let value = progress
                .map(|p| format!("{:.1}%", p * 100.).replace(".0%", "%"))
                .unwrap_or_else(|| "Progresso indisponivel".into());
            let bytes = file
                .size_bytes
                .map(|s| format!("{s} bytes"))
                .unwrap_or_else(|| "Tamanho indisponivel".into());
            let mut row = r::col()
                .key(prefix.clone())
                .role("group")
                .label(file.name.clone())
                .a11y_value(format!("{status}; {bytes}; {value}"))
                .w_full()
                .padding(tok::SPACE.m)
                .gap(tok::SPACE.s)
                .radius(tok::RADIUS.card)
                .fill(colour(q.card))
                .border(1., colour(q.sep))
                .child(
                    r::text(file.name.clone())
                        .key(format!("{prefix}-name"))
                        .font(text_style(tok::TYPE.callout_strong))
                        .color(colour(q.text))
                        .wrap_anywhere()
                        .min_w(0.)
                        .shrink(),
                )
                .child(
                    r::text(format!("{status} | {bytes}"))
                        .key(format!("{prefix}-status"))
                        .role("status")
                        .color(colour(q.text2))
                        .wrap_anywhere()
                        .min_w(0.)
                        .shrink(),
                );
            if let Some(preview) = previews.remove(id) {
                row = row.child(
                    crate::col()
                        .w_full()
                        .min_w(0.)
                        .clip(tok::RADIUS.control)
                        .child(preview.w_full().min_w(0.).decorative())
                        .el,
                );
            }
            if matches!(file.status, UploadStatus::Uploading | UploadStatus::Queued) {
                row = row.child(r::text(value.clone()).color(colour(q.text2)));
                if let Some(progress) = progress {
                    row = row.child(
                        ProgressBar::new(
                            format!("{prefix}-progress"),
                            (progress * 1000.).round() as usize,
                            1000,
                            BarSize::Panel,
                            format!("Progresso de {}", file.name),
                        )
                        .spoken(value)
                        .reduced_motion(self.reduced)
                        .build(t)
                        .el,
                    )
                }
                let mut b = Button::row(format!("{prefix}-cancel"), "Cancelar")
                    .disabled(self.disabled || self.cancel.is_none());
                if let Some(f) = &self.cancel {
                    b = f(b, id.clone())
                }
                row = row.child(b.build(t).el.label(format!("Cancelar {}", file.name)));
            }
            if let UploadStatus::Error(message) = &file.status {
                row = row.child(
                    r::text(message.clone())
                        .role("alert")
                        .color(colour(q.red_text))
                        .wrap_anywhere()
                        .min_w(0.)
                        .shrink(),
                );
                let mut b = Button::row(format!("{prefix}-retry"), "Tentar novamente")
                    .disabled(self.disabled || self.retry.is_none());
                if let Some(f) = &self.retry {
                    b = f(b, id.clone())
                }
                row = row.child(
                    b.build(t)
                        .el
                        .label(format!("Tentar novamente {}", file.name)),
                );
            }
            if let Some(remove) = &self.remove {
                let button =
                    Button::row(format!("{key}-remove-{id}"), "Remover").disabled(self.disabled);
                row = row.child(
                    remove(button, id.clone())
                        .build(t)
                        .el
                        .label(format!("Remover {}", file.name)),
                );
            }
            list = list.card(prefix, Node::from_el(row));
        }
        if seen.is_empty() {
            root = root.child(
                r::text("Nenhum arquivo")
                    .role("status")
                    .color(colour(q.text2)),
            )
        } else {
            root = root.child(list.build::<()>(t).el)
        }
        Node::from_el(root)
    }
}
