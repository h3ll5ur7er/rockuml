//! Reads style sheets: `selector { Property value }` blocks that nest, `--variables`, `@media` for dark mode.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use regex::Regex;

use super::Style;
use super::names::{PName, SName};
use super::signature::StyleSignature;
use super::value::{Specificity, Value, ValueReading};

/// PlantUML's `StyleParsingException`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StyleParsingError {
    pub(crate) message: String,
    /// The line the faulty statement starts on, from 0.
    pub(crate) line: usize,
}

/// Reads characters line by line, each line trimmed, never looking past the end of the current line.
struct CharInspector {
    lines: Vec<Vec<char>>,
    line: usize,
    position: usize,
}

impl CharInspector {
    /// Every line ends with `\n`.
    fn new(lines: &[&str]) -> Self {
        let lines = lines
            .iter()
            .map(|line| {
                let mut chars: Vec<char> = crate::text::trin(line).chars().collect();
                chars.push('\n');
                chars
            })
            .collect();
        Self {
            lines,
            line: 0,
            position: 0,
        }
    }

    /// `'\0'` past the end of the line or of the text.
    fn peek(&self, ahead: usize) -> char {
        self.lines
            .get(self.line)
            .and_then(|line| line.get(self.position + ahead))
            .copied()
            .unwrap_or('\0')
    }

    fn jump(&mut self) {
        let Some(line) = self.lines.get(self.line) else {
            return;
        };
        self.position += 1;
        if self.position == line.len() {
            self.position = 0;
            self.line += 1;
        }
    }
}

/// A block as written: the elements it is for, its own properties, and the blocks inside.
#[derive(Default)]
struct RawStyleRule {
    /// Empty for an `@media` block.
    selectors: Vec<String>,
    starred: bool,
    properties: Vec<(PName, String)>,
    children: Vec<RawStyleRule>,
}

impl RawStyleRule {
    fn is_media_block(&self) -> bool {
        self.selectors.is_empty()
    }

    /// A property declared again keeps its place.
    fn put_property(&mut self, name: PName, value: String) {
        match self.properties.iter_mut().find(|(known, _)| *known == name) {
            Some((_, existing)) => *existing = value,
            None => self.properties.push((name, value)),
        }
    }
}

/// PlantUML's `RawStyleParser`.
struct RawStyleParser {
    inspector: CharInspector,
    variables: HashMap<String, String>,
    /// The blocks open around the current position, innermost last.
    stack: Vec<RawStyleRule>,
    top_level: Vec<RawStyleRule>,
    /// Where the statement being read starts, so that an error points at it and not at wherever it is noticed.
    statement_line: usize,
}

impl RawStyleParser {
    fn parse(lines: &[&str]) -> Result<Vec<RawStyleRule>, StyleParsingError> {
        let mut parser = Self {
            inspector: CharInspector::new(lines),
            variables: HashMap::new(),
            stack: Vec::new(),
            top_level: Vec::new(),
            statement_line: 0,
        };
        parser.run()?;
        Ok(parser.top_level)
    }

    fn run(&mut self) -> Result<(), StyleParsingError> {
        loop {
            self.skip_whitespace_and_comments();
            self.statement_line = self.inspector.line;
            match self.peek() {
                '\0' => break,
                '}' => {
                    self.jump();
                    self.close_current_rule();
                }
                '@' => self.parse_at_rule()?,
                ':' => {
                    self.jump();
                    let first_name = self.read_identifier();
                    self.parse_selector_head(first_name)?;
                }
                _ => self.parse_statement_starting_with_identifier()?,
            }
        }
        // Blocks still open at the end are closed there.
        while !self.stack.is_empty() {
            self.close_current_rule();
        }
        Ok(())
    }

    fn peek(&self) -> char {
        self.inspector.peek(0)
    }

    fn jump(&mut self) {
        self.inspector.jump();
    }

    fn error<T>(&self, message: String) -> Result<T, StyleParsingError> {
        Err(StyleParsingError {
            message,
            line: self.statement_line,
        })
    }

    fn parse_statement_starting_with_identifier(&mut self) -> Result<(), StyleParsingError> {
        let head = self.read_identifier();
        if head.is_empty() {
            return self.error(format!("Unexpected character '{}'", self.peek()));
        }
        if let Some(variable) = head.strip_prefix("--") {
            let value = self.read_value();
            let value = self.resolve_variables(value);
            self.variables.insert(variable.to_owned(), value);
            return Ok(());
        }
        self.skip_whitespace_and_comments();
        if matches!(self.peek(), ',' | '*' | '{') {
            self.parse_selector_head(head)
        } else {
            self.parse_property_declaration(&head)
        }
    }

