use super::*;
use crate::testing::{Harness, Key};

#[test]
fn select_keeps_current_until_pick() {
    let mut h = Harness::new(
        (Some(0usize), true),
        |s, cx| {
            Select::new("select", "Area", &["Design", "QA", "Docs"])
                .current(s.0)
                .open(s.1)
                .on_toggle(|s: &mut (Option<usize>, bool), b, _| s.1 = b)
                .on_pick(|s: &mut (Option<usize>, bool), i, _| {
                    s.0 = Some(i);
                    s.1 = false;
                })
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 300.),
        false,
    );
    assert_eq!(h.find("select").unwrap().role, "combobox");
    h.press("select-option-1");
    assert_eq!(*h.state(), (Some(1), false));
}
#[test]
fn outlined_combobox_highlights_available_result_without_selecting() {
    let mut h = Harness::new(
        (TextEdit::new(""), None::<usize>),
        |s, cx| {
            Combobox::new(
                "combo",
                "Find area",
                &s.0,
                &["Disabled", "Available", "Third"],
            )
            .outlined(true)
            .placeholder("Search by name")
            .show_all_when_empty(true)
            .open(true)
            .disabled_indices(&[0])
            .on_query(|s: &mut (TextEdit, Option<usize>)| &mut s.0, |_, _, _| {})
            .on_pick(|s: &mut (TextEdit, Option<usize>), i, _| s.1 = Some(i))
            .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 300.),
        false,
    );
    let q = Theme::new(false, Accent::Blue).tone();
    assert_eq!(
        h.inspect("combo").unwrap().border_color,
        Some(crate::theme::colour(q.sep))
    );
    h.press("combo-input");
    h.frame(1.);
    assert!(h.find("combo-input").unwrap().focused);
    let first = h.inspect("combo-option-1").unwrap();
    assert_eq!(
        first.fill,
        crate::theme::colour(q.fill2),
        "editor focused: {}",
        h.state().0.inner().focused
    );
    assert!(!first.item_selected);
    assert_eq!(h.state().1, None);
    h.key(Key::Down);
    h.frame(0.);
    assert!(h.find("combo-option-1").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().1, Some(1));
}

