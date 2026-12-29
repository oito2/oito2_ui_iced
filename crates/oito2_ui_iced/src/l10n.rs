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

//! Localized strings in English and Brazilian Portuguese.

use std::ops::Deref;

pub use oito2_ui::{AccentColor, Locale, Month, Strings, TimeUnit, Weekday};

use crate::date::{Date, Time};

/// Localized texts of the OITO2 widgets in English or Brazilian Portuguese.
///
/// The texts are the methods of [`Strings`], reached through `Deref` (for
/// example `localizations.close_window()`). This type adds the date and time
/// formats of the locale. English is the fallback of
/// [`Localizations::for_locale`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Localizations {
    strings: Strings,
}

impl Default for Localizations {
    fn default() -> Self {
        Self::en()
    }
}

impl From<Locale> for Localizations {
    fn from(locale: Locale) -> Self {
        Self {
            strings: Strings::new(locale),
        }
    }
}

impl Deref for Localizations {
    type Target = Strings;

    fn deref(&self) -> &Strings {
        &self.strings
    }
}

impl Localizations {
    /// Returns the English texts.
    #[must_use]
    pub fn en() -> Self {
        Locale::En.into()
    }

    /// Returns the Brazilian Portuguese texts.
    #[must_use]
    pub fn pt_br() -> Self {
        Locale::PtBr.into()
    }

    /// Returns the texts for a language tag such as `pt-BR`, `pt_BR` or
    /// `pt`: Portuguese for any `pt` language, English otherwise.
    #[must_use]
    pub fn for_locale(tag: &str) -> Self {
        Locale::resolve(tag).into()
    }
}

/// The first day of a calendar week for a language tag such as `en-GB` or
/// `pt_BR`, from 0 (Sunday) to 6 (Saturday).
///
/// The region of the tag decides, or the main region of its language when it
/// names none. A week starts on Monday everywhere else.
#[must_use]
pub fn first_day_of_week(tag: &str) -> u32 {
    let mut parts = tag.split(['-', '_']);
    let language = parts.next().unwrap_or_default().to_ascii_lowercase();
    let mut script = None;
    let mut region = None;

    for part in parts {
        match part.len() {
            4 if script.is_none() && part.bytes().all(|b| b.is_ascii_alphabetic()) => {
                script = Some(part.to_ascii_lowercase());
            }
            2 if part.bytes().all(|b| b.is_ascii_alphabetic()) => {
                region = Some(part.to_ascii_uppercase());
                break;
            }
            _ => break,
        }
    }

    if let Some(region) = region {
        return match region.as_str() {
            "AG" | "AS" | "BD" | "BR" | "BS" | "BT" | "BW" | "BZ" | "CA" | "CO" | "DM" | "DO"
            | "ET" | "GT" | "GU" | "HK" | "HN" | "ID" | "IL" | "IN" | "IS" | "JM" | "JP" | "KE"
            | "KH" | "KR" | "LA" | "MH" | "MM" | "MO" | "MT" | "MX" | "MZ" | "NI" | "NP" | "PA"
            | "PE" | "PH" | "PK" | "PR" | "PT" | "PY" | "SA" | "SG" | "SV" | "TH" | "TT" | "TW"
            | "UM" | "US" | "VE" | "VI" | "WS" | "YE" | "ZA" | "ZW" => 0,
            "MV" => 5,
            "AF" | "BH" | "DJ" | "DZ" | "EG" | "IQ" | "IR" | "JO" | "KW" | "LY" | "OM" | "QA"
            | "SD" | "SY" => 6,
            _ => 1,
        };
    }

    match (language.as_str(), script.as_deref()) {
        ("zh", Some("hant" | "hanb" | "bopo")) | ("tg", Some("arab")) => 0,
        ("yue", Some("hans")) | ("en", Some("shaw")) => 1,
        ("az" | "ku" | "uz", Some("arab")) => 6,
        (
            "aa" | "af" | "am" | "as" | "bal" | "bho" | "bn" | "brx" | "ceb" | "ch" | "chr" | "cr"
            | "dav" | "doi" | "dz" | "ebu" | "en" | "fil" | "gez" | "gn" | "gu" | "guz" | "haw"
            | "he" | "hi" | "hnj" | "id" | "ik" | "in" | "is" | "iu" | "iw" | "ja" | "jv" | "jw"
            | "kam" | "ki" | "kln" | "km" | "kn" | "ko" | "kok" | "ks" | "lah" | "lkt" | "lo"
            | "luo" | "luy" | "mai" | "mas" | "mer" | "mh" | "mic" | "ml" | "mni" | "moh" | "mr"
            | "mt" | "my" | "nd" | "ne" | "nr" | "nso" | "nv" | "oj" | "om" | "or" | "pa" | "pt"
            | "qu" | "quc" | "raj" | "sa" | "saq" | "sat" | "sd" | "sid" | "sm" | "sn" | "ss"
            | "st" | "su" | "ta" | "te" | "th" | "ti" | "tl" | "tn" | "trv" | "ts" | "ur" | "ve"
            | "wal" | "xh" | "yue" | "zu",
            _,
        ) => 0,
        ("dv", _) => 5,
        ("ae" | "ar" | "ckb" | "fa" | "lrc" | "mzn" | "ps" | "syr", _) => 6,
        _ => 1,
    }
}

