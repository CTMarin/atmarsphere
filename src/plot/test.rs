use super::*;

fn assert_close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9);
}

#[test]
fn given_nonzero_span_when_padded_range_then_adds_five_percent_each_side() {
    let padded: Range<f64> = padded_range(0.0, 100.0);

    assert_close(padded.start, -5.0);
    assert_close(padded.end, 105.0);
}

#[test]
fn given_zero_span_when_padded_range_then_adds_one_unit_each_side() {
    let padded: Range<f64> = padded_range(10.0, 10.0);

    assert_close(padded.start, 9.0);
    assert_close(padded.end, 11.0);
}

#[test]
fn given_points_when_data_ranges_then_covers_min_and_max_with_padding() {
    let points: Vec<(f64, f64)> = vec![(0.0, 700.0), (100.0, 900.0)];

    let (x_range, y_range): (Range<f64>, Range<f64>) = data_ranges(&points);

    assert_close(x_range.start, -5.0);
    assert_close(x_range.end, 105.0);
    assert_close(y_range.start, 690.0);
    assert_close(y_range.end, 910.0);
}

#[test]
fn given_no_points_when_draw_scatter_plot_then_returns_plot_error() {
    let temporary_directory: tempfile::TempDir = tempfile::tempdir().unwrap();
    let output_path: std::path::PathBuf = temporary_directory.path().join("plot.svg");
    let labels: PlotLabels = PlotLabels {
        title: "title",
        x_label: "x",
        y_label: "y",
    };

    let result: Result<(), AtmarsphereError> = draw_scatter_plot(&[], &labels, &output_path);

    assert!(matches!(result, Err(AtmarsphereError::Plot(_))));
}

#[test]
fn given_svg_and_logo_when_insert_logo_then_image_is_placed_before_closing_tag() {
    let svg_content: &str = "<svg>\n<rect/>\n</svg>\n";

    let result: String = insert_logo(svg_content, b"<svg/>");

    let image_position: usize = result.find("<image").unwrap();
    let closing_tag_position: usize = result.rfind("</svg>").unwrap();
    assert!(result.contains("data:image/svg+xml;base64,PHN2Zy8+"));
    assert!(result.contains("width=\"48\""));
    assert!(image_position < closing_tag_position);
    assert!(result.ends_with("</svg>\n"));
}

#[test]
fn given_svg_when_insert_font_faces_then_style_follows_opening_tag() {
    let svg_content: &str = "<svg width=\"10\" height=\"10\">\n<rect/>\n</svg>\n";

    let result: String = insert_font_faces(svg_content);

    assert!(result.starts_with("<svg width=\"10\" height=\"10\"><defs><style>@font-face"));
    assert_eq!(result.matches("@font-face").count(), 2);
    assert!(result.contains("font-weight:700"));
    assert!(result.contains("<rect/>"));
    assert!(result.ends_with("</svg>\n"));
}

#[test]
fn given_content_without_svg_tag_when_insert_font_faces_then_returns_it_unchanged() {
    let result: String = insert_font_faces("no svg here");

    assert_eq!(result, "no svg here");
}

fn channels(color: RGBColor) -> (u8, u8, u8) {
    (color.0, color.1, color.2)
}

#[test]
fn given_zero_value_when_diverging_color_then_returns_neutral_color() {
    let color: RGBColor = diverging_color(0.0, 10.0);

    assert_eq!(channels(color), channels(NEUTRAL_COLOR));
}

#[test]
fn given_value_at_positive_limit_when_diverging_color_then_returns_positive_pole() {
    let color: RGBColor = diverging_color(10.0, 10.0);

    assert_eq!(channels(color), channels(POSITIVE_POLE_COLOR));
}

#[test]
fn given_value_at_negative_limit_when_diverging_color_then_returns_negative_pole() {
    let color: RGBColor = diverging_color(-10.0, 10.0);

    assert_eq!(channels(color), channels(NEGATIVE_POLE_COLOR));
}

#[test]
fn given_value_beyond_limit_when_diverging_color_then_is_clamped_to_pole() {
    let color: RGBColor = diverging_color(20.0, 10.0);

    assert_eq!(channels(color), channels(POSITIVE_POLE_COLOR));
}

#[test]
fn given_cells_when_symmetric_limit_then_returns_largest_absolute_value() {
    let cells: Vec<(f64, f64, f64)> = vec![(0.0, 0.0, -30.0), (1.0, 0.0, 12.0)];

    let limit: f64 = symmetric_limit(&cells);

    assert_close(limit, 30.0);
}

#[test]
fn given_all_zero_cells_when_symmetric_limit_then_returns_one() {
    let cells: Vec<(f64, f64, f64)> = vec![(0.0, 0.0, 0.0), (1.0, 1.0, 0.0)];

    let limit: f64 = symmetric_limit(&cells);

    assert_close(limit, 1.0);
}

#[test]
fn given_cells_when_heatmap_ranges_then_spans_last_cell_edge() {
    let cells: Vec<(f64, f64, f64)> = vec![(10.0, 0.0, 1.0), (12.0, 23.0, 2.0)];

    let (x_range, y_range): (Range<f64>, Range<f64>) = heatmap_ranges(&cells);

    assert_close(x_range.start, 10.0);
    assert_close(x_range.end, 13.0);
    assert_close(y_range.start, 0.0);
    assert_close(y_range.end, 24.0);
}

#[test]
fn given_no_cells_when_draw_heatmap_then_returns_plot_error() {
    let temporary_directory: tempfile::TempDir = tempfile::tempdir().unwrap();
    let output_path: std::path::PathBuf = temporary_directory.path().join("heatmap.svg");
    let labels: PlotLabels = PlotLabels {
        title: "title",
        x_label: "x",
        y_label: "y",
    };

    let result: Result<(), AtmarsphereError> = draw_heatmap(&[], &labels, "value", &output_path);

    assert!(matches!(result, Err(AtmarsphereError::Plot(_))));
}

#[test]
fn given_whole_number_when_format_tick_then_has_no_decimals() {
    let label: String = format_tick(&100.0);

    assert_eq!(label, "100");
}

#[test]
fn given_negative_whole_number_when_format_tick_then_keeps_sign_without_decimals() {
    let label: String = format_tick(&-50.0);

    assert_eq!(label, "-50");
}

#[test]
fn given_fractional_number_when_format_tick_then_keeps_decimals() {
    let label: String = format_tick(&0.5);

    assert_eq!(label, "0.5");
}

#[test]
fn given_floating_point_noise_when_format_tick_then_rounds_it_away() {
    let label: String = format_tick(&(0.1 + 0.2));

    assert_eq!(label, "0.3");
}

#[test]
fn given_negative_zero_when_format_tick_then_returns_zero() {
    let label: String = format_tick(&-0.0);

    assert_eq!(label, "0");
}
