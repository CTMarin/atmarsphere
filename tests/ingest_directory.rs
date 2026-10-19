use std::{
    fs,
    path::{Path, PathBuf},
};

use atmarsphere::ingest::ingest_directory;
use atmarsphere::model::IngestReport;
use tempfile::TempDir;

#[test]
fn given_directory_ingested_twice_when_ingest_directory_then_second_run_skips_all() {
    let temporary_directory: TempDir = TempDir::new().unwrap();
    let raw_directory: PathBuf = temporary_directory.path().join("raw");
    let output_directory: PathBuf = temporary_directory.path().join("processed");
    let fixture_path: PathBuf =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.TAB");
    fs::create_dir_all(&raw_directory).unwrap();
    fs::copy(&fixture_path, raw_directory.join("sample.TAB")).unwrap();
    let pattern: String = format!("{}/*.TAB", raw_directory.display());

    let first_report: IngestReport =
        ingest_directory(&pattern, Path::new(&output_directory)).unwrap();
    let second_report: IngestReport =
        ingest_directory(&pattern, Path::new(&output_directory)).unwrap();

    assert_eq!(first_report.written.len(), 1);
    assert_eq!(first_report.skipped.len(), 0);
    assert!(first_report.failures.is_empty());
    assert_eq!(second_report.written.len(), 0);
    assert_eq!(second_report.skipped.len(), 1);
    assert!(second_report.failures.is_empty());
}
