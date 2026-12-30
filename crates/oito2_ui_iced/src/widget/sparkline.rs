// Copyright (C) 2026  OITO2
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! Sparklines: small static charts of a series of numbers, such as a
//! transfer speed over the last minute, with the statistics of the series
//! and its summary in words.
//!
//! Values that are not finite are skipped: a line joins the values around
//! them and their bar is left empty. One value draws a dot or a single bar,
//! and equal values a flat line across the middle. The chart takes neither
//! clicks nor the focus; [`describe`] says in words what it shows, for a
//! tooltip or a text beside it.
//!
//! ```no_run
//! use oito2_ui_iced::widget::sparkline::{SparklineType, sparkline};
//!
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, ()> {
//! sparkline([3.0, 5.0, 4.0, 8.0, 6.5])
//!     .kind(SparklineType::Area)
//!     .show_last(true)
//!     .into()
//! # }
//! ```

use iced::advanced::graphics::geometry::{self, Frame, LineCap, LineJoin, Path, Stroke};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget};
use iced::{Color, Element, Length, Point, Rectangle, Size, mouse};

use super::helpers::{ReadingDirection, draw_frame};
use super::info::InfoType;
use crate::Theme;
use crate::format::Format;
use crate::l10n::Localizations;
use crate::theme::contrast;

/// The width of a sparkline laid out without a width limit.
pub const DEFAULT_WIDTH: f32 = 120.0;

/// The height of a sparkline, by default.
pub const DEFAULT_HEIGHT: f32 = 32.0;

/// The thickness of the line, by default.
pub const DEFAULT_STROKE_WIDTH: f32 = 2.0;

/// The opacity of the filled area under the line.
const AREA_OPACITY: f32 = 0.2;

/// The width of the ring around a marker.
const MARKER_RING: f32 = 1.0;

/// The part of the range of the values that the change from the first to the
/// last has to exceed to be a trend, by default.
pub const DEFAULT_TREND_THRESHOLD: f64 = 0.1;

/// Where a series goes from its first to its last value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Trend {
    /// The last value is well above the first.
    Rising,
    /// The change is small beside the range of the values.
    #[default]
    Steady,
    /// The last value is well below the first.
    Falling,
}

impl Trend {
    /// The trend in words, such as "rising".
    #[must_use]
    pub fn label(self, l10n: &Localizations) -> &'static str {
        match self {
            Self::Rising => l10n.trend_rising(),
            Self::Steady => l10n.trend_steady(),
            Self::Falling => l10n.trend_falling(),
        }
    }
}

/// The statistics of a series. Values that are not finite count for
/// nothing, but keep their positions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SparklineStats {
    /// How many values are finite.
    pub count: usize,
    /// The lowest value.
    pub min: f64,
    /// The highest value.
    pub max: f64,
    /// The first value.
    pub first: f64,
    /// The last value.
    pub last: f64,
    /// The position of the first of the lowest values.
    pub min_index: usize,
    /// The position of the first of the highest values.
    pub max_index: usize,
    /// The position of the last value.
    pub last_index: usize,
}

impl SparklineStats {
    /// The statistics of `values`, or `None` when none of them is finite.
    #[must_use]
    pub fn of(values: &[f64]) -> Option<Self> {
        let mut finite = values
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, value)| value.is_finite());
        let (index, value) = finite.next()?;
        let mut stats = Self {
            count: 1,
            min: value,
            max: value,
            first: value,
            last: value,
            min_index: index,
            max_index: index,
            last_index: index,
        };

        for (index, value) in finite {
            stats.count += 1;
            stats.last = value;
            stats.last_index = index;

            if value < stats.min {
                stats.min = value;
                stats.min_index = index;
            }
            if value > stats.max {
                stats.max = value;
                stats.max_index = index;
            }
        }

        Some(stats)
    }

    /// The trend of the series: the change from the first to the last value
    /// counts when it exceeds `threshold` times the range of the values.
    #[must_use]
    pub fn trend(&self, threshold: f64) -> Trend {
        let range = self.max - self.min;
        let change = self.last - self.first;
        let limit = threshold * range;

        if range <= 0.0 {
            Trend::Steady
        } else if change > limit {
            Trend::Rising
        } else if change < -limit {
            Trend::Falling
        } else {
            Trend::Steady
        }
    }
}