#[test]
fn invalid_form_focuses_first_error_without_submit() {
    let mut h = Harness::new(
        (TextEdit::new(""), 0),
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            Form::new("form")
                .field(
                    Field::editor(
                        "f",
                        "Name",
                        TextField::new("name", &s.0, false)
                            .label("Name")
                            .on_edit(|s: &mut (TextEdit, i32)| &mut s.0),
                    )
                    .required(true)
                    .help("Enter a name")
                    .error("Required")
                    .build(&t),
                )
                .first_error("name-input")
                .on_submit(|s: &mut (TextEdit, i32), _| s.1 += 1)
                .build(&t)
        },
        (360., 250.),
        false,
    );
    let info = h.inspect("name-input").unwrap();
    assert_eq!(info.label.as_deref(), Some("Name"));
    assert!(
        info.description
            .as_deref()
            .unwrap_or("")
            .contains("Required")
    );
    h.press("form-submit");
    assert_eq!(h.state().1, 0);
    assert!(h.find("name-input").unwrap().focused);
}
#[test]
fn masked_field_keeps_display_and_digits() {
    let mut h = Harness::new(
        (TextEdit::new(""), String::new()),
        |s, cx| {
            MaskedField::new("mask", "CPF", Mask::Cpf, &s.0)
                .on_change(
                    |s: &mut (TextEdit, String)| &mut s.0,
                    |s: &mut (TextEdit, String), v, _| s.1 = v,
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 100.),
        false,
    );
    h.press("mask-input");
    h.paste("123x45678901");
    h.frame(0.);
    assert_eq!(h.state().1, "12345678901");
    assert_eq!(h.state().0.text(), "123.456.789-01");
}
#[test]
fn masked_field_initial_raw_digits_preserve_display_caret_for_first_edit() {
    for initial in ["123456", "123.456"] {
        let mut h = Harness::new(
            (TextEdit::new(initial), String::new()),
            |s, cx| {
                MaskedField::new("mask", "CPF", Mask::Cpf, &s.0)
                    .on_change(
                        |s: &mut (TextEdit, String)| &mut s.0,
                        |s: &mut (TextEdit, String), v, _| s.1 = v,
                    )
                    .build(&Theme::new(cx.system_dark, Accent::Blue))
            },
            (360., 100.),
            false,
        );
        assert_eq!(h.a11y("mask-input").unwrap()["value"], "123.456");
        assert!(h.state().1.is_empty());
        h.press("mask-input");
        assert!(h.find("mask-input").unwrap().focused);
        assert_eq!(h.state().0.text(), "123.456");
        assert!(h.state().1.is_empty());
        h.key(Key::Home);
        h.frame(0.);
        for _ in 0..4 {
            h.key(Key::Right);
            h.frame(0.);
        }
        // The caret after "123." in the displayed value precedes digit 4.
        h.paste("9");
        h.frame(0.);
        assert_eq!(h.state().1, "1239456");
        assert_eq!(h.state().0.text(), "123.945.6");
        h.key(Key::Home);
        h.frame(0.);
        for _ in 0..4 {
            h.key(Key::Right);
            h.frame(0.);
        }
        h.key_raw(rune::Key::Backspace);
        h.frame(0.);
        assert_eq!(h.state().1, "129456");
        assert_eq!(h.state().0.text(), "129.456");
    }
}
#[test]
fn masked_field_raw_money_syncs_without_initial_callback_and_keeps_ime() {
    let mut h = Harness::new(
        (TextEdit::new("1234"), String::new(), 0usize),
        |s, cx| {
            MaskedField::new("money", "Money", Mask::Money, &s.0)
                .on_change(
                    |s: &mut (TextEdit, String, usize)| &mut s.0,
                    |s: &mut (TextEdit, String, usize), v, _| {
                        s.1 = v;
                        s.2 += 1;
                    },
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 100.),
        false,
    );
    assert_eq!(h.a11y("money-input").unwrap()["value"], "12,34");
    assert_eq!(h.state().2, 0);
    h.press("money-input");
    assert!(h.find("money-input").unwrap().focused);
    assert_eq!(h.state().0.text(), "12,34");
    assert_eq!(h.state().2, 0);
    h.key(Key::End);
    h.frame(0.);
    h.ime(rune::Ime::Preedit("5".into(), None, Vec::new()));
    h.frame(0.);
    assert_eq!(h.state().0.inner().preedit().unwrap().0, "5");
    assert_eq!(h.state().2, 0);
    h.ime(rune::Ime::Commit("5".into()));
    h.frame(0.);
    assert_eq!(h.state().1, "12345");
    assert_eq!(h.state().0.text(), "123,45");
    assert_eq!(h.state().2, 1);
}

#[test]
fn masked_field_separator_backspace_defers_to_active_ime() {
    let mut h = Harness::new(
        (TextEdit::new("123.456"), 0usize),
        |s, cx| {
            MaskedField::new("mask", "CPF", Mask::Cpf, &s.0)
                .on_change(
                    |s: &mut (TextEdit, usize)| &mut s.0,
                    |s: &mut (TextEdit, usize), _, _| s.1 += 1,
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 100.),
        false,
    );
    h.press("mask-input");
    h.key(Key::Home);
    h.frame(0.);
    for _ in 0..4 {
        h.key(Key::Right);
        h.frame(0.);
    }
    assert_eq!(h.state().0.inner().focus, 4);
    h.ime(rune::Ime::Preedit("pending".into(), None, Vec::new()));
    h.frame(0.);
    assert_eq!(h.state().0.inner().preedit().unwrap().0, "pending");
    h.key_raw(rune::Key::Backspace);
    h.frame(0.);
    assert_eq!(h.state().0.text(), "123.456");
    assert_eq!(h.state().1, 0);
    assert_eq!(h.state().0.inner().preedit().unwrap().0, "pending");
    h.ime(rune::Ime::Preedit("9".into(), None, Vec::new()));
    h.frame(0.);
    assert_eq!(h.state().0.inner().preedit().unwrap().0, "9");
    assert_eq!(h.state().1, 0);
    h.ime(rune::Ime::Commit("9".into()));
    h.frame(0.);
    assert_eq!(h.state().0.text(), "123.945.6");
    assert_eq!(h.state().1, 1);
    h.key(Key::Home);
    h.frame(0.);
    for _ in 0..4 {
        h.key(Key::Right);
        h.frame(0.);
    }
    h.key_raw(rune::Key::Backspace);
    h.frame(0.);
    assert_eq!(h.state().0.text(), "129.456");
    assert_eq!(h.state().1, 2);
}
#[test]
fn masked_field_disabled_and_unbound_display_raw_digits_passively() {
    let mut h = Harness::new(
        (TextEdit::new("123456"), 0usize),
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    MaskedField::new("disabled", "CPF", Mask::Cpf, &s.0)
                        .disabled(true)
                        .on_change(
                            |s: &mut (TextEdit, usize)| &mut s.0,
                            |s: &mut (TextEdit, usize), _, _| s.1 += 1,
                        )
                        .build(&t),
                )
                .child(MaskedField::new("unbound", "CPF", Mask::Cpf, &s.0).build(&t))
        },
        (360., 200.),
        false,
    );
    for key in ["disabled-input", "unbound-input"] {
        assert_eq!(h.a11y(key).unwrap()["value"], "123.456");
        h.press(key);
        h.paste("9");
        h.frame(0.);
        assert_eq!(h.state().0.text(), "123456");
        assert_eq!(h.state().1, 0);
    }
}
#[test]
fn number_steps_and_time_date_pick() {
    let mut h = Harness::new(
        8i64,
        |s, cx| {
            NumberField::new("num", "Amount", *s, 0, 10, 3)
                .on_change(|s: &mut i64, v, _| *s = v)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (300., 100.),
        false,
    );
    h.press("num-up");
    assert_eq!(*h.state(), 10);
    let mut h = Harness::new(
        None,
        |s, cx| {
            DatePicker::new("date", "Date", *s, CivilDate::new(2024, 2, 1).unwrap())
                .open(true)
                .on_pick(|s: &mut Option<CivilDate>, v, _| *s = Some(v))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 540.),
        false,
    );
    h.press("date-day-29");
    assert_eq!(*h.state(), CivilDate::new(2024, 2, 29));
    let mut h = Harness::new(
        None,
        |s, cx| {
            TimePicker::new("time", "Time", *s)
                .open(true)
                .on_pick(|s: &mut Option<CivilTime>, v, _| *s = Some(v))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 540.),
        false,
    );
    h.press("time-hour-23");
    assert_eq!(*h.state(), CivilTime::new(23, 0));
}
#[test]
fn suggestion_does_not_offer_stale_result() {
    let h = Harness::new(
        TextEdit::new("new"),
        |s, cx| {
            SuggestionSearch::new("search", "Find", s, &["Old"])
                .result_query("old")
                .open(true)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 200.),
        false,
    );
    assert!(h.find("search-option-0").is_none());
}
#[test]
fn radio_slider_and_rating_have_value_actions() {
    let mut h = Harness::new(
        None,
        |s, cx| {
            RadioGroup::new("radio", "Choice", &["A", "B", "C"])
                .selected(*s)
                .disabled_indices(&[1])
                .on_pick(|s: &mut Option<usize>, i, _| *s = Some(i))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 200.),
        false,
    );
    h.press("radio-option-1");
    assert_eq!(*h.state(), None);
    h.press("radio-option-2");
    assert_eq!(*h.state(), Some(2));
    let mut h = Harness::new(
        5.,
        |s, cx| {
            Slider::new("slider", "Value", 0., 10., 1., *s)
                .on_change(|s: &mut f64, v, _| *s = v)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 120.),
        false,
    );
    h.key(Key::Tab);
    h.key(Key::End);
    h.frame(0.);
    assert_eq!(*h.state(), 10.);
    let mut h = Harness::new(
        Some(1),
        |s, cx| {
            Rating::new("rating", "Score", *s, 5)
                .on_pick(|s: &mut Option<u8>, v, _| *s = v)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 120.),
        false,
    );
    h.press("rating-option-4");
    assert_eq!(*h.state(), Some(5));
    h.press("rating-clear");
    assert_eq!(*h.state(), None);
}
#[test]
fn tags_remove_by_identity() {
    let mut h = Harness::new(
        vec![
            Tag {
                id: "a".into(),
                label: "Same".into(),
            },
            Tag {
                id: "b".into(),
                label: "Same".into(),
            },
        ],
        |s, cx| {
            Tags::new("tags", "Tags", s)
                .on_remove(|s: &mut Vec<Tag>, id, _| s.retain(|x| x.id != id))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 150.),
        false,
    );
    h.press("tags-remove-b");
    assert_eq!(h.state()[0].id, "a");
    assert_eq!(h.state().len(), 1);
}

#[test]
fn suggestion_keyboard_moves_from_editor_to_result() {
    let mut h = Harness::new(
        (TextEdit::new("ca"), None::<usize>),
        |s, cx| {
            SuggestionSearch::new("search", "Find", &s.0, &["Cafe", "Camera"])
                .open(true)
                .on_query(|s: &mut (TextEdit, Option<usize>)| &mut s.0, |_, _, _| {})
                .on_pick(|s: &mut (TextEdit, Option<usize>), i, _| s.1 = Some(i))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 250.),
        false,
    );
    h.press("search-input");
    h.key(Key::Down);
    h.frame(0.);
    assert!(h.find("search-option-0").unwrap().focused);
    h.key(Key::Down);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().1, Some(1));
}

#[test]
fn date_escape_preserves_value_and_returns_trigger() {
    let initial = CivilDate::new(2024, 2, 3).unwrap();
    let mut h = Harness::new(
        (true, Some(initial)),
        |s, cx| {
            DatePicker::new("date", "Date", s.1, CivilDate::new(2024, 2, 1).unwrap())
                .open(s.0)
                .on_toggle(|s: &mut (bool, Option<CivilDate>), b, _| s.0 = b)
                .on_pick(|s: &mut (bool, Option<CivilDate>), v, _| s.1 = Some(v))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 450.),
        false,
    );
    h.press("date-day-3");
    h.key(Key::Escape);
    h.frame(0.);
    assert_eq!(*h.state(), (false, Some(initial)));
    assert!(h.find("date").unwrap().focused);
}

#[test]
fn time_invalid_draft_does_not_commit() {
    let mut h = Harness::new(
        (
            TextEdit::new("24"),
            TextEdit::new("00"),
            CivilTime::new(9, 30),
        ),
        |s, cx| {
            TimePicker::new("time", "Time", s.2)
                .open(true)
                .drafts(
                    &s.0,
                    &s.1,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>)| &mut s.0,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>)| &mut s.1,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>), v, _| s.2 = Some(v),
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 450.),
        false,
    );
    h.press("time-hour-draft-input");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().2, CivilTime::new(9, 30));
}

