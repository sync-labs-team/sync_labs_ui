use crate::testing::{Harness, Key};
use crate::{Accent, ComboChoice, Combobox, Ctx, Node, SuggestionSearch, TextEdit, Theme};

struct State {
    edit: TextEdit,
    choices: Vec<ComboChoice>,
    selected: Vec<String>,
    picks: Vec<(String, bool)>,
    closes: usize,
    open: bool,
    multiple: bool,
    request_generation: u64,
    result_generation: u64,
    result_query: String,
    loading: bool,
}

fn fixture() -> State {
    State {
        edit: TextEdit::new("ca"),
        choices: vec![
            ComboChoice::new("a", "Café").group("team", "Equipes"),
            ComboChoice::new("b", "Café").group("personal", "Pessoal"),
            ComboChoice::new("c", "Café bloqueado")
                .group("team", "Equipes")
                .disabled(true),
            ComboChoice::new("dupe", "Café extra"),
            ComboChoice::new("dupe", "Café extra"),
            ComboChoice::new("", "Café sem ID"),
        ],
        selected: vec!["missing".into()],
        picks: vec![],
        closes: 0,
        open: true,
        multiple: true,
        request_generation: 3,
        result_generation: 3,
        result_query: "ca".into(),
        loading: false,
    }
}

fn view(s: &State, cx: &Ctx) -> Node {
    Combobox::from_choices("combo", "Projects", &s.edit, &s.choices)
        .selected_ids(&s.selected)
        .multiple(s.multiple)
        .show_all_when_empty(true)
        .open(s.open)
        .loading(s.loading)
        .result_query(&s.result_query)
        .request_generation(s.request_generation)
        .result_generation(s.result_generation)
        .on_query(
            |s: &mut State| &mut s.edit,
            |s, _, _| s.request_generation += 1,
        )
        .on_select_choice(|s: &mut State, id, desired, _| {
            s.picks.push((id.clone(), desired));
            if !s.multiple {
                s.selected.clear();
            }
            if desired && !s.selected.contains(&id) {
                s.selected.push(id);
            } else if !desired {
                s.selected.retain(|selected| selected != &id);
            }
        })
        .on_close(|s: &mut State, _| {
            s.open = false;
            s.closes += 1;
        })
        .on_open(|s: &mut State, _| s.open = true)
        .build(&Theme::new(cx.system_dark, Accent::Blue))
}

fn settle(h: &mut Harness<State>) {
    for _ in 0..12 {
        h.frame(1. / 60.);
    }
}
fn option(id: &str) -> String {
    format!("combo-option-{}-{id}", id.len())
}
fn group(id: &str) -> String {
    format!("combo-group-{}-{id}", id.len())
}
fn state(h: &Harness<State>, key: &str, state: &str) -> bool {
    h.a11y(key)
        .and_then(|n| n["states"].as_array().cloned())
        .is_some_and(|states| states.iter().any(|v| v == state))
}

