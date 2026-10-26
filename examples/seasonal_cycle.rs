use std::{iter::zip, path::Path};

use atmarsphere::{
    plot::{PlotLabels, draw_scatter_plot},
    storage::schema,
};
use polars::prelude::*;

const SOLS_PER_MARTIAN_YEAR: f64 = 669.0;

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
            .and(col(schema::LMST_SOL).lt(lit(SOLS_PER_MARTIAN_YEAR))),
    );

    let hourly_mean_lazy_frame: LazyFrame = valid_pressure_lazy_frame
        .with_column(
            (col(schema::LMST_SECONDS) / lit(3600.0))
                .floor()
                .cast(DataType::UInt32)
                .alias("lmst_hour"),
        )
        .group_by([col(schema::LMST_SOL), col("lmst_hour")])
        .agg([col(schema::PRESSURE_PA)
            .mean()
            .alias("hourly_mean_pressure_pa")])
        .sort(
            [schema::LMST_SOL, "lmst_hour"],
            SortMultipleOptions::default(),
        );

    let sol_mean_lazy_frame: LazyFrame = hourly_mean_lazy_frame
        .group_by([col(schema::LMST_SOL)])
        .agg([
            col("hourly_mean_pressure_pa")
                .mean()
                .alias("sol_mean_pressure_pa"),
            col("lmst_hour").len().alias("number_of_hours_in_sol"),
        ])
        .filter(col("number_of_hours_in_sol").eq(lit(24)))
        .sort([schema::LMST_SOL], SortMultipleOptions::default());

    let mean_pressure_by_sol_dataframe: DataFrame = sol_mean_lazy_frame.collect()?;
    println!("{}", mean_pressure_by_sol_dataframe);

    let pressure_by_sol_points: Vec<(f64, f64)> = zip(
        mean_pressure_by_sol_dataframe
            .column(schema::LMST_SOL)?
            .u32()?
            .iter(),
        mean_pressure_by_sol_dataframe
            .column("sol_mean_pressure_pa")?
            .f64()?
            .iter(),
    )
    .filter_map(|(sol, pressure)| match (sol, pressure) {
        (Some(sol), Some(pressure)) => Some((sol as f64, pressure)),
        _ => None,
    })
    .collect();

    let plot_labels: PlotLabels = PlotLabels {
        title: "Mars ATM Pressure Curiosity/REMS",
        x_label: "Sol",
        y_label: "ATM Pressure (Pa)",
    };

    draw_scatter_plot(
        &pressure_by_sol_points,
        &plot_labels,
        Path::new("figures/seasonal_cycle.svg"),
    )?;

    Ok(())
}