#[test]
fn slider_decimal_ticks_and_real_range() {
    let mut h = Harness::new(
        0.3f64,
        |s, cx| {
            Slider::new("decimal-slider", "Width", 0., 1., 0.3, *s)
                .on_change(|s: &mut f64, v, _| *s = v)
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 120.),
        false,
    );
    assert_eq!(h.find("decimal-slider").unwrap().role, "slider");
    h.key(Key::Tab);
    h.key(Key::End);
    h.frame(0.);
    assert_eq!(*h.state(), 1.);
    h.key(Key::Left);
    h.frame(0.);
    assert!((*h.state() - 0.9).abs() < 1e-12);
}

#[test]
fn money_sequential_edits_skip_virtual_zeroes() {
    let mut h = Harness::new(
        (TextEdit::new(""), String::new()),
        |s, cx| {
            MaskedField::new("money", "Money", Mask::Money, &s.0)
                .on_change(
                    |s: &mut (TextEdit, String)| &mut s.0,
                    |s: &mut (TextEdit, String), v, _| s.1 = v,
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 100.),
        false,
    );
    h.press("money-input");
    h.key(Key::Char('1'));
    h.frame(0.);
    assert_eq!(h.state().1, "1");
    h.key(Key::Char('2'));
    h.frame(0.);
    assert_eq!(h.state().1, "12");
    assert_eq!(h.state().0.text(), "0,12");
}

#[test]
fn number_decimal_draft_commits_on_blur_to_exact_units() {
    let mut h = Harness::new(
        (TextEdit::new("1,23"), 0i64),
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    NumberField::new("num", "Value", s.1, -1000, 1000, 1)
                        .scale(2)
                        .edit(&s.0, |s: &mut (TextEdit, i64)| &mut s.0)
                        .on_change(|s: &mut (TextEdit, i64), v, _| s.1 = v)
                        .on_draft_submit(
                            |s: &mut (TextEdit, i64)| &mut s.0,
                            |s: &mut (TextEdit, i64), v, _| s.1 = v,
                        )
                        .build(&t),
                )
                .child(
                    Button::row("other", "Other")
                        .on_press(|_: &mut (TextEdit, i64), _| {})
                        .build(&t),
                )
        },
        (360., 180.),
        false,
    );
    assert_eq!(h.find("num-draft-input").unwrap().role, "spinbutton");
    h.press("num-draft-input");
    h.press("other");
    assert_eq!(h.state().1, 123);
}

