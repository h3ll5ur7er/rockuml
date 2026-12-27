//! PlantUML's style sheets: the `.skin` defaults and `<style>` blocks, CSS-like rules whose properties
//! merge by specificity and declaration order.

mod from_skinparam;
mod merged;
mod names;
mod parser;
mod signature;
mod style_values;
mod value;

use std::collections::BTreeMap;

use from_skinparam::skinparam_styles;
pub(crate) use names::{PName, SName};
pub(crate) use parser::StyleParsingError;
use parser::parse_style_text;
pub(crate) use signature::StyleSignature;
pub(crate) use style_values::max_width;
pub(crate) use value::{Value, ValueReading};

/// The properties a line like `BackGroundColor:pink;LineColor:red` declares, outside of any rule.
pub(crate) fn parse_declarations(line: &str) -> Result<Option<Style>, StyleParsingError> {
    let rule = format!("anything {{{line}}}");
    Ok(parse_style_text(&[&rule], &mut 0)?.into_iter().next())
}

/// The properties of one rule, or of an element once every matching rule is merged.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Style {
    signature: StyleSignature,
    properties: BTreeMap<PName, Value>,
}

impl Style {
    pub(crate) fn new(signature: StyleSignature, properties: BTreeMap<PName, Value>) -> Self {
        Self {
            signature,
            properties,
        }
    }

    pub(crate) fn signature(&self) -> &StyleSignature {
        &self.signature
    }

    pub(crate) fn value(&self, name: PName) -> Option<&Value> {
        self.properties.get(&name)
    }

    pub(crate) fn has_value(&self, name: PName) -> bool {
        self.properties.contains_key(&name)
    }

    fn with_value(&self, name: PName, value: Value) -> Style {
        let mut properties = self.properties.clone();
        properties.insert(name, value);
        Style::new(self.signature.clone(), properties)
    }

    #[must_use]
    fn with_ancestor_rank(&self, rank: i32) -> Style {
        let properties = self
            .properties
            .iter()
            .map(|(&name, value)| (name, value.with_ancestor_rank(rank)))
            .collect();
        Style::new(self.signature.clone(), properties)
    }

    /// `other` declared over this style: its properties win unless this one's are more specific.
    #[must_use]
    pub(crate) fn merge_with(&self, other: &Style) -> Style {
        let mut properties = self.properties.clone();
        for (&name, value) in &other.properties {
            properties.insert(name, value.merge_with(self.properties.get(&name)));
        }
        Style::new(self.signature.merge_with(&other.signature), properties)
    }

    /// A nested rule like `group { header {} }` over this flat one like `groupHeader`, keeping only what the
    /// nested rule sets itself rather than inherits from `nested_parent`.
    #[must_use]
    pub(crate) fn merge_nested_child_over(&self, nested: &Style, nested_parent: &Style) -> Style {
        let divergent: BTreeMap<PName, Value> = nested
            .properties
            .iter()
            .filter(|(name, value)| {
                nested_parent
                    .properties
                    .get(name)
                    .is_none_or(|ancestor| Some(ancestor).as_string() != Some(*value).as_string())
            })
            .map(|(name, value)| (*name, value.clone()))
            .collect();
        if divergent.is_empty() {
            return self.clone();
        }
        self.merge_with(&Style::new(nested.signature.clone(), divergent))
    }
}

/// All rules in force for a diagram: the skin's, then the diagram's own.
#[derive(Clone, Debug, Default)]
pub(crate) struct StyleBuilder {
    /// In declaration order, one for each signature.
    styles: Vec<Style>,
    /// Numbers declarations so that later ones win.
    counter: i32,
}

impl StyleBuilder {
    /// The builder with the rules of one of PlantUML's embedded `.skin` files, like `plantuml.skin`.
    ///
    /// # Panics
    /// See [`Self::apply_skin`].
    pub(crate) fn load_skin(name: &str) -> Self {
        let mut builder = Self::default();
        builder.apply_skin(name);
        builder
    }

