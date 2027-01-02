//! The label of a link drawn as a node on its way (PlantUML's `EntityImageTransitionLabel`).

use crate::abel::Entity;
use crate::creole::{CreoleMode, SheetBlock2};
use crate::diagram::cuca::CucaDiagram;
use crate::klimt::font::StringBounder;
use crate::klimt::geom::XDimension2D;
use crate::klimt::shape::{URectangle, UShape};
use crate::klimt::ugraphic::UGraphic;
use crate::klimt::{HorizontalAlignment, TextBlock};
use crate::skin::font_param::FontParam;
use crate::svek::IEntityImage;

const MARGIN: f64 = 4.0;

pub(crate) struct EntityImageTransitionLabel {
    text_block: SheetBlock2,
}

impl EntityImageTransitionLabel {
    pub(crate) fn new(entity: &Entity, diagram: &CucaDiagram) -> Self {
        let skin = diagram.skin();
        let font = skin.get_font_configuration(FontParam::Arrow, entity.stereotype.as_ref());
        Self {
            text_block: entity.display.create0(
                &font,
                HorizontalAlignment::Center,
                skin,
                0.0,
                CreoleMode::Full,
            ),
        }
    }
}

impl TextBlock for EntityImageTransitionLabel {
    fn calculate_dimension(&self, string_bounder: &dyn StringBounder) -> XDimension2D {
        self.text_block
            .calculate_dimension(string_bounder)
            .delta(MARGIN * 2.0, MARGIN * 2.0)
    }

    fn draw_u(&self, ug: &UGraphic) {
        let dim_total = self.calculate_dimension(ug.string_bounder());
        ug.draw(&UShape::Rectangle(
            URectangle::new(dim_total.width, dim_total.height).rounded(5.0),
        ));
        let dim_text = self.text_block.calculate_dimension(ug.string_bounder());
        self.text_block.draw_u(&ug.translated(
            (dim_total.width - dim_text.width) / 2.0,
            (dim_total.height - dim_text.height) / 2.0,
        ));
    }
}

impl IEntityImage for EntityImageTransitionLabel {}