#[test]
fn select_skips_disabled_and_closes_on_outside() {
    let mut h = Harness::new(
        (Some(0usize), true),
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    Select::new("select", "Area", &["A", "B", "C"])
                        .current(s.0)
                        .disabled_indices(&[1])
                        .open(s.1)
                        .on_toggle(|s: &mut (Option<usize>, bool), b, _| s.1 = b)
                        .on_pick(|s: &mut (Option<usize>, bool), i, _| {
                            s.0 = Some(i);
                            s.1 = false
                        })
                        .build(&t),
                )
                .child(
                    Button::row("outside", "Outside")
                        .on_press(|_: &mut (Option<usize>, bool), _| {})
                        .build(&t),
                )
        },
        (360., 400.),
        false,
    );
    h.press("select-option-1");
    assert_eq!(h.state().0, Some(0));
    if !h.state().1 {
        h.press("select");
    }
    h.press("select-option-0");
    assert!(!h.state().1);
    h.press("select");
    h.press("outside");
    assert_eq!(*h.state(), (Some(0), false));
}

#[test]
fn suggestion_aba_generation_dismisses_stale_and_restores_confirmed() {
    let mut h = Harness::new(
        (TextEdit::new("a"), true),
        |s, cx| {
            SuggestionSearch::new("search", "Find", &s.0, &["A"])
                .result_query("a")
                .request_generation(3)
                .result_generation(1)
                .open(s.1)
                .on_query(|s: &mut (TextEdit, bool)| &mut s.0, |_, _, _| {})
                .on_cancel(
                    |s: &mut (TextEdit, bool)| &mut s.0,
                    "Confirmed",
                    |s: &mut (TextEdit, bool), _| s.1 = false,
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 250.),
        false,
    );
    assert!(h.find("search-option-0").is_none());
    h.press("search-input");
    h.key(Key::Escape);
    h.frame(0.);
    assert_eq!(h.state().0.text(), "Confirmed");
    assert!(!h.state().1);
}

#[test]
fn date_arrows_navigate_without_committing() {
    let initial = CivilDate::new(2024, 2, 1).unwrap();
    let mut h = Harness::new(
        Some(initial),
        |s, cx| {
            DatePicker::new("date", "Date", *s, CivilDate::new(2024, 2, 1).unwrap())
                .open(true)
                .on_pick(|s: &mut Option<CivilDate>, v, _| *s = Some(v))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 450.),
        false,
    );
    h.key(Key::Tab);
    h.key(Key::Tab);
    h.frame(0.);
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(*h.state(), Some(initial));
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!(*h.state(), Some(initial));
}

#[test]
fn time_draft_steps_without_commit_until_apply() {
    let mut h = Harness::new(
        (
            TextEdit::new("09"),
            TextEdit::new("59"),
            CivilTime::new(9, 59),
        ),
        |s, cx| {
            TimePicker::new("time", "Time", s.2)
                .open(true)
                .drafts(
                    &s.0,
                    &s.1,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>)| &mut s.0,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>)| &mut s.1,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>), v, _| s.2 = Some(v),
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 500.),
        false,
    );
    h.press("time-plus");
    assert_eq!(h.state().0.text(), "10");
    assert_eq!(h.state().1.text(), "00");
    assert_eq!(h.state().2, CivilTime::new(9, 59));
    h.press("time-apply");
    assert_eq!(h.state().2, CivilTime::new(10, 0));
}