    /// The rules of an embedded `.skin` file, merged over the current ones.
    ///
    /// # Panics
    /// If no such skin is embedded, or it does not parse: skins are named by the code, never by users.
    pub(crate) fn apply_skin(&mut self, name: &str) {
        let text = crate::assets::get(&format!("skin/{name}"))
            .unwrap_or_else(|| panic!("{name} is embedded"));
        let text = String::from_utf8_lossy(text);
        let lines: Vec<&str> = text.lines().collect();
        self.apply_style_sheet(&lines)
            .unwrap_or_else(|error| panic!("{name} parses: {error:?}"));
    }

    /// The builder with the rules of a style sheet alone, as `skin` loads one.
    pub(crate) fn from_style_sheet(lines: &[&str]) -> Result<Self, StyleParsingError> {
        let mut builder = Self::default();
        builder.apply_style_sheet(lines)?;
        Ok(builder)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.styles.is_empty()
    }

    /// The properties a style sheet must give its root to be used on its own: without them it is a fragment,
    /// meant to be merged over another one (`StyleLoader.getMissingRootProperties`).
    pub(crate) fn missing_root_properties(&self) -> Vec<PName> {
        const MANDATORY_ROOT_PROPERTIES: [PName; 8] = [
            PName::FontName,
            PName::FontSize,
            PName::FontStyle,
            PName::FontColor,
            PName::LineColor,
            PName::LineThickness,
            PName::BackGroundColor,
            PName::HorizontalAlignment,
        ];
        let root = self.merged_style(&StyleSignature::of(&[SName::Root]));
        MANDATORY_ROOT_PROPERTIES
            .into_iter()
            .filter(|&property| !root.as_ref().is_some_and(|root| root.has_value(property)))
            .collect()
    }

    /// The rules of a style sheet, merged over the current ones.
    pub(crate) fn apply_style_sheet(&mut self, lines: &[&str]) -> Result<(), StyleParsingError> {
        let styles = parse_style_text(lines, &mut self.counter)?;
        self.mute(styles);
        Ok(())
    }

    /// Adds rules, each merged over an existing rule of the same signature.
    fn mute(&mut self, styles: impl IntoIterator<Item = Style>) {
        for style in styles {
            match self
                .styles
                .iter_mut()
                .find(|existing| existing.signature() == style.signature())
            {
                Some(existing) => *existing = existing.merge_with(&style),
                None => self.styles.push(style),
            }
        }
    }

    /// The rules `skinparam key value` stands for, merged over the current ones.
    pub(crate) fn apply_skinparam(&mut self, key: &str, value: &str) {
        let styles = skinparam_styles(key, value, &mut self.counter);
        self.mute(styles);
    }

    /// The style of a node of a mind map or work breakdown: its own rules, then the rules each ancestor
    /// passes down with `*`, a nearer ancestor's weighing more (`Idea.getStyle`, `WElement.getStyle`).
    /// `ancestors` are the ancestors' signatures, nearest first.
    pub(crate) fn merged_style_of_tree_node(
        &self,
        own: &StyleSignature,
        ancestors: impl IntoIterator<Item = StyleSignature>,
    ) -> Option<Style> {
        let mut result = self.merged_style_special(own, 0)?;
        for (ancestor, rank) in ancestors.into_iter().zip((i32::MIN..0).rev()) {
            if let Some(style) = self.merged_style_special(&ancestor.with_star(), rank) {
                result = result.merge_with(&style);
            }
        }
        Some(result)
    }

    /// Like [`Self::merged_style`], with starred rules weighing as passed down by the ancestor of that rank
    /// (`getMergedStyleSpecial`).
    fn merged_style_special(&self, element: &StyleSignature, ancestor_rank: i32) -> Option<Style> {
        self.styles
            .iter()
            .filter(|style| style.signature().matches(element))
            .map(|style| {
                if style.signature().is_starred() {
                    style.with_ancestor_rank(ancestor_rank)
                } else {
                    style.clone()
                }
            })
            .reduce(|merged, style| merged.merge_with(&style))
    }

