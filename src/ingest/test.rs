use super::*;
use tempfile::TempDir;

#[test]
fn given_tab_path_when_generate_output_path_then_returns_parquet_in_output_dir() {
    let input_path: &Path = Path::new("data/raw/SOL_00584_00707/SOL00660/sample.TAB");
    let output_directory: &Path = Path::new("out");

    let output_path: Result<PathBuf, AtmarsphereError> =
        generate_output_path(input_path, output_directory);

    assert_eq!(output_path.unwrap(), PathBuf::from("out/sample.parquet"));
}

#[test]
fn given_path_without_file_name_when_generate_output_path_then_returns_invalid_file_name() {
    let input_path: &Path = Path::new("");
    let output_directory: &Path = Path::new("out");

    let output_path: Result<PathBuf, AtmarsphereError> =
        generate_output_path(input_path, output_directory);

    assert!(matches!(
        output_path,
        Err(AtmarsphereError::InvalidFileName(_))
    ));
}

#[test]
fn given_existing_parquet_when_process_entry_then_returns_skipped() {
    let temporary_directory: TempDir = TempDir::new().unwrap();
    let fixture_path: PathBuf =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.TAB");
    let tab_path: PathBuf = temporary_directory.path().join("sample.TAB");
    let output_directory: PathBuf = temporary_directory.path().join("processed");
    fs::copy(&fixture_path, &tab_path).unwrap();
    fs::create_dir_all(&output_directory).unwrap();
    let existing_parquet_path: PathBuf =
        generate_output_path(&tab_path, &output_directory).unwrap();
    fs::write(&existing_parquet_path, b"").unwrap();

    let outcome: FileOutcome = process_entry(Ok(tab_path), &output_directory);

    assert!(matches!(outcome, FileOutcome::Skipped(_)));
}