#[test]
fn tags_add_button_retains_duplicate_draft() {
    let mut h = Harness::new(
        (
            vec![Tag {
                id: "draft".into(),
                label: "Draft".into(),
            }],
            TextEdit::new("draft"),
        ),
        |s, cx| {
            Tags::new("tags", "Labels", &s.0)
                .edit(&s.1)
                .on_add(
                    |s: &mut (Vec<Tag>, TextEdit)| &mut s.1,
                    |s: &mut (Vec<Tag>, TextEdit), label, _| {
                        s.0.push(Tag {
                            id: label.clone(),
                            label,
                        });
                        s.1.clear()
                    },
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 200.),
        false,
    );
    h.press("tags-add-input");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().0.len(), 1);
    assert_eq!(h.state().1.text(), "draft");
    assert_eq!(h.all().iter().filter(|e| e.role == "alert").count(), 1);
    assert_eq!(
        h.a11y("tags-add-error").unwrap()["name"],
        "Tag already exists"
    );
    assert!(h.find("tags-duplicate").is_none());
}

#[test]
fn number_disabled_draft_blur_cannot_commit() {
    let mut h = Harness::new(
        (TextEdit::new("2"), 1i64, 0usize),
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    NumberField::new("num", "Value", s.1, 0, 10, 1)
                        .disabled(true)
                        .edit(&s.0, |s: &mut (TextEdit, i64, usize)| &mut s.0)
                        .on_change(|s: &mut (TextEdit, i64, usize), v, _| {
                            s.1 = v;
                            s.2 += 1
                        })
                        .on_draft_submit(
                            |s: &mut (TextEdit, i64, usize)| &mut s.0,
                            |s: &mut (TextEdit, i64, usize), v, _| {
                                s.1 = v;
                                s.2 += 1
                            },
                        )
                        .build(&t),
                )
                .child(
                    Button::row("other", "Other")
                        .on_press(|_: &mut (TextEdit, i64, usize), _| {})
                        .build(&t),
                )
        },
        (360., 180.),
        false,
    );
    h.press("num-draft-input");
    h.press("other");
    h.frame(0.);
    assert_eq!((h.state().1, h.state().2), (1, 0));
}
#[test]
fn time_enter_commits_valid_draft_from_either_editor() {
    let mut h = Harness::new(
        (TextEdit::new("12"), TextEdit::new("34"), None, 0usize),
        |s, cx| {
            TimePicker::new("time", "Time", s.2)
                .open(true)
                .drafts(
                    &s.0,
                    &s.1,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>, usize)| &mut s.0,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>, usize)| &mut s.1,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>, usize), v, _| {
                        s.2 = Some(v);
                        s.3 += 1
                    },
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 500.),
        false,
    );
    h.press("time-hour-draft-input");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().2, CivilTime::new(12, 34));
    assert_eq!(h.state().3, 1);
    h.press("time-minute-draft-input");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().3, 2);
}
#[test]
fn suggestion_arrow_reopens_without_picking() {
    let mut h = Harness::new(
        (TextEdit::new("ca"), false, None::<usize>),
        |s, cx| {
            SuggestionSearch::new("search", "Find", &s.0, &["Cafe", "Camera"])
                .open(s.1)
                .on_query(
                    |s: &mut (TextEdit, bool, Option<usize>)| &mut s.0,
                    |_, _, _| {},
                )
                .on_open(|s: &mut (TextEdit, bool, Option<usize>), _| s.1 = true)
                .on_pick(|s: &mut (TextEdit, bool, Option<usize>), i, _| s.2 = Some(i))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 250.),
        false,
    );
    h.press("search-input");
    h.key(Key::Down);
    h.frame(0.);
    assert!(h.state().1);
    assert_eq!(h.state().2, None);
    assert!(h.find("search-option-0").is_some());
}

fn number_host(s: &(TextEdit, i64), cx: &Ctx) -> Node {
    let t = Theme::new(cx.system_dark, Accent::Blue);
    col()
        .child(
            NumberField::new("num", "Value", s.1, -1000, 1000, 1)
                .scale(2)
                .edit(&s.0, |s: &mut (TextEdit, i64)| &mut s.0)
                .on_change(|s: &mut (TextEdit, i64), v, _| s.1 = v)
                .on_draft_submit(
                    |s: &mut (TextEdit, i64)| &mut s.0,
                    |s: &mut (TextEdit, i64), v, _| s.1 = v,
                )
                .build(&t),
        )
        .child(
            Button::row("other", "Other")
                .on_press(|_: &mut (TextEdit, i64), _| {})
                .build(&t),
        )
}