/// Describes a series in words from its `stats`, such as "Minimum 3, maximum
/// 12, last 8, rising".
#[must_use]
pub fn describe(stats: Option<&SparklineStats>, threshold: f64, l10n: &Localizations) -> String {
    let format = Format::new(l10n.locale().tag());
    let number = |value| format.decimal(value, 3);

    match stats {
        None => l10n.no_data().to_owned(),
        Some(stats) if stats.count == 1 => l10n.sparkline_value(&number(stats.last)),
        Some(stats) => l10n.sparkline_summary(
            &number(stats.min),
            &number(stats.max),
            &number(stats.last),
            stats.trend(threshold).label(l10n),
        ),
    }
}

/// How a sparkline draws its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SparklineType {
    /// A line through the values.
    #[default]
    Line,
    /// A line through the values, with the area down to the baseline filled.
    Area,
    /// One bar per value from the baseline.
    Bars,
}

/// A chart of `values`, oldest first, evenly spaced over the available
/// width.
///
/// The vertical range goes from the lowest to the highest value, and
/// includes zero for bars. The area and the bars start from zero, or from
/// the edge of the range closest to it.
pub fn sparkline(values: impl Into<Vec<f64>>) -> Sparkline {
    Sparkline {
        values: values.into(),
        kind: SparklineType::Line,
        tone: None,
        color: None,
        min: None,
        max: None,
        show_min: false,
        show_max: false,
        show_last: false,
        stroke_width: DEFAULT_STROKE_WIDTH,
        width: Length::Fill,
        height: DEFAULT_HEIGHT,
        direction: ReadingDirection::LeftToRight,
    }
}

/// A small static chart. See [`sparkline`].
#[derive(Debug, Clone)]
pub struct Sparkline {
    values: Vec<f64>,
    kind: SparklineType,
    tone: Option<InfoType>,
    color: Option<Color>,
    min: Option<f64>,
    max: Option<f64>,
    show_min: bool,
    show_max: bool,
    show_last: bool,
    stroke_width: f32,
    width: Length,
    height: f32,
    direction: ReadingDirection,
}

impl Sparkline {
    /// Sets how the values are drawn (a line by default).
    #[must_use]
    pub fn kind(mut self, kind: SparklineType) -> Self {
        self.kind = kind;
        self
    }

    /// Draws the chart in the color of `tone`, raised to 3:1 against the
    /// surface (the fill of selected controls by default).
    #[must_use]
    pub fn tone(mut self, tone: InfoType) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Draws the chart in `color` as it is, in place of the tone.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the value at the bottom edge (the lowest value by default).
    /// Lower values are drawn at the edge; a value that is not finite is
    /// ignored.
    #[must_use]
    pub fn min(mut self, min: f64) -> Self {
        self.min = min.is_finite().then_some(min);
        self
    }

    /// Sets the value at the top edge (the highest value by default).
    /// Higher values are drawn at the edge; a value that is not finite is
    /// ignored.
    #[must_use]
    pub fn max(mut self, max: f64) -> Self {
        self.max = max.is_finite().then_some(max);
        self
    }

    /// Sets whether a dot marks the first lowest value (false by default).
    #[must_use]
    pub fn show_min(mut self, show: bool) -> Self {
        self.show_min = show;
        self
    }

    /// Sets whether a dot marks the first highest value (false by default).
    #[must_use]
    pub fn show_max(mut self, show: bool) -> Self {
        self.show_max = show;
        self
    }

    /// Sets whether a dot marks the last value (false by default).
    #[must_use]
    pub fn show_last(mut self, show: bool) -> Self {
        self.show_last = show;
        self
    }

