//! The filled circle of an initial state, or the smaller one of a junction (PlantUML's `CircleStart`).

use crate::color::{Colors, HColor};
use crate::klimt::TextBlock;
use crate::klimt::font::StringBounder;
use crate::klimt::geom::XDimension2D;
use crate::klimt::shape::{UEllipse, UShape};
use crate::klimt::ugraphic::{UGraphic, UStroke};
use crate::style::{PName, Style};

const SIZE: f64 = 20.0;
const JUNCTION_SIZE: f64 = 12.0;

pub(crate) struct CircleStart {
    back_color: HColor,
    line_color: HColor,
    shadowing: f64,
    stroke: UStroke,
    size: f64,
}

impl CircleStart {
    pub(crate) fn new(style: &Style, colors: &Colors) -> Self {
        Self::of_size(style, colors, SIZE)
    }

    pub(crate) fn junction(style: &Style, colors: &Colors) -> Self {
        Self::of_size(style, colors, JUNCTION_SIZE)
    }

    /// The element's own colours win over the style's.
    fn of_size(style: &Style, colors: &Colors, size: f64) -> Self {
        Self {
            back_color: colors.get_color_of(style, PName::BackGroundColor),
            line_color: colors.get_color_of(style, PName::LineColor),
            shadowing: style.shadowing(),
            stroke: style.stroke(),
            size,
        }
    }
}

impl TextBlock for CircleStart {
    fn calculate_dimension(&self, _string_bounder: &dyn StringBounder) -> XDimension2D {
        XDimension2D::new(self.size, self.size)
    }

    fn draw_u(&self, ug: &UGraphic) {
        ug.with_color(self.line_color.clone())
            .with_backcolor(self.back_color.clone())
            .with_stroke(self.stroke)
            .draw(&UShape::Ellipse(
                UEllipse::new(self.size, self.size).with_delta_shadow(self.shadowing),
            ));
    }
}
