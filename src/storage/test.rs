use super::*;
use crate::model::{ConfidenceFlag, ObservationTime, PressureConfidence, PressureReading};
use polars::prelude::{ParquetReader, SerReader};
use tempfile::TempDir;

fn build_record(timestamp: i64, pressure: PressureReading) -> Record {
    Record {
        time: ObservationTime {
            timestamp,
            lmst_sol: 1,
            ltst_sol: 1,
            lmst_seconds: 100.5,
            ltst_seconds: 200.5,
        },
        pressure,
    }
}

fn build_complete_record(timestamp: i64) -> Record {
    build_record(
        timestamp,
        PressureReading {
            value_pa: Some(705.83),
            uncertainty_pa: Some(2.7),
            confidence: Some(PressureConfidence {
                oscillator: ConfidenceFlag::GOOD,
                shadow_effect: ConfidenceFlag::BAD,
            }),
        },
    )
}

fn build_incomplete_record(timestamp: i64) -> Record {
    build_record(
        timestamp,
        PressureReading {
            value_pa: None,
            uncertainty_pa: None,
            confidence: None,
        },
    )
}

#[test]
fn given_records_when_records_to_dataframe_then_has_one_row_per_record_and_schema_columns() {
    let records: Vec<Record> = vec![build_complete_record(1), build_complete_record(2)];

    let dataframe: DataFrame = records_to_dataframe(&records).unwrap();

    let column_names: Vec<String> = dataframe
        .get_column_names()
        .iter()
        .map(|name| name.to_string())
        .collect();
    let expected_column_names: Vec<&str> = vec![
        schema::TIMESTAMP,
        schema::LMST_SOL,
        schema::LTST_SOL,
        schema::LMST_SECONDS,
        schema::LTST_SECONDS,
        schema::PRESSURE_PA,
        schema::PRESSURE_UNCERTAINTY_PA,
        schema::PRESSURE_OSCILLATOR_OK,
        schema::PRESSURE_SHADOW_EFFECT_OK,
    ];
    assert_eq!(dataframe.height(), 2);
    assert_eq!(column_names, expected_column_names);
}

#[test]
fn given_record_with_missing_values_when_records_to_dataframe_then_columns_are_null() {
    let records: Vec<Record> = vec![build_complete_record(1), build_incomplete_record(2)];

    let dataframe: DataFrame = records_to_dataframe(&records).unwrap();

    let pressure_null_count: usize = dataframe.column(schema::PRESSURE_PA).unwrap().null_count();
    let oscillator_null_count: usize = dataframe
        .column(schema::PRESSURE_OSCILLATOR_OK)
        .unwrap()
        .null_count();
    assert_eq!(pressure_null_count, 1);
    assert_eq!(oscillator_null_count, 1);
}

#[test]
fn given_dataframe_when_write_parquet_then_file_exists_without_temporary_file() {
    let temporary_directory: TempDir = TempDir::new().unwrap();
    let parquet_path: PathBuf = temporary_directory.path().join("sample.parquet");
    let temporary_file_path: PathBuf = temporary_directory.path().join("sample.parquet.tmp");
    let records: Vec<Record> = vec![build_complete_record(1), build_complete_record(2)];
    let mut dataframe: DataFrame = records_to_dataframe(&records).unwrap();

    write_parquet(&mut dataframe, &parquet_path).unwrap();

    let parquet_file: File = File::open(&parquet_path).unwrap();
    let read_back_dataframe: DataFrame = ParquetReader::new(parquet_file).finish().unwrap();
    assert!(parquet_path.exists());
    assert!(!temporary_file_path.exists());
    assert_eq!(read_back_dataframe.height(), 2);
}
