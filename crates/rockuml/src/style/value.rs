use crate::color::HColor;
use crate::klimt::HorizontalAlignment;
use crate::klimt::font::UFontFace;

/// Which of two declarations of a property wins: the greater one, compared field by field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Specificity {
    /// Whether the rule passes the property down a tree of nodes with `*`.
    ancestor_cascade: bool,
    /// 0 for the node itself, then lower with each generation up.
    ancestor_rank: i32,
    stereotype_count: usize,
    /// Later declarations have higher numbers.
    order: i32,
}

impl Specificity {
    pub(super) fn at_order(order: i32) -> Self {
        Self {
            order,
            ..Self::default()
        }
    }

    #[must_use]
    pub(super) fn with_stereotype_count(self, stereotype_count: usize) -> Self {
        Self {
            stereotype_count,
            ..self
        }
    }

    #[cfg(test)]
    pub(super) fn order(self) -> i32 {
        self.order
    }

    fn with_ancestor_rank(self, ancestor_rank: i32) -> Self {
        Self {
            ancestor_cascade: true,
            ancestor_rank,
            ..self
        }
    }
}

/// A property's value as written, for the light scheme and the `@media dark` one. The more specific
/// declaration wins merges.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DarkString {
    light: Option<String>,
    dark: Option<String>,
    specificity: Specificity,
}

impl DarkString {
    fn merge_with(&self, other: &DarkString) -> DarkString {
        let higher = || {
            if self.specificity > other.specificity {
                self.clone()
            } else {
                other.clone()
            }
        };
        if (self.dark.is_none() && other.dark.is_none())
            || (self.light.is_none() && other.light.is_none())
        {
            return higher();
        }
        if self.dark.is_none() && other.light.is_none() {
            return DarkString {
                light: self.light.clone(),
                dark: other.dark.clone(),
                specificity: self.specificity,
            };
        }
        if other.dark.is_none() && self.light.is_none() {
            return DarkString {
                light: other.light.clone(),
                dark: self.dark.clone(),
                specificity: other.specificity,
            };
        }
        higher()
    }
}

/// A property's value: as written in a style sheet (PlantUML's `ValueImpl`), or a colour a diagram element
/// overrides it with (`ValueColor`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Written(DarkString),
    Color {
        color: HColor,
        specificity: Specificity,
    },
}

impl Value {
    pub(crate) fn regular(text: &str, specificity: Specificity) -> Self {
        Self::Written(DarkString {
            light: Some(text.to_owned()),
            dark: None,
            specificity,
        })
    }

    pub(crate) fn dark(text: &str, specificity: Specificity) -> Self {
        Self::Written(DarkString {
            light: None,
            dark: Some(text.to_owned()),
            specificity,
        })
    }

    pub(crate) fn specificity(&self) -> Specificity {
        match self {
            Self::Written(written) => written.specificity,
            Self::Color { specificity, .. } => *specificity,
        }
    }

    #[must_use]
    fn with_specificity(&self, specificity: Specificity) -> Self {
        match self {
            Self::Written(written) => Self::Written(DarkString {
                specificity,
                ..written.clone()
            }),
            Self::Color { color, .. } => Self::Color {
                color: color.clone(),
                specificity,
            },
        }
    }

    #[must_use]
    pub(super) fn with_stereotype_count(&self, count: usize) -> Self {
        self.with_specificity(self.specificity().with_stereotype_count(count))
    }

    #[must_use]
    pub(super) fn with_ancestor_rank(&self, rank: i32) -> Self {
        self.with_specificity(self.specificity().with_ancestor_rank(rank))
    }

    /// This value declared over `previous`. A colour override only gives way to a more specific declaration.
    #[must_use]
    pub(crate) fn merge_with(&self, previous: Option<&Value>) -> Value {
        match (self, previous) {
            (Self::Written(written), Some(Self::Written(previous))) => {
                Self::Written(written.merge_with(previous))
            }
            (_, Some(previous)) if previous.specificity() > self.specificity() => previous.clone(),
            _ => self.clone(),
        }
    }

    fn light(&self) -> Option<String> {
        match self {
            Self::Written(written) => written.light.clone(),
            Self::Color { color, .. } => Some(color.as_string()),
        }
    }
}

