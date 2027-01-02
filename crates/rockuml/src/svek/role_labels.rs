//! The roles at the ends of a link, as in `A "1"/"-owner" --> B` (PlantUML's `RoleLabels`).

use crate::creole::{CreoleMode, Display};
use crate::klimt::blocks::{TextBlockHorizontal, TextBlockMarged};
use crate::klimt::font::FontConfiguration;
use crate::klimt::geom::{ClockwiseTopRightBottomLeft, RectangleArea, XDimension2D, XPoint2D};
use crate::klimt::{HorizontalAlignment, TextBlock};
use crate::skin::SkinParam;
use crate::skin::visibility_modifier::VisibilityModifier;

const GAP: f64 = 2.0;
const MIN_DISTANCE_FOR_DIRECTION: f64 = 15.0;
const SEARCH_STEP: f64 = 2.0;
const SEARCH_RANGE: f64 = 30.0;

/// The role, a leading visibility character shown as the icon attributes have.
pub(crate) fn create(role: &str, font: &FontConfiguration, skin: &SkinParam) -> Box<dyn TextBlock> {
    let icon_size = skin.class_attribute_icon_size();
    let modifier = (icon_size > 0)
        .then(|| VisibilityModifier::get_visibility_modifier(role, true))
        .flatten();
    let text = match modifier {
        Some(_) => crate::java::trim(&role[1..]),
        None => role,
    };
    let text = Box::new(Display::with_newlines(text).create0(
        font,
        skin.get_default_text_alignment(HorizontalAlignment::Center),
        skin,
        0.0,
        CreoleMode::Full,
    ));
    let Some(modifier) = modifier else {
        return text;
    };
    let icon = modifier.get_u_block(icon_size, modifier.get_foreground().get(skin), None, false);
    let icon = TextBlockMarged::new(
        icon,
        ClockwiseTopRightBottomLeft::top_right_bottom_left(2.0, 1.0, 0.0, 0.0),
    );
    Box::new(TextBlockHorizontal::merge_lr(Box::new(icon), text))
}

/// Where the top left corner of a role goes: across the line from the quantifier at the same end, or, when
/// that place is taken by one of the `obstacles` or the quantifier, at the closest free one.
#[derive(Clone, Copy)]
pub(crate) struct RolePlacement<'a> {
    pub q_dim: XDimension2D,
    pub r_dim: XDimension2D,
    pub quantifier_pos: XPoint2D,
    /// The end of the line the role is at.
    pub this_endpoint: XPoint2D,
    pub other_endpoint: XPoint2D,
    /// Points of the line.
    pub samples: &'a [XPoint2D],
}