#[test]
fn number_editable_draft_arrow_steps_update_host_and_display() {
    let mut h = Harness::new(
        (TextEdit::new("1,00"), 100i64),
        number_host,
        (360., 180.),
        false,
    );
    h.press("num-draft-input");
    assert!(h.find("num-draft-input").unwrap().focused);
    h.key(Key::Up);
    h.frame(0.);
    assert_eq!(h.state().1, 101, "editable spinbutton Up must step");
    assert_eq!(h.state().0.text(), "1,01");
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!(h.state().1, 100);
    assert_eq!(h.state().0.text(), "1,00");
    assert!(h.find("num-draft-input").unwrap().focused);
    h.press("other");
    assert_eq!(h.state().1, 100);
}
#[test]
fn number_editable_arrows_preserve_active_ime_composition() {
    let mut h = Harness::new(
        (TextEdit::new("1,00"), 100i64),
        number_host,
        (360., 180.),
        false,
    );
    h.press("num-draft-input");
    h.ime(rune::Ime::Preedit("pending".into(), None, Vec::new()));
    h.frame(0.);
    assert!(h.state().0.inner().is_composing());
    assert_eq!(h.state().0.inner().preedit().unwrap().0, "pending");
    assert_eq!(h.state().0.text(), "1,00");
    h.key(Key::Up);
    h.frame(0.);
    assert_eq!(h.state().1, 100);
    assert_eq!(h.state().0.text(), "1,00");
    assert!(h.state().0.inner().is_composing());
    assert_eq!(h.state().0.inner().preedit().unwrap().0, "pending");
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!(h.state().1, 100);
    assert!(h.state().0.inner().is_composing());
    assert_eq!(h.state().0.inner().preedit().unwrap().0, "pending");
    h.ime(rune::Ime::Preedit(String::new(), None, Vec::new()));
    h.frame(0.);
    assert!(!h.state().0.inner().is_composing());
    h.key(Key::Up);
    h.frame(0.);
    assert_eq!(h.state().1, 101);
}
#[test]
fn number_editable_arrows_respect_live_draft_bounds_and_host_reconciliation() {
    let mut h = Harness::new(
        (TextEdit::new("1,00"), 100i64, 0usize, false, false),
        |s, cx| {
            NumberField::new("num", "Value", s.1, -1000, 1000, 1)
                .scale(2)
                .disabled(s.3)
                .edit(&s.0, |s: &mut (TextEdit, i64, usize, bool, bool)| &mut s.0)
                .on_change(|s: &mut (TextEdit, i64, usize, bool, bool), v, _| {
                    s.2 += 1;
                    if s.4 {
                        s.0.set_text(&sync_labs_ui_core::fields::display_scaled(s.1, 2).unwrap());
                    } else {
                        s.1 = v;
                    }
                })
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 150.),
        false,
    );
    h.press("num-draft-input");
    h.update(|s, _| s.0.set_text("5,00"));
    h.key(Key::Up);
    h.frame(0.);
    assert_eq!((h.state().1, h.state().2), (501, 1));
    assert_eq!(h.state().0.text(), "5,01");
    h.update(|s, _| s.0.set_text("incomplete"));
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!((h.state().1, h.state().2), (501, 1));
    assert_eq!(h.state().0.text(), "incomplete");
    h.update(|s, _| s.0.set_text("10,00"));
    h.key(Key::Up);
    h.frame(0.);
    assert_eq!((h.state().1, h.state().2), (501, 1));
    assert_eq!(h.state().0.text(), "10,00");
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!((h.state().1, h.state().2), (999, 2));
    h.update(|s, _| s.4 = true);
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!((h.state().1, h.state().2), (999, 3));
    assert_eq!(h.state().0.text(), "9,99");
    h.update(|s, _| s.3 = true);
    h.press("num-draft-input");
    h.key(Key::Down);
    h.frame(0.);
    assert_eq!((h.state().1, h.state().2), (999, 3));
    assert_eq!(h.state().0.text(), "9,99");
}
#[test]
fn number_step_then_blur_keeps_stepped_value() {
    let mut h = Harness::new(
        (TextEdit::new("1.00"), 100i64),
        number_host,
        (360., 180.),
        false,
    );
    h.press("num-up");
    assert_eq!(h.state().1, 101);
    h.press("num-draft-input");
    h.press("other");
    assert_eq!(h.state().1, 101, "the blur undid the step");
}

// Guard (passes today): a typed draft is confirmed by the blur before "+" steps from it.
#[test]
fn number_typed_draft_then_plus_steps_from_typed() {
    let mut h = Harness::new(
        (TextEdit::new("1.00"), 100i64),
        number_host,
        (360., 180.),
        false,
    );
    h.press("num-draft-input");
    h.update(|s, _| s.0.set_text("5.00"));
    h.press("num-up");
    assert_eq!(
        h.state().1,
        501,
        "the step started from the old value and dropped the typed one"
    );
}

#[test]
fn radio_options_are_contoured_rows() {
    for dark in [false, true] {
        let h = Harness::new(
            Some(0usize),
            |s, cx| {
                RadioGroup::new("radio", "Choice", &["A", "B", "C"])
                    .selected(*s)
                    .disabled_indices(&[2])
                    .on_pick(|s: &mut Option<usize>, i, _| *s = Some(i))
                    .build(&Theme::new(cx.system_dark, Accent::Blue))
            },
            (320., 240.),
            dark,
        );
        let q = Theme::new(dark, Accent::Blue);
        for (i, border) in [q.tone().accent_text, q.tone().sep, q.tone().sep]
            .into_iter()
            .enumerate()
        {
            let row = h.inspect(&format!("radio-option-{i}")).unwrap();
            assert_eq!(row.border_color, Some(crate::theme::colour(border)));
            assert_eq!(row.fill, crate::theme::colour(q.tone().card));
            assert!(row.rect[3] >= 40.);
        }
    }
}

