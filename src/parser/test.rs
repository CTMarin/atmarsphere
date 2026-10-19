use super::*;
use crate::model::ConfidenceFlag;

fn assert_close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9);
}

#[test]
fn given_missing_value_when_parse_optional_field_then_returns_none() {
    let raw_value: &str = "-999.00";

    let parsed_pressure: Result<Option<f64>, AtmarsphereError> = parse_optional_field(raw_value);

    assert_eq!(parsed_pressure.unwrap(), None);
}

#[test]
fn given_valid_float_when_parse_optional_field_then_returns_some() {
    let raw_value: &str = "757.90";

    let parsed_pressure: Result<Option<f64>, AtmarsphereError> = parse_optional_field(raw_value);

    assert_eq!(parsed_pressure.unwrap(), Some(757.9));
}

#[test]
fn given_invalid_float_when_parse_optional_field_then_returns_invalid_float() {
    let raw_value: &str = "abc";

    let parsed_pressure: Result<Option<f64>, AtmarsphereError> = parse_optional_field(raw_value);

    assert!(matches!(
        parsed_pressure,
        Err(AtmarsphereError::InvalidFloat(_))
    ));
}

#[test]
fn given_valid_confidence_when_parse_optional_field_then_returns_some_confidence() {
    let raw_value: &str = "01";

    let parsed_confidence: Result<Option<PressureConfidence>, AtmarsphereError> =
        parse_optional_field(raw_value);

    assert_eq!(
        parsed_confidence.unwrap(),
        Some(PressureConfidence {
            oscillator: ConfidenceFlag::BAD,
            shadow_effect: ConfidenceFlag::GOOD,
        })
    );
}

#[test]
fn given_missing_confidence_when_parse_optional_field_then_returns_none() {
    let raw_value: &str = "-999.00";

    let parsed_confidence: Result<Option<PressureConfidence>, AtmarsphereError> =
        parse_optional_field(raw_value);

    assert_eq!(parsed_confidence.unwrap(), None);
}

#[test]
fn given_lmst_with_milliseconds_when_parse_sol_time_then_returns_sol_and_seconds() {
    let raw_time: &str = "00660M00:00:51.314";

    let parsed_time: Result<(u32, f64), AtmarsphereError> = parse_sol_time(raw_time);

    assert_eq!(parsed_time.unwrap(), (660, 51.314));
}

#[test]
fn given_ltst_without_milliseconds_when_parse_sol_time_then_returns_sol_and_seconds() {
    let raw_time: &str = "00660 00:32:22";

    let parsed_time: Result<(u32, f64), AtmarsphereError> = parse_sol_time(raw_time);

    assert_eq!(parsed_time.unwrap(), (660, 1942.0));
}

#[test]
fn given_afternoon_time_when_parse_sol_time_then_adds_hours_minutes_and_seconds() {
    let raw_time: &str = "00010M13:45:02.123";

    let (sol, seconds): (u32, f64) = parse_sol_time(raw_time).unwrap();

    assert_eq!(sol, 10);
    assert_close(seconds, 49502.123);
}

#[test]
fn given_text_shorter_than_sol_when_parse_sol_time_then_returns_invalid_sol_time() {
    let raw_time: &str = "abc";

    let parsed_time: Result<(u32, f64), AtmarsphereError> = parse_sol_time(raw_time);

    assert!(matches!(
        parsed_time,
        Err(AtmarsphereError::InvalidSolTime(_))
    ));
}

#[test]
fn given_time_with_two_parts_when_parse_sol_time_then_returns_invalid_sol_time() {
    let raw_time: &str = "00660M00:00";

    let parsed_time: Result<(u32, f64), AtmarsphereError> = parse_sol_time(raw_time);

    assert!(matches!(
        parsed_time,
        Err(AtmarsphereError::InvalidSolTime(_))
    ));
}

#[test]
fn given_non_numeric_sol_when_parse_sol_time_then_returns_invalid_int() {
    let raw_time: &str = "ABCDEM00:00:00";

    let parsed_time: Result<(u32, f64), AtmarsphereError> = parse_sol_time(raw_time);

    assert!(matches!(parsed_time, Err(AtmarsphereError::InvalidInt(_))));
}

#[test]
fn given_existing_index_when_get_column_then_returns_value() {
    let record: StringRecord = StringRecord::from(vec!["a", "b"]);

    let column_value: Result<&str, AtmarsphereError> = get_column(&record, 1);

    assert_eq!(column_value.unwrap(), "b");
}

#[test]
fn given_index_out_of_range_when_get_column_then_returns_missing_column() {
    let record: StringRecord = StringRecord::from(vec!["a", "b"]);

    let column_value: Result<&str, AtmarsphereError> = get_column(&record, 5);

    assert!(matches!(
        column_value,
        Err(AtmarsphereError::MissingColumn(5))
    ));
}
