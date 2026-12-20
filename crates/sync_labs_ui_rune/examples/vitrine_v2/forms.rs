//! Candidate batch F scenes; registration remains a serial integration step.
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;
use ui::*;

#[derive(Clone, Copy, Default)]
pub(crate) enum Section {
    #[default]
    Select,
    Grouped,
    Form,
    Mask,
    Number,
    Date,
    Time,
    Suggestion,
    Radio,
    Slider,
    Tags,
    Rating,
}

#[derive(Clone, Copy)]
pub(crate) enum GroupedScene {
    Single,
    Multi,
    Loading,
    Stale,
    Disabled,
}

struct GroupedDemo {
    mode: GroupedScene,
    edit: TextEdit,
    choices: Vec<ComboChoice>,
    selected: Vec<String>,
    open: bool,
    multiple: bool,
    loading: bool,
    request_generation: u64,
    result_generation: u64,
    result_query: String,
    picks: usize,
    closes: usize,
}

impl GroupedDemo {
    fn new(mode: GroupedScene) -> Self {
        let unavailable = matches!(mode, GroupedScene::Disabled);
        Self {
            mode,
            edit: TextEdit::new(""),
            choices: vec![
                ComboChoice::new("team-atlas", "Atlas")
                    .group("team", "Team projects")
                    .disabled(unavailable),
                ComboChoice::new("team-archived", "Archived")
                    .group("team", "Team projects")
                    .disabled(true),
                ComboChoice::new("personal-atlas", "Atlas")
                    .group("personal", "Personal projects")
                    .disabled(unavailable),
            ],
            selected: if unavailable {
                Vec::new()
            } else {
                vec!["team-atlas".into()]
            },
            open: true,
            multiple: matches!(mode, GroupedScene::Multi),
            loading: matches!(mode, GroupedScene::Loading),
            request_generation: 2,
            result_generation: if matches!(mode, GroupedScene::Stale) {
                1
            } else {
                2
            },
            result_query: String::new(),
            picks: 0,
            closes: 0,
        }
    }

    fn current(&self) -> bool {
        !self.loading
            && self.request_generation == self.result_generation
            && self.result_query == self.edit.text()
    }

    fn pick(&mut self, id: String, desired: bool) {
        if !self.current()
            || !self
                .choices
                .iter()
                .any(|choice| choice.id == id && !choice.disabled)
        {
            return;
        }
        self.picks += 1;
        if !self.multiple {
            self.selected.clear();
        }
        if desired {
            if !self.selected.contains(&id) {
                self.selected.push(id);
            }
        } else {
            self.selected.retain(|selected| selected != &id);
        }
    }
}

pub(crate) struct SampleState {
    pub section: Section,
    selected: Option<usize>,
    select_open: bool,
    combo_open: bool,
    combo_selected: Option<usize>,
    combo_query: TextEdit,
    grouped: Option<GroupedDemo>,
    search_confirmed: String,
    search_generation: u64,
    open: bool,
    query: TextEdit,
    field: TextEdit,
    form_kind: Option<usize>,
    form_kind_open: bool,
    form_note: TextEdit,
    form_attempted: bool,
    sent: bool,
    mask: [TextEdit; 4],
    digits: [String; 4],
    number: i64,
    number_edit: TextEdit,
    date: Option<CivilDate>,
    date_draft: TextEdit,
    month: CivilDate,
    time: Option<CivilTime>,
    hour: TextEdit,
    minute: TextEdit,
    radio: Option<usize>,
    slider: f64,
    slider_width: f32,
    tags: Vec<Tag>,
    tag_edit: TextEdit,
    rating: Option<u8>,
    rating_locked: bool,
}
impl Default for SampleState {
    fn default() -> Self {
        Self {
            section: Section::Select,
            selected: Some(0),
            select_open: false,
            combo_open: false,
            combo_selected: None,
            combo_query: TextEdit::new(""),
            grouped: None,
            search_confirmed: String::new(),
            search_generation: 0,
            open: true,
            query: TextEdit::new(""),
            field: TextEdit::new(""),
            form_kind: None,
            form_kind_open: false,
            form_note: TextEdit::new(""),
            form_attempted: false,
            sent: false,
            mask: std::array::from_fn(|_| TextEdit::new("")),
            digits: std::array::from_fn(|_| String::new()),
            number: 400,
            number_edit: TextEdit::new("4,00"),
            date: None,
            date_draft: TextEdit::new(""),
            month: CivilDate::new(2024, 2, 1).unwrap(),
            time: CivilTime::new(9, 30),
            hour: TextEdit::new("09"),
            minute: TextEdit::new("30"),
            radio: Some(0),
            slider: 40.,
            slider_width: super::super::initial_vitrine_width()
                .map(|width| (width - 2. * tok::SPACE.l - tok::SPACE.x3).max(0.))
                .unwrap_or(180.),
            tags: vec![
                Tag {
                    id: "draft".into(),
                    label: "Draft".into(),
                },
                Tag {
                    id: "design".into(),
                    label: "Design".into(),
                },
            ],
            tag_edit: TextEdit::new(""),
            rating: None,
            rating_locked: false,
        }
    }
}
impl SampleState {
    pub(crate) fn grouped(mode: GroupedScene) -> Self {
        Self {
            section: Section::Grouped,
            grouped: Some(GroupedDemo::new(mode)),
            ..Self::default()
        }
    }
}

