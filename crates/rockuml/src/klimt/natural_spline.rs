//! Smooth curves through points (PlantUML's `NaturalSpline`).

use super::geom::{XCubicCurve2D, XPoint2D};

/// `NaturalSpline.through`: a natural cubic spline (second derivative 0 at both ends), one Bézier curve per
/// interval. Empty when it cannot be built: fewer than two points, or x values that do not strictly increase.
pub(crate) fn through(points: &[XPoint2D]) -> Vec<XCubicCurve2D> {
    let n = points.len();
    if n < 2 {
        return Vec::new();
    }
    let h: Vec<f64> = points
        .windows(2)
        .map(|pair| pair[1].x - pair[0].x)
        .collect();
    if h.iter().any(|&width| width <= 0.0) {
        return Vec::new();
    }
    let m = second_derivatives(points, &h);
    (0..n - 1)
        .map(|i| {
            let (p0, p1) = (points[i], points[i + 1]);
            let slope = (p1.y - p0.y) / h[i];
            let start = slope - h[i] * (2.0 * m[i] + m[i + 1]) / 6.0;
            let end = slope + h[i] * (m[i] + 2.0 * m[i + 1]) / 6.0;
            XCubicCurve2D::new(
                p0,
                XPoint2D::new(p0.x + h[i] / 3.0, p0.y + start * h[i] / 3.0),
                XPoint2D::new(p1.x - h[i] / 3.0, p1.y - end * h[i] / 3.0),
                p1,
            )
        })
        .collect()
}

/// The second derivatives at the points, from the tridiagonal system solved with the Thomas algorithm.
fn second_derivatives(points: &[XPoint2D], h: &[f64]) -> Vec<f64> {
    let n = points.len();
    let mut m = vec![0.0; n];
    let mut c = vec![0.0; n];
    let mut d = vec![0.0; n];
    for i in 1..n - 1 {
        let b = 2.0 * (h[i - 1] + h[i]);
        let r = 6.0
            * ((points[i + 1].y - points[i].y) / h[i] - (points[i].y - points[i - 1].y) / h[i - 1]);
        let denominator = b - h[i - 1] * c[i - 1];
        c[i] = h[i] / denominator;
        d[i] = (r - h[i - 1] * d[i - 1]) / denominator;
    }
    for i in (1..n - 1).rev() {
        m[i] = d[i] - c[i] * m[i + 1];
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(coordinates: &[(f64, f64)]) -> Vec<XPoint2D> {
        coordinates
            .iter()
            .map(|&(x, y)| XPoint2D::new(x, y))
            .collect()
    }

    #[test]
    fn curves_join_the_points_with_the_same_slope() {
        let points = points(&[(0.0, 0.0), (3.0, 6.0), (6.0, 0.0)]);
        let curves = through(&points);
        assert_eq!(curves.len(), 2);
        assert_eq!(curves[0].get_p1(), points[0]);
        assert_eq!(curves[0].get_p2(), points[1]);
        assert_eq!(curves[1].get_p2(), points[2]);
        // The middle point is the top: its tangent is level on both sides.
        assert_eq!(curves[0].get_ctrl_p2(), XPoint2D::new(2.0, 6.0));
        assert_eq!(curves[1].get_ctrl_p1(), XPoint2D::new(4.0, 6.0));
    }

    #[test]
    fn no_curve_without_two_points_of_increasing_x() {
        assert_eq!(through(&points(&[(0.0, 0.0)])), []);
        assert_eq!(through(&points(&[(0.0, 0.0), (0.0, 1.0)])), []);
        assert_eq!(through(&points(&[(0.0, 0.0), (2.0, 1.0), (1.0, 1.0)])), []);
    }
}