/// Reading a property, present or not. A missing property reads as a neutral default.
pub(crate) trait ValueReading {
    fn as_string(&self) -> String;
    fn as_int(&self) -> i32;
    fn as_int_or_minus_one(&self) -> i32;
    fn as_double(&self) -> f64;
    fn as_font_face(&self) -> UFontFace;
    fn as_horizontal_alignment(&self) -> Option<HorizontalAlignment>;
    fn as_color(&self) -> HColor;
}

impl ValueReading for Option<&Value> {
    fn as_string(&self) -> String {
        self.and_then(Value::light).unwrap_or_default()
    }

    fn as_int(&self) -> i32 {
        self.map_or(0, |_| digits(&self.as_string()).parse().unwrap_or(0))
    }

    fn as_int_or_minus_one(&self) -> i32 {
        self.map_or(0, |_| digits(&self.as_string()).parse().unwrap_or(-1))
    }

    /// Only digits and dots count, so `1.5px` reads as 1.5; nothing readable gives NaN.
    fn as_double(&self) -> f64 {
        self.map_or(0.0, |_| {
            let number: String = self
                .as_string()
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            number.parse().unwrap_or(f64::NAN)
        })
    }

    fn as_font_face(&self) -> UFontFace {
        let text = self.as_string();
        match text.trim().to_lowercase().as_str() {
            "" | "plain" | "normal" => UFontFace::NORMAL,
            "bold" => UFontFace::BOLD,
            "italic" => UFontFace::ITALIC,
            "lighter" => UFontFace::with_weight(300),
            "bolder" => UFontFace::with_weight(800),
            weight => weight
                .parse()
                .map_or(UFontFace::NORMAL, UFontFace::with_weight),
        }
    }

    /// A missing property reads as left; an unknown name as nothing.
    fn as_horizontal_alignment(&self) -> Option<HorizontalAlignment> {
        match self {
            None => Some(HorizontalAlignment::Left),
            Some(_) => HorizontalAlignment::from_name(&self.as_string()),
        }
    }

    /// Unknown colour names read as white. PlantUML fails on a colour declared only for dark mode; here
    /// it reads as missing.
    fn as_color(&self) -> HColor {
        if let Some(Value::Color { color, .. }) = self {
            return color.clone();
        }
        let Some(text) = self.and_then(Value::light) else {
            return HColor::BLACK;
        };
        if text.eq_ignore_ascii_case("none") || text.eq_ignore_ascii_case("transparent") {
            return HColor::NONE;
        }
        HColor::parse(&text).ok().flatten().unwrap_or(HColor::WHITE)
    }
}

fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(order: i32) -> Specificity {
        Specificity::at_order(order)
    }

    #[test]
    fn the_later_declaration_wins_a_merge() {
        let early = Value::regular("red", at(1));
        let late = Value::regular("blue", at(2));
        assert_eq!(late.merge_with(Some(&early)), late);
        assert_eq!(early.merge_with(Some(&late)), late);
    }

    #[test]
    fn light_and_dark_declarations_combine() {
        let light = Value::regular("white", at(1));
        let dark = Value::dark("black", at(2));
        let combined = dark.merge_with(Some(&light));
        assert_eq!(Some(&combined).as_string(), "white");
        assert_eq!(combined.specificity(), at(1));
    }

    #[test]
    fn a_colour_declared_only_for_dark_mode_reads_as_missing() {
        let dark = Value::dark("red", at(1));
        assert_eq!(Some(&dark).as_color(), HColor::BLACK);
        assert_eq!(
            Some(&Value::regular("red", at(1))).as_color(),
            HColor::parse("red").unwrap().unwrap()
        );
    }

    #[test]
    fn numbers_are_read_from_digits_only() {
        let value = Value::regular("1.5px", at(1));
        assert_eq!(Some(&value).as_double(), 1.5);
        assert_eq!(Some(&value).as_int(), 15);
        assert!(Some(&Value::regular("x", at(1))).as_double().is_nan());
        assert_eq!(None.as_double(), 0.0);
        assert_eq!(Some(&Value::regular("x", at(1))).as_int_or_minus_one(), -1);
    }
}