#[test]
fn grouped_multi_choices_use_stable_ids_and_explicit_host_callbacks() {
    let mut h = Harness::new(fixture(), view, (360., 420.), false);
    settle(&mut h);
    assert_eq!(h.find("combo-input").unwrap().role, "combobox");
    assert_eq!(h.find("combo-options").unwrap().role, "listbox");
    assert!(state(&h, "combo-options", "multiselectable"));
    for (id, label) in [("team", "Equipes"), ("personal", "Pessoal")] {
        let g = h.find(&group(id)).unwrap();
        assert_eq!(g.role, "group");
        assert_eq!(g.label, label);
        assert!(!h.inspect(&group(id)).unwrap().focusable);
    }
    assert_eq!(h.find(&option("a")).unwrap().label, "Café");
    assert_eq!(h.find(&option("b")).unwrap().label, "Café");
    assert!(state(&h, &option("c"), "disabled"));
    assert_eq!(
        h.all().iter().filter(|e| e.key == option("dupe")).count(),
        1
    );
    assert!(h.find(&option("")).is_none());
    assert!(h.find(&option("missing")).is_none());

    h.press(&option("a"));
    settle(&mut h);
    h.press(&option("b"));
    settle(&mut h);
    assert_eq!(h.state().selected, ["missing", "a", "b"]);
    h.press(&option("c"));
    settle(&mut h);
    assert_eq!(h.state().picks, [("a".into(), true), ("b".into(), true)]);
    assert_eq!(h.state().selected, ["missing", "a", "b"]);
    assert!(h.state().open);
    assert_eq!(h.state().closes, 0);
    assert!(h.find("combo-input").unwrap().focused);
    assert!(h.inspect(&option("a")).unwrap().item_selected);
    assert!(h.inspect(&option("b")).unwrap().item_selected);
    assert!(state(&h, &option("a"), "selected"));
    assert!(state(&h, &option("b"), "selected"));
    assert_eq!(h.state().edit.text(), "ca");
    assert!(h.state().open);
    let viewport = h.a11y("combo-viewport").unwrap();
    let actions = viewport["actions"].as_array().unwrap();
    assert!(
        viewport["name"]
            .as_str()
            .is_some_and(|n| !n.trim().is_empty()),
        "grouped viewport needs an accessible name: {viewport}"
    );
    assert!(actions.iter().any(|a| a == "set-scroll-offset"));
    assert!(!actions.iter().any(|a| a == "click"));
    h.key(Key::Tab);
    settle(&mut h);
    assert!(
        h.all()
            .iter()
            .any(|e| e.focused && e.key.starts_with("combo-option-"))
    );
    assert!(!h.find("combo-viewport").unwrap().focused);
    assert_eq!(h.state().picks.len(), 2);
    h.press("combo-input");
    settle(&mut h);
    // The scoped scroll surface must not capture or hide an outside blur.
    h.press_at(355., 410.);
    settle(&mut h);
    assert!(!h.state().open);
    assert_eq!(h.state().closes, 1);
    assert!(!h.find("combo-input").unwrap().focused);
    assert_eq!(h.state().picks.len(), 2);
    h.press("combo-input");
    h.key(Key::Down);
    settle(&mut h);
    assert!(h.state().open);
    assert_eq!(h.state().picks.len(), 2);

    // Host reorder: keyboard destination follows actual IDs, never prior ordinal/label.
    h.update(|s, _| s.choices.swap(0, 1));
    settle(&mut h);
    h.press("combo-input");
    h.key(Key::Down);
    settle(&mut h);
    assert!(h.find(&option("b")).unwrap().focused);
    h.key(Key::Enter);
    settle(&mut h);
    assert_eq!(
        h.state().picks,
        [("a".into(), true), ("b".into(), true), ("b".into(), false)]
    );
    assert!(state(&h, &option("a"), "selected"));
    assert!(!state(&h, &option("b"), "selected"));
    assert!(h.find("combo-input").unwrap().focused);
    let closes = h.state().closes;
    h.key(Key::Escape);
    settle(&mut h);
    assert!(!h.state().open);
    assert_eq!(h.state().closes, closes + 1);
    assert!(h.find("combo-input").unwrap().focused);
    assert_eq!(h.state().picks.len(), 3);
    // Option-focused Escape must also return to the same editable field,
    // without an extra dismiss or another selection.
    h.key(Key::Down);
    settle(&mut h);
    assert!(h.state().open);
    h.key(Key::Down);
    settle(&mut h);
    assert!(h.find(&option("b")).unwrap().focused);
    h.key(Key::Escape);
    settle(&mut h);
    assert!(!h.state().open);
    assert_eq!(h.state().closes, closes + 2);
    assert!(h.find("combo-input").unwrap().focused);
    assert_eq!(h.state().picks.len(), 3);
}

#[test]
fn grouped_choices_keep_aba_generation_loading_and_empty_guards() {
    let mut s = fixture();
    s.result_generation = 1;
    let mut h = Harness::new(s, view, (360., 420.), true);
    settle(&mut h);
    assert!(h.find(&option("a")).is_none());
    assert!(h.find(&group("team")).is_none());
    assert!(h.inspect_text("Loading").is_some());
    h.press("combo-input");
    h.key(Key::Down);
    h.key(Key::Enter);
    settle(&mut h);
    assert!(h.state().picks.is_empty());
    h.update(|s, _| s.result_generation = 3);
    settle(&mut h);
    assert!(h.find(&option("a")).is_some());
    h.update(|s, _| s.loading = true);
    settle(&mut h);
    assert!(h.find(&option("a")).is_none());
    h.update(|s, _| {
        s.loading = false;
        s.edit.set_text("zz");
    });
    settle(&mut h);
    assert!(h.find(&option("a")).is_none());
    assert!(h.inspect_text("Loading").is_some());
    h.update(|s, _| {
        s.result_query = "zz".into();
        s.request_generation = 4;
        s.result_generation = 4;
    });
    settle(&mut h);
    assert!(h.inspect_text("No results").is_some());
    assert!(h.find(&group("team")).is_none());
    assert!(h.state().picks.is_empty());
}

