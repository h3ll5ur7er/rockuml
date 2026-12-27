//! A diagram's `skinparam` settings and the styles they feed (PlantUML's `SkinParam`).

pub(crate) mod actor;
pub(crate) mod arrow;
pub(crate) mod body;
pub(crate) mod component;
pub(crate) mod component_style;
pub(crate) mod font_param;
pub(crate) mod rose;
pub(crate) mod symbol;
pub(crate) mod visibility_modifier;

#[cfg(test)]
pub(crate) mod test_drawing;

use actor::ActorStyle;
use component_style::ComponentStyle;
use font_param::FontParam;

use crate::decoration::LinkStyle;
use crate::decoration::symbol::PackageStyle;

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;

use crate::color::{ColorMapper, HColor};
use crate::diagram::UmlSource;
use crate::java;
use crate::klimt::HorizontalAlignment;
use crate::klimt::geom::ClockwiseTopRightBottomLeft;
use crate::klimt::png::SplitParam;
use crate::klimt::sprite::{Sprite, SpriteContainer, SpriteImage};
use crate::klimt::ugraphic::UStroke;
use crate::pattern::java_regex;
use crate::stereo::Stereotype;
use crate::style::{
    PName, SName, Style, StyleBuilder, StyleParsingError, StyleSignature, ValueReading,
};
use crate::svek::{ConditionEndStyle, ConditionStyle};

const DEFAULT_SKIN: &str = "plantuml.skin";

/// Cheap to clone, as layouts of composite states clone their diagram: sprites and images are shared.
#[derive(Clone, Default)]
pub(crate) struct SkinParam {
    /// Loaded from the default skin when first needed. Diagram elements keep the builder in force when they
    /// were declared, so a change makes a new builder rather than changing the shared one.
    style_builder: OnceCell<Rc<StyleBuilder>>,
    /// The style sheet `skin` chose to start from instead of the default skin.
    default_skin: Option<Rc<StyleBuilder>>,
    params: HashMap<String, String>,
    /// PlantUML remembers every value it looked up, even when a later `skinparam` changes it.
    looked_up: RefCell<HashMap<String, Option<String>>>,
    sprites: Rc<HashMap<String, Rc<dyn Sprite>>>,
    /// The base64 data of the PNGs the source refers to by MD5.
    md5_map: Rc<HashMap<String, String>>,
    /// The files and URLs the source names, by name; `None` for those that could not be read.
    files: Rc<HashMap<String, Option<Vec<u8>>>>,
    rankdir: Rankdir,
}

/// Which way entity diagrams flow (PlantUML's `Rankdir`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Rankdir {
    #[default]
    TopToBottom,
    LeftToRight,
}

impl SpriteContainer for SkinParam {
    fn get_sprite(&self, name: &str) -> Option<Rc<dyn Sprite>> {
        self.sprites
            .get(name)
            .cloned()
            .or_else(|| SpriteImage::from_internal(name))
    }

    fn get_from_md5(&self, md5: &str) -> Option<&str> {
        self.md5_map.get(md5).map(String::as_str)
    }

    fn image_file(&self, src: &str) -> Option<&[u8]> {
        self.file(src)
    }

    fn get_padding(&self) -> ClockwiseTopRightBottomLeft {
        SkinParam::get_padding(self)
    }
}

impl SkinParam {
    /// With the images and files of `source`.
    pub(crate) fn new(source: &UmlSource) -> Self {
        Self {
            md5_map: Rc::new(source.md5_map().clone()),
            files: Rc::new(source.files().clone()),
            ..Self::default()
        }
    }

    pub(crate) fn add_sprite(&mut self, name: String, sprite: Rc<dyn Sprite>) {
        Rc::make_mut(&mut self.sprites).insert(name, sprite);
    }

