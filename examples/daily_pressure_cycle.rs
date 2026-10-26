use std::{ops::Sub, path::Path};

use atmarsphere::{
    plot::{PlotLabels, draw_heatmap},
    storage::schema,
};
use polars::prelude::*;

const SOLS_PER_MARTIAN_YEAR: f64 = 669.0;
const LTST_HOUR: &str = "ltst_hour";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pressure_lazy_frame: LazyFrame = LazyFrame::scan_parquet(
        PlRefPath::new("data/processed/*.parquet"),
        ScanArgsParquet::default(),
    )?;

    let valid_pressure_lazy_frame: LazyFrame = pressure_lazy_frame.clone().filter(
        col(schema::PRESSURE_PA)
            .is_not_null()
            .and(col(schema::PRESSURE_OSCILLATOR_OK).eq(lit(true)))
            .and(col(schema::PRESSURE_SHADOW_EFFECT_OK).eq(lit(true)))
            .and(col(schema::LTST_SOL).lt(lit(SOLS_PER_MARTIAN_YEAR))),
    );

    let hourly_mean_lazy_frame: LazyFrame = valid_pressure_lazy_frame
        .with_column(
            (col(schema::LTST_SECONDS) / lit(3600.0))
                .floor()
                .cast(DataType::UInt32)
                .alias(LTST_HOUR),
        )
        .group_by([col(schema::LTST_SOL), col(LTST_HOUR)])
        .agg([col(schema::PRESSURE_PA)
            .mean()
            .alias("hourly_mean_pressure_pa")])
        .sort(
            [schema::LTST_SOL, LTST_HOUR],
            SortMultipleOptions::default(),
        );

    let pressure_anomaly_by_sols_lazy_frame: LazyFrame = hourly_mean_lazy_frame
        .with_columns([
            col("hourly_mean_pressure_pa")
                .mean()
                .over([col(schema::LTST_SOL)])?
                .alias("sol_mean_pressure_pa"),
            col(LTST_HOUR)
                .len()
                .over([col(schema::LTST_SOL)])?
                .alias("number_of_hours_in_sol"),
        ])
        .filter(col("number_of_hours_in_sol").eq(lit(24)))
        .with_column(
            col("hourly_mean_pressure_pa")
                .sub(col("sol_mean_pressure_pa"))
                .alias("pressure_anomaly_pa"),
        )
        .sort(
            [schema::LTST_SOL, LTST_HOUR],
            SortMultipleOptions::default(),
        );

    let pressure_anomaly_by_sols_dataframe: DataFrame =
        pressure_anomaly_by_sols_lazy_frame.collect()?;
    println!("{}", pressure_anomaly_by_sols_dataframe);

    let pressure_anomaly_by_sols_points: Vec<(f64, f64, f64)> = pressure_anomaly_by_sols_dataframe
        .column(schema::LTST_SOL)?
        .u32()?
        .iter()
        .zip(
            pressure_anomaly_by_sols_dataframe
                .column(LTST_HOUR)?
                .u32()?
                .iter(),
        )
        .zip(
            pressure_anomaly_by_sols_dataframe
                .column("pressure_anomaly_pa")?
                .f64()?
                .iter(),
        )
        .filter_map(|((sol, hour), anomaly)| match (sol, hour, anomaly) {
            (Some(sol), Some(hour), Some(anomaly)) => Some((sol as f64, hour as f64, anomaly)),
            _ => None,
        })
        .collect();

    let plot_labels: PlotLabels = PlotLabels {
        title: "Mars ATM Pressure Anomaly Curiosity/REMS",
        x_label: "Sol",
        y_label: "Hours in sol",
    };

    draw_heatmap(
        &pressure_anomaly_by_sols_points,
        &plot_labels,
        "Anomaly (Pa)",
        Path::new("figures/daily_pressure_cycle.svg"),
    )?;

    Ok(())
}
