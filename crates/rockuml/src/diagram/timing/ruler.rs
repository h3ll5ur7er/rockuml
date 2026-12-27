//! Where times go across the diagram, and the time axis below it (PlantUML's `TimingRuler`).

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::panels::{hline, path, vline};
use super::time::{BigDecimal, TimeTick, TimingFormat};
use super::timing_style;
use crate::color::HColor;
use crate::creole::{CreoleMode, Display, SheetBlock2};
use crate::klimt::font::StringBounder;
use crate::klimt::ugraphic::{UGraphic, UStroke};
use crate::klimt::{HorizontalAlignment, TextBlock};
use crate::skin::SkinParam;
use crate::style::{PName, SName, Style, ValueReading};

/// What the time axis below the diagram shows (`TimeAxisStategy`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TimeAxisStategy {
    Automatic,
    Hidden,
    /// A tick at each time named in the diagram, labelled with its name when it has one.
    Manual,
}

pub(super) struct TimingRuler {
    /// The diagram fills in a zero when drawing, after it has been measured, as PlantUML does.
    times: RefCell<BTreeSet<TimeTick>>,
    tick_interval_in_pixels: i64,
    forced_tick_unitary: i64,
    format: TimingFormat,
    /// Written at the end of the axis.
    unit: Option<String>,
    /// In the order of the axis, none overlapping another.
    breaks: Vec<Break>,
}

/// A stretch of time squeezed into `BREAK_IN_TICKS` tick intervals (`TimingRuler.Break`).
#[derive(Clone, Copy)]
struct Break {
    from: f64,
    to: f64,
}

impl Break {
    fn is_strictly_inside(self, time: f64) -> bool {
        time > self.from && time < self.to
    }

    fn overlaps(self, other: Self) -> bool {
        self.from < other.to && other.from < self.to
    }
}

/// A text below the axis, where it goes (`TimingRuler.TimeLabel`).
struct TimeLabel {
    text: SheetBlock2,
    x: f64,
    width: f64,
}

impl Default for TimingRuler {
    fn default() -> Self {
        Self {
            times: RefCell::default(),
            tick_interval_in_pixels: 50,
            forced_tick_unitary: 0,
            format: TimingFormat::Decimal,
            unit: None,
            breaks: Vec::new(),
        }
    }
}

const MAX_DIAGRAM_WIDTH: f64 = 4000.0;
const TICK_HEIGHT: f64 = 5.0;
/// The least room between the axis' unit and the time before it.
const UNIT_GAP: f64 = 6.0;
const BREAK_IN_TICKS: f64 = 0.5;
/// How far the zigzag edges of a break swing.
const BREAK_MARK: f64 = 3.0;

/// The dashed vertical lines of the time grid (`applyForVLines`).
pub(super) fn apply_for_vlines(ug: &UGraphic, style: &Style) -> UGraphic {
    ug.with_stroke(UStroke {
        dash_visible: 3.0,
        dash_space: 5.0,
        thickness: 0.5,
    })
    .with_color(style.value(PName::LineColor).as_color())
}

impl TimingRuler {
    pub(super) fn ensure_not_empty(&self) {
        let mut times = self.times.borrow_mut();
        let zero = || TimeTick::new(BigDecimal::ZERO, TimingFormat::Decimal);
        if times.is_empty() {
            times.insert(zero());
        }
        let (min, max) = (min(&times), max(&times));
        if max.time.signum() > 0 && min.time.signum() < 0 {
            times.insert(zero());
        }
    }

    pub(super) fn scale_in_pixels(&mut self, tick: i64, pixel: i64) {
        self.tick_interval_in_pixels = pixel;
        self.forced_tick_unitary = tick;
    }

    pub(super) fn add_time(&mut self, time: TimeTick) {
        if time.format != TimingFormat::Decimal {
            self.format = time.format.clone();
        }
        self.times.get_mut().insert(time);
    }

    pub(super) fn set_unit(&mut self, unit: &str) {
        self.unit = Some(unit.to_owned());
    }