    /// Sets the thickness of the line.
    #[must_use]
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width.max(0.0);
        self
    }

    /// Sets the width (the available width by default).
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(0.0);
        self
    }

    /// Sets the reading direction; the first value is at its start.
    #[must_use]
    pub fn direction(mut self, direction: ReadingDirection) -> Self {
        self.direction = direction;
        self
    }

    /// The radius of the dot of a marker.
    fn marker_radius(&self) -> f32 {
        self.stroke_width + 1.5
    }

    /// The color of the chart in `theme`.
    fn color_in(&self, theme: &Theme) -> Color {
        let roles = theme.roles();

        match (self.color, self.tone) {
            (Some(color), _) => color,
            (None, Some(tone)) => {
                contrast::ensure(tone.color(roles), &[roles.surface], contrast::NON_TEXT_AA)
            }
            (None, None) => roles.selected_fill(),
        }
    }

    /// The scale of the chart of `stats` in a box of `size`, or `None` when
    /// there is no room to draw.
    fn scale(&self, stats: &SparklineStats, size: Size) -> Option<Scale> {
        let bars = self.kind == SparklineType::Bars;
        let inset = if self.show_min || self.show_max || self.show_last {
            self.marker_radius() + MARKER_RING
        } else {
            self.stroke_width / 2.0
        };
        let side = if bars { 0.0 } else { inset };
        let area = Rectangle {
            x: side,
            y: inset,
            width: size.width - 2.0 * side,
            height: size.height - 2.0 * inset,
        };

        if area.width <= 0.0 || area.height <= 0.0 {
            return None;
        }

        let zero = |value: f64, pick: fn(f64, f64) -> f64| {
            if bars { pick(value, 0.0) } else { value }
        };
        let low = self.min.unwrap_or_else(|| zero(stats.min, f64::min));
        let high = self.max.unwrap_or_else(|| zero(stats.max, f64::max));

        Some(Scale {
            area,
            low: low.min(high),
            high: low.max(high),
            count: self.values.len(),
            bars,
            rtl: self.direction.is_rtl(),
        })
    }
}

/// Places the values of a chart in its area.
#[derive(Debug, Clone, Copy)]
struct Scale {
    area: Rectangle,
    low: f64,
    high: f64,
    count: usize,
    bars: bool,
    rtl: bool,
}

impl Scale {
    /// Whether every value is drawn at the same height.
    fn is_flat(&self) -> bool {
        self.high <= self.low
    }

    fn bottom(&self) -> f32 {
        self.area.y + self.area.height
    }

    /// The vertical position of `value`, inside the area; its middle when
    /// the range is empty.
    fn y(&self, value: f64) -> f32 {
        if self.is_flat() {
            return self.area.center_y();
        }

        // Halves keep the span of the largest numbers finite.
        let span = self.high / 2.0 - self.low / 2.0;
        let share = ((value / 2.0 - self.low / 2.0) / span).clamp(0.0, 1.0);

        self.bottom() - share as f32 * self.area.height
    }

    /// The vertical position from which the area and the bars start.
    fn baseline(&self) -> f32 {
        if self.is_flat() {
            self.bottom()
        } else {
            self.y(0.0_f64.clamp(self.low, self.high))
        }
    }

    /// The width of the place of one bar.
    fn slot(&self) -> f32 {
        self.area.width / self.count as f32
    }

    /// The horizontal center of the value at `index`.
    fn x(&self, index: usize) -> f32 {
        let offset = if self.bars {
            (index as f32 + 0.5) * self.slot()
        } else if self.count == 1 {
            self.area.width / 2.0
        } else {
            index as f32 * self.area.width / (self.count - 1) as f32
        };

        if self.rtl {
            self.area.x + self.area.width - offset
        } else {
            self.area.x + offset
        }
    }

    /// The bar of `value` at `index`.
    fn bar(&self, index: usize, value: f64) -> Rectangle {
        let slot = self.slot();
        let width = (slot - (slot * 0.25).min(2.0)).max(1.0);
        let (top, bottom) = if self.is_flat() {
            (self.area.y, self.bottom())
        } else {
            let (y, baseline) = (self.y(value), self.baseline());

            (y.min(baseline), y.max(baseline))
        };

        Rectangle {
            x: self.x(index) - width / 2.0,
            y: top,
            width,
            height: (bottom - top).max(1.0),
        }
    }
}