#[test]
fn field_select_exposes_validation_on_actual_combobox() {
    let h = Harness::new(
        (),
        |_, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            Field::select(
                "kind-field",
                "Category",
                Select::new("kind", "Category", &["A"]),
            )
            .input_key("kind")
            .required(true)
            .error("Choose a category")
            .build(&t)
        },
        (360., 180.),
        false,
    );
    let trigger = h.a11y("kind").unwrap();
    assert_eq!(trigger["role"], "combo-box");
    let states = trigger["states"].as_array().unwrap();
    assert!(states.iter().any(|v| v == "required"));
    assert!(states.iter().any(|v| v == "invalid"));
    assert_eq!(trigger["description"], "Choose a category");
}

#[test]
fn rating_stars_have_individual_card_boundaries() {
    for dark in [false, true] {
        let h = Harness::new(
            Some(3u8),
            |s, cx| {
                Rating::new("rating", "Score", *s, 5)
                    .on_pick(|s: &mut Option<u8>, v, _| *s = v)
                    .build(&Theme::new(cx.system_dark, Accent::Blue))
            },
            (360., 250.),
            dark,
        );
        let t = Theme::new(dark, Accent::Blue);
        for i in 0..5 {
            let star = h.inspect(&format!("rating-option-{i}")).unwrap();
            assert_eq!(star.fill, crate::theme::colour(t.tone().card));
            assert_eq!(
                star.border_color,
                Some(crate::theme::colour(if i == 2 {
                    t.tone().accent_text
                } else {
                    t.tone().sep
                }))
            );
            assert_eq!(star.rect[2], 38.);
            assert_eq!(star.rect[3], 38.);
        }
    }
}

#[test]
fn number_rejected_step_does_not_reappear_on_blur_when_host_reconciles_draft() {
    let mut h = Harness::new(
        (TextEdit::new("1.00"), 100i64, 0usize),
        |s, cx| {
            let t = Theme::new(cx.system_dark, Accent::Blue);
            col()
                .child(
                    NumberField::new("num", "Value", s.1, -1000, 1000, 1)
                        .scale(2)
                        .edit(&s.0, |s: &mut (TextEdit, i64, usize)| &mut s.0)
                        .on_change(|s: &mut (TextEdit, i64, usize), _candidate, _| {
                            // Reject the proposed step and reconcile the editable draft.
                            s.0.set_text(
                                &sync_labs_ui_core::fields::display_scaled(s.1, 2).unwrap(),
                            );
                        })
                        .on_draft_submit(
                            |s: &mut (TextEdit, i64, usize)| &mut s.0,
                            |s: &mut (TextEdit, i64, usize), value, _| {
                                s.1 = value;
                                s.2 += 1;
                            },
                        )
                        .build(&t),
                )
                .child(
                    Button::row("other", "Other")
                        .on_press(|_: &mut (TextEdit, i64, usize), _| {})
                        .build(&t),
                )
        },
        (360., 180.),
        false,
    );
    h.press("num-up");
    assert_eq!(h.state().1, 100);
    assert_eq!(h.state().0.text(), "1,00");
    h.press("num-draft-input");
    h.press("other");
    assert_eq!(h.state().1, 100);
    assert_eq!(h.state().2, 0);
}

#[test]
fn tags_duplicate_and_host_validation_have_one_alert_preserving_both_messages() {
    let mut h = Harness::new(
        (
            vec![Tag {
                id: "draft".into(),
                label: "Draft".into(),
            }],
            TextEdit::new("DRAFT"),
            0usize,
        ),
        |s, cx| {
            Tags::new("tags", "Labels", &s.0)
                .edit(&s.1)
                .error("Host validation")
                .on_add(
                    |s: &mut (Vec<Tag>, TextEdit, usize)| &mut s.1,
                    |s: &mut (Vec<Tag>, TextEdit, usize), _, _| s.2 += 1,
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 250.),
        false,
    );
    h.press("tags-add-button");
    h.press("tags-add-input");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().2, 0);
    assert_eq!(h.state().1.text(), "DRAFT");
    let alerts = h.all().iter().filter(|e| e.role == "alert").count();
    assert_eq!(alerts, 1);
    let error = h.a11y("tags-add-error").unwrap()["name"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(error.contains("Host validation") && error.contains("Tag already exists"));
}

#[test]
fn date_calendar_owns_gridcells_in_rows_with_weekday_headers() {
    let initial = CivilDate::new(2024, 2, 3).unwrap();
    let mut h = Harness::new(
        (true, Some(initial)),
        |s, cx| {
            DatePicker::new("date", "Date", s.1, CivilDate::new(2024, 2, 1).unwrap())
                .open(s.0)
                .min(CivilDate::new(2024, 2, 2).unwrap())
                .max(CivilDate::new(2024, 2, 28).unwrap())
                .on_toggle(|s: &mut (bool, Option<CivilDate>), b, _| s.0 = b)
                .on_pick(|s: &mut (bool, Option<CivilDate>), d, _| s.1 = Some(d))
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 540.),
        false,
    );
    let grid = h.a11y("date-calendar").unwrap();
    assert_eq!(
        grid["role"], "grid",
        "calendar accessibility ownership: {grid}"
    );
    assert_eq!(grid["rowCount"], 6);
    assert_eq!(grid["columnCount"], 7);
    let rows = grid["children"].as_array().unwrap();
    assert_eq!(rows.len(), 6);
    assert!(rows.iter().all(|row| row["role"] == "row"));
    let headers = rows[0]["children"].as_array().unwrap();
    assert_eq!(headers.len(), 7);
    assert!(
        headers
            .iter()
            .all(|header| header["role"] == "column-header")
    );
    let mut days = 0;
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row["rowIndex"], i + 1);
        if i == 0 {
            continue;
        }
        let children = row["children"].as_array().unwrap();
        for day in children {
            assert_eq!(day["role"], "grid-cell");
            days += 1;
            assert_eq!(day["key"], format!("date-day-{days}"));
            assert_eq!(day["columnIndex"], (3 + days - 1) % 7 + 1);
        }
    }
    assert_eq!(days, 29);
    let first = h.a11y("date-day-1").unwrap();
    assert!(
        first["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "disabled")
    );
    let selected = h.a11y("date-day-3").unwrap();
    assert!(
        selected["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "selected")
    );
    h.press("date-day-3");
    h.key(Key::Right);
    h.frame(0.);
    assert_eq!(h.state().1, Some(initial));
    assert!(h.find("date-day-4").unwrap().focused);
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(
        h.state().1,
        CivilDate::new(2024, 2, 4),
        "focus after Enter {:?}",
        h.all()
            .iter()
            .filter(|e| e.focused)
            .map(|e| &e.key)
            .collect::<Vec<_>>()
    );
    h.key(Key::Escape);
    h.frame(0.);
    assert!(h.a11y("date-calendar").is_none());
    assert!(h.find("date").unwrap().focused);
}

fn time_validation_harness(
    hour: &str,
    minute: &str,
) -> Harness<(TextEdit, TextEdit, Option<CivilTime>, usize)> {
    Harness::new(
        (TextEdit::new(hour), TextEdit::new(minute), None, 0),
        |s, cx| {
            TimePicker::new("time", "Time", s.2)
                .open(true)
                .drafts(
                    &s.0,
                    &s.1,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>, usize)| &mut s.0,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>, usize)| &mut s.1,
                    |s: &mut (TextEdit, TextEdit, Option<CivilTime>, usize), v, _| {
                        s.2 = Some(v);
                        s.3 += 1;
                    },
                )
                .build(&Theme::new(cx.system_dark, Accent::Blue))
        },
        (360., 800.),
        false,
    )
}