    /// The style of an element: every rule that applies to it, merged in declaration order.
    pub(crate) fn merged_style(&self, element: &StyleSignature) -> Option<Style> {
        self.styles
            .iter()
            .filter(|style| style.signature().matches(element))
            .fold(None, |merged: Option<Style>, style| match merged {
                None => Some(style.clone()),
                Some(merged) => Some(merged.merge_with(style)),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every property of the merged style as `Name=value(order)`, in declaration order of the names.
    fn dump(builder: &StyleBuilder, names: &[SName]) -> String {
        let style = builder.merged_style(&StyleSignature::of(names)).unwrap();
        style
            .properties
            .iter()
            .map(|(name, value)| {
                format!(
                    "{name:?}={}({})",
                    Some(value).as_string(),
                    value.specificity().order()
                )
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Expectations printed by PlantUML's `StyleLoader.loadSkin("plantuml.skin")` for the same signatures.
    #[test]
    fn the_default_skin_resolves_like_plantuml() {
        use SName::{
            Class, ClassDiagram, Document, Element, Header, MindmapDiagram, Node, Participant,
            Root, SequenceDiagram, Title,
        };
        let builder = StyleBuilder::load_skin("plantuml.skin");
        let cases: [(&[SName], &str); 6] = [
            (
                &[Root],
                "Shadowing=0.0(13) FontName=SansSerif(1) FontColor=black(4) FontSize=14(5) FontStyle=plain(6) BackGroundColor=#f1f1f1(12) RoundCorner=0(8) LineThickness=1.0(10) DiagonalCorner=0(9) HyperLinkColor=blue(2) HyperlinkUnderlineThickness=1(3) LineColor=#181818(11) HorizontalAlignment=left(7)",
            ),
            (
                &[Root, Document],
                "Shadowing=0.0(13) FontName=SansSerif(1) FontColor=black(4) FontSize=14(5) FontStyle=plain(6) BackGroundColor=white(14) RoundCorner=0(8) LineThickness=1.0(10) DiagonalCorner=0(9) HyperLinkColor=blue(2) HyperlinkUnderlineThickness=1(3) LineColor=#181818(11) HorizontalAlignment=left(7)",
            ),
            (
                &[Root, Document, Title],
                "Shadowing=0.0(13) FontName=SansSerif(1) FontColor=black(4) FontSize=14(21) FontStyle=bold(22) BackGroundColor=transparent(26) RoundCorner=0(8) LineThickness=1.0(10) DiagonalCorner=0(9) HyperLinkColor=blue(2) HyperlinkUnderlineThickness=1(3) LineColor=transparent(25) Padding=5(23) Margin=5(24) HorizontalAlignment=center(20)",
            ),
            (
                &[Root, Element, MindmapDiagram, Node],
                "Shadowing=0.0(53) FontName=SansSerif(1) FontColor=black(4) FontSize=14(5) FontStyle=plain(6) BackGroundColor=#f1f1f1(12) RoundCorner=25(156) LineThickness=1.5(157) DiagonalCorner=0(9) HyperLinkColor=blue(2) HyperlinkUnderlineThickness=1(3) LineColor=#181818(11) Padding=10(154) Margin=10(155) HorizontalAlignment=left(7)",
            ),
            (
                &[Root, Element, SequenceDiagram, Participant],
                "Shadowing=0.0(53) FontName=SansSerif(1) FontColor=black(4) FontSize=14(5) FontStyle=plain(6) BackGroundColor=#e2e2f0(104) RoundCorner=5(103) LineThickness=0.5(54) DiagonalCorner=0(9) HyperLinkColor=blue(2) HyperlinkUnderlineThickness=1(3) LineColor=#181818(11) Padding=7(106) HorizontalAlignment=center(105)",
            ),
            (
                &[Root, Element, ClassDiagram, Class, Header],
                "Shadowing=0.0(53) FontName=SansSerif(1) FontColor=black(4) FontSize=14(5) FontStyle=plain(6) BackGroundColor=#f1f1f1(12) RoundCorner=5(108) LineThickness=0.5(54) DiagonalCorner=0(9) HyperLinkColor=blue(2) HyperlinkUnderlineThickness=1(3) LineColor=#181818(11) HorizontalAlignment=left(7)",
            ),
        ];
        for (names, expected) in cases {
            assert_eq!(dump(&builder, names), expected, "{names:?}");
        }
    }
}