    /// Squeezes the time between two ticks, unless some of it already is.
    pub(super) fn add_break(&mut self, from: TimeTick, to: TimeTick) -> bool {
        let added = Break {
            from: from.time.double_value(),
            to: to.time.double_value(),
        };
        if self.breaks.iter().any(|other| added.overlaps(*other)) {
            return false;
        }
        self.breaks.push(added);
        self.breaks.sort_by(|b1, b2| b1.from.total_cmp(&b2.from));
        self.add_time(from);
        self.add_time(to);
        true
    }

    fn is_inside_break(&self, time: f64) -> bool {
        self.get_break_containing(time).is_some()
    }

    fn get_break_containing(&self, time: f64) -> Option<&Break> {
        self.breaks.iter().find(|b| b.is_strictly_inside(time))
    }

    fn get_breaks_duration(&self) -> f64 {
        self.breaks
            .iter()
            .fold(0.0, |result, b| result + (b.to - b.from))
    }

    fn min_time(&self) -> f64 {
        min(&self.times.borrow()).time.double_value()
    }

    fn max_time(&self) -> f64 {
        max(&self.times.borrow()).time.double_value()
    }

    fn get_optimal_tick_unit(&self) -> i64 {
        if self.forced_tick_unitary != 0 {
            return self.forced_tick_unitary;
        }
        let hcf_tick_unit = self.calculate_highest_common_factor();
        if hcf_tick_unit == 1 && self.calculate_diagram_width(hcf_tick_unit) > MAX_DIAGRAM_WIDTH {
            // A tick per time unit would make the diagram too wide: ticks then span what fits.
            let total_time_range = self.max_time() - self.min_time() - self.get_breaks_duration();
            return java_round(
                1.0 + (self.tick_interval_in_pixels as f64 * total_time_range / MAX_DIAGRAM_WIDTH),
            );
        }
        hcf_tick_unit
    }

    pub(super) fn get_width(&self) -> f64 {
        if self.times.borrow().is_empty() {
            return 100.0;
        }
        self.calculate_diagram_width(self.get_optimal_tick_unit())
    }

    fn calculate_diagram_width(&self, tick_unitary: i64) -> f64 {
        (self.get_pos_in_ticks(self.max_time(), tick_unitary) + 1.0)
            * self.tick_interval_in_pixels as f64
    }

    /// How many tick intervals a time is away from the first one, breaks being squeezed.
    fn get_pos_in_ticks(&self, time: f64, tick_unitary: i64) -> f64 {
        let min = self.min_time();
        let tick_unitary = tick_unitary as f64;
        let mut shift = 0.0;
        for b in &self.breaks {
            if time <= b.from {
                break;
            }
            if time < b.to {
                return (b.from - min) / tick_unitary
                    + shift
                    + BREAK_IN_TICKS * (time - b.from) / (b.to - b.from);
            }
            shift += BREAK_IN_TICKS - (b.to - b.from) / tick_unitary;
        }
        (time - min) / tick_unitary + shift
    }

    /// Times a tick apart from `first` to the end of the axis, jumping over breaks.
    fn get_regular_times(&self, first: f64) -> Vec<f64> {
        let tick_unitary = self.get_optimal_tick_unit();
        let width = self.get_width();
        let mut result = Vec::new();
        let mut i: i64 = 0;
        while result.len() <= 1000 {
            let time = first + (i * tick_unitary) as f64;
            if self.get_pos_in_pixel_internal(time) > width {
                break;
            }
            if let Some(inside) = self.get_break_containing(time) {
                let after = ((inside.to - first) / tick_unitary as f64).ceil() as i64;
                i = after.max(i + 1);
            } else {
                result.push(time);
                i += 1;
            }
        }
        result
    }

    /// The highest common factor of the times' integer parts, -1 when they are all zero.
    fn calculate_highest_common_factor(&self) -> i64 {
        let mut absolutes: Vec<i64> = self
            .times
            .borrow()
            .iter()
            .map(|time| time.time.long_value().abs())
            .filter(|&value| value > 0)
            .collect();
        absolutes.sort_unstable_by(|a, b| b.cmp(a));
        absolutes.dedup();
        absolutes
            .into_iter()
            .reduce(compute_highest_common_factor)
            .unwrap_or(-1)
    }

