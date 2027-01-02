//! The style of an element, merged from the rules of a builder (PlantUML's `getMergedStyle`).

use super::{SName, Style, StyleBuilder, StyleSignature};
use crate::stereo::Stereotype;

impl StyleSignature {
    /// # Panics
    ///
    /// If no rule applies, which cannot happen with the default skin for the elements PlantUML styles.
    pub(crate) fn get_merged_style(&self, builder: &StyleBuilder) -> Style {
        builder
            .merged_style(self)
            .expect("the default skin styles every element")
    }

    /// The style of an element with a stereotype (`withStereotype(stereotype)`).
    pub(crate) fn get_merged_style_with(
        &self,
        builder: &StyleBuilder,
        stereotype: Option<&Stereotype>,
    ) -> Style {
        self.with_stereotype_labels(stereotype)
            .get_merged_style(builder)
    }

    /// The style of the stereotype's own text (`forStereotypeItself(stereotype)`).
    pub(crate) fn get_merged_style_for_stereotype_itself(
        &self,
        builder: &StyleBuilder,
        stereotype: Option<&Stereotype>,
    ) -> Style {
        let labelled = self.with_stereotype_labels(stereotype);
        if labelled == *self {
            return self.get_merged_style(builder);
        }
        labelled
            .with_name(SName::Stereotype)
            .get_merged_style(builder)
    }
}
