//! What every diagram with a skin shares: skinparams and styles, and the title drawn around it
//! (PlantUML's `TitledDiagram` and `DiagramChromeFactory`).

use std::rc::Rc;

use super::chrome::{MainFrame, WithWarnings};
use super::scale::Scale;
use super::{DEFAULT_DPI, ExportSettings, NotYetPorted, UmlSource, parse_digits};
use crate::abel::DisplayPositioned;
use crate::command::CommandResult;
use crate::command::unported::NotPortedCommands;
use crate::creole::{CreoleParser, Display, SheetBlock1, SheetBlock2};
use crate::klimt::blocks::{DecorateEntityImage, Decoration, TextBlockBordered, TextBlockMarged};
use crate::warning::{Warning, Warnings};

use crate::klimt::geom::ClockwiseTopRightBottomLeft;
use crate::klimt::group::{UGroup, UGroupType};
use crate::klimt::png::{PageSplit, SplitParam};
use crate::klimt::sprite::SpriteContainer;

use super::cuca::CucaDiagram;
use super::description::DescriptionDiagram;
use super::sequence::SequenceDiagram;
use crate::color::{ColorMapper, ColorOrder};
use crate::klimt::font::StringBounder;
use crate::klimt::{HorizontalAlignment, TextBlock, VerticalAlignment};
use crate::skin::SkinParam;
use crate::style::{PName, SName, Style, StyleSignature, ValueReading};
use crate::text::LineLocation;

#[derive(Clone)]
pub(super) struct Titled {
    pub skin: SkinParam,
    pub pragma: Pragma,
    /// The diagram's own style name, like `saltDiagram`, for the styles of its legend and background.
    diagram_style: SName,
    /// The name SVG documents announce the diagram type with, like `SALT`.
    diagram_type: &'static str,
    title: Option<DisplayPositioned>,
    caption: Option<DisplayPositioned>,
    legend: Option<(DisplayPositioned, VerticalAlignment)>,
    header: Option<DisplayPositioned>,
    footer: Option<DisplayPositioned>,
    mainframe: Option<Display>,
    scale: Option<Scale>,
    pub split_pages: SplitPages,
    /// Whether a `skinparam` command ran, which makes entities take the skin's latest styles.
    skin_param_used: bool,
    /// Without repeats, in the order they came.
    warnings: Warnings,
    /// The first thing the diagram holds that rockuml cannot draw yet.
    not_ported: Option<NotYetPorted>,
}

/// `page 2x3`: how many PNG pages across and down the diagram is cut into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SplitPages {
    pub horizontal: u32,
    pub vertical: u32,
}

impl Default for SplitPages {
    fn default() -> Self {
        Self {
            horizontal: 1,
            vertical: 1,
        }
    }
}

impl SplitPages {
    fn with(self, param: SplitParam) -> Option<PageSplit> {
        (self != Self::default()).then_some(PageSplit {
            horizontal: self.horizontal,
            vertical: self.vertical,
            param,
        })
    }
}

/// `!pragma` settings PlantUML knows (PlantUML's `Pragma`); others are ignored.
#[derive(Clone, Default)]
pub(super) struct Pragma {
    values: Vec<(PragmaKey, Option<String>)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PragmaKey {
    SequenceMessageSpan,
    Teoz,
    UseIntermediatePackages,
    UseVerticalIf,
}

impl PragmaKey {
    /// Names match ignoring case and anything but letters, as in PlantUML.
    fn named(name: &str) -> Option<Self> {
        let simplified: String = name
            .chars()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        match simplified.as_str() {
            "sequencemessagespan" => Some(Self::SequenceMessageSpan),
            "teoz" => Some(Self::Teoz),
            "useintermediatepackages" => Some(Self::UseIntermediatePackages),
            "useverticalif" => Some(Self::UseVerticalIf),
            _ => None,
        }
    }

    /// The value of the pragma written without one.
    fn default_value(self) -> Option<&'static str> {
        match self {
            Self::Teoz => Some("true"),
            Self::SequenceMessageSpan | Self::UseIntermediatePackages | Self::UseVerticalIf => None,
        }
    }
}

