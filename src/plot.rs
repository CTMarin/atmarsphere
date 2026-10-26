use std::{fs, ops::Range, path::Path};

use base64::{Engine, engine::general_purpose::STANDARD};
use plotters::{
    backend::SVGBackend,
    chart::{ChartBuilder, ChartContext},
    coord::{Shift, cartesian::Cartesian2d, types::RangedCoordf64},
    drawing::{DrawingArea, IntoDrawingArea},
    element::{Circle, Rectangle, Text},
    style::{
        Color, FontStyle, IntoFont, RGBColor, TRANSPARENT,
        text_anchor::{HPos, Pos, VPos},
    },
};

use crate::model::AtmarsphereError;

const FIGURE_SIZE_PX: (u32, u32) = (1200, 600);
const FONT_FAMILY: &str = "IBM Plex Sans";
const REGULAR_FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Regular.otf");
const BOLD_FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Bold.otf");
const TITLE_FONT_SIZE: u32 = 32;
const AXIS_DESCRIPTION_FONT_SIZE: u32 = 20;
const TICK_LABEL_FONT_SIZE: u32 = 16;
const SIGNATURE_TEXT: &str = "github.com/CTMarin";
const SIGNATURE_FONT_SIZE: u32 = 13;
const SIGNATURE_BOTTOM_OFFSET_PX: u32 = 6;
const LOGO_SVG_PATH: Option<&str> = None;
const LOGO_SIZE_PX: u32 = 48;
const MARGIN_PX: u32 = 20;
const BOTTOM_MARGIN_PX: u32 = 36;
const X_LABEL_AREA_SIZE_PX: u32 = 50;
const Y_LABEL_AREA_SIZE_PX: u32 = 70;
const POINT_RADIUS_PX: u32 = 3;
const SURFACE_COLOR: RGBColor = RGBColor(0xfb, 0xf8, 0xf4);
const PRIMARY_INK: RGBColor = RGBColor(0x1f, 0x1b, 0x18);
const SECONDARY_INK: RGBColor = RGBColor(0x5a, 0x53, 0x4d);
const MUTED_INK: RGBColor = RGBColor(0x8c, 0x84, 0x7c);
const GRID_COLOR: RGBColor = RGBColor(0xe8, 0xe2, 0xda);
const AXIS_COLOR: RGBColor = RGBColor(0xc9, 0xc0, 0xb6);
pub const SERIES_COLORS: [RGBColor; 5] = [
    RGBColor(0xc4, 0x50, 0x1f),
    RGBColor(0x2e, 0x6f, 0xb5),
    RGBColor(0x1a, 0x9a, 0x8a),
    RGBColor(0xb8, 0x86, 0x0b),
    RGBColor(0x7a, 0x5c, 0xc9),
];
pub const MAX_SCATTER_SERIES: usize = 3;
const POINT_COLOR: RGBColor = SERIES_COLORS[0];
const AXIS_PADDING_RATIO: f64 = 0.05;
const COLOR_BAR_AREA_PX: u32 = 140;
const COLOR_BAR_STEPS: u32 = 100;
const NEGATIVE_POLE_COLOR: RGBColor = SERIES_COLORS[1];
const POSITIVE_POLE_COLOR: RGBColor = SERIES_COLORS[0];
const NEUTRAL_COLOR: RGBColor = RGBColor(0xec, 0xe6, 0xdf);

pub struct PlotLabels<'a> {
    pub title: &'a str,
    pub x_label: &'a str,
    pub y_label: &'a str,
}

