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

//! Usage bars: the fraction of a quota in use and the tone it gives.

/// The fraction from which a bar takes the warning tone, by default.
pub const DEFAULT_WARNING_AT: f64 = 0.7;

/// The fraction from which a bar takes the danger tone, by default.
pub const DEFAULT_DANGER_AT: f64 = 0.9;

/// The tone of a usage bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UsageTone {
    /// Plenty of the quota is left.
    #[default]
    Neutral,
    /// The quota is running out.
    Warning,
    /// The quota is nearly or fully used.
    Danger,
}

/// The fraction of `total` that `value` uses: negative for a negative value,
/// above 1 over the quota, and 0 when `total` is not positive.
#[must_use]
pub fn fraction(value: f64, total: f64) -> f64 {
    if total <= 0.0 { 0.0 } else { value / total }
}

/// The part of the bar that is filled for a `fraction`, from 0 to 1.
#[must_use]
pub fn fill(fraction: f64) -> f64 {
    if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The tone of a bar at `fraction`: danger from `danger_at` or over the
/// quota, warning from `warning_at`.
#[must_use]
pub fn tone(fraction: f64, warning_at: f64, danger_at: f64) -> UsageTone {
    if fraction > 1.0 || fraction >= danger_at {
        UsageTone::Danger
    } else if fraction >= warning_at {
        UsageTone::Warning
    } else {
        UsageTone::Neutral
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fill_stays_inside_the_bar() {
        for (fraction, filled) in [(-0.5, 0.0), (0.25, 0.25), (1.5, 1.0), (f64::NAN, 0.0)] {
            assert!((fill(fraction) - filled).abs() < f64::EPSILON);
        }
    }
}