impl Pragma {
    pub(super) fn define(&mut self, name: &str, value: Option<&str>) {
        let Some(key) = PragmaKey::named(name) else {
            return;
        };
        let value = value.or(key.default_value()).map(str::to_owned);
        self.values.retain(|(known, _)| *known != key);
        self.values.push((key, value));
    }

    /// `false` or `off`.
    pub(super) fn is_false(&self, key: PragmaKey) -> bool {
        self.values.iter().any(|(known, value)| {
            *known == key
                && value.as_deref().is_some_and(|value| {
                    value.eq_ignore_ascii_case("false") || value.eq_ignore_ascii_case("off")
                })
        })
    }

    /// `true` or `on`.
    pub(super) fn is_true(&self, key: PragmaKey) -> bool {
        self.values.iter().any(|(known, value)| {
            *known == key
                && value.as_deref().is_some_and(|value| {
                    value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("on")
                })
        })
    }
}

/// A diagram built from commands that apply to every titled diagram.
pub(super) trait TitledDiagram {
    fn titled(&mut self) -> &mut Titled;

    /// The entities of a class or object diagram, which `hide` and `show` commands treat their own way.
    fn class_or_object_diagram(&mut self) -> Option<&mut CucaDiagram> {
        None
    }

    /// The entities of a diagram that has them, whose names `set separator` splits.
    fn entity_diagram(&mut self) -> Option<&mut CucaDiagram> {
        self.class_or_object_diagram()
    }

    /// A description diagram, which applies `hide` and `show` by gender its own way.
    fn description_diagram(&mut self) -> Option<&mut DescriptionDiagram> {
        None
    }

    /// A sequence diagram, whose participants `hide stereotype` applies to.
    fn sequence_diagram(&mut self) -> Option<&mut SequenceDiagram> {
        None
    }

    /// `hide empty description`, which only state diagrams heed.
    fn set_hide_empty_description(&mut self, _hide: bool) {}

    fn set_legend(
        &mut self,
        legend: DisplayPositioned,
        vertical: VerticalAlignment,
    ) -> CommandResult {
        self.titled().set_legend(legend, vertical);
        Ok(())
    }
}

impl<D: TitledDiagram> NotPortedCommands for D {
    fn command_not_ported(&mut self, command: &'static str) {
        self.titled().not_ported(NotYetPorted(command));
    }
}

impl Titled {
    /// The skin draws the images of `source`.
    pub(super) fn new(
        diagram_style: SName,
        diagram_type: &'static str,
        source: &UmlSource,
    ) -> Self {
        Self {
            skin: SkinParam::new(source),
            pragma: Pragma::default(),
            diagram_style,
            diagram_type,
            title: None,
            caption: None,
            legend: None,
            header: None,
            footer: None,
            mainframe: None,
            scale: None,
            split_pages: SplitPages::default(),
            skin_param_used: false,
            warnings: source.warnings().clone(),
            not_ported: None,
        }
    }

    pub(super) fn is_skin_param_used(&self) -> bool {
        self.skin_param_used
    }

    pub(super) fn set_skin_param_used(&mut self, skin_param_used: bool) {
        self.skin_param_used = skin_param_used;
    }

    /// Keeps the first thing not ported, which the diagram is reported by.
    pub(super) fn not_ported(&mut self, what: NotYetPorted) {
        self.not_ported.get_or_insert(what);
    }

    pub(super) fn not_ported_part(&self) -> Option<NotYetPorted> {
        self.not_ported
    }

    pub(super) fn diagram_style(&self) -> SName {
        self.diagram_style
    }

    pub(super) fn add_warning(&mut self, warning: Warning) {
        self.warnings.add(warning);
    }

    pub(super) fn set_mainframe(&mut self, label: Display) {
        self.mainframe = Some(label);
    }

    pub(super) fn set_scale(&mut self, scale: Scale) {
        self.scale = Some(scale);
    }

    /// A blank title is ignored.
    pub(super) fn set_title(&mut self, title: Display, location: &LineLocation) {
        if !title.is_white() {
            self.title = Some(DisplayPositioned::centered(title, location));
        }
    }

