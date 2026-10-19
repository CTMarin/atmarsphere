use std::path::PathBuf;

use atmarsphere::model::{AtmarsphereError, ConfidenceFlag, PressureConfidence, Record};
use atmarsphere::parser::parse_tab_file;

fn assert_close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9);
}

fn load_sample_records() -> Vec<Record> {
    let fixture_path: PathBuf =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.TAB");
    let records: Result<Vec<Record>, AtmarsphereError> = parse_tab_file(&fixture_path);
    records.unwrap()
}

#[test]
fn given_sample_file_when_parse_tab_file_then_returns_one_record_per_line() {
    let records: Vec<Record> = load_sample_records();

    let complete_record: Record = records[2];
    let bad_oscillator_record: Record = records[1];
    assert_eq!(records.len(), 3);
    assert_eq!(complete_record.time.timestamp, 397584272);
    assert_eq!(complete_record.time.lmst_sol, 1);
    assert_close(complete_record.time.lmst_seconds, 47717.48);
    assert_eq!(complete_record.time.ltst_sol, 1);
    assert_close(complete_record.time.ltst_seconds, 49714.0);
    assert_eq!(complete_record.pressure.value_pa, Some(705.83));
    assert_eq!(complete_record.pressure.uncertainty_pa, Some(2.7));
    assert_eq!(
        complete_record.pressure.confidence,
        Some(PressureConfidence {
            oscillator: ConfidenceFlag::GOOD,
            shadow_effect: ConfidenceFlag::GOOD,
        })
    );
    assert_eq!(
        bad_oscillator_record.pressure.confidence,
        Some(PressureConfidence {
            oscillator: ConfidenceFlag::BAD,
            shadow_effect: ConfidenceFlag::GOOD,
        })
    );
}

#[test]
fn given_row_with_missing_pressure_when_parse_tab_file_then_pressure_fields_are_none() {
    let records: Vec<Record> = load_sample_records();

    let missing_pressure_record: Record = records[0];

    assert_eq!(missing_pressure_record.pressure.value_pa, None);
    assert_eq!(missing_pressure_record.pressure.uncertainty_pa, None);
    assert_eq!(missing_pressure_record.pressure.confidence, None);
}
