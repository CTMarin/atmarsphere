use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum AtmarsphereError {
    #[error("missing column {0}")]
    MissingColumn(usize),

    #[error("invalid integer: {0}")]
    InvalidInt(#[from] std::num::ParseIntError),

    #[error("invalid float: {0}")]
    InvalidFloat(#[from] std::num::ParseFloatError),

    #[error("csv error: {0}")]
    Csv(#[from] csv::Error),

    #[error("invalid sol time: {0}")]
    InvalidSolTime(String),

    #[error("invalid confidence level: {0}")]
    InvalidConfidenceLevel(String),

    #[error("glob pattern error: {0}")]
    InvalidGlobPattern(#[from] glob::PatternError),

    #[error("glob error: {0}")]
    InaccessiblePath(#[from] glob::GlobError),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("polars error: {0}")]
    Polars(#[from] polars::error::PolarsError),

    #[error("invalid file name: {0}")]
    InvalidFileName(PathBuf),

    #[error("plot error: {0}")]
    Plot(String),
}