pub fn draw_scatter_plot(
    points: &[(f64, f64)],
    labels: &PlotLabels,
    output_path: &Path,
) -> Result<(), AtmarsphereError> {
    if points.is_empty() {
        return Err(AtmarsphereError::Plot("no points to plot".to_string()));
    }

    let (x_range, y_range): (Range<f64>, Range<f64>) = data_ranges(points);

    render_branded_svg(output_path, |root: &DrawingArea<SVGBackend, Shift>| {
        let mut chart: ChartContext<SVGBackend, Cartesian2d<RangedCoordf64, RangedCoordf64>> =
            ChartBuilder::on(root)
                .caption(
                    labels.title,
                    (FONT_FAMILY, TITLE_FONT_SIZE, FontStyle::Bold)
                        .into_font()
                        .color(&PRIMARY_INK),
                )
                .margin(MARGIN_PX)
                .margin_bottom(BOTTOM_MARGIN_PX)
                .x_label_area_size(X_LABEL_AREA_SIZE_PX)
                .y_label_area_size(Y_LABEL_AREA_SIZE_PX)
                .build_cartesian_2d(x_range, y_range)
                .map_err(to_plot_error)?;

        chart
            .configure_mesh()
            .bold_line_style(GRID_COLOR)
            .light_line_style(TRANSPARENT)
            .x_label_formatter(&format_tick)
            .y_label_formatter(&format_tick)
            .axis_style(AXIS_COLOR)
            .x_desc(labels.x_label)
            .y_desc(labels.y_label)
            .axis_desc_style(
                (FONT_FAMILY, AXIS_DESCRIPTION_FONT_SIZE)
                    .into_font()
                    .color(&SECONDARY_INK),
            )
            .label_style(
                (FONT_FAMILY, TICK_LABEL_FONT_SIZE)
                    .into_font()
                    .color(&SECONDARY_INK),
            )
            .draw()
            .map_err(to_plot_error)?;

        chart
            .draw_series(points.iter().map(|&(x_value, y_value)| {
                Circle::new((x_value, y_value), POINT_RADIUS_PX, POINT_COLOR.filled())
            }))
            .map_err(to_plot_error)?;

        Ok(())
    })
}

pub fn draw_heatmap(
    cells: &[(f64, f64, f64)],
    labels: &PlotLabels,
    value_label: &str,
    output_path: &Path,
) -> Result<(), AtmarsphereError> {
    if cells.is_empty() {
        return Err(AtmarsphereError::Plot("no cells to plot".to_string()));
    }

    let (x_range, y_range): (Range<f64>, Range<f64>) = heatmap_ranges(cells);
    let limit: f64 = symmetric_limit(cells);

    render_branded_svg(output_path, |root: &DrawingArea<SVGBackend, Shift>| {
        let (heatmap_area, color_bar_area): (
            DrawingArea<SVGBackend, Shift>,
            DrawingArea<SVGBackend, Shift>,
        ) = root.split_horizontally(FIGURE_SIZE_PX.0 - COLOR_BAR_AREA_PX);

        let mut heatmap_chart: ChartContext<
            SVGBackend,
            Cartesian2d<RangedCoordf64, RangedCoordf64>,
        > = ChartBuilder::on(&heatmap_area)
            .caption(
                labels.title,
                (FONT_FAMILY, TITLE_FONT_SIZE, FontStyle::Bold)
                    .into_font()
                    .color(&PRIMARY_INK),
            )
            .margin(MARGIN_PX)
            .margin_bottom(BOTTOM_MARGIN_PX)
            .x_label_area_size(X_LABEL_AREA_SIZE_PX)
            .y_label_area_size(Y_LABEL_AREA_SIZE_PX)
            .build_cartesian_2d(x_range, y_range)
            .map_err(to_plot_error)?;

        heatmap_chart
            .configure_mesh()
            .disable_x_mesh()
            .disable_y_mesh()
            .x_label_formatter(&format_tick)
            .y_label_formatter(&format_tick)
            .axis_style(AXIS_COLOR)
            .x_desc(labels.x_label)
            .y_desc(labels.y_label)
            .axis_desc_style(
                (FONT_FAMILY, AXIS_DESCRIPTION_FONT_SIZE)
                    .into_font()
                    .color(&SECONDARY_INK),
            )
            .label_style(
                (FONT_FAMILY, TICK_LABEL_FONT_SIZE)
                    .into_font()
                    .color(&SECONDARY_INK),
            )
            .y_labels(9)
            .draw()
            .map_err(to_plot_error)?;

        heatmap_chart
            .draw_series(cells.iter().map(|&(x_value, y_value, cell_value)| {
                Rectangle::new(
                    [(x_value, y_value), (x_value + 1.0, y_value + 1.0)],
                    diverging_color(cell_value, limit).filled(),
                )
            }))
            .map_err(to_plot_error)?;

        let mut color_bar_chart: ChartContext<
            SVGBackend,
            Cartesian2d<RangedCoordf64, RangedCoordf64>,
        > = ChartBuilder::on(&color_bar_area)
            .margin(MARGIN_PX)
            .margin_top(TITLE_FONT_SIZE + MARGIN_PX)
            .margin_bottom(BOTTOM_MARGIN_PX + X_LABEL_AREA_SIZE_PX)
            .y_label_area_size(Y_LABEL_AREA_SIZE_PX)
            .build_cartesian_2d(0.0..1.0, -limit..limit)
            .map_err(to_plot_error)?;

        color_bar_chart
            .configure_mesh()
            .disable_x_mesh()
            .disable_y_mesh()
            .x_labels(0)
            .y_label_formatter(&format_tick)
            .axis_style(AXIS_COLOR)
            .y_desc(value_label)
            .axis_desc_style(
                (FONT_FAMILY, AXIS_DESCRIPTION_FONT_SIZE)
                    .into_font()
                    .color(&SECONDARY_INK),
            )
            .label_style(
                (FONT_FAMILY, TICK_LABEL_FONT_SIZE)
                    .into_font()
                    .color(&SECONDARY_INK),
            )
            .y_labels(5)
            .draw()
            .map_err(to_plot_error)?;

        let step_height: f64 = 2.0 * limit / COLOR_BAR_STEPS as f64;
        color_bar_chart
            .draw_series((0..COLOR_BAR_STEPS).map(|step_index: u32| {
                let step_bottom: f64 = -limit + step_index as f64 * step_height;
                let step_top: f64 = step_bottom + step_height;
                let step_middle: f64 = (step_bottom + step_top) / 2.0;
                Rectangle::new(
                    [(0.0, step_bottom), (1.0, step_top)],
                    diverging_color(step_middle, limit).filled(),
                )
            }))
            .map_err(to_plot_error)?;

        Ok(())
    })
}