    fn parse_selector_head(&mut self, first_name: String) -> Result<(), StyleParsingError> {
        let mut selectors = vec![first_name];
        self.skip_whitespace_and_comments();
        while self.peek() == ',' {
            self.jump();
            self.skip_whitespace_and_comments();
            selectors.push(self.read_identifier());
            self.skip_whitespace_and_comments();
        }
        let starred = self.peek() == '*';
        if starred {
            self.jump();
            self.skip_whitespace_and_comments();
        }
        if self.peek() != '{' {
            return self.error(format!(
                "Expected '{{' after selector [{}]",
                selectors.join(", ")
            ));
        }
        self.jump();
        self.stack.push(RawStyleRule {
            selectors,
            starred,
            ..RawStyleRule::default()
        });
        Ok(())
    }

    fn parse_at_rule(&mut self) -> Result<(), StyleParsingError> {
        self.jump();
        let mut header = String::new();
        loop {
            match self.peek() {
                '\0' | '}' | ';' => {
                    return self.error(format!("Unterminated @ rule: '@{header}'"));
                }
                '{' => break,
                c => header.push(c),
            }
            self.jump();
        }
        self.jump();
        self.stack.push(RawStyleRule::default());
        Ok(())
    }

    fn parse_property_declaration(&mut self, name: &str) -> Result<(), StyleParsingError> {
        if self.stack.is_empty() {
            return self.error(format!("Property '{name}' declared outside of any block"));
        }
        let value = self.read_value();
        let Some(property) = PName::retrieve(name) else {
            return Ok(());
        };
        let value = self.resolve_variables(value);
        self.check_numeric_value(property, &value)?;
        if let Some(rule) = self.stack.last_mut() {
            rule.put_property(property, value);
        }
        Ok(())
    }

    /// A value that is no number would draw nothing sensible, so it is refused where it is declared.
    fn check_numeric_value(&self, name: PName, value: &str) -> Result<(), StyleParsingError> {
        let is_numeric = matches!(
            name,
            PName::Shadowing
                | PName::LineThickness
                | PName::RoundCorner
                | PName::DiagonalCorner
                | PName::MinimumWidth
                | PName::BarWidth
                | PName::MarkerSize
        );
        if !is_numeric {
            return Ok(());
        }
        if value.is_empty() {
            return self.error(format!("Missing value for {}", name.java_name()));
        }
        let is_switch = ["true", "false", "yes", "no"]
            .iter()
            .any(|word| value.eq_ignore_ascii_case(word));
        let reads_as_number = !Some(&Value::regular(value, Specificity::default()))
            .as_double()
            .is_nan();
        if reads_as_number || (name == PName::Shadowing && is_switch) {
            return Ok(());
        }
        self.error(format!(
            "Invalid value '{value}' for {}: a number is expected",
            name.java_name()
        ))
    }

    /// A closing bracket too many closes nothing.
    fn close_current_rule(&mut self) {
        let Some(closed) = self.stack.pop() else {
            return;
        };
        match self.stack.last_mut() {
            Some(outer) => outer.children.push(closed),
            None => self.top_level.push(closed),
        }
    }

    /// Everything up to the end of the declaration, without the quotes around quoted parts.
    fn read_value(&mut self) -> String {
        self.skip_inline_spaces();
        while self.peek() == ':' {
            self.jump();
        }
        self.skip_inline_spaces();
        let mut value = String::new();
        loop {
            match self.peek() {
                '\0' | '\n' | '\r' | '}' => break,
                ';' => {
                    self.jump();
                    break;
                }
                '"' => value.push_str(&self.read_quoted()),
                c => {
                    value.push(c);
                    self.jump();
                }
            }
        }
        crate::java::trim(&value).to_owned()
    }

    /// A word or a quoted text. A stereotype selector, starting with a dot, may have spaces inside.
    fn read_identifier(&mut self) -> String {
        if self.peek() == '"' {
            return self.read_quoted();
        }
        let is_stereotype = self.peek() == '.';
        let mut text = String::new();
        loop {
            let c = self.peek();
            let ends_word = matches!(
                c,
                '\0' | '\t' | '\n' | '\r' | '{' | '}' | ';' | ',' | ':' | '*'
            ) || (c == ' ' && !is_stereotype);
            if ends_word {
                break;
            }
            text.push(c);
            self.jump();
        }
        if is_stereotype {
            crate::java::trim(&text).to_owned()
        } else {
            text
        }
    }

