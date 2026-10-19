use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

use glob::{GlobError, glob};
use polars::frame::DataFrame;

use crate::{
    model::{AtmarsphereError, FileOutcome, IngestReport, Record},
    parser::parse_tab_file,
    storage::{records_to_dataframe, write_parquet},
};

pub fn ingest_directory(
    pattern: &str,
    output_dir: &Path,
) -> Result<IngestReport, AtmarsphereError> {
    fs::create_dir_all(output_dir)?;

    let mut written: Vec<PathBuf> = vec![];
    let mut skipped: Vec<PathBuf> = vec![];
    let mut failures: Vec<(PathBuf, AtmarsphereError)> = vec![];

    for entry in glob(pattern)? {
        match process_entry(entry, output_dir) {
            FileOutcome::Written(path) => {
                log::info!("written {}", path.display());
                written.push(path)
            }
            FileOutcome::Skipped(path) => {
                log::debug!("skipped {}", path.display());
                skipped.push(path)
            }
            FileOutcome::Failed(path, error) => {
                log::warn!("failed {}: {error}", path.display());
                failures.push((path, error))
            }
        }
    }

    Ok(IngestReport {
        written,
        skipped,
        failures,
    })
}

pub fn ingest_file(input: &Path, output_path: &Path) -> Result<(), AtmarsphereError> {
    let records: Vec<Record> = parse_tab_file(input)?;
    let mut dataframe: DataFrame = records_to_dataframe(&records)?;
    write_parquet(&mut dataframe, &output_path)?;

    Ok(())
}

fn generate_output_path(input_path: &Path, output_dir: &Path) -> Result<PathBuf, AtmarsphereError> {
    let file_stem: &OsStr = input_path
        .file_stem()
        .ok_or_else(|| AtmarsphereError::InvalidFileName(input_path.to_path_buf()))?;

    Ok(output_dir.join(file_stem).with_extension("parquet"))
}

fn process_entry(entry: Result<PathBuf, GlobError>, output_dir: &Path) -> FileOutcome {
    let path: PathBuf = match entry {
        Ok(path) => path,
        Err(error) => return FileOutcome::Failed(error.path().to_path_buf(), error.into()),
    };
    let output_path: PathBuf = match generate_output_path(&path, output_dir) {
        Ok(output_path) => output_path,
        Err(error) => return FileOutcome::Failed(path, error),
    };
    if output_path.exists() {
        return FileOutcome::Skipped(path);
    }

    match ingest_file(&path, &output_path) {
        Ok(()) => FileOutcome::Written(path),
        Err(error) => FileOutcome::Failed(path, error),
    }
}

#[cfg(test)]
mod test;