fn render_branded_svg<DrawContent>(
    output_path: &Path,
    draw_content: DrawContent,
) -> Result<(), AtmarsphereError>
where
    DrawContent: FnOnce(&DrawingArea<SVGBackend, Shift>) -> Result<(), AtmarsphereError>,
{
    if let Some(parent_directory) = output_path.parent() {
        fs::create_dir_all(parent_directory)?;
    }

    let mut svg_content: String = String::new();

    {
        let root: DrawingArea<SVGBackend, Shift> =
            SVGBackend::with_string(&mut svg_content, FIGURE_SIZE_PX).into_drawing_area();
        root.fill(&SURFACE_COLOR).map_err(to_plot_error)?;

        draw_content(&root)?;

        let signature_x: i32 = (FIGURE_SIZE_PX.0 - MARGIN_PX) as i32;
        let signature_y: i32 = (FIGURE_SIZE_PX.1 - SIGNATURE_BOTTOM_OFFSET_PX) as i32;
        root.draw(&Text::new(
            SIGNATURE_TEXT,
            (signature_x, signature_y),
            (FONT_FAMILY, SIGNATURE_FONT_SIZE)
                .into_font()
                .color(&MUTED_INK)
                .pos(Pos::new(HPos::Right, VPos::Bottom)),
        ))
        .map_err(to_plot_error)?;

        root.present().map_err(to_plot_error)?;
    }

    svg_content = insert_font_faces(&svg_content);

    if let Some(logo_path) = LOGO_SVG_PATH {
        let logo_svg_bytes: Vec<u8> = fs::read(logo_path)?;
        svg_content = insert_logo(&svg_content, &logo_svg_bytes);
    }

    fs::write(output_path, svg_content)?;

    Ok(())
}

fn insert_font_faces(svg_content: &str) -> String {
    let encoded_regular_font: String = STANDARD.encode(REGULAR_FONT_BYTES);
    let encoded_bold_font: String = STANDARD.encode(BOLD_FONT_BYTES);
    let font_faces: String = format!(
        "<defs><style>@font-face{{font-family:\"{FONT_FAMILY}\";font-weight:400;src:url(data:font/otf;base64,{encoded_regular_font}) format(\"opentype\");}}@font-face{{font-family:\"{FONT_FAMILY}\";font-weight:700;src:url(data:font/otf;base64,{encoded_bold_font}) format(\"opentype\");}}</style></defs>"
    );

    let opening_tag_end: Option<usize> = svg_content.find("<svg").and_then(|tag_start: usize| {
        svg_content[tag_start..]
            .find('>')
            .map(|relative_end: usize| tag_start + relative_end + 1)
    });

    match opening_tag_end {
        Some(insertion_index) => format!(
            "{}{}{}",
            &svg_content[..insertion_index],
            font_faces,
            &svg_content[insertion_index..]
        ),
        None => svg_content.to_string(),
    }
}

