//! Lines, areas and scatters (PlantUML's `LineRenderer`, `AreaRenderer` and `ScatterRenderer`).

use super::text::draw_value_label;
use super::{ChartAxis, ChartSeries, MarkerShape};
use crate::color::HColor;
use crate::klimt::dot_path::DotPath;
use crate::klimt::geom::XPoint2D;
use crate::klimt::natural_spline;
use crate::klimt::shape::{UEllipse, URectangle, UShape};
use crate::klimt::ugraphic::{UGraphic, UStroke};
use crate::skin::SkinParam;
use crate::style::{PName, SName, StyleSignature, ValueReading};

/// What the plots of a chart share: the plot's size, its categories and the axes values go by.
pub(super) struct Plot<'a> {
    pub skin: &'a SkinParam,
    pub width: f64,
    pub height: f64,
    pub category_count: usize,
    pub axis: &'a ChartAxis,
    pub x_axis: &'a ChartAxis,
}

impl Plot<'_> {
    fn category_width(&self) -> f64 {
        self.width / self.category_count as f64
    }

    /// The middle of category `index`.
    fn category_x(&self, index: usize) -> f64 {
        (index as f64 + 0.5) * self.category_width()
    }

    fn value_y(&self, value: f64) -> f64 {
        self.height - (value - self.axis.min) / (self.axis.max - self.axis.min) * self.height
    }

    /// The points of a series: at its coordinates, or in the middle of the categories. Missing values have none.
    fn points(&self, series: &ChartSeries) -> Vec<Option<XPoint2D>> {
        let point = |x: f64, value: Option<f64>| Some(XPoint2D::new(x, self.value_y(value?)));
        match &series.x_values {
            Some(x_values) => x_values
                .iter()
                .zip(&series.values)
                .map(|(&x, &value)| point(self.x_axis.value_to_pixel(x, 0.0, self.width), value))
                .collect(),
            None => series
                .values
                .iter()
                .take(self.category_count)
                .enumerate()
                .map(|(i, &value)| point(self.category_x(i), value))
                .collect(),
        }
    }

    /// A segment from one point to the next. None touches a missing point, so there is a gap there.
    fn draw_segments(ug: &UGraphic, points: &[Option<XPoint2D>]) {
        for pair in points.windows(2) {
            if let [Some(p1), Some(p2)] = pair {
                ug.translated(p1.x, p1.y).draw(&UShape::Line {
                    dx: p2.x - p1.x,
                    dy: p2.y - p1.y,
                });
            }
        }
    }

    /// `LineRenderer.draw`: the points joined, without markers. A line that cannot be
    /// smooth, as its points do not go steadily to the right, has straight segments.
    pub(super) fn draw_line(
        &self,
        ug: &UGraphic,
        series: &ChartSeries,
        color: &HColor,
        line_thickness: f64,
    ) {
        if self.category_count == 0 && !series.has_explicit_x_values() {
            return;
        }
        let ug = ug
            .with_color(color.clone())
            .with_stroke(UStroke::with_thickness(line_thickness));
        let mut points = self.points(series);
        if series.interpolate {
            let present: Vec<XPoint2D> = points.iter().copied().flatten().collect();
            let curves = natural_spline::through(&present);
            if !curves.is_empty() {
                ug.with_backcolor(HColor::NONE)
                    .draw(&DotPath::of(curves).to_u_path());
                return;
            }
        }
        if series.connect {
            points.retain(Option::is_some);
        }
        Self::draw_segments(&ug, &points);
    }

    /// `AreaRenderer.draw`: the values filled down to `baseline`, the top of the areas below, or to the
    /// axis's minimum.
    pub(super) fn draw_area(
        &self,
        ug: &UGraphic,
        series: &ChartSeries,
        color: &HColor,
        baseline: Option<&[f64]>,
    ) {
        if self.category_count == 0 {
            return;
        }
        let base = |i: usize| baseline.and_then(|baseline| baseline.get(i).copied());
        let values: Vec<f64> = series.present_values().take(self.category_count).collect();
        let tops: Vec<XPoint2D> = values
            .iter()
            .enumerate()
            .map(|(i, &value)| {
                let top = base(i).map_or(value, |base| base + value);
                XPoint2D::new(self.category_x(i), self.value_y(top))
            })
            .collect();
        let bottoms = (0..values.len()).rev().map(|i| {
            (
                self.category_x(i),
                self.value_y(base(i).unwrap_or(self.axis.min)),
            )
        });
        let polygon = tops
            .iter()
            .map(|top| (top.x, top.y))
            .chain(bottoms)
            .collect();
        ug.with_color(color.clone())
            .with_backcolor(color.clone())
            .draw(&UShape::polygon(polygon));
        let outline: Vec<Option<XPoint2D>> = tops.iter().copied().map(Some).collect();
        Self::draw_segments(
            &ug.with_color(color.clone())
                .with_stroke(UStroke::with_thickness(2.0)),
            &outline,
        );
        if series.show_labels {
            for (top, &value) in tops.iter().zip(&values) {
                draw_value_label(ug, self.skin, value, &HColor::BLACK, top.x, top.y - 8.0);
            }
        }
    }

    /// `ScatterRenderer.draw`: a marker at each point, in the style's size and shape. The series' own colour
    /// goes before the style's `MarkerColor`, and that before `line_color`.
    pub(super) fn draw_scatter(&self, ug: &UGraphic, series: &ChartSeries, line_color: &HColor) {
        if self.category_count == 0 && !series.has_explicit_x_values() {
            return;
        }
        let style = StyleSignature::of(&[
            SName::Root,
            SName::Element,
            SName::ChartDiagram,
            SName::Scatter,
        ])
        .get_merged_style_with(
            &self.skin.current_style_builder(),
            series.stereotype.as_ref(),
        );
        let (marker_color, label_color) = match &series.color {
            Some(color) => (color.clone(), color.clone()),
            None => (
                if style.has_value(PName::MarkerColor) {
                    style.value(PName::MarkerColor).as_color()
                } else {
                    line_color.clone()
                },
                style.value(PName::FontColor).as_color(),
            ),
        };
        let size = match style.value(PName::MarkerSize).as_double() {
            size if size > 0.0 => size,
            _ => 8.0,
        };
        let shape = MarkerShape::named(&style.value(PName::MarkerShape).as_string())
            .unwrap_or(series.marker_shape);
        for (point, value) in self
            .points(series)
            .into_iter()
            .flatten()
            .zip(series.present_values())
        {
            draw_marker(ug, &marker_color, point.x, point.y, size, shape);
            if series.show_labels {
                let label_y = point.y - size / 2.0 - 8.0;
                draw_value_label(ug, self.skin, value, &label_color, point.x, label_y);
            }
        }
    }
}

/// A marker of `size` centred on (`x`, `y`).
pub(super) fn draw_marker(
    ug: &UGraphic,
    color: &HColor,
    x: f64,
    y: f64,
    size: f64,
    shape: MarkerShape,
) {
    let ug = ug.with_color(color.clone()).with_backcolor(color.clone());
    match shape {
        MarkerShape::Circle => ug
            .translated(x - size / 2.0, y - size / 2.0)
            .draw(&UShape::Ellipse(UEllipse::new(size, size))),
        MarkerShape::Square => ug
            .translated(x - size / 2.0, y - size / 2.0)
            .draw(&UShape::Rectangle(URectangle::new(size, size))),
        MarkerShape::Triangle => ug.translated(x, y).draw(&UShape::polygon(vec![
            (0.0, -size / 2.0),
            (-size / 2.0, size / 2.0),
            (size / 2.0, size / 2.0),
        ])),
    }
}
