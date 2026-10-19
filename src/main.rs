use std::path::Path;
use std::process::ExitCode;

use atmarsphere::ingest::ingest_directory;

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let report = match ingest_directory("data/raw/**/*RMD*.TAB", Path::new("data/processed")) {
        Ok(report) => report,
        Err(error) => {
            log::error!("ingestion aborted: {error}");
            return ExitCode::FAILURE;
        }
    };

    log::info!(
        "done: {} written, {} skipped, {} failed",
        report.written.len(),
        report.skipped.len(),
        report.failures.len()
    );

    if report.failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