    fn read_quoted(&mut self) -> String {
        self.jump();
        let mut text = String::new();
        while !matches!(self.peek(), '\0' | '"') {
            text.push(self.peek());
            self.jump();
        }
        if self.peek() == '"' {
            self.jump();
        }
        text
    }

    fn skip_inline_spaces(&mut self) {
        while matches!(self.peek(), ' ' | '\t') {
            self.jump();
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            match (self.peek(), self.inspector.peek(1)) {
                (' ' | '\t' | '\n' | '\r', _) => self.jump(),
                ('/', '/') => {
                    while !matches!(self.peek(), '\0' | '\n') {
                        self.jump();
                    }
                }
                ('/', quote @ ('*' | '\'')) => {
                    self.jump();
                    self.jump();
                    self.skip_past_comment_end(quote);
                }
                _ => return,
            }
        }
    }

    fn skip_past_comment_end(&mut self, quote: char) {
        while self.peek() != '\0' {
            let is_end = self.peek() == quote && self.inspector.peek(1) == '/';
            self.jump();
            if is_end {
                self.jump();
                return;
            }
        }
    }

    /// Replaces each `var(--name)` whose variable is known.
    fn resolve_variables(&self, value: String) -> String {
        static VAR_REF: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"var\(\s*-*([A-Za-z_][-A-Za-z0-9_]*)\s*\)").unwrap());
        VAR_REF
            .replace_all(&value, |captures: &regex::Captures| {
                self.variables
                    .get(&captures[1])
                    .cloned()
                    .unwrap_or_else(|| captures[0].to_owned())
            })
            .into_owned()
    }
}

/// The rules of a style sheet, one per selector and block with properties (`StyleLoader.parseStyleText`). Its
/// declarations are numbered on from `counter`, which everything parsed for one diagram shares.
pub(super) fn parse_style_text(
    lines: &[&str],
    counter: &mut i32,
) -> Result<Vec<Style>, StyleParsingError> {
    let mut styles = Vec::new();
    for rule in RawStyleParser::parse(lines)? {
        let outside = [StyleSignature::empty()];
        if rule.is_media_block() {
            // Whatever the condition says, what is inside is for dark mode.
            for nested in &rule.children {
                flatten(nested, &outside, true, counter, &mut styles);
            }
        } else {
            flatten(&rule, &outside, false, counter, &mut styles);
        }
    }
    Ok(styles)
}

/// The rules of `rule` and the blocks inside it, within each of the `outer` selectors.
fn flatten(
    rule: &RawStyleRule,
    outer: &[StyleSignature],
    dark: bool,
    counter: &mut i32,
    styles: &mut Vec<Style>,
) {
    let signatures: Vec<StyleSignature> = rule
        .selectors
        .iter()
        .flat_map(|selector| {
            outer.iter().map(move |outer| {
                let signature = selector_within(outer, selector);
                if rule.starred {
                    signature.with_star()
                } else {
                    signature
                }
            })
        })
        .collect();
    let declared: Vec<(PName, &str, i32)> = rule
        .properties
        .iter()
        .map(|(name, value)| {
            *counter += 1;
            (*name, value.as_str(), *counter)
        })
        .collect();
    if !declared.is_empty() {
        styles.extend(signatures.iter().map(|signature| {
            let properties: BTreeMap<PName, Value> = declared
                .iter()
                .map(|&(name, text, order)| {
                    let specificity = Specificity::at_order(order)
                        .with_stereotype_count(signature.stereotype_count());
                    let value = if dark {
                        Value::dark(text, specificity)
                    } else {
                        Value::regular(text, specificity)
                    };
                    (name, value)
                })
                .collect();
            Style::new(signature.clone(), properties)
        }));
    }
    for child in &rule.children {
        flatten(child, &signatures, dark, counter, styles);
    }
}

