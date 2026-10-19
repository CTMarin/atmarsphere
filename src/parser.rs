mod columns;

use std::{num::ParseFloatError, path::Path, str::FromStr};

use csv::StringRecord;

use crate::model::{
    AtmarsphereError, ObservationTime, PressureConfidence, PressureReading, Record,
};

const MISSING_TEXT: &str = "-999.00";

pub fn parse_tab_file(path_to_file: &Path) -> Result<Vec<Record>, AtmarsphereError> {
    let mut results: Vec<Record> = vec![];

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .trim(csv::Trim::All)
        .from_path(path_to_file)?;

    for result in reader.records() {
        let row: StringRecord = result?;

        let timestamp: i64 = get_column(&row, columns::TIMESTAMP)?.parse()?;
        let (lmst_sol, lmst_seconds): (u32, f64) =
            parse_sol_time(get_column(&row, columns::LMST)?)?;
        let (ltst_sol, ltst_seconds): (u32, f64) =
            parse_sol_time(get_column(&row, columns::LTST)?)?;
        let value_pa: Option<f64> =
            parse_optional_field::<f64>(get_column(&row, columns::PRESSURE)?)?;
        let uncertainty_pa: Option<f64> =
            parse_optional_field::<f64>(get_column(&row, columns::PRESSURE_UNCERTAINTY)?)?;
        let confidence: Option<PressureConfidence> = parse_optional_field::<PressureConfidence>(
            get_column(&row, columns::PRESSURE_CONFIDENCE)?,
        )?;

        results.push(Record {
            time: ObservationTime {
                timestamp,
                lmst_sol,
                ltst_sol,
                lmst_seconds,
                ltst_seconds,
            },
            pressure: PressureReading {
                value_pa,
                uncertainty_pa,
                confidence,
            },
        });
    }

    Ok(results)
}

fn get_column(raw_row: &StringRecord, index: usize) -> Result<&str, AtmarsphereError> {
    raw_row
        .get(index)
        .ok_or(AtmarsphereError::MissingColumn(index))
}

fn parse_optional_field<T>(raw: &str) -> Result<Option<T>, AtmarsphereError>
where
    T: FromStr,
    AtmarsphereError: From<T::Err>,
{
    if raw == MISSING_TEXT {
        return Ok(None);
    }
    Ok(Some(raw.parse::<T>()?))
}

fn parse_sol_time(time: &str) -> Result<(u32, f64), AtmarsphereError> {
    let sol: u32 = time
        .get(0..5)
        .ok_or_else(|| AtmarsphereError::InvalidSolTime(time.to_string()))?
        .parse()?;
    let string_time: &str = time
        .get(6..)
        .ok_or_else(|| AtmarsphereError::InvalidSolTime(time.to_string()))?;
    let time_parts: Vec<f64> = string_time
        .split(':')
        .map(|part| part.parse::<f64>())
        .collect::<Result<Vec<f64>, ParseFloatError>>()?;
    let [hours, minutes, seconds] = time_parts[..] else {
        return Err(AtmarsphereError::InvalidSolTime(time.to_string()));
    };

    Ok((sol, hours * 3600.0 + minutes * 60.0 + seconds))
}

#[cfg(test)]
mod test;
