//! A history state, a circle around `H`, or `H*` for a deep history (PlantUML's `EntityImagePseudoState`
//! and `EntityImageDeepHistory`).

use crate::abel::Entity;
use crate::color::HColor;
use crate::creole::{CreoleMode, Display, SheetBlock2};
use crate::diagram::cuca::CucaDiagram;
use crate::klimt::font::StringBounder;
use crate::klimt::geom::XDimension2D;
use crate::klimt::shape::{UEllipse, UShape};
use crate::klimt::ugraphic::{UGraphic, UStroke};
use crate::klimt::{HorizontalAlignment, TextBlock};
use crate::style::{PName, SName, StyleSignature};
use crate::svek::IEntityImage;

const SIZE: f64 = 22.0;

pub(crate) struct EntityImagePseudoState {
    desc: SheetBlock2,
    border_color: HColor,
    background_color: HColor,
    stroke: UStroke,
    shadow: f64,
}

impl EntityImagePseudoState {
    /// A shallow history, `H`.
    pub(crate) fn new(entity: &Entity, diagram: &CucaDiagram) -> Self {
        Self::with_text(entity, diagram, "H", &["history"])
    }

    /// A deep history, `H*` (`EntityImageDeepHistory`).
    pub(crate) fn deep_history(entity: &Entity, diagram: &CucaDiagram) -> Self {
        Self::with_text(entity, diagram, "H*", &["history", "deepHistory"])
    }

    /// `implicit_stereotypes` let styles select the history however it was written (`getImplicitStereotypes`).
    fn with_text(
        entity: &Entity,
        diagram: &CucaDiagram,
        history_text: &str,
        implicit_stereotypes: &[&str],
    ) -> Self {
        let signature = StyleSignature::of(&[
            SName::Root,
            SName::Element,
            diagram.get_style_name(),
            SName::Diamond,
        ]);
        let style = implicit_stereotypes
            .iter()
            .fold(signature, |signature, implicit| {
                signature.with_stereotype(implicit)
            })
            .get_merged_style_with(
                &diagram.skin().current_style_builder(),
                entity.stereotype.as_ref(),
            );
        let desc = Display::create([history_text]).create0(
            &style.font_configuration_with(&entity.colors),
            HorizontalAlignment::Center,
            diagram.skin(),
            0.0,
            CreoleMode::Full,
        );
        Self {
            desc,
            border_color: entity.colors.get_color_of(&style, PName::LineColor),
            background_color: entity.colors.get_color_of(&style, PName::BackGroundColor),
            stroke: style.stroke_with(&entity.colors),
            shadow: style.shadowing(),
        }
    }
}

impl TextBlock for EntityImagePseudoState {
    fn calculate_dimension(&self, _string_bounder: &dyn StringBounder) -> XDimension2D {
        XDimension2D::new(SIZE, SIZE)
    }

    fn draw_u(&self, ug: &UGraphic) {
        let ug = ug
            .with_stroke(self.stroke)
            .with_backcolor(self.background_color.clone())
            .with_color(self.border_color.clone());
        ug.draw(&UShape::Ellipse(
            UEllipse::new(SIZE, SIZE).with_delta_shadow(self.shadow),
        ));
        let dim_desc = self.desc.calculate_dimension(ug.string_bounder());
        let x = (SIZE - dim_desc.width) / 2.0;
        let y = (SIZE - dim_desc.height) / 2.0;
        self.desc.draw_u(&ug.translated(x, y));
    }
}

impl IEntityImage for EntityImagePseudoState {}
