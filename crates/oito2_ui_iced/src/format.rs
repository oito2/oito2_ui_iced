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

//! Locale-aware formatting of numbers, byte sizes, compact numbers and
//! relative times, and reading of typed numbers.

use std::time::SystemTime;

use crate::collections::is_space;
use crate::l10n::{Locale, Localizations, TimeUnit};
use crate::widget::number_entry::MAX_DECIMALS;

/// The units of [`Format::bytes`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ByteUnits {
    /// Powers of 1000: B, kB, MB, GB, TB, PB.
    #[default]
    Si,
    /// Powers of 1024: B, KiB, MiB, GiB, TiB, PiB.
    Iec,
}

/// The number conventions of a locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumberLocale {
    English,
    Portuguese,
}

impl NumberLocale {
    /// The digit group separator.
    fn group(self) -> char {
        match self {
            Self::English => ',',
            Self::Portuguese => '.',
        }
    }

    /// The decimal separator.
    fn decimal(self) -> char {
        match self {
            Self::English => '.',
            Self::Portuguese => ',',
        }
    }
}

const SI_UNITS: [&str; 6] = ["B", "kB", "MB", "GB", "TB", "PB"];
const IEC_UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];

/// Locale-aware formatting of numbers, byte sizes, compact numbers and
/// relative times, such as "1,234.50", "1.5 MB", "1.23K" and "3 minutes ago".
///
/// Numbers follow the locale (English or Brazilian Portuguese); relative
/// times use the [`Localizations`] of the same locale.
#[derive(Debug, Clone, Copy)]
pub struct Format {
    locale: NumberLocale,
    strings: Localizations,
}

impl Default for Format {
    fn default() -> Self {
        Self::new("en")
    }
}

impl Format {
    /// Creates a formatter for a language tag such as `en`, `pt-BR` or
    /// `pt_BR`; unknown locales fall back to English.
    #[must_use]
    pub fn new(tag: &str) -> Self {
        let strings = Localizations::for_locale(tag);
        let locale = if strings.locale() == Locale::PtBr {
            NumberLocale::Portuguese
        } else {
            NumberLocale::English
        };

        Self { locale, strings }
    }

    /// The strings used for relative times.
    #[must_use]
    pub fn strings(&self) -> &Localizations {
        &self.strings
    }

    /// Formats `value`, a finite number, with at most `max_fraction_digits`
    /// decimals, rounded half away from zero, without trailing zeros and
    /// with the locale separators.
    pub(crate) fn decimal(&self, value: f64, max_fraction_digits: usize) -> String {
        let text = rounded_text(value.abs(), max_fraction_digits);
        let (integer, fraction) = text.split_once('.').unwrap_or((&text, ""));

        self.grouped(
            value < 0.0 && !is_zero(&text),
            integer,
            fraction.trim_end_matches('0'),
        )
    }

    /// Joins the digits of a number with the locale separators: the integer
    /// digits in groups of three, then the fraction digits, if any.
    fn grouped(&self, negative: bool, integer: &str, fraction: &str) -> String {
        let mut out = String::new();

        if negative {
            out.push('-');
        }

        let digits = integer.len();

        for (index, digit) in integer.chars().enumerate() {
            if index > 0 && (digits - index).is_multiple_of(3) {
                out.push(self.locale.group());
            }

            out.push(digit);
        }

        if !fraction.is_empty() {
            out.push(self.locale.decimal());
            out.push_str(fraction);
        }

        out
    }

    /// Formats `value` with exactly `decimals` decimal places (at most
    /// [`MAX_DECIMALS`]), rounded half away from zero on its exact value, so
    /// `1.115` with 2 decimals reads "1.11", the thousands grouped and the locale separators, such as `1234.5` with 2 decimals as
    /// "1,234.50" (or "1.234,50" in Portuguese).
    #[must_use]
    pub fn number(&self, value: f64, decimals: usize) -> String {
        if let Some(text) = not_finite(value) {
            return text.to_owned();
        }

        let text = rounded_text(value.abs(), decimals.min(MAX_DECIMALS));
        let (integer, fraction) = text.split_once('.').unwrap_or((&text, ""));

        self.grouped(value < 0.0 && !is_zero(&text), integer, fraction)
    }