impl RolePlacement<'_> {
    pub(crate) fn get_position(self, obstacles: &[RectangleArea]) -> XPoint2D {
        // A diagonal line can leave its node vertically and then bend, so the direction is taken near the end.
        let towards = self.get_point_away_from_endpoint();
        let dir_x = towards.x - self.this_endpoint.x;
        let dir_y = towards.y - self.this_endpoint.y;
        let XPoint2D { x, y } = self.quantifier_pos;
        if dir_x.abs() + dir_y.abs() < 0.001 {
            return XPoint2D::new(x, y + self.q_dim.height);
        }
        let preferred = self.get_mirrored_position(dir_x, dir_y);
        let mut forbidden = obstacles.to_vec();
        forbidden.push(RectangleArea::new(
            x,
            y,
            x + self.q_dim.width,
            y + self.q_dim.height,
        ));
        if self.is_clear_of(preferred, &forbidden) {
            return preferred;
        }
        self.search_free_position(dir_x, dir_y, &forbidden)
            .unwrap_or(preferred)
    }

    fn get_mirrored_position(self, dir_x: f64, dir_y: f64) -> XPoint2D {
        let (q, r) = (self.q_dim, self.r_dim);
        let samples = self.samples.iter();
        if dir_y.abs() >= dir_x.abs() {
            let role_y = self.quantifier_pos.y;
            let line_x = self.this_endpoint.x;
            // The line may lean towards the role at its height.
            let beside = samples
                .filter(|pt| pt.y >= role_y - GAP && pt.y <= role_y + r.height + GAP)
                .map(|pt| pt.x);
            let role_x = if self.quantifier_pos.x + q.width / 2.0 < line_x {
                beside.fold(line_x + GAP, |role_x, x| role_x.max(x + GAP))
            } else {
                beside.fold(line_x - r.width - GAP, |role_x, x| {
                    role_x.min(x - r.width - GAP)
                })
            };
            return XPoint2D::new(role_x, role_y);
        }
        let role_x = self.quantifier_pos.x;
        let line_y = self.this_endpoint.y;
        let beside = samples
            .filter(|pt| pt.x >= role_x - GAP && pt.x <= role_x + r.width + GAP)
            .map(|pt| pt.y);
        let role_y = if self.quantifier_pos.y + q.height / 2.0 < line_y {
            beside.fold(line_y + GAP, |role_y, y| role_y.max(y + GAP))
        } else {
            beside.fold(line_y - r.height - GAP, |role_y, y| {
                role_y.min(y - r.height - GAP)
            })
        };
        XPoint2D::new(role_x, role_y)
    }

    /// The free place near the end of the line closest to the mirror image of the quantifier.
    fn search_free_position(
        self,
        dir_x: f64,
        dir_y: f64,
        forbidden: &[RectangleArea],
    ) -> Option<XPoint2D> {
        let endpoint = self.this_endpoint;
        let r = self.r_dim;
        let length = libm::hypot(dir_x, dir_y);
        let (tx, ty) = (dir_x / length, dir_y / length);
        let qx = self.quantifier_pos.x + self.q_dim.width / 2.0;
        let qy = self.quantifier_pos.y + self.q_dim.height / 2.0;
        let along = (qx - endpoint.x) * tx + (qy - endpoint.y) * ty;
        let ideal_x = 2.0 * (endpoint.x + tx * along) - qx;
        let ideal_y = 2.0 * (endpoint.y + ty * along) - qy;

        let mut best = None;
        let mut best_distance = f64::MAX;
        for x in steps(
            endpoint.x - r.width - SEARCH_RANGE,
            endpoint.x + SEARCH_RANGE,
        ) {
            for y in steps(
                endpoint.y - r.height - SEARCH_RANGE,
                endpoint.y + SEARCH_RANGE,
            ) {
                // Sliding along the line is better than moving away from it.
                let delta_x = x + r.width / 2.0 - ideal_x;
                let delta_y = y + r.height / 2.0 - ideal_y;
                let distance = (delta_x * tx + delta_y * ty).abs()
                    + 2.0 * (-delta_x * ty + delta_y * tx).abs();
                if distance >= best_distance {
                    continue;
                }
                let candidate = XPoint2D::new(x, y);
                if self.is_clear_of(candidate, forbidden) && self.is_clear_of_line(candidate) {
                    best = Some(candidate);
                    best_distance = distance;
                }
            }
        }
        best
    }

    fn is_clear_of(self, pos: XPoint2D, forbidden: &[RectangleArea]) -> bool {
        let (x2, y2) = (pos.x + self.r_dim.width, pos.y + self.r_dim.height);
        !forbidden.iter().any(|area| {
            pos.x < area.get_max_x()
                && x2 > area.get_min_x()
                && pos.y < area.get_max_y()
                && y2 > area.get_min_y()
        })
    }

    fn is_clear_of_line(self, pos: XPoint2D) -> bool {
        let (x2, y2) = (pos.x + self.r_dim.width, pos.y + self.r_dim.height);
        !self.samples.iter().any(|pt| {
            pt.x >= pos.x - GAP && pt.x <= x2 + GAP && pt.y >= pos.y - GAP && pt.y <= y2 + GAP
        })
    }

    /// The point of the line closest to its end that is far enough from it to give a direction.
    fn get_point_away_from_endpoint(self) -> XPoint2D {
        let mut result = self.other_endpoint;
        let mut best = f64::MAX;
        for pt in self.samples {
            let distance = pt.distance(self.this_endpoint);
            if distance >= MIN_DISTANCE_FOR_DIRECTION && distance < best {
                best = distance;
                result = *pt;
            }
        }
        result
    }
}

fn steps(from: f64, to: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(from), |x| Some(x + SEARCH_STEP)).take_while(move |x| *x <= to)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: XDimension2D = XDimension2D::new(20.0, 10.0);

    fn below_a_node(quantifier_pos: XPoint2D) -> RolePlacement<'static> {
        RolePlacement {
            q_dim: SIZE,
            r_dim: SIZE,
            quantifier_pos,
            this_endpoint: XPoint2D::new(100.0, 50.0),
            other_endpoint: XPoint2D::new(100.0, 150.0),
            samples: &[],
        }
    }

    #[test]
    fn a_role_goes_across_the_line_from_the_quantifier() {
        let left = below_a_node(XPoint2D::new(70.0, 55.0)).get_position(&[]);
        assert_eq!(left, XPoint2D::new(102.0, 55.0));
        let right = below_a_node(XPoint2D::new(110.0, 55.0)).get_position(&[]);
        assert_eq!(right, XPoint2D::new(78.0, 55.0));
    }

    #[test]
    fn a_line_leaning_towards_the_role_pushes_it_away() {
        let placement = RolePlacement {
            samples: &[XPoint2D::new(106.0, 60.0)],
            ..below_a_node(XPoint2D::new(70.0, 55.0))
        };
        assert_eq!(placement.get_position(&[]), XPoint2D::new(108.0, 55.0));
    }

    #[test]
    fn a_role_moves_off_a_node() {
        let node = RectangleArea::new(60.0, 0.0, 140.0, 60.0);
        let position = below_a_node(XPoint2D::new(70.0, 55.0)).get_position(&[node]);
        assert!(position.y >= 60.0, "{position:?}");
    }
}
