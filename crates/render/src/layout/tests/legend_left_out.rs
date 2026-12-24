//! The rows a legend too tall for its box leaves out, counted by layer (#5508).

use super::*;

/// `first` listed over `second`, each a classified raster drawn by its colour table.
fn rasters(first: &str, first_classes: usize, second: &str, second_classes: usize) -> Map {
    use rustgis_data::raster::{ColorHint, Crs, GeoTransform, Raster};
    let mut map = Map::new("m");
    for (name, n) in [(second, second_classes), (first, first_classes)] {
        let gt = GeoTransform { origin_x: 0.0, origin_y: 1.0, pixel_width: 0.01, pixel_height: -0.01 };
        let mut palette = vec![[0, 0, 0, 0]; 256];
        for (v, px) in palette.iter_mut().enumerate().take(n + 1).skip(1) {
            *px = [v as u8, 255 - v as u8, 128, 255];
        }
        let data: Vec<f32> = (1..=n).map(|v| v as f32).collect();
        let mut r = Raster::new(name, n as u32, 1, vec![data], gt, Crs::LonLat, None, ColorHint::Palette(palette), "UInt8").unwrap();
        r.bands[0].classes = vec![String::new(), "Forest".into()];
        let mut rl = rustgis_map::raster::RasterLayer::from_path(r, format!("{name}.tif"));
        rl.style.renderer = rustgis_map::raster::RasterRenderer::colormap();
        map.add_raster(name, rl);
    }
    map
}

/// What `legend_missing` fitted `map`'s legend in a box `h` points tall at 1:1, untitled.
fn fitted(map: &Map, h: f32) -> legend::Fitted {
    let mut pm = Pixmap::new(400, 400).unwrap();
    let mut fitted = None;
    crate::canvas::with_canvas(&mut pm, |c| {
        let r = Rect::from_xywh(0.0, 0.0, 400.0, h).unwrap();
        fitted = legend::legend_missing(c, r, map, (("", ""), 1, LegendFit::Manual), None, opts(true), INK, 1.0).1;
    });
    fitted.expect("a legend is fitted")
}

/// The rows `rows` from `at` on counted by the layer or heading each belongs to, as the drawing
/// counts what a legend too tall for its box leaves out.
fn left_out_from(rows: &[LegendRow], at: usize) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    let mut current = "";
    for row in &rows[at..] {
        match row {
            LegendRow::Break | LegendRow::OneRow | LegendRow::Under => continue,
            LegendRow::Plain(l, ..) | LegendRow::Class(l, ..) | LegendRow::Sizes(l, ..) | LegendRow::Heat(l, ..) => {
                current = l.name.as_str();
            }
            LegendRow::Head(name) | LegendRow::Heading(name) => current = name.as_ref(),
            LegendRow::Picture(_) => {}
        }
        match out.iter_mut().find(|(n, _)| n.as_str() == current) {
            Some((_, c)) => *c += 1,
            None => out.push((current.to_string(), 1)),
        }
    }
    out
}

/// Where the one column of `map`'s legend in a box `h` points tall at 1:1 stops: its first row it
/// leaves undrawn, counted as [`legend::legend_column`] counts it.
fn column_stop(map: &Map, opts: &LegendOptions, h: f32) -> usize {
    let rows = legend::legend_rows(map, None, opts);
    let sides = legend::symbol_sides(&rows, opts.scale);
    let sizes = legend::RowSizes::of(&rows, &sides, opts.size, opts.look());
    let m = legend::Measured::new(&rows, &sides, &sizes);
    let starts = legend::drawn_starts(m, 1, legend::balanced(m, 1, h).1, h);
    assert_eq!(starts, [0], "one column holds every row");
    let mut pm = Pixmap::new(400, 400).unwrap();
    let mut stop = 0;
    crate::canvas::with_canvas(&mut pm, |c| {
        let r = Rect::from_xywh(0.0, 0.0, 400.0, h).unwrap();
        let mut undrawn = Default::default();
        stop = legend::legend_column(c, r, m, (false, 0.0), map, opts, INK, 1.0, (legend::Pass::Ink, &mut undrawn));
    });
    stop
}

/// A legend too tall for its box is fitted with the rows it left out counted by the layer they
/// belong to, in the order first met — the very rows its column stops at.
#[test]
fn a_too_tall_legend_counts_the_rows_it_left_out_by_layer() {
    let map = rasters("Alpha", 8, "Beta", 20);
    let opts = opts(true);
    let total = legend::legend_rows(&map, None, &opts).len();
    // Room for about half its rows.
    let h = (total / 2) as f32 * LEGEND_ROW;
    let f = fitted(&map, h);
    assert!(f.too_tall, "{f:?}");
    let stop = column_stop(&map, &opts, h);
    assert!(stop > 0 && stop < total, "{stop} of {total}");
    let rows = legend::legend_rows(&map, None, &opts);
    assert_eq!(f.left_out, left_out_from(&rows, stop));
    assert!(f.left_out.iter().all(|(name, _)| name == "Alpha" || name == "Beta"), "{:?}", f.left_out);
}