    /// Reads the number in `text`, written with the locale separators, or
    /// `None` when it is not a number.
    ///
    /// Group separators and white space are ignored, a leading `+`, `-` or
    /// minus sign (U+2212) is read, and exponents are not. A number too
    /// large for an `f64` gives `None`.
    #[must_use]
    pub fn parse_number(&self, text: &str) -> Option<f64> {
        let mut plain = String::new();

        for c in text.trim_matches(is_space).chars() {
            match c {
                c if c == self.locale.group() || is_space(c) => {}
                c if c == self.locale.decimal() => plain.push('.'),
                '\u{2212}' => plain.push('-'),
                c => plain.push(c),
            }
        }

        let digits = plain.trim_start_matches(['-', '+']);
        let well_formed = plain.len() - digits.len() <= 1
            && digits.chars().any(|c| c.is_ascii_digit())
            && digits.chars().all(|c| c.is_ascii_digit() || c == '.');

        if well_formed {
            plain.parse().ok().filter(|value: &f64| value.is_finite())
        } else {
            None
        }
    }

    /// Whether `text` holds only digits, the locale separators, signs and
    /// white space, the characters a number can be typed with.
    #[cfg(feature = "svg")]
    pub(crate) fn accepts_number(&self, text: &str) -> bool {
        text.chars().all(|c| {
            c.is_ascii_digit()
                || c == self.locale.group()
                || c == self.locale.decimal()
                || matches!(c, '-' | '+' | '\u{2212}')
                || c.is_whitespace()
        })
    }

    /// Formats a byte count in `units`, such as `1536` as "1.5 kB" (or
    /// "1,5 kB" in Portuguese), with at most `fraction_digits` decimals.
    ///
    /// Picks the largest unit, up to petabytes, that keeps the value at
    /// least 1; counts below one kilobyte keep no decimals. The decimals are
    /// rounded apart from the integer part, so 1150 bytes read "1.1 kB".
    /// Negative counts keep their sign.
    #[must_use]
    pub fn bytes(&self, bytes: i64, units: ByteUnits, fraction_digits: usize) -> String {
        let (base, names) = match units {
            ByteUnits::Si => (1000.0, &SI_UNITS),
            ByteUnits::Iec => (1024.0, &IEC_UNITS),
        };
        let sign = if bytes < 0 { "-" } else { "" };
        let mut value = bytes.unsigned_abs() as f64;
        let mut unit = 0;

        while value >= base && unit < names.len() - 1 {
            value /= base;
            unit += 1;
        }

        // Moves to the next unit when rounding would show the base itself.
        let digits = fraction_digits.min(MAX_DECIMALS);
        let factor = 10f64.powi(i32::try_from(digits).unwrap_or(0));

        if unit > 0 && unit < names.len() - 1 && (value * factor).round() / factor >= base {
            value /= base;
            unit += 1;
        }

        let factor = if unit == 0 { 1.0 } else { factor };
        let mut integer = value.floor();
        let mut fraction = ((value - integer) * factor).round();

        if fraction >= factor {
            integer += 1.0;
            fraction = 0.0;
        }

        let fraction = if fraction == 0.0 {
            String::new()
        } else {
            format!("{fraction:0digits$.0}")
        };
        let number = self.grouped(
            false,
            &format!("{integer:.0}"),
            fraction.trim_end_matches('0'),
        );

        format!("{sign}{number} {}", names[unit])
    }

