use crate::button::{Act, act};
use crate::select::option_row;
use crate::theme::{colour, text_style};
use crate::{Node, TextEdit, TextField, Theme, Tx, fold_matches};
use rune as r;
use std::{collections::HashSet, rc::Rc};
use sync_labs_ui_core::fields::results_current_generation;
use sync_labs_ui_tokens as tok;

/// Stable app-owned combobox option. Labels may repeat; IDs identify choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboChoice {
    pub id: String,
    pub label: String,
    pub group: Option<(String, String)>,
    pub disabled: bool,
}

impl ComboChoice {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            group: None,
            disabled: false,
        }
    }

    pub fn group(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.group = Some((id.into(), label.into()));
        self
    }

    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

type ChoicePick = Rc<dyn Fn(String, bool) -> Act>;

struct ChoiceMode {
    choices: Vec<ComboChoice>,
    selected: Vec<String>,
    multiple: bool,
    pick: Option<ChoicePick>,
}

struct ChoiceGroup {
    group: Option<(String, String)>,
    choices: Vec<ComboChoice>,
}

fn choice_key(prefix: &str, kind: &str, id: &str) -> String {
    format!("{prefix}-{kind}-{}-{id}", id.len())
}

fn valid_choice(choice: &ComboChoice) -> bool {
    !choice.id.trim().is_empty() && !choice.label.trim().is_empty()
}

impl ChoiceMode {
    /// First valid ID wins before filtering, group order/label from first
    /// occurrence, and items preserve host order within each group.
    fn groups(&self, query: &str) -> Vec<ChoiceGroup> {
        let mut seen = HashSet::new();
        let mut groups: Vec<ChoiceGroup> = Vec::new();
        for choice in &self.choices {
            if !valid_choice(choice) || !seen.insert(choice.id.as_str()) {
                continue;
            }
            let group = choice
                .group
                .as_ref()
                .filter(|(id, label)| !id.trim().is_empty() && !label.trim().is_empty());
            let pos = groups
                .iter()
                .position(|g| g.group.as_ref().map(|(id, _)| id) == group.map(|(id, _)| id));
            let index = pos.unwrap_or_else(|| {
                groups.push(ChoiceGroup {
                    group: group.cloned(),
                    choices: Vec::new(),
                });
                groups.len() - 1
            });
            if fold_matches(&choice.label, query) {
                groups[index].choices.push(choice.clone());
            }
        }
        groups.retain(|g| !g.choices.is_empty());
        groups
    }

