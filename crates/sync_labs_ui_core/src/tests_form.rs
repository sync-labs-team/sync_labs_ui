use super::{date::*, fields::*};
#[test]
fn masks_preserve_digits_and_exact_centavos() {
    assert_eq!(Mask::Cpf.normalize("123.x45.678-9012"), "12345678901");
    assert_eq!(Mask::Cpf.display("12345678901"), "123.456.789-01");
    assert_eq!(Mask::Cnpj.display("12345678000199"), "12.345.678/0001-99");
    assert_eq!(Mask::Phone.display("11987654321"), "(11) 98765-4321");
    assert_eq!(Mask::Money.display("123"), "1,23");
    assert_eq!(Mask::Money.display("1"), "0,01");
    assert_eq!(Mask::Money.cents("9223372036854775808"), None);
    assert_eq!(Mask::Cpf.cents("123"), None);
}
#[test]
fn integer_step_is_checked_and_saturating() {
    assert_eq!(
        step_integer(i64::MAX - 1, i64::MIN, i64::MAX, u64::MAX, true),
        Some(i64::MAX)
    );
    assert_eq!(
        step_integer(i64::MIN + 1, i64::MIN, i64::MAX, u64::MAX, false),
        Some(i64::MIN)
    );
    assert_eq!(step_integer(4, 0, 10, 0, true), None);
    assert_eq!(parse_integer("99", 0, 10), None);
    assert_eq!(parse_integer("-4", -9, 10), Some(-4));
}
#[test]
fn civil_date_and_time_validate_and_roll() {
    assert!(CivilDate::new(2024, 2, 29).is_some());
    assert!(CivilDate::new(2023, 2, 29).is_none());
    assert_eq!(
        CivilDate::new(2026, 12, 31).unwrap().next_month(true),
        CivilDate::new(2027, 1, 1)
    );
    assert_eq!(
        CivilDate::new(2026, 1, 1).unwrap().next_month(false),
        CivilDate::new(2025, 12, 1)
    );
    assert_eq!(CivilTime::parse("23:59"), CivilTime::new(23, 59));
    assert_eq!(CivilTime::parse("24:00"), None);
}
#[test]
fn slider_invalid_and_snap() {
    assert_eq!(slider_value(f64::NAN, 0., 10., 1.), None);
    assert_eq!(slider_value(4., 0., 10., 0.), None);
    assert_eq!(slider_value(9.6, 0., 10., 3.), Some(9.));
    assert_eq!(slider_value(12., 0., 10., 3.), Some(10.));
}
#[test]
fn suggestions_only_current_query() {
    assert!(!results_current("café", "ca"));
    assert!(results_current(" café ", "café"));
}

#[test]
fn weekday_is_monday_first() {
    assert_eq!(CivilDate::new(2024, 2, 29).unwrap().weekday(), 3);
    assert_eq!(CivilDate::new(2026, 12, 1).unwrap().weekday(), 1);
    assert_eq!(CivilDate::new(1, 1, 1).unwrap().weekday(), 0);
}

#[test]
fn masked_separator_backspace_removes_previous_digit() {
    assert_eq!(
        Mask::Cpf.backspace_separator("123.456", 4),
        Some(("124.56".into(), 2))
    );
    assert_eq!(Mask::Cpf.backspace_separator("123.456", 3), None);
    assert_eq!(
        Mask::Phone.backspace_separator("(12) 345", 5),
        Some(("(13) 45".into(), 2))
    );
}

#[test]
fn money_virtual_zeroes_and_grouping() {
    let m = Mask::Money;
    assert_eq!(m.normalize("0,01"), "1");
    assert_eq!(m.normalize("0,012"), "12");
    assert_eq!(m.display("123456789"), "1.234.567,89");
    assert_eq!(m.normalize("00000000000000000000123456789"), "123456789");
}
#[test]
fn decimal_parse_and_display_without_float() {
    assert_eq!(parse_scaled("1,23", 2, -500, 500), Some(123));
    assert_eq!(parse_scaled("-0.05", 2, -500, 500), Some(-5));
    assert_eq!(parse_scaled("1,234", 2, -500, 500), None);
    assert_eq!(
        display_scaled(i64::MIN, 2).as_deref(),
        Some("-92233720368547758,08")
    );
}
#[test]
fn slider_ticks_preserve_decimal_and_final_endpoint() {
    let ticks = SliderTicks::new(0., 1., 0.3).unwrap();
    assert_eq!(ticks.count(), 4);
    assert_eq!(ticks.value(4), Some(1.));
    assert_eq!(ticks.index(1.), Some(4));
    assert!((ticks.value(3).unwrap() - 0.9).abs() < 1e-12);
    assert!(SliderTicks::new(1e16, 1e16 + 100., 0.01).is_none());
    assert!(SliderTicks::new(0., 1., 1e-9).is_none());
}
#[test]
fn suggestion_generation_rejects_aba() {
    assert!(!results_current_generation("a", 3, "a", 1));
    assert!(results_current_generation("a", 3, "a", 3));
}

#[test]
fn civil_date_parse_rejects_invalid_draft() {
    assert_eq!(CivilDate::parse("29/02/2024"), CivilDate::new(2024, 2, 29));
    assert_eq!(CivilDate::parse("29/02/2023"), None);
    assert_eq!(CivilDate::parse("1/2/2024"), None);
}

#[test]
fn civil_minute_steps_clamp_midnight_and_end() {
    assert_eq!(
        CivilTime::new(23, 59).unwrap().step_minutes(1),
        CivilTime::new(23, 59).unwrap()
    );
    assert_eq!(
        CivilTime::new(0, 0).unwrap().step_minutes(-1),
        CivilTime::new(0, 0).unwrap()
    );
    assert_eq!(
        CivilTime::new(9, 59).unwrap().step_minutes(1),
        CivilTime::new(10, 0).unwrap()
    );
}

#[test]
fn money_deletion_has_no_virtual_zero_trap() {
    assert_eq!(
        Mask::Money.backspace_separator("0,01", 4),
        Some((String::new(), 0))
    );
    assert_eq!(
        Mask::Money.backspace_separator("0,12", 2),
        Some(("0,12".into(), 0))
    );
    assert_eq!(
        Mask::Money.backspace_separator("1.234,56", 2),
        Some(("234,56".into(), 0))
    );
}