fn insert_logo(svg_content: &str, logo_svg_bytes: &[u8]) -> String {
    let encoded_logo: String = STANDARD.encode(logo_svg_bytes);
    let logo_x: u32 = FIGURE_SIZE_PX.0 - MARGIN_PX - LOGO_SIZE_PX;
    let logo_element: String = format!(
        "<image href=\"data:image/svg+xml;base64,{encoded_logo}\" x=\"{logo_x}\" y=\"{MARGIN_PX}\" width=\"{LOGO_SIZE_PX}\" height=\"{LOGO_SIZE_PX}\"/>\n"
    );

    match svg_content.rfind("</svg>") {
        Some(closing_tag_index) => format!(
            "{}{}{}",
            &svg_content[..closing_tag_index],
            logo_element,
            &svg_content[closing_tag_index..]
        ),
        None => svg_content.to_string(),
    }
}

fn to_plot_error(error: impl std::fmt::Display) -> AtmarsphereError {
    AtmarsphereError::Plot(error.to_string())
}

fn format_tick(value: &f64) -> String {
    let rounded_value: f64 = (value * 1_000_000.0).round() / 1_000_000.0;
    let normalized_value: f64 = rounded_value + 0.0;

    format!("{normalized_value}")
}

fn data_ranges(points: &[(f64, f64)]) -> (Range<f64>, Range<f64>) {
    let (min_x, max_x, min_y, max_y): (f64, f64, f64, f64) = points.iter().fold(
        (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ),
        |(current_min_x, current_max_x, current_min_y, current_max_y), &(x_value, y_value)| {
            (
                f64::min(current_min_x, x_value),
                f64::max(current_max_x, x_value),
                f64::min(current_min_y, y_value),
                f64::max(current_max_y, y_value),
            )
        },
    );

    (padded_range(min_x, max_x), padded_range(min_y, max_y))
}

fn padded_range(minimum: f64, maximum: f64) -> Range<f64> {
    let span: f64 = maximum - minimum;
    let padding: f64 = if span == 0.0 {
        1.0
    } else {
        span * AXIS_PADDING_RATIO
    };

    (minimum - padding)..(maximum + padding)
}

fn heatmap_ranges(cells: &[(f64, f64, f64)]) -> (Range<f64>, Range<f64>) {
    let (min_x, max_x, min_y, max_y): (f64, f64, f64, f64) = cells.iter().fold(
        (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ),
        |(current_min_x, current_max_x, current_min_y, current_max_y), &(x_value, y_value, _)| {
            (
                f64::min(current_min_x, x_value),
                f64::max(current_max_x, x_value),
                f64::min(current_min_y, y_value),
                f64::max(current_max_y, y_value),
            )
        },
    );

    (min_x..(max_x + 1.0), min_y..(max_y + 1.0))
}

fn symmetric_limit(cells: &[(f64, f64, f64)]) -> f64 {
    let largest_absolute_value: f64 = cells
        .iter()
        .fold(0.0, |current_largest, &(_, _, cell_value)| {
            f64::max(current_largest, cell_value.abs())
        });

    if largest_absolute_value == 0.0 {
        1.0
    } else {
        largest_absolute_value
    }
}

fn diverging_color(value: f64, limit: f64) -> RGBColor {
    let ratio: f64 = (value / limit).clamp(-1.0, 1.0);

    if ratio > 0.0 {
        interpolate_color(NEUTRAL_COLOR, POSITIVE_POLE_COLOR, ratio)
    } else {
        interpolate_color(NEUTRAL_COLOR, NEGATIVE_POLE_COLOR, -ratio)
    }
}

fn interpolate_color(start: RGBColor, end: RGBColor, fraction: f64) -> RGBColor {
    RGBColor(
        interpolate_channel(start.0, end.0, fraction),
        interpolate_channel(start.1, end.1, fraction),
        interpolate_channel(start.2, end.2, fraction),
    )
}

fn interpolate_channel(start: u8, end: u8, fraction: f64) -> u8 {
    let start_value: f64 = f64::from(start);
    let end_value: f64 = f64::from(end);

    (start_value + (end_value - start_value) * fraction).round() as u8
}

#[cfg(test)]
mod test;