    /// A title no source line asked for, as JSON and YAML diagrams read theirs.
    pub(super) fn set_title_without_source(&mut self, title: Display) {
        self.title = Some(DisplayPositioned {
            display: title,
            alignment: HorizontalAlignment::Center,
            location: None,
        });
    }

    pub(super) fn set_caption(&mut self, caption: Display, location: &LineLocation) {
        self.caption = Some(DisplayPositioned::centered(caption, location));
    }

    pub(super) fn set_legend(&mut self, legend: DisplayPositioned, vertical: VerticalAlignment) {
        self.legend = Some((legend, vertical));
    }

    pub(super) fn set_header(&mut self, header: DisplayPositioned) {
        self.header = Some(header);
    }

    pub(super) fn set_footer(&mut self, footer: DisplayPositioned) {
        self.footer = Some(footer);
    }

    /// Where headers or footers go when the command does not say: as their style aligns text.
    pub(super) fn default_alignment(&self, part: SName) -> HorizontalAlignment {
        self.document_style(Some(part))
            .value(PName::HorizontalAlignment)
            .as_horizontal_alignment()
            .unwrap_or_default()
    }

    fn document_style(&self, name: Option<SName>) -> Style {
        let mut names = vec![SName::Root, SName::Document];
        names.extend(name);
        self.style(&names)
    }

    fn style(&self, names: &[SName]) -> Style {
        self.skin
            .merged_style(&StyleSignature::of(names))
            .expect("the skin styles the document")
    }

    /// The diagram's drawing with its warnings, mainframe, legend, title, caption, header and footer around
    /// it, added in PlantUML's order. `string_bounder` measures the drawing for its mainframe.
    pub(super) fn add_chrome<'a>(
        &'a self,
        drawing: Box<dyn TextBlock + 'a>,
        string_bounder: &Rc<dyn StringBounder>,
    ) -> Box<dyn TextBlock + 'a> {
        self.add_chrome_titled(drawing, string_bounder, self.title.as_ref())
    }

    /// Like [`Self::add_chrome`], with another title, as the pages of sequence diagrams have.
    pub(super) fn add_chrome_titled<'a>(
        &'a self,
        drawing: Box<dyn TextBlock + 'a>,
        string_bounder: &Rc<dyn StringBounder>,
        title: Option<&'a DisplayPositioned>,
    ) -> Box<dyn TextBlock + 'a> {
        let mut result = drawing;
        let warnings = self.warnings.as_slice();
        if !warnings.is_empty() {
            result = Box::new(WithWarnings::new(result, warnings));
        }
        if let Some(label) = &self.mainframe {
            let style = self.document_style(Some(SName::Mainframe));
            result = Box::new(MainFrame::new(
                result,
                label,
                &style,
                string_bounder.clone(),
                &self.skin,
            ));
        }
        if let Some((legend, vertical)) = &self.legend {
            let style = self.style(&[
                SName::Root,
                SName::Document,
                self.diagram_style,
                SName::Legend,
            ]);
            let decoration = legend.decoration("legend", &style, &self.skin);
            result = Box::new(DecorateEntityImage::add(result, decoration, *vertical));
        }
        if let Some(title) = title {
            let style = self.document_style(Some(SName::Title));
            result = Box::new(DecorateEntityImage::add(
                result,
                title.decoration("title", &style, &self.skin),
                VerticalAlignment::Top,
            ));
        }
        if let Some(caption) = &self.caption {
            let style = self.document_style(Some(SName::Caption));
            result = Box::new(DecorateEntityImage::add(
                result,
                caption.decoration("caption", &style, &self.skin),
                VerticalAlignment::Bottom,
            ));
        }
        let ribbon = |part: &Option<DisplayPositioned>, name, class| {
            part.as_ref()
                .filter(|part| !part.display.lines().is_empty())
                .map(|part| part.decoration(class, &self.document_style(Some(name)), &self.skin))
        };
        let header = ribbon(&self.header, SName::Header, "header");
        let footer = ribbon(&self.footer, SName::Footer, "footer");
        if header.is_some() || footer.is_some() {
            result = Box::new(DecorateEntityImage::new(result, header, footer));
        }
        result
    }

    /// The document style's margin if it sets one, otherwise the diagram's own default.
    pub(super) fn export_settings(
        &self,
        seed: i64,
        default_margins: ClockwiseTopRightBottomLeft,
    ) -> ExportSettings {
        let document = self.document_style(None);
        let margin = if document.has_value(PName::Margin) {
            document.margin()
        } else {
            default_margins
        };
        let background = self.style(&[SName::Root, SName::Document, self.diagram_style]);
        ExportSettings {
            margin,
            seed,
            backcolor: Some(background.value(PName::BackGroundColor).as_color()),
            diagram_type: Some(self.diagram_type),
            scale: self.scale,
            dpi: self.dpi(),
            svg_link_target: Some(
                self.skin
                    .value("svglinktarget")
                    .unwrap_or_else(|| "_top".to_owned()),
            ),
            preserve_aspect_ratio: self
                .skin
                .value("preserveaspectratio")
                .unwrap_or_else(|| "none".to_owned()),
            color_mapper: self.mute_color_mapper(),
            split: self.split_pages.with(self.skin.split_param()),
        }
    }

    /// The resolution `skinparam dpi` asks for.
    pub(super) fn dpi(&self) -> u32 {
        self.skin
            .value("dpi")
            .as_deref()
            .and_then(parse_digits)
            .unwrap_or(DEFAULT_DPI)
    }

    /// PlantUML first checks `skinparam mode dark`, which paints the dark variants of colours; those are not
    /// ported.
    fn mute_color_mapper(&self) -> ColorMapper {
        match self.skin.value("monochrome").as_deref() {
            Some("true") => return ColorMapper::Monochrome,
            Some("reverse") => return ColorMapper::MonochromeReverse,
            _ => {}
        }
        match self.skin.value("reversecolor") {
            Some(reversecolor) if reversecolor.eq_ignore_ascii_case("dark") => {
                ColorMapper::LightnessInverse
            }
            Some(reversecolor) => ColorOrder::from_string(&reversecolor)
                .map_or(ColorMapper::Identity, ColorMapper::Reverse),
            None => ColorMapper::Identity,
        }
    }
}