/// Calendar data and date and time formats of the date and time widgets.
impl Localizations {
    /// The first day of a calendar week, from 0 (Sunday) to 6 (Saturday).
    #[must_use]
    pub fn first_day_of_week(&self) -> u32 {
        first_day_of_week(self.locale().tag())
    }

    /// The month and year of `date`, as a calendar heading: "November 2026"
    /// or "novembro de 2026".
    #[must_use]
    pub fn month_year(&self, date: Date) -> String {
        self.strings
            .month_year(&self.month_of(date), i64::from(date.year()))
    }

    /// `date` in full: "Monday, November 9, 2026" or "segunda-feira, 9 de
    /// novembro de 2026".
    #[must_use]
    pub fn full_date(&self, date: Date) -> String {
        let weekday = Weekday::ALL[date.weekday() as usize % 7];

        self.strings.full_date(
            &self.weekday_name(weekday),
            i64::from(date.day()),
            &self.month_of(date),
            i64::from(date.year()),
        )
    }

    /// The name of the month of `date`.
    fn month_of(&self, date: Date) -> String {
        self.month_name(Month::ALL[(date.month() as usize + 11) % 12])
    }

    /// `date` in the compact numeric format: `mm/dd/yyyy` in English,
    /// `dd/mm/yyyy` in Portuguese.
    #[must_use]
    pub fn compact_date(&self, date: Date) -> String {
        let (year, month, day) = (date.year(), date.month(), date.day());

        match self.locale() {
            Locale::En => format!("{month:02}/{day:02}/{year:04}"),
            Locale::PtBr => format!("{day:02}/{month:02}/{year:04}"),
        }
    }

    /// Parses a date in the compact numeric format of
    /// [`compact_date`](Self::compact_date): three groups of digits split by
    /// `/`, in the language's order, without surrounding spaces. Returns
    /// `None` for any other text, a day that does not exist or a year
    /// outside [`Date::MIN`]..=[`Date::MAX`].
    #[must_use]
    pub fn parse_compact_date(&self, text: &str) -> Option<Date> {
        let (year, month, day) = self.compact_parts(text)?;

        Date::new(year, month, day)
    }

    /// Parses a date as a date entry does: the compact numeric format of
    /// [`parse_compact_date`](Self::parse_compact_date), ignoring
    /// surrounding spaces.
    ///
    /// A year written with one or two digits is taken as the year with
    /// those last digits that falls from 80 years before to 19 years after
    /// the year of `reference`, so `26` reads as 2026 in 2026 and `99` as
    /// 1999. A year written with three or more digits is used as written.
    /// Returns `None` when the text does not parse.
    #[must_use]
    pub fn parse_date(&self, text: &str, reference: Date) -> Option<Date> {
        let text = text.trim();
        let (year, month, day) = self.compact_parts(text)?;

        if year >= 100 || has_long_number(text) {
            return Date::new(year, month, day);
        }

        let reference = reference.year();
        let mut year = reference - reference % 100 + year;

        if year > reference + 19 {
            year -= 100;
        } else if year < reference - 80 {
            year += 100;
        }

        Date::new(year, month, day)
    }