    /// Formats `value` in compact form with three significant digits, such
    /// as `1234` as "1.23K" (or "1,23 mil" in Portuguese).
    ///
    /// The digits of the integer part are never removed or grouped. A value
    /// that is not finite reads `NaN`, `∞` or `-∞`.
    #[must_use]
    pub fn compact_number(&self, value: f64) -> String {
        const SUFFIXES_EN: [&str; 5] = ["", "K", "M", "B", "T"];
        const SUFFIXES_PT: [&str; 5] = ["", "\u{a0}mil", "\u{a0}mi", "\u{a0}bi", "\u{a0}tri"];

        if let Some(text) = not_finite(value) {
            return text.to_owned();
        }

        let suffixes = match self.locale {
            NumberLocale::English => &SUFFIXES_EN,
            NumberLocale::Portuguese => &SUFFIXES_PT,
        };
        let magnitude = value.abs();
        let mut rounded = parsed(&significant(magnitude));
        let mut divisor = 1.0;
        let mut suffix = "";
        let mut scale = 1.0;

        // Rounding to three digits can reach the next scale.
        for name in &suffixes[1..] {
            scale *= 1000.0;

            if rounded < scale {
                break;
            }

            divisor = scale;
            suffix = name;
            rounded = parsed(&significant(rounded / scale)) * scale;
        }

        let text = significant(magnitude / divisor);
        let text = match text.split_once('.') {
            Some((integer, fraction)) => match fraction.trim_end_matches('0') {
                "" => integer.to_owned(),
                fraction => format!("{integer}{}{fraction}", self.locale.decimal()),
            },
            None => text,
        };
        let sign = if value < 0.0 { "-" } else { "" };

        format!("{sign}{text}{suffix}")
    }

    /// Describes `time` relative to `now`, such as "3 minutes ago" or
    /// "in 2 days".
    ///
    /// See [`Format::relative_seconds`] for the rounding rules.
    #[must_use]
    pub fn relative_time(&self, time: SystemTime, now: SystemTime) -> String {
        let offset = match time.duration_since(now) {
            Ok(ahead) => i64::try_from(ahead.as_secs()).unwrap_or(i64::MAX),
            Err(behind) => -i64::try_from(behind.duration().as_secs()).unwrap_or(i64::MAX),
        };

        self.relative_seconds(offset)
    }

    /// Describes a time `offset_seconds` away from now, negative for the
    /// past and positive for the future.
    ///
    /// Offsets within 45 seconds read as the "just now" string. Larger
    /// offsets are rounded to minutes below 45 minutes, hours below 22
    /// hours, days below six and a half days, weeks below 30 days, months
    /// (of 30 days) below 365 days and years beyond.
    #[must_use]
    pub fn relative_seconds(&self, offset_seconds: i64) -> String {
        const DAY: i64 = 86_400;

        let future = offset_seconds >= 0;
        let seconds = offset_seconds.unsigned_abs().min(i64::MAX as u64) as i64;

        if seconds < 45 {
            return self.strings.just_now().to_string();
        }

        let round = |divisor: i64| (seconds as f64 / divisor as f64).round() as i64;
        let (count, unit) = if seconds < 45 * 60 {
            (round(60).max(1), TimeUnit::Minute)
        } else if seconds < 22 * 3600 {
            (round(3600), TimeUnit::Hour)
        } else if seconds < 13 * 43_200 {
            (round(DAY), TimeUnit::Day)
        } else if seconds < 30 * DAY {
            (round(7 * DAY), TimeUnit::Week)
        } else if seconds < 365 * DAY {
            (round(30 * DAY).max(1), TimeUnit::Month)
        } else {
            (round(365 * DAY), TimeUnit::Year)
        };

        if future {
            self.strings.time_from_now(count, unit)
        } else {
            self.strings.time_ago(count, unit)
        }
    }
}

/// Rounds `value` half away from zero to `decimals` places, on its exact
/// decimal expansion; a value that is not finite stays as it is.
#[cfg(feature = "svg")]
pub(crate) fn round(value: f64, decimals: usize) -> f64 {
    if !value.is_finite() {
        return value;
    }

    let rounded = parsed(&rounded_text(value.abs(), decimals.min(MAX_DECIMALS)));

    if value < 0.0 && rounded != 0.0 {
        -rounded
    } else {
        rounded
    }
}