    /// The names of the sprites the source defines, sorted (`getAllSpriteNames`).
    pub(crate) fn get_all_sprite_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.sprites.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }

    fn style_builder(&self) -> &StyleBuilder {
        self.style_builder.get_or_init(|| {
            self.default_skin
                .clone()
                .unwrap_or_else(|| Rc::new(StyleBuilder::load_skin(DEFAULT_SKIN)))
        })
    }

    /// `skin`: the style sheet to start from. As in PlantUML, it is too late once a style was needed.
    pub(crate) fn set_default_skin(&mut self, skin: StyleBuilder) {
        self.default_skin = Some(Rc::new(skin));
    }

    /// A file or URL the source names, as it was read before the diagram was built.
    pub(crate) fn file(&self, name: &str) -> Option<&[u8]> {
        self.files.get(name)?.as_deref()
    }

    /// The rules in force now, which later changes leave untouched.
    pub(crate) fn current_style_builder(&self) -> Rc<StyleBuilder> {
        self.style_builder();
        self.style_builder.get().expect("just initialised").clone()
    }

    fn style_builder_mut(&mut self) -> &mut StyleBuilder {
        self.style_builder();
        Rc::make_mut(self.style_builder.get_mut().expect("just initialised"))
    }

    pub(crate) fn merged_style(&self, element: &StyleSignature) -> Option<Style> {
        self.style_builder().merged_style(element)
    }

    /// The rules of a `<style>` block, merged over the current ones.
    pub(crate) fn apply_style_sheet(&mut self, lines: &[&str]) -> Result<(), StyleParsingError> {
        self.style_builder_mut().apply_style_sheet(lines)
    }

    /// `skinparam key value`: remembered under the normalised key, and turned into style rules.
    pub(crate) fn set_param(&mut self, key: &str, value: &str) {
        for normalised in clean_for_key(key) {
            self.params
                .insert(normalised.clone(), java::trim(value).to_owned());
            self.style_builder_mut().apply_skinparam(&normalised, value);
        }
        if key.eq_ignore_ascii_case("style") && value.eq_ignore_ascii_case("strictuml") {
            self.style_builder_mut().apply_skin("strictuml.skin");
        }
    }

    fn value_is(&self, key: &str, expected: &str) -> bool {
        self.value(key)
            .is_some_and(|value| value.eq_ignore_ascii_case(expected))
    }

    /// `skinparam backgroundColor`, or the document style's background.
    pub(crate) fn get_background_color(&self) -> HColor {
        match self.value("backgroundcolor") {
            Some(value)
                if value.eq_ignore_ascii_case("transparent")
                    || value.eq_ignore_ascii_case("none") =>
            {
                HColor::NONE
            }
            Some(value) => HColor::parse_or_white(&value),
            None => self
                .merged_style(&StyleSignature::of(&[SName::Root, SName::Document]))
                .expect("the skin styles the document")
                .value(PName::BackGroundColor)
                .as_color(),
        }
    }

    /// `circledCharacterRadius`, or what suits the circled characters' font size.
    pub(crate) fn get_circled_character_radius(&self) -> i32 {
        self.as_int("circledCharacterRadius")
            .unwrap_or_else(|| self.get_font(FontParam::CircledCharacter, None).size() / 3 + 6)
    }

    /// `classAttributeIconSize`: the size of visibility icons, 0 to write visibilities as characters.
    pub(crate) fn class_attribute_icon_size(&self) -> i32 {
        self.as_int("classAttributeIconSize").unwrap_or(10)
    }

    /// `nodesep`: the pixels between nodes side by side, 0 to leave them to the layout.
    pub(crate) fn get_nodesep(&self) -> i32 {
        self.as_int("nodesep").unwrap_or(0)
    }

    /// `ranksep`: the pixels between ranks, 0 to leave them to the layout.
    pub(crate) fn get_ranksep(&self) -> i32 {
        self.as_int("ranksep").unwrap_or(0)
    }

    /// The letter `spotChar<<stereotype>>` gives the stereotype's spot.
    pub(crate) fn get_circled_character(&self, stereotype: &Stereotype) -> Option<char> {
        self.value(&format!("spotchar{}", stereotype.label_double_comparator()))
            .and_then(|value| value.chars().next())
    }

    /// `genericDisplay old`: generics written after the name rather than in a box.
    pub(crate) fn display_generic_with_old_fashion(&self) -> bool {
        self.value_is("genericDisplay", "old")
    }

    /// `getAsInt`: the value if it is only digits.
    fn as_int(&self, key: &str) -> Option<i32> {
        self.value(key)
            .filter(|value| is_digits(value))
            .and_then(|value| value.parse().ok())
    }

    /// How the pieces `page` cuts PNG images into are framed (`getSplitParam`).
    pub(crate) fn split_param(&self) -> SplitParam {
        let color = |key| {
            self.value(key)
                .map(|name| HColor::parse_or_white(&name).to_color(ColorMapper::Identity))
        };
        SplitParam::new(
            color("pagebordercolor"),
            color("pageexternalcolor"),
            self.as_int("pagemargin").unwrap_or(0),
        )
    }

    /// The space between the lines of an arrow drawn in several colours.
    pub(crate) fn color_arrow_separation_space(&self) -> i32 {
        self.as_int("colorarrowseparationspace").unwrap_or(0)
    }

    pub(crate) fn strict_uml_style(&self) -> bool {
        self.value_is("style", "strictuml")
    }

    /// `shadowing`, or `shadowing<<stereotype>>`: whether shapes the style does not shadow cast one anyway,
    /// as they do by default unless the style is strict UML.
    pub(crate) fn shadowing(&self, stereotype: Option<&Stereotype>) -> bool {
        if let Some(value) = stereotype.and_then(|stereotype| {
            self.value(&format!(
                "shadowing{}",
                stereotype.label_double_comparator()
            ))
        }) {
            return value.eq_ignore_ascii_case("true");
        }
        match self.value("shadowing") {
            Some(value) if value.eq_ignore_ascii_case("false") => false,
            Some(value) if value.eq_ignore_ascii_case("true") => true,
            _ => !self.strict_uml_style(),
        }
    }

    pub(crate) fn response_message_below_arrow(&self) -> bool {
        self.value_is("responsemessagebelowarrow", "true")
    }

    pub(crate) fn actor_style(&self) -> ActorStyle {
        ActorStyle::named(&self.value("actorstyle").unwrap_or_default())
    }

    /// Strict UML draws UML 2 components whatever `componentStyle` says.
    pub(crate) fn component_style(&self) -> ComponentStyle {
        if self.strict_uml_style() {
            return ComponentStyle::Uml2;
        }
        let value = self.value("componentstyle").unwrap_or_default();
        if value.eq_ignore_ascii_case("uml1") {
            ComponentStyle::Uml1
        } else if value.eq_ignore_ascii_case("rectangle") {
            ComponentStyle::Rectangle
        } else {
            ComponentStyle::Uml2
        }
    }

    pub(crate) fn package_style(&self) -> PackageStyle {
        self.value("packageStyle")
            .and_then(|value| PackageStyle::from_string(&value))
            .unwrap_or(PackageStyle::Folder)
    }

    /// `stereotypeAlignment`, centred by default.
    pub(crate) fn stereotype_alignment(&self) -> HorizontalAlignment {
        self.value("stereotypealignment")
            .and_then(|value| HorizontalAlignment::from_name(&value))
            .unwrap_or(HorizontalAlignment::Center)
    }

    /// `packageTitleAlignment`, centred by default.
    pub(crate) fn package_title_alignment(&self) -> HorizontalAlignment {
        self.value("packageTitleAlignment")
            .and_then(|value| HorizontalAlignment::from_name(&value))
            .unwrap_or(HorizontalAlignment::Center)
    }

    /// The stroke `<param>Thickness` or a `<param>Style` other than plain sets, like `arrowThickness`
    /// (`getThickness(LineParam, null)`).
    pub(crate) fn get_thickness(&self, param: &str) -> Option<UStroke> {
        let thickness = self
            .value(&format!("{param}thickness"))
            .filter(|value| value.chars().all(|c| c.is_ascii_digit() || c == '.'));
        if let Some(thickness) = thickness {
            return Some(
                LinkStyle::NORMAL
                    .go_thickness(thickness.parse().unwrap_or_default())
                    .get_stroke3(),
            );
        }
        self.value(&format!("{param}style"))
            .and_then(|value| LinkStyle::from_string2(&value))
            .filter(|style| !style.is_normal())
            .map(LinkStyle::get_stroke3)
    }

    /// `defaultTextAlignment`, or `default`.
    pub(crate) fn get_default_text_alignment(
        &self,
        default: HorizontalAlignment,
    ) -> HorizontalAlignment {
        self.value("defaulttextalignment")
            .and_then(|value| HorizontalAlignment::from_name(&value))
            .unwrap_or(default)
    }

    /// Where activity diagrams put arrow labels: `skinparam arrowMessageAlignment`, left when it names no
    /// alignment (`getHorizontalAlignment(arrowMessageAlignment, null, false, null)`).
    pub(crate) fn arrow_message_alignment(&self) -> HorizontalAlignment {
        self.value("arrowMessageAlignment")
            .and_then(|value| HorizontalAlignment::from_name(&value))
            .unwrap_or(HorizontalAlignment::Left)
    }

    /// `skinparam conditionStyle`, a hexagon by default (`getConditionStyle`).
    pub(crate) fn get_condition_style(&self) -> ConditionStyle {
        self.value("conditionStyle")
            .and_then(|value| ConditionStyle::from_string(&value))
            .unwrap_or(ConditionStyle::InsideHexagon)
    }

    /// `skinparam conditionEndStyle`, a diamond by default (`getConditionEndStyle`).
    pub(crate) fn get_condition_end_style(&self) -> ConditionEndStyle {
        self.value("conditionEndStyle")
            .and_then(|value| ConditionEndStyle::from_string(&value))
            .unwrap_or(ConditionEndStyle::Diamond)
    }

    /// The direction `left to right direction` and `top to bottom direction` set.
    pub(crate) fn get_rankdir(&self) -> Rankdir {
        self.rankdir
    }

    pub(crate) fn set_rankdir(&mut self, rankdir: Rankdir) {
        self.rankdir = rankdir;
    }

    /// `noteTextAlignment`, then `defaultTextAlignment`, then `default`.
    pub(crate) fn note_text_alignment(&self, default: HorizontalAlignment) -> HorizontalAlignment {
        ["noteTextAlignment", "defaulttextalignment"]
            .iter()
            .find_map(|key| {
                self.value(key)
                    .and_then(|value| HorizontalAlignment::from_name(&value))
            })
            .unwrap_or(default)
    }

    pub(crate) fn force_sequence_participant_underlined(&self) -> bool {
        self.value_is("sequenceParticipant", "underline")
    }

    /// `maxMessageSize`: how wide messages may grow before they wrap, or 0.
    pub(crate) fn max_message_size(&self) -> f64 {
        let value = self
            .value("wrapmessagewidth")
            .or_else(|| self.value("maxmessagesize"));
        crate::style::max_width(&value.unwrap_or_default())
    }

    /// `BoxPadding`: the room each side of a box around participants, or 0 unless a plain decimal.
    pub(crate) fn box_padding(&self) -> f64 {
        self.get_as_double("boxPadding")
    }

    /// `padding`: the room around texts laid out as sheets, the same on every side, or 0 unless a plain decimal.
    pub(crate) fn get_padding(&self) -> ClockwiseTopRightBottomLeft {
        ClockwiseTopRightBottomLeft::same(self.get_as_double("padding"))
    }

    fn get_as_double(&self, key: &str) -> f64 {
        self.value(key)
            .filter(|value| is_int_or_decimal(value))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0.0)
    }

    /// `roundCorner` when written in digits, else 0 (`getRoundCorner(CornerParam.DEFAULT, null)`).
    pub(crate) fn get_round_corner(&self) -> f64 {
        self.value("roundcorner")
            .filter(|value| is_digits(value))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0.0)
    }

    /// `swimlaneWidth`: the least width of a swimlane when written in digits,
    /// [`Self::SWIMLANE_WIDTH_SAME`] for `same`, else 0.
    pub(crate) fn swimlane_width(&self) -> f64 {
        let value = self.value("swimlanewidth").unwrap_or_default();
        if value.eq_ignore_ascii_case("same") {
            return Self::SWIMLANE_WIDTH_SAME;
        }
        if is_digits(&value) {
            return value.parse().unwrap_or(0.0);
        }
        0.0
    }

    /// `swimlaneWidth same`: every lane as wide as the widest.
    pub(crate) const SWIMLANE_WIDTH_SAME: f64 = -1.0;

    /// `swimlaneWrapTitleWidth`: how wide a swimlane title may grow before it wraps, a number or `auto`.
    pub(crate) fn swimlane_wrap_title_width(&self) -> Option<String> {
        self.value("swimlanewraptitlewidth")
    }

    pub(crate) fn value(&self, key: &str) -> Option<String> {
        if let Some(known) = self.looked_up.borrow().get(key) {
            return known.clone();
        }
        let found = clean_for_key(key)
            .iter()
            .find_map(|normalised| self.params.get(normalised))
            .cloned();
        self.looked_up
            .borrow_mut()
            .insert(key.to_owned(), found.clone());
        found
    }
}