/// A path through `points`, closed when `close`.
fn polyline(points: impl IntoIterator<Item = Point>, close: bool) -> Path {
    Path::new(|path| {
        for (index, point) in points.into_iter().enumerate() {
            if index == 0 {
                path.move_to(point);
            } else {
                path.line_to(point);
            }
        }

        if close {
            path.close();
        }
    })
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Sparkline
where
    Renderer: geometry::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Fixed(self.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(
            self.width,
            Length::Fixed(self.height),
            Size::new(DEFAULT_WIDTH, self.height),
        );
        let width = if size.width.is_finite() {
            size.width
        } else {
            DEFAULT_WIDTH
        };

        layout::Node::new(Size::new(width, size.height))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();

        if !bounds.intersects(viewport) {
            return;
        }

        let Some(stats) = SparklineStats::of(&self.values) else {
            return;
        };
        let Some(scale) = self.scale(&stats, bounds.size()) else {
            return;
        };

        let color = self.color_in(theme);
        let baseline = scale.baseline();
        let finite = || {
            self.values
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, value)| value.is_finite())
        };
        let mut frame = Frame::new(renderer, bounds.size());

        if scale.bars {
            for (index, value) in finite() {
                let bar = scale.bar(index, value);

                frame.fill_rectangle(bar.position(), bar.size(), color);
            }
        } else if stats.count == 1 {
            let center = Point::new(scale.x(stats.last_index), scale.y(stats.last));

            frame.fill(&Path::circle(center, self.stroke_width), color);
        } else {
            let points: Vec<Point> = finite()
                .map(|(index, value)| Point::new(scale.x(index), scale.y(value)))
                .collect();

            if self.kind == SparklineType::Area
                && let (Some(first), Some(last)) = (points.first(), points.last())
            {
                let floor = [Point::new(last.x, baseline), Point::new(first.x, baseline)];
                let area = polyline(points.iter().copied().chain(floor), true);

                frame.fill(&area, color.scale_alpha(AREA_OPACITY));
            }

            frame.stroke(
                &polyline(points, false),
                Stroke::default()
                    .with_color(color)
                    .with_width(self.stroke_width)
                    .with_line_cap(LineCap::Round)
                    .with_line_join(LineJoin::Round),
            );
        }

        let markers = [
            (self.show_min, stats.min_index, stats.min),
            (self.show_max, stats.max_index, stats.max),
            (self.show_last, stats.last_index, stats.last),
        ];

        for (_, index, value) in markers.into_iter().filter(|(show, ..)| *show) {
            let y = scale.y(value);
            let y = if scale.bars { y.min(baseline) } else { y };
            let center = Point::new(scale.x(index), y);
            let radius = self.marker_radius();

            frame.fill(
                &Path::circle(center, radius + MARKER_RING),
                theme.roles().surface,
            );
            frame.fill(&Path::circle(center, radius), color);
        }

        draw_frame(renderer, frame, bounds.position());
    }
}

impl<'a, Message, Renderer> From<Sparkline> for Element<'a, Message, Theme, Renderer>
where
    Renderer: geometry::Renderer + 'a,
{
    fn from(sparkline: Sparkline) -> Self {
        Element::new(sparkline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Size = Size::new(102.0, 32.0);

    fn scale(chart: &Sparkline) -> Scale {
        let stats = SparklineStats::of(&chart.values).expect("finite values");

        chart.scale(&stats, SIZE).expect("room")
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn a_line_spans_the_box_inside_its_stroke() {
        let scale = scale(&sparkline([2.0, 6.0, 4.0]));

        assert!(close(scale.x(0), 1.0) && close(scale.x(2), 101.0));
        assert!(close(scale.y(2.0), 31.0) && close(scale.y(6.0), 1.0));
        assert!(close(scale.y(4.0), 16.0));
        assert!(close(scale.baseline(), 31.0), "zero is below the range");
    }

    #[test]
    fn the_first_value_is_at_the_right_in_right_to_left_text() {
        let chart = sparkline([1.0, 2.0]).direction(ReadingDirection::RightToLeft);

        assert!(close(scale(&chart).x(0), 101.0));
    }

    #[test]
    fn bars_start_from_zero_and_grow_to_both_sides() {
        let scale = scale(&sparkline([4.0, -4.0]).kind(SparklineType::Bars));
        let (up, down) = (scale.bar(0, 4.0), scale.bar(1, -4.0));

        assert!(close(up.y + up.height, 16.0) && close(down.y, 16.0));
        assert!(close(up.height, 15.0) && close(down.height, 15.0));
    }

    #[test]
    fn equal_values_are_flat_and_one_out_of_the_range_stays_at_the_edge() {
        assert!(close(scale(&sparkline([5.0, 5.0])).y(5.0), 16.0));

        let chart = sparkline([0.0, 50.0]).min(f64::NAN).max(10.0);
        assert!(close(scale(&chart).y(50.0), 1.0));
    }

    #[test]
    fn the_largest_numbers_have_a_place() {
        let scale = scale(&sparkline([f64::MIN, 0.0, f64::MAX]));

        assert!(close(scale.y(0.0), 16.0));
    }

    #[test]
    fn a_box_without_room_draws_nothing() {
        let chart = sparkline([1.0, 2.0]);
        let stats = SparklineStats::of(&chart.values).expect("finite values");

        assert!(chart.scale(&stats, Size::new(1.0, 1.0)).is_none());
    }
}