    fn get_nb_tick(&self) -> i64 {
        let times = self.times.borrow();
        if times.is_empty() {
            return 1;
        }
        let delta = max(&times).time.long_value() - min(&times).time.long_value();
        drop(times);
        1000.min(1 + delta / self.get_optimal_tick_unit())
    }

    pub(super) fn get_pos_in_pixel(&self, when: &TimeTick) -> f64 {
        self.get_pos_in_pixel_internal(when.time.double_value())
    }

    pub(super) fn get_pos_in_pixel_internal(&self, time: f64) -> f64 {
        self.get_pos_in_ticks(time, self.get_optimal_tick_unit())
            * self.tick_interval_in_pixels as f64
    }

    pub(super) fn draw_time_axis(
        &self,
        ug: &UGraphic,
        strategy: TimeAxisStategy,
        codes: &[(String, TimeTick)],
        skin: &SkinParam,
    ) {
        if strategy == TimeAxisStategy::Hidden {
            return;
        }
        let style_timeline = timing_style(skin, &[SName::Timeline]);
        let ug = ug
            .with_stroke(style_timeline.stroke())
            .with_color(style_timeline.value(PName::LineColor).as_color());
        if strategy == TimeAxisStategy::Automatic {
            self.draw_ticks_automatic(&ug);
        } else {
            self.draw_ticks_manual(&ug);
        }
        for label in self.get_time_labels(ug.string_bounder(), strategy, codes, skin) {
            label
                .text
                .draw_u(&ug.translated(label.x, TICK_HEIGHT + 1.0));
        }
    }

    fn draw_ticks_manual(&self, ug: &UGraphic) {
        let first_tick_position = self.get_first_tick_position();
        let axis_end = self.get_axis_end(TimeAxisStategy::Manual);
        self.draw_axis_line(ug, first_tick_position, axis_end - first_tick_position);
        for tick in self.times.borrow().iter() {
            if !self.is_inside_break(tick.time.double_value()) {
                ug.translated(self.get_pos_in_pixel(tick), 0.0)
                    .draw(&vline(TICK_HEIGHT));
            }
        }
    }

    fn draw_ticks_automatic(&self, ug: &UGraphic) {
        let axis_end = self.get_axis_end(TimeAxisStategy::Automatic);
        let draw_tick = |x: f64| ug.translated(x, 0.0).draw(&vline(TICK_HEIGHT));
        if self.breaks.is_empty() {
            let first_tick_position = self.get_first_tick_position();
            let mut i = 0;
            while first_tick_position + (i * self.tick_interval_in_pixels) as f64 <= axis_end {
                draw_tick(first_tick_position + (i * self.tick_interval_in_pixels) as f64);
                i += 1;
            }
            ug.translated(first_tick_position, 0.0)
                .draw(&hline(axis_end - first_tick_position));
            return;
        }
        let ticks = self.get_axis_times();
        for &time in &ticks {
            draw_tick(self.get_pos_in_pixel_internal(time));
        }
        for b in &self.breaks {
            draw_tick(self.get_pos_in_pixel_internal(b.from));
            draw_tick(self.get_pos_in_pixel_internal(b.to));
        }
        let first_position = self.get_pos_in_pixel_internal(ticks[0]);
        self.draw_axis_line(ug, first_position, axis_end - first_position);
    }

    /// The times with a tick on an automatic axis with breaks.
    fn get_axis_times(&self) -> Vec<f64> {
        self.get_regular_times(self.get_first_positive_or_zero_value())
    }

    fn get_first_tick_position(&self) -> f64 {
        self.get_pos_in_pixel_internal(self.get_first_positive_or_zero_value())
    }

    /// Where the last tick interval that fits ends.
    fn get_axis_end(&self, strategy: TimeAxisStategy) -> f64 {
        if strategy == TimeAxisStategy::Automatic && !self.breaks.is_empty() {
            let last = *self.get_axis_times().last().expect("the axis has a tick");
            return self.get_pos_in_pixel_internal(last);
        }
        let first_tick_position = self.get_first_tick_position();
        let width = self.get_width();
        let mut nb = 0;
        while first_tick_position + (nb * self.tick_interval_in_pixels) as f64 <= width {
            nb += 1;
        }
        first_tick_position + ((nb - 1) * self.tick_interval_in_pixels) as f64
    }