/// `isDigits`: ASCII digits only, at least one.
fn is_digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit())
}

/// `\d+(\.\d+)?`.
fn is_int_or_decimal(value: &str) -> bool {
    match value.split_once('.') {
        Some((int, decimals)) => is_digits(int) && is_digits(decimals),
        None => is_digits(value),
    }
}

/// The keys a skinparam is stored under: lowercase, without `_` or `.`, with long and legacy names
/// shortened, and one key per `<<stereotype>>` in it.
fn clean_for_key(key: &str) -> Vec<String> {
    static SEQUENCE: LazyLock<Regex> =
        LazyLock::new(|| java_regex("sequence(participant|actor)", false));
    static ARROW: LazyLock<Regex> = LazyLock::new(|| {
        java_regex(
            "(activity|class|component|object|sequence|state|usecase)arrow",
            false,
        )
    });
    static ALIGN: LazyLock<Regex> = LazyLock::new(|| java_regex("align$", false));
    // PlantUML finds the stereotypes case-insensitively and removes them case-sensitively, which is the
    // same for a pattern without letters.
    static STEREOTYPE: LazyLock<Regex> = LazyLock::new(|| java_regex(r"\<\<(.*?)\>\>", false));

    let key = java::trim(&key.to_lowercase()).replace(['_', '.'], "");
    let key = SEQUENCE.replace_all(&key, "$1");
    let key = ARROW.replace_all(&key, "arrow");
    let key = ALIGN.replace_all(&key, "alignment");
    let without_stereotypes = STEREOTYPE.replace_all(&key, "");
    let keys: Vec<String> = STEREOTYPE
        .captures_iter(&key)
        .map(|captures| format!("{without_stereotypes}<<{}>>", &captures[1]))
        .collect();
    if keys.is_empty() {
        vec![key.into_owned()]
    } else {
        keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_normalised_like_plantuml() {
        assert_eq!(
            clean_for_key(" Sequence_Participant.BackgroundColor "),
            ["participantbackgroundcolor"]
        );
        assert_eq!(clean_for_key("ClassArrowColor"), ["arrowcolor"]);
        assert_eq!(clean_for_key("noteTextAlign"), ["notetextalignment"]);
        assert_eq!(
            clean_for_key("nodeBackgroundColor<<DB>><<Big>>"),
            ["nodebackgroundcolor<<db>>", "nodebackgroundcolor<<big>>"]
        );
    }

    #[test]
    fn skinparams_change_the_styles() {
        let mut skin = SkinParam::default();
        skin.set_param("BackgroundColor", "#ABCDEF");
        let document = skin
            .merged_style(&StyleSignature::of(&[SName::Root, SName::Document]))
            .unwrap();
        assert_eq!(
            document.value(PName::BackGroundColor).as_string(),
            "#ABCDEF"
        );
        assert_eq!(skin.value("backgroundcolor").as_deref(), Some("#ABCDEF"));
    }

    #[test]
    fn the_background_comes_from_the_skinparam_or_the_document() {
        let background = |value: Option<&str>| {
            let mut skin = SkinParam::default();
            if let Some(value) = value {
                skin.set_param("backgroundColor", value);
            }
            skin.get_background_color()
        };
        assert_eq!(background(None), HColor::WHITE);
        assert_eq!(
            background(Some("#ABCDEF")),
            HColor::parse("#ABCDEF").unwrap().unwrap()
        );
        assert_eq!(background(Some("Transparent")), HColor::NONE);
        assert_eq!(background(Some("nosuchcolor")), HColor::WHITE);
    }

    #[test]
    fn box_padding_is_a_plain_decimal() {
        let padding = |value: Option<&str>| {
            let mut skin = SkinParam::default();
            if let Some(value) = value {
                skin.set_param("BoxPadding", value);
            }
            skin.box_padding()
        };
        assert_eq!(padding(None), 0.0);
        assert_eq!(padding(Some("12.5")), 12.5);
        assert_eq!(padding(Some("-3")), 0.0);
        assert_eq!(padding(Some("1e3")), 0.0);
    }

    #[test]
    fn padding_is_the_same_on_every_side_and_a_plain_decimal() {
        let padding = |value: &str| {
            let mut skin = SkinParam::default();
            skin.set_param("padding", value);
            skin.get_padding()
        };
        assert_eq!(
            SkinParam::default().get_padding(),
            ClockwiseTopRightBottomLeft::none()
        );
        assert_eq!(padding("5"), ClockwiseTopRightBottomLeft::same(5.0));
        assert_eq!(padding("2.5"), ClockwiseTopRightBottomLeft::same(2.5));
        assert_eq!(padding("5px"), ClockwiseTopRightBottomLeft::none());
    }

    #[test]
    fn the_strictuml_style_loads_its_skin() {
        let mut skin = SkinParam::default();
        skin.set_param("style", "strictuml");
        let element = StyleSignature::of(&[SName::Root, SName::Element]);
        let shadowing = skin.merged_style(&element).unwrap();
        assert_eq!(shadowing.value(PName::Shadowing).as_string(), "0.0");
    }

    #[test]
    fn shapes_cast_shadows_unless_skinparams_or_strict_uml_say_otherwise() {
        let shadowing = |params: &[(&str, &str)], stereotype: Option<&str>| {
            let mut skin = SkinParam::default();
            for (key, value) in params {
                skin.set_param(key, value);
            }
            skin.shadowing(stereotype.map(Stereotype::new).as_ref())
        };
        assert!(shadowing(&[], None));
        assert!(!shadowing(&[("shadowing", "false")], None));
        assert!(!shadowing(&[("style", "strictuml")], None));
        assert!(shadowing(
            &[("style", "strictuml"), ("shadowing", "true")],
            None
        ));
        let by_stereotype = [("shadowing", "true"), ("shadowing<<flat>>", "no")];
        assert!(!shadowing(&by_stereotype, Some("<<flat>>")));
        assert!(shadowing(&by_stereotype, Some("<<other>>")));
    }

    #[test]
    fn looked_up_values_are_remembered_like_plantuml() {
        let mut skin = SkinParam::default();
        assert_eq!(skin.value("handwritten"), None);
        skin.set_param("handwritten", "true");
        assert_eq!(skin.value("handwritten"), None);
    }
}
