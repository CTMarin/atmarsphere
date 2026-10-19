use std::path::PathBuf;

use crate::model::AtmarsphereError;

pub enum FileOutcome {
    Written(PathBuf),
    Skipped(PathBuf),
    Failed(PathBuf, AtmarsphereError),
}

pub struct IngestReport {
    pub written: Vec<PathBuf>,
    pub skipped: Vec<PathBuf>,
    pub failures: Vec<(PathBuf, AtmarsphereError)>,
}