#[test]
fn grouped_single_empty_query_and_keyboard_skips_disabled_across_groups() {
    let mut s = fixture();
    s.multiple = false;
    s.selected = vec!["a".into()];
    s.edit.set_text("");
    s.result_query.clear();
    let mut h = Harness::new(s, view, (360., 420.), false);
    settle(&mut h);
    assert!(!state(&h, "combo-options", "multiselectable"));
    assert!(h.find(&group("team")).is_some());
    assert!(h.find(&group("personal")).is_some());
    assert!(h.find(&option("a")).is_some());
    assert!(h.find(&option("b")).is_some());
    assert!(state(&h, &option("a"), "selected"));
    assert!(state(&h, &option("c"), "disabled"));
    h.press("combo-input");
    h.key(Key::Down);
    settle(&mut h);
    assert!(h.find(&option("a")).unwrap().focused);
    // Team also contains disabled c; skip it and the next group's heading.
    h.key(Key::Down);
    settle(&mut h);
    assert!(h.find(&option("b")).unwrap().focused);
    assert!(h.state().picks.is_empty());
    h.key(Key::Enter);
    settle(&mut h);
    assert_eq!(h.state().picks, [("b".into(), true)]);
    assert_eq!(h.state().selected, ["b"]);
    assert!(state(&h, &option("b"), "selected"));
    assert!(!state(&h, &option("a"), "selected"));
    assert!(h.state().open, "host owns popup");
    assert_eq!(h.state().edit.text(), "", "host owns query");
    // Single selection is a request to select, not a multi-mode deselection.
    h.press(&option("b"));
    settle(&mut h);
    assert_eq!(h.state().picks, [("b".into(), true), ("b".into(), true)]);
    assert_eq!(h.state().selected, ["b"]);
}

#[test]
fn focused_option_cannot_pick_when_generation_becomes_stale() {
    let mut h = Harness::new(fixture(), view, (360., 420.), true);
    settle(&mut h);
    h.press("combo-input");
    h.key(Key::Down);
    settle(&mut h);
    assert!(h.find(&option("a")).unwrap().focused);
    h.update(|s, _| s.request_generation += 1);
    settle(&mut h);
    assert!(h.find(&option("a")).is_none());
    assert!(h.inspect_text("Loading").is_some());
    h.key(Key::Enter);
    settle(&mut h);
    assert!(h.state().picks.is_empty());
    assert_eq!(h.state().selected, ["missing"]);
    h.update(|s, _| s.result_generation = s.request_generation);
    settle(&mut h);
    assert!(h.find(&option("a")).is_some());
    assert!(h.state().picks.is_empty());
}

#[test]
fn grouped_invalid_labels_do_not_create_unnamed_options_or_groups() {
    let mut s = fixture();
    s.edit.set_text("");
    s.result_query.clear();
    s.choices = vec![
        ComboChoice::new("blank", " \t "),
        ComboChoice::new("retry", ""),
        ComboChoice::new("retry", "Valid"),
        ComboChoice::new("plain", "Plain").group("unnamed", " \t "),
        ComboChoice::new("unkeyed", "Unkeyed").group("  ", "Ignored"),
        ComboChoice::new(" ", "Whitespace ID"),
    ];
    s.multiple = false;
    s.selected = vec!["blank".into(), "retry".into()];
    let mut h = Harness::new(s, view, (360., 420.), false);
    settle(&mut h);
    assert!(h.find(&option("blank")).is_none());
    assert!(h.find(&option(" ")).is_none());
    assert_eq!(h.find(&option("retry")).unwrap().label, "Valid");
    assert!(state(&h, &option("retry"), "selected"));
    assert!(h.find(&group("unnamed")).is_none());
    assert!(h.find(&group("  ")).is_none());
    assert_eq!(h.find(&option("plain")).unwrap().label, "Plain");
    assert_eq!(h.find(&option("unkeyed")).unwrap().label, "Unkeyed");
    h.press(&option("plain"));
    settle(&mut h);
    assert_eq!(h.state().picks, [("plain".into(), true)]);
}

#[test]
fn legacy_suggestion_index_path_still_uses_original_keys_and_callback() {
    type Legacy = (TextEdit, Option<usize>, bool);
    for editable in [false, true] {
        let mut h = Harness::new(
            (TextEdit::new("ca"), None::<usize>, editable),
            |s, cx| {
                let mut search = SuggestionSearch::new("legacy", "Find", &s.0, &["Café", "Camera"])
                    .open(true)
                    .on_pick(|s: &mut Legacy, index, _| s.1 = Some(index));
                if s.2 {
                    search = search.on_query(|s: &mut Legacy| &mut s.0, |_, _, _| {});
                }
                search.build(&Theme::new(cx.system_dark, Accent::Blue))
            },
            (360., 300.),
            false,
        );
        assert!(h.find("legacy-option-0").is_some());
        assert!(h.find("legacy-option-1").is_some());
        h.press("legacy-option-1");
        assert_eq!(h.state().1, Some(1));
        for _ in 0..12 {
            h.frame(1. / 60.);
        }
        let input = h.inspect("legacy-input").unwrap();
        // Rune's input without an edit accessor cannot take focus, unlike the
        // editable legacy constructor with on_query.
        assert_eq!(input.focusable, editable);
        assert_eq!(input.focused, editable);
    }
}
