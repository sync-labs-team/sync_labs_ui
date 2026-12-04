use crate::button::act;
use crate::select::option_row;
use crate::theme::colour;
use crate::{Node, TextEdit, TextField, Theme, Tx, fold_matches};
use rune as r;
use std::rc::Rc;
use sync_labs_ui_core::fields::results_current_generation;
use sync_labs_ui_tokens as tok;

/// Application-owned query/results, with explicit stale-response guard and selection.
/// ```
/// use sync_labs_ui_rune::{SuggestionSearch,TextEdit,Theme,Accent};
/// let edit=TextEdit::new("ca");
/// let _=SuggestionSearch::new("search","Find",&edit,&["Cafe"]).open(true).build(&Theme::new(false,Accent::Blue));
/// ```
pub struct SuggestionSearch<'a> {
    key: String,
    label: String,
    edit: &'a TextEdit,
    items: Vec<String>,
    result_query: Option<String>,
    request_generation: Option<u64>,
    result_generation: Option<u64>,
    show_all_when_empty: bool,
    disabled_indices: Vec<usize>,
    dismiss: Option<Box<dyn FnOnce(r::El) -> r::El>>,
    loading: bool,
    open: bool,
    disabled: bool,
    query: Option<Box<dyn FnOnce(TextField) -> TextField>>,
    pick: Option<Rc<dyn Fn(r::El, usize) -> r::El>>,
    navigate: Option<Box<dyn FnOnce(r::El, String) -> r::El>>,
    close: Option<Rc<dyn Fn(r::El) -> r::El>>,
    reopen: Option<Box<dyn FnOnce(r::El) -> r::El>>,
}
impl<'a> SuggestionSearch<'a> {
    pub fn new<T: AsRef<str>>(
        key: impl Into<String>,
        label: impl Into<String>,
        edit: &'a TextEdit,
        items: &[T],
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            edit,
            items: items.iter().map(|s| s.as_ref().into()).collect(),
            result_query: None,
            request_generation: None,
            result_generation: None,
            show_all_when_empty: false,
            disabled_indices: vec![],
            dismiss: None,
            loading: false,
            open: false,
            disabled: false,
            query: None,
            pick: None,
            navigate: None,
            close: None,
            reopen: None,
        }
    }
    pub fn result_query(mut self, s: impl Into<String>) -> Self {
        self.result_query = Some(s.into());
        self
    }
    /// Required for async results; increment whenever a host starts a request.
    pub fn request_generation(mut self, generation: u64) -> Self {
        self.request_generation = Some(generation);
        self
    }
    pub fn result_generation(mut self, generation: u64) -> Self {
        self.result_generation = Some(generation);
        self
    }
    /// An editable select shows all options on empty; search prompts for text by default.
    pub fn show_all_when_empty(mut self, on: bool) -> Self {
        self.show_all_when_empty = on;
        self
    }
    pub fn disabled_indices(mut self, indices: &[usize]) -> Self {
        self.disabled_indices = indices.to_vec();
        self
    }
    pub fn loading(mut self, b: bool) -> Self {
        self.loading = b;
        self
    }
    pub fn open(mut self, b: bool) -> Self {
        self.open = b;
        self
    }
    pub fn disabled(mut self, b: bool) -> Self {
        self.disabled = b;
        self
    }
    pub fn on_query<S: 'static>(
        mut self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        f: impl Fn(&mut S, String, &mut Tx<'_>) + 'static,
    ) -> Self {
        let access = Rc::new(access);
        let a = access.clone();
        self.query = Some(Box::new(move |field| {
            field.on_edit(move |s| a(s)).map_input(move |el| {
                el.on_input_change(move |s: &mut S, tx| {
                    let q = access(s).text().to_owned();
                    f(s, q, &mut Tx::new(tx));
                })
            })
        }));
        self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        let input = format!("{}-input", self.key);
        self.navigate = Some(Box::new(move |el, first| {
            el.on_input_key(move |_: &mut S, ev, tx| {
                if matches!(ev.key, r::Key::Down | r::Key::Up) {
                    tx.focus(first.clone(), true);
                    true
                } else {
                    false
                }
            })
        }));
        self.pick = Some(Rc::new(move |el, i| {
            let f = f.clone();
            let k = input.clone();
            act(move |s: &mut S, tx| {
                f(s, i, tx);
                tx.focus(&k)
            })
            .apply(el)
        }));
        self
    }
    /// Up/Down on the closed editor requests reopening without selecting a result.
    pub fn on_open<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        self.reopen = Some(Box::new(move |el| {
            el.on_input_key(move |s: &mut S, ev, tx| {
                if !matches!(ev.key, r::Key::Up | r::Key::Down) {
                    return false;
                }
                f(s, &mut Tx::new(tx));
                true
            })
        }));
        self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx<'_>) + 'static) -> Self {
        let f = Rc::new(f);
        let input = format!("{}-input", self.key);
        let dismiss = f.clone();
        self.dismiss = Some(Box::new(move |el| {
            el.on_focus_within_change(move |s: &mut S, within, tx| {
                if !within {
                    dismiss(s, &mut Tx::new(tx));
                }
            })
        }));
        self.close = Some(Rc::new(move |el| {
            let f = f.clone();
            let k = input.clone();
            el.on_key(move |s: &mut S, ev, tx| {
                if ev.key != r::Key::Escape {
                    return false;
                }
                let mut tx = Tx::new(tx);
                f(s, &mut tx);
                tx.focus(&k);
                true
            })
        }));
        self
    }
    /// Restore the app's confirmed text on Escape or focus leaving the dropdown.
    pub fn on_cancel<S: 'static>(
        self,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
        confirmed: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx<'_>) + 'static,
    ) -> Self {
        let confirmed = confirmed.into();
        self.on_close(move |s, tx| {
            access(s).set_text(&confirmed);
            f(s, tx)
        })
    }
    pub fn build(self, t: &Theme) -> Node {
        let q = t.tone();
        let key = self.key;
        let open = self.open && !self.disabled;
        let current = match (
            &self.result_query,
            self.request_generation,
            self.result_generation,
        ) {
            (None, None, None) => true,
            (Some(q), Some(g), Some(r)) => results_current_generation(self.edit.text(), g, q, r),
            _ => false,
        };
        let prompt = self.edit.text().trim().is_empty() && !self.show_all_when_empty;
        let options: Vec<_> = self
            .items
            .into_iter()
            .enumerate()
            .filter(|(_, s)| fold_matches(s, self.edit.text()))
            .collect();
        let first = options
            .iter()
            .find(|(i, _)| !self.disabled_indices.contains(i))
            .map(|(i, _)| *i);
        let list_key = format!("{key}-options");
        let option_key = key.clone();
        let close = self.close.clone();
        let mut field = TextField::new(key.clone(), self.edit, self.disabled).label(self.label);
        if let Some(f) = self.query.filter(|_| !self.disabled) {
            field = f(field)
        }
        let result_key = first
            .filter(|_| open && current && !prompt && !self.loading && self.pick.is_some())
            .map(|i| format!("{key}-option-{i}"));
        let editor_key = key.clone();
        let labelled = self.edit.text().to_owned();
        field = field.map_input(move |el| {
            el.role("combobox")
                .expanded(open)
                .controls(format!("{editor_key}-options"))
                .a11y_value(labelled)
        });
        if let (Some(first), Some(navigate)) = (result_key, self.navigate) {
            field = field.map_input(move |el| navigate(el, first));
        }
        if !open
            && !self.disabled
            && let Some(reopen) = self.reopen
        {
            field = field.map_input(reopen);
        }
        // The input receives all edits and the combobox state.
        let mut input = field.build(t).el;
        if let Some(f) = close.as_ref() {
            input = f(input)
        }
        // The query input remains a Tab stop; the next stop is the first available result.
        let mut wrap = r::col().w_full().gap(tok::SPACE.xs).child(input);
        if open && let Some(dismiss) = self.dismiss {
            wrap = dismiss(wrap)
        }
        if open {
            let mut list = r::col()
                .key(list_key)
                .role("listbox")
                .focus_group()
                .w_full()
                .fill(colour(q.card))
                .radius(tok::RADIUS.field)
                .padding(tok::SPACE.xs);
            if prompt {
                list = list.child(
                    r::text("Digite para buscar")
                        .role("status")
                        .color(colour(q.text2)),
                );
            } else if self.loading || !current {
                list = list.child(r::text("Loading").role("status").color(colour(q.text2)));
            } else if options.is_empty() {
                list = list.child(r::text("No results").role("status").color(colour(q.text2)));
            } else {
                for (i, label) in options {
                    let mut row = option_row(format!("{option_key}-option-{i}"), label, false, t);
                    if let Some(f) = &close {
                        row = f(row)
                    }
                    if self.disabled_indices.contains(&i) || self.pick.is_none() {
                        row = row.disabled(true)
                    } else if let Some(f) = &self.pick {
                        row = f(row, i)
                    }
                    list = list.child(row)
                }
            }
            wrap = wrap.child(
                r::col()
                    .w_full()
                    .max_h(200.)
                    .scroll(r::ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(list),
            );
        }
        Node::from_el(wrap)
    }
}
/// Editable combobox uses the same query/result contract as suggestion search.
pub type Combobox<'a> = SuggestionSearch<'a>;