    /// The year, month and day of a date in the compact numeric format,
    /// checked against the calendar with the year as written (year 0
    /// included), or `None` when the text does not parse.
    fn compact_parts(&self, text: &str) -> Option<(i32, u32, u32)> {
        let mut parts = text.split('/');
        let (first, second, year) = (parts.next()?, parts.next()?, parts.next()?);

        if parts.next().is_some() {
            return None;
        }

        let number = |part: &str| -> Option<u32> {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            part.parse().ok()
        };
        let (first, second, year) = (number(first)?, number(second)?, number(year)?);
        let (month, day) = match self.locale() {
            Locale::En => (first, second),
            Locale::PtBr => (second, first),
        };
        let year = i32::try_from(year).ok()?;

        // Year 0 is a leap year; any other year shares its leap rule with
        // the dates `Date` supports.
        let leap_year = if year == 0 { 2000 } else { year };
        let valid = (1..=12).contains(&month)
            && day >= 1
            && Date::new(leap_year.min(9999), month, 1)
                .is_some_and(|first| day <= first.days_in_month());

        valid.then_some((year, month, day))
    }

    /// `time` as text: `h:mm AM` in English unless `use_24_hour` is set,
    /// `HH:mm` otherwise and always in Portuguese.
    #[must_use]
    pub fn time_of_day(&self, time: Time, use_24_hour: bool) -> String {
        let (hour, minute) = (time.hour(), time.minute());

        if use_24_hour || self.locale() == Locale::PtBr {
            return format!("{hour:02}:{minute:02}");
        }

        let marker = if hour < 12 {
            self.time_am()
        } else {
            self.time_pm()
        };
        let hour = match hour % 12 {
            0 => 12,
            h => h,
        };

        format!("{hour}:{minute:02} {marker}")
    }

    /// Parses a time typed in a time entry: an hour of one or two digits, a
    /// separator (`:`, `.`, `h` or `H`), two minute digits and an optional
    /// AM or PM marker before or after (the locale's markers, or `a`, `am`,
    /// `p`, `pm`, in any case, with or without spaces and dots). Without a
    /// marker the hour is 0 to 23; with one it is 1 to 12. Returns `None`
    /// for any other text, and for one longer than 32 characters.
    #[must_use]
    pub fn parse_time(&self, text: &str) -> Option<Time> {
        if text.chars().nth(MAX_TIME_LENGTH).is_some() {
            return None;
        }

        let digits_at = text.find(|c: char| c.is_ascii_digit())?;
        let (prefix, rest) = text.split_at(digits_at);

        let hour_len = rest.bytes().take_while(u8::is_ascii_digit).count();
        if hour_len > 2 {
            return None;
        }
        let hour: u32 = rest[..hour_len].parse().ok()?;

        let rest = rest[hour_len..].trim_start();
        let rest = rest.strip_prefix([':', '.', 'h', 'H'])?.trim_start();

        let minute_digits = rest.get(..2)?;
        if !minute_digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let minute: u32 = minute_digits.parse().ok()?;

        let (prefix, suffix) = (marker(prefix), marker(&rest[2..]));
        if minute > 59 || (!prefix.is_empty() && !suffix.is_empty()) {
            return None;
        }

        let written = if suffix.is_empty() { prefix } else { suffix };
        if written.is_empty() {
            return Time::new(hour, minute);
        }

        let is_am = ["a", "am"].contains(&&*written) || written == marker(self.time_am());
        let is_pm = ["p", "pm"].contains(&&*written) || written == marker(self.time_pm());

        if !is_am && !is_pm || !(1..=12).contains(&hour) {
            return None;
        }

        Time::new(hour % 12 + if is_pm { 12 } else { 0 }, minute)
    }
}

/// The most characters a typed time has.
const MAX_TIME_LENGTH: usize = 32;

/// An AM or PM marker in lower case, without its white space and dots.
fn marker(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && *c != '.')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether `text` holds a run of three or more ASCII digits.
fn has_long_number(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_digit())
        .any(|run| run.len() >= 3)
}