/// PlantUML's `RawSelector.classify`. An unknown name counts as a stereotype.
fn selector_within(outer: &StyleSignature, selector: &str) -> StyleSignature {
    if !selector.starts_with('.') {
        let depth = selector
            .strip_prefix("depth(")
            .and_then(|rest| rest.strip_suffix(')'))
            .and_then(|depth| crate::java::trim(depth).parse().ok());
        if let Some(depth) = depth {
            return outer.with_level(depth);
        }
        if let Some(name) = SName::retrieve(selector) {
            return outer.with_name(name);
        }
    }
    outer.with_stereotype(selector)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Vec<Style>, StyleParsingError> {
        let lines: Vec<&str> = text.lines().collect();
        parse_style_text(&lines, &mut 0)
    }

    fn error(text: &str) -> (usize, String) {
        let error = parse(text).unwrap_err();
        (error.line, error.message)
    }

    #[test]
    fn nested_blocks_extend_the_outer_selector() {
        let styles =
            parse("document {\n  BackGroundColor white\n  title {\n    FontSize 14\n  }\n}")
                .unwrap();
        assert_eq!(styles.len(), 2);
        assert_eq!(
            styles[0].signature(),
            &StyleSignature::of(&[SName::Document])
        );
        assert!(styles[0].has_value(PName::BackGroundColor));
        assert_eq!(
            styles[1].signature(),
            &StyleSignature::of(&[SName::Document, SName::Title])
        );
    }

    #[test]
    fn variables_and_quoted_words_are_resolved() {
        let styles = parse(
            "root {\n --bg: #f1f1f1;\n BackGroundColor: var(--bg);\n FontName \"Courier New\"\n LineStyle var(--none)\n}",
        )
        .unwrap();
        assert_eq!(
            styles[0].value(PName::BackGroundColor).as_string(),
            "#f1f1f1"
        );
        assert_eq!(styles[0].value(PName::FontName).as_string(), "Courier New");
        assert_eq!(styles[0].value(PName::LineStyle).as_string(), "var(--none)");
    }

    #[test]
    fn selector_lists_and_stereotypes_make_one_rule_each() {
        let styles = parse("node, .Big_One {\n LineColor red\n}").unwrap();
        assert_eq!(styles.len(), 2);
        assert_eq!(
            styles[1].signature(),
            &StyleSignature::empty().with_stereotype("bigone")
        );
        assert_eq!(
            styles[1].value(PName::LineColor).unwrap().specificity(),
            Specificity::at_order(1).with_stereotype_count(1)
        );
    }

    #[test]
    fn comments_are_skipped() {
        let styles = parse("// line\nroot { /* block */ FontSize 9 /' quote '/ }").unwrap();
        assert_eq!(styles.len(), 1);
        assert_eq!(styles[0].value(PName::FontSize).as_int(), 9);
    }

    #[test]
    fn media_blocks_are_for_dark_mode() {
        let styles = parse(
            "root { FontColor black }\n@media (prefers-color-scheme:dark) {\n root { FontColor white }\n}\nroot { LineColor red }",
        )
        .unwrap();
        let colors: Vec<String> = styles
            .iter()
            .map(|style| style.value(PName::FontColor).as_string())
            .collect();
        assert_eq!(colors, ["black", "", ""]);
        assert_eq!(styles[2].value(PName::LineColor).as_string(), "red");
    }

    #[test]
    fn missing_and_surplus_brackets_are_forgiven() {
        assert_eq!(parse("root {\n node {\n FontSize 9").unwrap().len(), 1);
        assert_eq!(parse("root { FontSize 9 } }").unwrap().len(), 1);
    }

    #[test]
    fn stars_and_depths_need_no_space_between_them() {
        let styles = parse("depth(2)* { FontSize 9 }").unwrap();
        assert_eq!(
            styles[0].signature(),
            &StyleSignature::empty().with_level(2).with_star()
        );
    }

    #[test]
    fn malformed_sheets_are_reported_with_their_line() {
        for (text, line, message) in [
            (
                "root {\n}\nFontSize 9",
                2,
                "Property 'FontSize' declared outside of any block",
            ),
            ("{\n}", 0, "Unexpected character '{'"),
            (
                "root, node\nFontSize 1",
                0,
                "Expected '{' after selector [root, node]",
            ),
            ("\n@media x;", 1, "Unterminated @ rule: '@media x'"),
            ("root {\n Shadowing\n}", 1, "Missing value for Shadowing"),
            (
                "root {\n LineThickness fat\n}",
                1,
                "Invalid value 'fat' for LineThickness: a number is expected",
            ),
        ] {
            assert_eq!(error(text), (line, message.to_owned()), "{text}");
        }
        assert!(parse("root { Shadowing yes }").is_ok());
        assert!(parse("root { LineThickness 2px }").is_ok());
    }
}
