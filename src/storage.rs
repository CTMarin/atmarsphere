pub mod schema;

use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

use polars::{df, error::PolarsResult, frame::DataFrame, io::parquet::write::ParquetWriter};

use crate::model::{AtmarsphereError, Record};

pub fn records_to_dataframe(records: &[Record]) -> PolarsResult<DataFrame> {
    let timestamps: Vec<i64> = records.iter().map(|record| record.time.timestamp).collect();
    let lmst_sols: Vec<u32> = records.iter().map(|record| record.time.lmst_sol).collect();
    let ltst_sols: Vec<u32> = records.iter().map(|record| record.time.ltst_sol).collect();
    let lmst_seconds: Vec<f64> = records
        .iter()
        .map(|record| record.time.lmst_seconds)
        .collect();
    let ltst_seconds: Vec<f64> = records
        .iter()
        .map(|record| record.time.ltst_seconds)
        .collect();
    let pressure_pa: Vec<Option<f64>> = records
        .iter()
        .map(|record| record.pressure.value_pa)
        .collect();
    let pressure_uncertainties_pa: Vec<Option<f64>> = records
        .iter()
        .map(|record| record.pressure.uncertainty_pa)
        .collect();
    let pressure_oscillator_ok: Vec<Option<bool>> = records
        .iter()
        .map(|record| {
            record
                .pressure
                .confidence
                .and_then(|confidence| confidence.oscillator.as_bool())
        })
        .collect();
    let pressure_shadow_effect_ok: Vec<Option<bool>> = records
        .iter()
        .map(|record| {
            record
                .pressure
                .confidence
                .and_then(|confidence| confidence.shadow_effect.as_bool())
        })
        .collect();

    df![
        schema::TIMESTAMP => timestamps,
        schema::LMST_SOL => lmst_sols,
        schema::LTST_SOL => ltst_sols,
        schema::LMST_SECONDS => lmst_seconds,
        schema::LTST_SECONDS => ltst_seconds,
        schema::PRESSURE_PA => pressure_pa,
        schema::PRESSURE_UNCERTAINTY_PA => pressure_uncertainties_pa,
        schema::PRESSURE_OSCILLATOR_OK => pressure_oscillator_ok,
        schema::PRESSURE_SHADOW_EFFECT_OK => pressure_shadow_effect_ok
    ]
}

pub fn write_parquet(dataframe: &mut DataFrame, path: &Path) -> Result<(), AtmarsphereError> {
    let temporary_file_path: PathBuf = path.with_extension("parquet.tmp");
    let temporary_file: File = File::create(&temporary_file_path)?;

    ParquetWriter::new(temporary_file).finish(dataframe)?;
    fs::rename(&temporary_file_path, path)?;

    Ok(())
}

#[cfg(test)]
mod test;