const OPTIONS: [&str; 3] = ["Design", "Quality assurance", "Documentation"];
pub(crate) fn view(s: &super::State, cx: &Ctx) -> Node {
    let a = &s.forms;
    let t = Theme::new(cx.system_dark, Accent::Blue);
    let q = t.tone();
    let title = |words: &str| {
        text(words)
            .style(tok::TYPE.large_title)
            .color(q.text)
            .wrap()
    };
    let status = |words: String| text(words).style(tok::TYPE.callout).color(q.text2).wrap();
    let base = col()
        .key("forms-sample")
        .w_full()
        .h_full()
        .fill(q.page)
        .pad(tok::SPACE.l)
        .gap(tok::SPACE.m);
    match a.section {
        Section::Select => base
            .child(title("Select and combobox"))
            .child(
                text("Select · Area")
                    .key("area-select-label")
                    .style(tok::TYPE.caption_strong)
                    .color(q.text2)
                    .decorative(),
            )
            .child(
                Select::new("area-select", "Area", &OPTIONS)
                    .open(a.select_open)
                    .outlined(true)
                    .current(a.selected)
                    .disabled_indices(&[2])
                    .on_toggle(|s: &mut super::State, b, _| s.forms.select_open = b)
                    .on_pick(|s: &mut super::State, i, _| {
                        s.forms.selected = Some(i);
                        s.forms.select_open = false
                    })
                    .build(&t)
                    .max_w(620.),
            )
            .child(
                status(
                    a.selected
                        .and_then(|i| OPTIONS.get(i))
                        .map_or("No area selected".into(), |v| format!("Selected: {v}")),
                )
                .key("area-select-status"),
            )
            .child(
                text("Combobox · Find area")
                    .key("area-combo-label")
                    .style(tok::TYPE.caption_strong)
                    .color(q.text2)
                    .decorative(),
            )
            .child(
                Combobox::new("area-combo", "Find area", &a.combo_query, &OPTIONS)
                    .show_all_when_empty(true)
                    .outlined(true)
                    .placeholder("Search by name")
                    .open(a.combo_open)
                    .on_open(|s: &mut super::State, _| s.forms.combo_open = true)
                    .disabled_indices(&[2])
                    .on_query(
                        |s: &mut super::State| &mut s.forms.combo_query,
                        |s: &mut super::State, _, _| s.forms.combo_open = true,
                    )
                    .on_pick(|s: &mut super::State, i, _| {
                        s.forms.combo_selected = Some(i);
                        s.forms.combo_query.set_text(OPTIONS[i]);
                        s.forms.combo_open = false
                    })
                    .on_cancel(
                        |s: &mut super::State| &mut s.forms.combo_query,
                        a.combo_selected.map(|i| OPTIONS[i]).unwrap_or(""),
                        |s: &mut super::State, _| s.forms.combo_open = false,
                    )
                    .build(&t)
                    .max_w(620.),
            )
            .child(
                status(
                    a.combo_selected
                        .and_then(|i| OPTIONS.get(i))
                        .map_or("No result selected".into(), |v| format!("Selected: {v}")),
                )
                .key("area-combo-status"),
            ),
        Section::Grouped => {
            let demo = a.grouped.as_ref().expect("grouped sample");
            let title_text = match demo.mode {
                GroupedScene::Single => "Grouped combobox · single",
                GroupedScene::Multi => "Grouped combobox · multiple",
                GroupedScene::Loading => "Grouped combobox · loading",
                GroupedScene::Stale => "Grouped combobox · stale result",
                GroupedScene::Disabled => "Grouped combobox · unavailable choices",
            };
            let mut content = base
                .child(title(title_text))
                .child(status("Fictional choices · app-owned IDs".into()))
                .child(
                    Combobox::from_choices("grouped", "Project", &demo.edit, &demo.choices)
                        .selected_ids(&demo.selected)
                        .multiple(demo.multiple)
                        .show_all_when_empty(true)
                        .open(demo.open)
                        .loading(demo.loading)
                        .request_generation(demo.request_generation)
                        .result_generation(demo.result_generation)
                        .result_query(&demo.result_query)
                        .on_query(
                            |s: &mut super::State| {
                                &mut s.forms.grouped.as_mut().expect("grouped sample").edit
                            },
                            |s: &mut super::State, _, _| {
                                let d = s.forms.grouped.as_mut().expect("grouped sample");
                                d.request_generation = d.request_generation.saturating_add(1);
                                d.open = true;
                                d.loading = true;
                            },
                        )
                        .on_select_choice(|s: &mut super::State, id, desired, _| {
                            s.forms
                                .grouped
                                .as_mut()
                                .expect("grouped sample")
                                .pick(id, desired);
                        })
                        .on_open(|s: &mut super::State, _| {
                            s.forms.grouped.as_mut().expect("grouped sample").open = true;
                        })
                        .on_close(|s: &mut super::State, _| {
                            let d = s.forms.grouped.as_mut().expect("grouped sample");
                            d.open = false;
                            d.closes += 1;
                        })
                        .build(&t),
                );
            if !demo.current() {
                content = content.child(
                    Button::row("grouped-resolve", "Resolve local sample")
                        .on_press(|s: &mut super::State, _| {
                            let d = s.forms.grouped.as_mut().expect("grouped sample");
                            d.result_query = d.edit.text().to_owned();
                            d.result_generation = d.request_generation;
                            d.loading = false;
                            d.open = true;
                        })
                        .build(&t),
                );
            }
            content
                .child(status(format!(
                    "Selected IDs: {}",
                    demo.selected.join(", ")
                )))
                .child(status(format!(
                    "Picks: {} · Closes: {}",
                    demo.picks, demo.closes
                )))
                .child(status(format!(
                    "Request {} · Result {}",
                    demo.request_generation, demo.result_generation
                )))
        }
        Section::Form => {
            let name_invalid = a.field.text().trim().is_empty();
            let kind_invalid = a.form_kind.is_none();
            let first = if name_invalid {
                Some("name-input-input")
            } else if kind_invalid {
                Some("form-kind")
            } else {
                None
            };
            let mut name = Field::editor(
                "name-field",
                "Nome do relatório fictício",
                TextField::new("name-input", &a.field, false)
                    .label("Nome do relatório fictício")
                    .on_edit(|s: &mut super::State| &mut s.forms.field),
            )
            .input_key("name-input-input")
            .required(true)
            .help("Escolha um rótulo de exemplo, não dado pessoal.");
            if a.form_attempted && name_invalid {
                name = name.error("Preencha o nome.");
            }
            let mut kind = Field::select(
                "kind-field",
                "Categoria",
                Select::new("form-kind", "Categoria", &["Grupo Alfa", "Grupo Beta"])
                    .current(a.form_kind)
                    .open(a.form_kind_open)
                    .on_toggle(|s: &mut super::State, open, _| s.forms.form_kind_open = open)
                    .on_pick(|s: &mut super::State, index, _| {
                        s.forms.form_kind = Some(index);
                        s.forms.form_kind_open = false;
                    }),
            )
            .input_key("form-kind")
            .required(true);
            if a.form_attempted && kind_invalid {
                kind = kind.error("Escolha a categoria.");
            }
            let note = Field::editor(
                "note-field",
                "Observação",
                TextField::new("form-note", &a.form_note, false)
                    .label("Observação")
                    .multiline()
                    .rows(2, 4)
                    .on_edit(|s: &mut super::State| &mut s.forms.form_note),
            )
            .input_key("form-note-input")
            .help("Opcional, somente local.");
            let form = Form::new("form")
                .field(name.build(&t))
                .field(kind.build(&t))
                .field(note.build(&t))
                .primary_submit("Aplicar filtros")
                .on_submit(move |s: &mut super::State, tx| {
                    s.forms.form_attempted = true;
                    s.forms.sent = first.is_none();
                    if let Some(key) = first {
                        tx.focus(key);
                    }
                });
            base.child(title("Formulário")).child(
                col()
                    .w_full()
                    .max_w(640.)
                    .gap(tok::SPACE.s)
                    .child(form.build(&t))
                    .child(
                        Button::row("form-clear", "Limpar")
                            .on_press(|s: &mut super::State, _| {
                                s.forms.field.clear();
                                s.forms.form_kind = None;
                                s.forms.form_kind_open = false;
                                s.forms.form_note.clear();
                                s.forms.form_attempted = false;
                                s.forms.sent = false;
                            })
                            .build(&t),
                    )
                    .child(status(
                        if a.sent {
                            "Sample submitted"
                        } else {
                            "Nenhuma submissão"
                        }
                        .into(),
                    )),
            )
        }
        Section::Mask => {
            let mut content = base.child(title("Masked fields"));
            for (i, (key, label, mask, example)) in [
                ("cpf", "CPF (fictional)", Mask::Cpf, "000.000.000-00"),
                ("cnpj", "CNPJ (fictional)", Mask::Cnpj, "00.000.000/0000-00"),
                ("phone", "Phone (fictional)", Mask::Phone, "(00) 00000-0000"),
                ("money", "Decimal amount", Mask::Money, "0,00"),
            ]
            .into_iter()
            .enumerate()
            {
                content = content
                    .child(
                        MaskedField::new(key, label, mask, &a.mask[i])
                            .on_change(
                                move |s: &mut super::State| &mut s.forms.mask[i],
                                move |s: &mut super::State, d, _| s.forms.digits[i] = d,
                            )
                            .build(&t),
                    )
                    .child(status(format!(
                        "Format: {example} - digits: {}",
                        a.digits[i]
                    )));
            }
            content
        }
        Section::Number => base.child(title("Number field")).child(
            NumberField::new("number", "Quantity", a.number, -1000, 1000, 25)
                .scale(2)
                .edit(&a.number_edit, |s: &mut super::State| {
                    &mut s.forms.number_edit
                })
                .on_change(|s: &mut super::State, v, _| {
                    s.forms.number = v;
                    s.forms
                        .number_edit
                        .set_text(&sync_labs_ui_core::fields::display_scaled(v, 2).unwrap())
                })
                .on_draft_submit(
                    |s: &mut super::State| &mut s.forms.number_edit,
                    |s: &mut super::State, v, _| s.forms.number = v,
                )
                .build(&t)
                .max_w(640.),
        ),
        Section::Date => base.child(title("Date picker")).child(
            DatePicker::new("date", "Due date", a.date, a.month)
                .draft(
                    &a.date_draft,
                    |s: &mut super::State| &mut s.forms.date_draft,
                    |s: &mut super::State, d, tx| {
                        s.forms.date = Some(d);
                        s.forms.open = false;
                        tx.focus("date");
                    },
                )
                .open(a.open)
                .on_toggle(|s: &mut super::State, b, _| {
                    s.forms.open = b;
                    if !b {
                        s.forms
                            .date_draft
                            .set_text(&s.forms.date.map(CivilDate::display).unwrap_or_default());
                    }
                })
                .on_month(|s: &mut super::State, d, _| s.forms.month = d)
                .on_pick(|s: &mut super::State, d, tx| {
                    s.forms.date = Some(d);
                    tx.focus("date");
                    s.forms.date_draft.set_text(&d.display());
                    s.forms.open = false
                })
                .build(&t),
        ),
        Section::Time => base.child(title("Time picker")).child(
            TimePicker::new("time", "Time", a.time)
                .drafts(
                    &a.hour,
                    &a.minute,
                    |s: &mut super::State| &mut s.forms.hour,
                    |s: &mut super::State| &mut s.forms.minute,
                    |s: &mut super::State, v, tx| {
                        s.forms.time = Some(v);
                        s.forms.open = false;
                        tx.focus("time");
                    },
                )
                .open(a.open)
                .on_toggle(|s: &mut super::State, b, _| {
                    s.forms.open = b;
                    if !b && let Some(time) = s.forms.time {
                        s.forms.hour.set_text(&format!("{:02}", time.hour()));
                        s.forms.minute.set_text(&format!("{:02}", time.minute()));
                    }
                })
                .on_pick(|s: &mut super::State, v, _| {
                    s.forms.time = Some(v);
                    s.forms.hour.set_text(&format!("{:02}", v.hour()));
                    s.forms.minute.set_text(&format!("{:02}", v.minute()));
                })
                .build(&t)
                .max_w(640.),
        ),
        Section::Suggestion => base.child(title("Search suggestions")).child(
            SuggestionSearch::new("search", "Search", &a.query, &OPTIONS)
                .open(a.open)
                .on_open(|s: &mut super::State, _| s.forms.open = true)
                .result_query(a.query.text())
                .request_generation(a.search_generation)
                .result_generation(a.search_generation)
                .on_query(
                    |s: &mut super::State| &mut s.forms.query,
                    |s: &mut super::State, _, _| {
                        s.forms.search_generation = s.forms.search_generation.saturating_add(1);
                        s.forms.open = true
                    },
                )
                .on_pick(|s: &mut super::State, i, _| {
                    s.forms.search_confirmed = OPTIONS[i].into();
                    s.forms.query.set_text(OPTIONS[i]);
                    s.forms.open = false
                })
                .on_cancel(
                    |s: &mut super::State| &mut s.forms.query,
                    a.search_confirmed.clone(),
                    |s: &mut super::State, _| s.forms.open = false,
                )
                .build(&t),
        ),
        Section::Radio => base.child(title("Radio group")).child(
            RadioGroup::new("radio", "Visibility", &["Private", "Team", "Unavailable"])
                .selected(a.radio)
                .disabled_indices(&[2])
                .on_pick(|s: &mut super::State, i, _| s.forms.radio = Some(i))
                .build(&t)
                .max_w(640.),
        ),
        Section::Slider => base.child(title("Slider")).child(
            Slider::new("slider", "Width", 0., 100., 5., a.slider)
                .track_width(a.slider_width)
                .on_change(|s: &mut super::State, v, _| s.forms.slider = v)
                .build(&t)
                .key("slider-shell")
                .on_layout(|s: &mut super::State, rect| {
                    s.forms.slider_width = (rect.w - tok::SPACE.x3).max(0.);
                }),
        ),
        Section::Tags => base.child(title("Tags")).child(
            Tags::new("tags", "Labels", &a.tags)
                .edit(&a.tag_edit)
                .on_add(
                    |s: &mut super::State| &mut s.forms.tag_edit,
                    |s: &mut super::State, label, _| {
                        let id = label.to_lowercase();
                        if !s.forms.tags.iter().any(|t| t.id == id) {
                            s.forms.tags.push(Tag { id, label });
                            s.forms.tag_edit.clear();
                        }
                    },
                )
                .on_remove(|s: &mut super::State, id, _| s.forms.tags.retain(|t| t.id != id))
                .build(&t)
                .max_w(640.),
        ),
        Section::Rating => base.child(title("Rating")).child(
            col()
                .w_full()
                .max_w(640.)
                .gap(tok::SPACE.s)
                .child(
                    Rating::new("rating", "Avaliação fictícia", a.rating, 5)
                        .disabled(a.rating_locked)
                        .on_pick(|s: &mut super::State, v, _| s.forms.rating = v)
                        .build(&t),
                )
                .child(
                    row()
                        .align(Align::Center)
                        .gap(tok::SPACE.s)
                        .child(
                            CheckBox::new("rating-lock", a.rating_locked, "Somente leitura")
                                .on_toggle(|s: &mut super::State, _| {
                                    s.forms.rating_locked = !s.forms.rating_locked
                                })
                                .build(&t),
                        )
                        .child(text("Somente leitura").color(q.text).decorative()),
                )
                .child(status(
                    a.rating
                        .map(|v| format!("{v} de 5"))
                        .unwrap_or_else(|| "Nenhuma avaliação fictícia".into()),
                )),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui::testing::Harness;

    #[test]
    fn select_combobox_scene_labels_and_query_results_are_visible() {
        let mut state = super::super::State::default();
        state.forms.section = Section::Select;
        let mut h = Harness::new(state, super::view, (360., 800.), false);
        assert_eq!(h.find("area-select-label").unwrap().text, "Select · Area");
        assert_eq!(
            h.find("area-combo-label").unwrap().text,
            "Combobox · Find area"
        );
        assert!(h.find("area-select-options").is_none());
        h.press("area-select");
        h.frame(1.);
        h.press("area-select-option-1");
        h.frame(1.);
        assert_eq!(h.state().forms.selected, Some(1));
        assert_eq!(
            h.find("area-select-status").unwrap().text,
            "Selected: Quality assurance"
        );
        h.press("area-combo-input");
        h.key(ui::testing::Key::Down);
        h.frame(1.);
        assert!(h.find("area-combo-option-0").is_some());
        h.press("area-combo-option-2");
        assert_eq!(h.state().forms.combo_selected, None);
        if !h.state().forms.combo_open {
            h.press("area-combo-input");
            h.key(ui::testing::Key::Down);
            h.frame(1.);
        }
        h.press("area-combo-option-0");
        h.frame(1.);
        assert_eq!(h.state().forms.combo_selected, Some(0));
        assert_eq!(
            h.find("area-combo-status").unwrap().text,
            "Selected: Design"
        );
        assert!(!h.state().forms.combo_open);
    }

    #[test]
    fn rating_scene_starts_empty_and_can_lock_selection() {
        let mut state = super::super::State::default();
        state.forms.section = Section::Rating;
        let mut h = Harness::new(state, super::view, (360., 800.), false);
        assert_eq!(h.state().forms.rating, None);
        h.press("rating-option-2");
        assert_eq!(h.state().forms.rating, Some(3));
        h.press("rating-lock");
        h.press("rating-option-0");
        h.press("rating-clear");
        assert_eq!(h.state().forms.rating, Some(3));
        h.press("rating-lock");
        h.press("rating-clear");
        assert_eq!(h.state().forms.rating, None);
    }

    #[test]
    fn field_form_scene_validates_after_submit_and_clears() {
        let mut state = super::super::State::default();
        state.forms.section = Section::Form;
        let mut h = Harness::new(state, super::view, (360., 800.), false);
        assert!(h.find("name-field-error").is_none());
        assert_eq!(h.find("form-submit").unwrap().label, "Aplicar filtros");
        assert!(h.find("form-clear").is_some());
        h.press("form-submit");
        assert!(h.find("name-field-error").is_some());
        assert!(h.find("name-input-input").unwrap().focused);
        h.paste("Fictional");
        h.frame(0.);
        h.press("form-kind");
        h.press("form-kind-option-0");
        h.press("form-submit");
        assert!(h.state().forms.sent);
        h.update(|s, _| s.forms.field.clear());
        h.press("form-submit");
        assert!(!h.state().forms.sent);
        assert!(h.find("name-input-input").unwrap().focused);
        h.press("form-clear");
        assert!(!h.state().forms.sent);
        assert!(h.state().forms.field.text().is_empty());
        assert!(h.find("name-field-error").is_none());
    }
}