    /// The axis from `x` on, interrupted by its breaks.
    fn draw_axis_line(&self, ug: &UGraphic, x: f64, length: f64) {
        let end = x + length;
        let mut current = x;
        for b in &self.breaks {
            let start = self.get_pos_in_pixel_internal(b.from);
            let stop = self.get_pos_in_pixel_internal(b.to);
            if stop <= current || start >= end {
                continue;
            }
            if start > current {
                ug.translated(current, 0.0).draw(&hline(start - current));
            }
            current = stop;
        }
        if current == x {
            ug.translated(x, 0.0).draw(&hline(length));
        } else if end > current {
            ug.translated(current, 0.0).draw(&hline(end - current));
        }
    }

    fn get_time_labels(
        &self,
        string_bounder: &dyn StringBounder,
        strategy: TimeAxisStategy,
        codes: &[(String, TimeTick)],
        skin: &SkinParam,
    ) -> Vec<TimeLabel> {
        let time_label = |text: &str, get_x: &dyn Fn(f64) -> f64| {
            let text = time_text_block(text, skin);
            let width = text.calculate_dimension(string_bounder).width;
            TimeLabel {
                text,
                x: get_x(width),
                width,
            }
        };
        let mut result: Vec<TimeLabel> = self
            .get_labelled_times(strategy, codes)
            .iter()
            .map(|(time, label)| time_label(label, &|width| self.get_label_x(*time, width)))
            .collect();
        if let Some(unit) = &self.unit {
            // Right-aligned on the last tick, the unit never widens the diagram: the times it would overlap
            // make room for it.
            let axis_end = self.get_axis_end(strategy);
            let unit = time_label(unit, &|width| axis_end - width);
            while result
                .last()
                .is_some_and(|label| label.x + label.width + UNIT_GAP > unit.x)
            {
                result.pop();
            }
            result.push(unit);
        }
        result
    }

    fn get_labelled_times(
        &self,
        strategy: TimeAxisStategy,
        codes: &[(String, TimeTick)],
    ) -> Vec<(f64, String)> {
        if strategy == TimeAxisStategy::Automatic {
            return self
                .round_values()
                .into_iter()
                .map(|round| (round as f64, self.format.format_long(round)))
                .collect();
        }
        self.times
            .borrow()
            .iter()
            .filter(|tick| !self.is_inside_break(tick.time.double_value()))
            .map(|tick| {
                let label = codes.iter().find(|(_, coded)| coded == tick).map_or_else(
                    || self.format.format_decimal(tick.time),
                    |(code, _)| code.clone(),
                );
                (tick.time.double_value(), label)
            })
            .filter(|(_, label)| !label.is_empty())
            .collect()
    }

    /// Labels are centred on their tick, but pushed away from a break at its edges so that both stay readable.
    fn get_label_x(&self, time: f64, label_width: f64) -> f64 {
        let x = self.get_pos_in_pixel_internal(time);
        if self.breaks.iter().any(|b| time == b.to) {
            x
        } else if self.breaks.iter().any(|b| time == b.from) {
            x - label_width
        } else {
            x - label_width / 2.0
        }
    }

    fn get_first_positive_or_zero_value(&self) -> f64 {
        self.times
            .borrow()
            .iter()
            .find(|time| time.time.signum() >= 0)
            .expect("a time from zero on")
            .time
            .double_value()
    }

    fn round_values(&self) -> BTreeSet<i64> {
        let mut result: BTreeSet<i64> = if self.forced_tick_unitary == 0 {
            self.times
                .borrow()
                .iter()
                .map(|tick| tick.time.long_value())
                .collect()
        } else if self.breaks.is_empty() {
            let min = min(&self.times.borrow()).time.long_value();
            (0..=self.get_nb_tick())
                .map(|i| self.forced_tick_unitary * i + min)
                .collect()
        } else {
            self.get_regular_times(self.min_time())
                .into_iter()
                .filter(|&time| !self.is_too_close_to_break(time))
                .map(|time| time as i64)
                .collect()
        };
        if result.first().is_some_and(|&first| first < 0)
            && result.last().is_some_and(|&last| last > 0)
        {
            result.insert(0);
        }
        for b in &self.breaks {
            result.insert(b.from as i64);
            result.insert(b.to as i64);
        }
        result.retain(|&time| !self.is_inside_break(time as f64));
        result
    }