impl DisplayPositioned {
    fn centered(display: Display, location: &LineLocation) -> Self {
        Self {
            display,
            alignment: HorizontalAlignment::Center,
            location: Some(location.clone()),
        }
    }

    fn decoration<'a>(
        &self,
        class: &str,
        style: &Style,
        sprites: &dyn SpriteContainer,
    ) -> Decoration<'a> {
        let mut group = UGroup::at(self.location.as_ref());
        group.put(UGroupType::Class, class);
        Decoration {
            block: bordered_text(&self.display, style, sprites),
            alignment: self.alignment,
            group: Some(group),
        }
    }
}

/// PlantUML's `EntityImageLegend`: a legend a group shows in its header, styled like the diagram's legend.
pub(crate) fn entity_image_legend(
    note: &Display,
    skin: &SkinParam,
    diagram_style: SName,
) -> Box<dyn TextBlock> {
    let style = skin
        .merged_style(&StyleSignature::of(&[
            SName::Root,
            SName::Document,
            diagram_style,
            SName::Legend,
        ]))
        .expect("the skin styles legends");
    bordered_text(note, &style, skin)
}

/// `Style.createTextBlockBordered`: the text in the style's font, padded, bordered, then given margins.
fn bordered_text<'a>(
    display: &Display,
    style: &Style,
    sprites: &dyn SpriteContainer,
) -> Box<dyn TextBlock + 'a> {
    let alignment = display.natural_alignment().unwrap_or_else(|| {
        style
            .value(PName::HorizontalAlignment)
            .as_horizontal_alignment()
            .unwrap_or_default()
    });
    let sheet = CreoleParser::new(style.font_configuration(), alignment, sprites)
        .create_sheet(display.lines());
    let text = SheetBlock2::new(SheetBlock1::new(sheet, ClockwiseTopRightBottomLeft::none()));
    let bordered = TextBlockBordered::new(
        text,
        style.stroke(),
        style.value(PName::LineColor).as_color(),
        style.value(PName::BackGroundColor).as_color(),
        f64::from(style.value(PName::RoundCorner).as_int()),
        style.padding(),
    );
    Box::new(TextBlockMarged::new(bordered, style.margin()))
}