#[test]
fn time_picker_blank_drafts_start_without_invalid_fields() {
    let mut h = time_validation_harness("", "");
    assert!(
        h.a11y("time-hour-draft-error").is_none(),
        "initial empty hour is not a validation error"
    );
    assert!(h.a11y("time-minute-draft-error").is_none());
    for key in ["time-hour-draft-input", "time-minute-draft-input"] {
        let field = h.a11y(key).unwrap();
        assert!(
            !field["states"]
                .as_array()
                .is_some_and(|states| states.iter().any(|v| v == "invalid"))
        );
    }
    assert!(h.all().iter().all(|e| e.role != "alert"));
    let apply = h.a11y("time-apply").unwrap();
    assert!(
        apply["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|state| state == "disabled")
    );
    h.press("time-apply");
    h.press("time-hour-draft-input");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().2, None);
    assert_eq!(h.state().3, 0);
    h.paste("09");
    h.frame(0.);
    assert!(h.a11y("time-minute-draft-error").is_none());
    h.press("time-minute-draft-input");
    h.paste("30");
    h.frame(0.);
    h.press("time-apply");
    h.frame(0.);
    assert_eq!(h.state().2, CivilTime::new(9, 30));
    assert_eq!(h.state().3, 1);
}

#[test]
fn time_picker_invalid_fields_are_independent_and_submit_remains_guarded() {
    let mut h = time_validation_harness("24", "30");
    let invalid = |h: &Harness<_>, field| {
        h.a11y(field).unwrap()["states"]
            .as_array()
            .is_some_and(|states| states.iter().any(|v| v == "invalid"))
    };
    assert!(invalid(&h, "time-hour-draft-input"));
    assert_eq!(
        h.a11y("time-hour-draft-input").unwrap()["description"],
        "Use HH (00-23)"
    );
    assert!(
        !invalid(&h, "time-minute-draft-input"),
        "the valid minute was marked invalid by the malformed hour"
    );
    assert_eq!(h.a11y("time-hour-draft-error").unwrap()["role"], "alert");
    assert!(h.a11y("time-minute-draft-error").is_none());
    h.press("time-apply");
    h.press("time-hour-draft-input");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().3, 0);
    h.key(Key::Ctrl('a'));
    h.paste("09");
    h.frame(0.);
    assert!(!invalid(&h, "time-hour-draft-input"));
    h.press("time-minute-draft-input");
    h.key(Key::Ctrl('a'));
    h.paste("60");
    h.frame(0.);
    assert!(!invalid(&h, "time-hour-draft-input"));
    assert!(invalid(&h, "time-minute-draft-input"));
    assert_eq!(
        h.a11y("time-minute-draft-input").unwrap()["description"],
        "Use MM (00-59)"
    );
    assert!(h.a11y("time-hour-draft-error").is_none());
    assert_eq!(h.a11y("time-minute-draft-error").unwrap()["role"], "alert");
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().3, 0);
    h.key(Key::Ctrl('a'));
    h.paste("59");
    h.frame(0.);
    assert!(h.all().iter().all(|e| e.role != "alert"));
    h.key(Key::Enter);
    h.frame(0.);
    assert_eq!(h.state().2, CivilTime::new(9, 59));
    assert_eq!(h.state().3, 1);
}