    /// Whether a regular label would collide with the label of a break's edge.
    fn is_too_close_to_break(&self, time: f64) -> bool {
        let tick_unitary = self.get_optimal_tick_unit() as f64;
        self.breaks
            .iter()
            .flat_map(|b| [b.from, b.to])
            .any(|edge| time != edge && (time - edge).abs() < tick_unitary)
    }

    pub(super) fn draw_vlines(&self, ug: &UGraphic, height: f64, skin: &SkinParam) {
        let ug = apply_for_vlines(ug, &timing_style(skin, &[SName::Timegrid]));
        let draw_line = |x: f64| ug.translated(x, 0.0).draw(&vline(height));
        if self.breaks.is_empty() {
            for i in 0..=self.get_nb_tick() {
                draw_line((self.tick_interval_in_pixels * i) as f64);
            }
        } else {
            for time in self.get_regular_times(self.min_time()) {
                draw_line(self.get_pos_in_pixel_internal(time));
            }
        }
    }

    /// Covers what a player draws inside each break, between two zigzag edges.
    pub(super) fn draw_breaks(&self, ug: &UGraphic, height: f64, back: &HColor, skin: &SkinParam) {
        let style_timeline = timing_style(skin, &[SName::Timeline]);
        let ug_mask = ug.with_color(back.clone()).with_backcolor(back.clone());
        let ug_edge = ug
            .with_stroke(style_timeline.stroke())
            .with_color(style_timeline.value(PName::LineColor).as_color());
        for b in &self.breaks {
            let left = get_zigzag(self.get_pos_in_pixel_internal(b.from), height);
            let right = get_zigzag(self.get_pos_in_pixel_internal(b.to), height);
            let mask: Vec<_> = left.iter().chain(right.iter().rev()).copied().collect();
            ug_mask.draw(&path(&mask));
            ug_edge.draw(&path(&left));
            ug_edge.draw(&path(&right));
        }
    }

    pub(super) fn get_height(&self, string_bounder: &dyn StringBounder, skin: &SkinParam) -> f64 {
        time_text_block(&self.format.format_long(0), skin)
            .calculate_dimension(string_bounder)
            .height
    }
}

/// A time as the axis writes it.
fn time_text_block(text: &str, skin: &SkinParam) -> SheetBlock2 {
    Display::with_newlines(text).create0(
        &timing_style(skin, &[SName::Timeline]).font_configuration(),
        HorizontalAlignment::Left,
        skin,
        0.0,
        CreoleMode::Full,
    )
}

/// The edge of a break at `x`, from the top of a player to its bottom.
fn get_zigzag(x: f64, height: f64) -> Vec<(f64, f64)> {
    let nb = java_round(height / (2.0 * BREAK_MARK)).max(1);
    (0..=nb)
        .map(|i| {
            let dx = if i == 0 || i == nb {
                0.0
            } else if i % 2 == 0 {
                -BREAK_MARK / 2.0
            } else {
                BREAK_MARK / 2.0
            };
            (x + dx, height * i as f64 / nb as f64)
        })
        .collect()
}

fn min(times: &BTreeSet<TimeTick>) -> &TimeTick {
    times.first().expect("the ruler has times")
}

fn max(times: &BTreeSet<TimeTick>) -> &TimeTick {
    times.last().expect("the ruler has times")
}

fn compute_highest_common_factor(mut a: i64, mut b: i64) -> i64 {
    let mut r = a;
    while r != 0 {
        r = a % b;
        a = b;
        b = r;
    }
    a.abs()
}

/// `Math.round`: halves round up.
fn java_round(value: f64) -> i64 {
    (value + 0.5).floor() as i64
}