    fn selected(&self, id: &str) -> bool {
        if self.multiple {
            self.selected.iter().any(|selected| selected == id)
        } else {
            // Even inconsistent supplied selection cannot expose two selected
            // options in single mode. The host remains the state authority.
            self.selected
                .iter()
                .find(|selected| {
                    self.choices.iter().any(|choice| {
                        valid_choice(choice) && choice.id.as_str() == selected.as_str()
                    })
                })
                .is_some_and(|selected| selected == id)
        }
    }
}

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
    choices: Option<ChoiceMode>,
    result_query: Option<String>,
    request_generation: Option<u64>,
    result_generation: Option<u64>,
    show_all_when_empty: bool,
    outlined: bool,
    placeholder: String,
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
            choices: None,
            result_query: None,
            request_generation: None,
            result_generation: None,
            show_all_when_empty: false,
            outlined: false,
            placeholder: String::new(),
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
    /// Use card surfaces outlined with the separator token, and highlight the
    /// first available result while the editor has focus.
    pub fn outlined(mut self, on: bool) -> Self {
        self.outlined = on;
        self
    }
    /// Placeholder shown when the editor is empty; accessible name stays the supplied label.
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = value.into();
        self
    }
    /// Opt into stable-ID grouped choices instead of the legacy index path.
    /// Blank IDs or labels are omitted, duplicate valid IDs use the first
    /// occurrence. Blank group IDs or labels mean ungrouped; a repeated
    /// valid group uses its first label.
    /// Results still obey the query/generation guard. The app owns selection,
    /// query and open state; no request or selection is performed on render.
    ///
    /// ```
    /// use sync_labs_ui_rune::{Combobox, ComboChoice, TextEdit, Theme, Accent};
    /// let edit = TextEdit::new("");
    /// let choices = [ComboChoice::new("a", "Alpha").group("team", "Team")];
    /// let _ = Combobox::from_choices("pick", "Project", &edit, &choices)
    ///     .show_all_when_empty(true).open(true).build(&Theme::new(false, Accent::Blue));
    /// ```
    pub fn from_choices(
        key: impl Into<String>,
        label: impl Into<String>,
        edit: &'a TextEdit,
        choices: &[ComboChoice],
    ) -> Self {
        let mut search = Self::new(key, label, edit, &[] as &[&str]);
        search.choices = Some(ChoiceMode {
            choices: choices.to_vec(),
            selected: Vec::new(),
            multiple: false,
            pick: None,
        });
        search
    }

    /// Host selection in stable-choice mode; missing IDs do not create options.
    pub fn selected_ids(mut self, ids: &[String]) -> Self {
        if let Some(choices) = &mut self.choices {
            choices.selected = ids.to_vec();
        }
        self
    }

    /// Stable-choice mode supports one or multiple selected IDs. Default single.
    pub fn multiple(mut self, on: bool) -> Self {
        if let Some(choices) = &mut self.choices {
            choices.multiple = on;
        }
        self
    }

    /// Explicit request to the host. Single mode requests true; multiple mode
    /// toggles the current selected state. This never replaces query/selection,
    /// closes the options, or interprets the label as an identity.
    pub fn on_select_choice<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, bool, &mut Tx<'_>) + 'static,
    ) -> Self {
        if let Some(choices) = &mut self.choices {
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
            choices.pick = Some(Rc::new(move |id, desired| {
                let f = f.clone();
                let key = input.clone();
                act(move |s: &mut S, tx| {
                    f(s, id.clone(), desired, tx);
                    tx.focus(&key);
                })
            }));
        }
        self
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
        let grouped = self.choices.is_some();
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
            let handle = move |s: &mut S, ev: &r::KeyEvent, tx: &mut r::Tx| {
                if ev.key != r::Key::Escape {
                    return false;
                }
                let mut tx = Tx::new(tx);
                f(s, &mut tx);
                tx.focus(&k);
                true
            };
            if grouped {
                // The editable field's normal key route owns Escape and
                // blurs before a bubbling handler can preserve its focus.
                // Preview runs after Rune's IME composition guard, before
                // the text editor, and is installed only while open.
                el.on_key_preview(handle)
            } else {
                el.on_key(handle)
            }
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
        let groups = self
            .choices
            .as_ref()
            .map(|choices| choices.groups(self.edit.text()));
        let first = options
            .iter()
            .find(|(i, _)| !self.disabled_indices.contains(i))
            .map(|(i, _)| *i);
        let list_key = format!("{key}-options");
        let option_key = key.clone();
        let close = self.close.clone();
        let grouped = self.choices.is_some();
        let viewport_label = format!("{} options", self.label);
        let mut field = TextField::new(key.clone(), self.edit, self.disabled)
            .label(self.label)
            .placeholder(self.placeholder);
        if let Some(f) = self.query.filter(|_| !self.disabled) {
            field = f(field)
        }
        let result_key = if open && current && !prompt && !self.loading {
            if let (Some(choices), Some(groups)) = (&self.choices, &groups) {
                choices.pick.as_ref().and_then(|_| {
                    groups
                        .iter()
                        .flat_map(|g| &g.choices)
                        .find(|choice| !choice.disabled)
                        .map(|choice| choice_key(&key, "option", &choice.id))
                })
            } else {
                first
                    .filter(|_| self.pick.is_some())
                    .map(|i| format!("{key}-option-{i}"))
            }
        } else {
            None
        };
        let editor_key = key.clone();
        let labelled = self.edit.text().to_owned();
        let highlighted_key = if self.outlined && self.edit.inner().focused {
            result_key.clone()
        } else {
            None
        };
        let active = highlighted_key.clone();
        field = field.map_input(move |el| {
            let el = el
                .role("combobox")
                .expanded(open)
                .controls(format!("{editor_key}-options"))
                .a11y_value(labelled);
            if let Some(key) = active {
                el.active_descendant(key)
            } else {
                el
            }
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
        if self.outlined {
            input = input.fill(colour(q.card)).border(1., colour(q.sep));
        }
        if !grouped && let Some(f) = close.as_ref() {
            input = f(input)
        }
        // The query input remains a Tab stop; the next stop is the first available result.
        let mut wrap = r::col().w_full().gap(tok::SPACE.xs).child(input);
        if open
            && grouped
            && let Some(f) = close.as_ref()
        {
            wrap = f(wrap);
        }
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
            if self.outlined {
                list = list.border(1., colour(q.sep));
            }
            if let Some(choices) = &self.choices {
                list = list.multiselectable(choices.multiple);
            }
            if prompt {
                list = list.child(
                    r::text("Digite para buscar")
                        .role("status")
                        .color(colour(q.text2)),
                );
            } else if self.loading || !current {
                list = list.child(r::text("Loading").role("status").color(colour(q.text2)));
            } else if groups.as_ref().map_or(options.is_empty(), Vec::is_empty) {
                list = list.child(r::text("No results").role("status").color(colour(q.text2)));
            } else if let (Some(choices), Some(groups)) = (&self.choices, groups) {
                for group in groups {
                    let rows = group.choices.into_iter().map(|choice| {
                        let selected = choices.selected(&choice.id);
                        let key = choice_key(&option_key, "option", &choice.id);
                        let highlighted = highlighted_key.as_deref() == Some(key.as_str());
                        let row = option_row(key, choice.label, selected, highlighted, t);
                        if choice.disabled || choices.pick.is_none() {
                            let row = row.disabled(true);
                            if self.outlined {
                                row.layer_opacity(0.55)
                            } else {
                                row
                            }
                        } else if let Some(f) = &choices.pick {
                            f(choice.id, !choices.multiple || !selected).apply(row)
                        } else {
                            row
                        }
                    });
                    if let Some((id, label)) = group.group {
                        list = list.child(
                            r::col()
                                .key(choice_key(&option_key, "group", &id))
                                .role("group")
                                .label(label.clone())
                                .w_full()
                                .child(
                                    r::text(label)
                                        .font(text_style(tok::TYPE.caption))
                                        .color(colour(q.text2))
                                        .padding(tok::SPACE.s)
                                        .a11y_hidden(),
                                )
                                .children(rows),
                        );
                    } else {
                        list = list.children(rows);
                    }
                }
            } else {
                for (i, label) in options {
                    let key = format!("{option_key}-option-{i}");
                    let highlighted = highlighted_key.as_deref() == Some(key.as_str());
                    let mut row = option_row(key, label, false, highlighted, t);
                    if let Some(f) = &close {
                        row = f(row)
                    }
                    if self.disabled_indices.contains(&i) || self.pick.is_none() {
                        row = row.disabled(true);
                        if self.outlined {
                            row = row.layer_opacity(0.55);
                        }
                    } else if let Some(f) = &self.pick {
                        row = f(row, i)
                    }
                    list = list.child(row)
                }
            }
            let mut viewport = r::col()
                .w_full()
                .max_h(200.)
                .scroll(r::ScrollSpec {
                    stick_bottom: false,
                })
                .child(list);
            if self.choices.is_some() {
                // Disabled options/headings have no primary hit target. The
                // scroll region is a genuine focusable primary surface, but
                // is skipped by Tab; blank presses preserve the editor.
                // Enabled descendant options still take focus normally.
                viewport = viewport
                    .key(format!("{key}-viewport"))
                    .label(viewport_label)
                    .focusable(true)
                    .tab_index(-1)
                    .preserve_focus_on_press(true);
            }
            wrap = wrap.child(viewport);
        }
        Node::from_el(wrap)
    }
}
/// Editable combobox uses the same query/result contract as suggestion search.
pub type Combobox<'a> = SuggestionSearch<'a>;