/// Writes `magnitude`, a finite number from 0 up, with exactly `decimals`
/// decimal places and a `.`, rounded half away from zero on its exact
/// decimal expansion.
fn rounded_text(magnitude: f64, decimals: usize) -> String {
    // The formatting of the standard library is exact but rounds a half to
    // the even digit. The value is a half exactly when it needs one binary
    // place more than the decimals, and the next number above it then rounds
    // away from zero.
    let places = i32::try_from(decimals).unwrap_or(i32::MAX - 1);
    let half = (magnitude * 2f64.powi(places + 1)).fract() == 0.0
        && (magnitude * 2f64.powi(places)).fract() != 0.0;
    let magnitude = if half { magnitude.next_up() } else { magnitude };

    format!("{magnitude:.decimals$}")
}

/// Writes `magnitude`, a finite number from 0 up, rounded to three
/// significant digits, keeping every digit of the integer part.
fn significant(magnitude: f64) -> String {
    let text = format!("{magnitude:e}");
    let exponent: i32 = text
        .split_once('e')
        .and_then(|(_, exponent)| exponent.parse().ok())
        .unwrap_or(0);

    rounded_text(magnitude, usize::try_from(2 - exponent).unwrap_or(0))
}

/// Reads a number written by [`rounded_text`].
fn parsed(text: &str) -> f64 {
    text.parse().unwrap_or(0.0)
}

/// Whether the number written as `text` is zero.
fn is_zero(text: &str) -> bool {
    text.chars().all(|c| matches!(c, '0' | '.'))
}

/// The text of a value that is not finite.
fn not_finite(value: f64) -> Option<&'static str> {
    if value.is_nan() {
        Some("NaN")
    } else if value == f64::INFINITY {
        Some("∞")
    } else if value == f64::NEG_INFINITY {
        Some("-∞")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en() -> Format {
        Format::new("en")
    }

    fn pt() -> Format {
        Format::new("pt_BR")
    }

    #[test]
    fn numbers_keep_the_decimals_and_the_locale_separators() {
        assert_eq!(en().number(12.0, 0), "12");
        assert_eq!(en().number(7.26, 1), "7.3");
        assert_eq!(en().number(10.0, 1), "10.0");
        assert_eq!(en().number(1234.5, 2), "1,234.50");
        assert_eq!(pt().number(1234.5, 2), "1.234,50");
        assert_eq!(en().number(-1_234_567.0, 0), "-1,234,567");
        assert_eq!(en().number(-0.01, 0), "0");
    }

    #[test]
    fn numbers_round_half_away_from_zero_on_the_exact_value() {
        assert_eq!(en().number(0.125, 2), "0.13");
        assert_eq!(en().number(-0.125, 2), "-0.13");
        assert_eq!(en().number(2.5, 0), "3");
        assert_eq!(en().number(1.115, 2), "1.11");
        assert_eq!(en().number(0.5, 0), "1");
        assert_eq!(en().number(f64::INFINITY, 2), "∞");
    }

    #[cfg(feature = "svg")]
    #[test]
    fn rounded_values_match_the_text_of_a_field() {
        assert!((round(1.115, 2) - 1.11).abs() < f64::EPSILON);
        assert!((round(-0.125, 2) + 0.13).abs() < f64::EPSILON);
        assert!(round(-0.001, 2).is_sign_positive());
        assert!(round(f64::NEG_INFINITY, 2).is_infinite());
    }

    #[test]
    fn parses_the_locale_format_and_rejects_the_rest() {
        assert_eq!(en().parse_number("7.26"), Some(7.26));
        assert_eq!(en().parse_number(" 1,234 "), Some(1234.0));
        assert_eq!(pt().parse_number("1.234,5"), Some(1234.5));
        assert_eq!(en().parse_number("\u{2212}3"), Some(-3.0));
        assert_eq!(en().parse_number("+4"), Some(4.0));

        for text in ["..", "", "-", "--3", "1e5", "inf"] {
            assert_eq!(en().parse_number(text), None, "{text:?}");
        }
    }

    #[cfg(feature = "svg")]
    #[test]
    fn accepts_only_number_characters() {
        assert!(en().accepts_number("-1,234.5"));
        assert!(en().accepts_number("1\u{a0}234"));
        assert!(!en().accepts_number("12a"));
    }

    #[test]
    fn a_number_too_large_is_no_number() {
        assert_eq!(en().parse_number(&"9".repeat(400)), None);
    }
}
