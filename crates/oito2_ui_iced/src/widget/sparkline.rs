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

//! Sparklines: the statistics of a series of numbers and its summary in
//! words.

use crate::format::Format;
use crate::l10n::Localizations;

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
