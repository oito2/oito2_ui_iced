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

//! Password strength: how hard a password is to guess, from 0 to 4, with
//! hints to make it stronger.

use std::collections::HashSet;
use std::sync::LazyLock;

use oito2_ui::password_lists::{COMMON_PASSWORDS, COMMON_WORDS};

use crate::l10n::Localizations;
use crate::text::{is_letter_or_number, simple_lowercase};

/// How many characters of a password are estimated; the ones after them add
/// nothing to its level.
pub const MAX_ESTIMATED_LENGTH: usize = 128;

/// The most digits and symbols around a common password or word that still
/// counts as that password or word.
const MAX_AFFIX: usize = 6;

/// The longest part of a password looked up in the word lists.
const MAX_WORD_LENGTH: usize = 24;

/// The keyboard rows a run of neighboring keys follows.
const KEYBOARD_ROWS: [&str; 5] = [
    "qwertyuiop",
    "asdfghjkl",
    "zxcvbnm",
    "1234567890",
    "qazwsxedcrfvtgbyhnujmikolp",
];

static PASSWORDS: LazyLock<HashSet<&str>> =
    LazyLock::new(|| COMMON_PASSWORDS.iter().copied().collect());
static WORDS: LazyLock<HashSet<&str>> = LazyLock::new(|| COMMON_WORDS.iter().copied().collect());

/// A way to make a password stronger, in the order they are listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PasswordHint {
    /// The password is, or holds, a very common password.
    AvoidCommon,
    /// It holds data of the user, such as a name.
    AvoidPersonalInfo,
    /// It holds a common word.
    AvoidWords,
    /// It holds a date or a year.
    AvoidDates,
    /// It holds a sequence, such as `abcd` or `qwerty`.
    AvoidSequences,
    /// It holds repeated characters or groups.
    AvoidRepeats,
    /// It has fewer than 12 characters.
    AddLength,
    /// It uses fewer than three kinds of characters.
    MixCharacters,
}

impl PasswordHint {
    /// The text of the hint.
    #[must_use]
    pub fn label(self, l10n: &Localizations) -> &'static str {
        match self {
            Self::AvoidCommon => l10n.password_avoid_common(),
            Self::AvoidPersonalInfo => l10n.password_avoid_personal_info(),
            Self::AvoidWords => l10n.password_avoid_words(),
            Self::AvoidDates => l10n.password_avoid_dates(),
            Self::AvoidSequences => l10n.password_avoid_sequences(),
            Self::AvoidRepeats => l10n.password_avoid_repeats(),
            Self::AddLength => l10n.password_add_length(),
            Self::MixCharacters => l10n.password_mix_characters(),
        }
    }
}

/// The strength of a password.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PasswordStrength {
    /// The level: 0 very weak, 1 weak, 2 fair, 3 good and 4 strong.
    pub level: u8,
    /// How to make the password stronger, without repetitions; empty for a
    /// strong password.
    pub hints: Vec<PasswordHint>,
}

impl PasswordStrength {
    /// Estimates the strength of `password`.
    ///
    /// `user_inputs` are data of the user that a password should not hold,
    /// such as the name and the email address; they are split into words.
    #[must_use]
    pub fn estimate(password: &str, user_inputs: &[&str]) -> Self {
        let all: Vec<char> = password.chars().collect();

        if all.is_empty() {
            return Self::default();
        }

        let chars = &all[..all.len().min(MAX_ESTIMATED_LENGTH)];
        let lower: Vec<char> = chars.iter().copied().map(simple_lowercase).collect();
        let plain: Vec<char> = lower
            .iter()
            .map(|c| if c.len_utf16() == 1 { *c } else { '\u{FFFD}' })
            .collect();
        let readings = readings(&lower);
        let core = core(&readings);
        let per_char = f64::from(alphabet_size(chars)).log2();

        let mut matches = words(chars, &lower, &readings, user_inputs);
        matches.extend(dates(&plain));
        matches.extend(runs(&lower));
        matches.extend(keyboard_runs(&plain));
        matches.extend(repeats(&lower, per_char));
        // The sort is stable: matches of one length keep their order.
        matches.sort_by_key(|found| std::cmp::Reverse(found.end - found.start));

        let mut covered = vec![false; chars.len()];
        let mut hints = Vec::new();
        let mut bits = 0.0;

        for found in matches {
            let span = &mut covered[found.start..found.end];

            if span.contains(&true) {
                continue;
            }

            span.fill(true);
            bits += found.bits;
            hints.push(found.hint);
        }

        for _ in covered.iter().filter(|covered| !**covered) {
            bits += per_char;
        }

        let level = if core == Some(PasswordHint::AvoidCommon) {
            0
        } else {
            let mut level = level_of(bits);

            if all.len() < 8 {
                level = level.min(1);
            }
            if hints.contains(&PasswordHint::AvoidDates) {
                level = level.min(2);
            }
            if core.is_some() {
                level = level.min(1);
            }
            if level < 4 && kinds(&all).iter().filter(|used| **used).count() < 3 {
                hints.push(PasswordHint::MixCharacters);
            }

            level
        };

        if level == 4 {
            return Self {
                level,
                hints: Vec::new(),
            };
        }

        hints.extend(core);
        if all.len() < 12 {
            hints.push(PasswordHint::AddLength);
        }
        hints.sort_unstable();
        hints.dedup();

        Self { level, hints }
    }

    /// The name of the level.
    #[must_use]
    pub fn label(&self, l10n: &Localizations) -> &'static str {
        match self.level {
            0 => l10n.password_very_weak(),
            1 => l10n.password_weak(),
            2 => l10n.password_fair(),
            3 => l10n.password_good(),
            _ => l10n.password_strong(),
        }
    }
}

/// A part of a password that is guessed early.
struct Match {
    start: usize,
    end: usize,
    bits: f64,
    hint: PasswordHint,
}

/// The level of a password of `bits`. A total just below a limit reaches it,
/// because logarithms differ in their last bit between platforms.
fn level_of(bits: f64) -> u8 {
    match bits + 1e-9 {
        bits if bits < 28.0 => 0,
        bits if bits < 36.0 => 1,
        bits if bits < 50.0 => 2,
        bits if bits < 64.0 => 3,
        _ => 4,
    }
}

/// The base-2 logarithm of a count of characters.
fn log2(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX)).log2()
}

/// The first UTF-16 code unit of `c`.
fn code(c: char) -> u16 {
    c.encode_utf16(&mut [0; 2])[0]
}

/// Which kinds of characters `chars` use: lowercase, uppercase, digits,
/// ASCII symbols and others.
fn kinds(chars: &[char]) -> [bool; 5] {
    let mut used = [false; 5];

    for c in chars {
        let kind = match c {
            'a'..='z' => 0,
            'A'..='Z' => 1,
            '0'..='9' => 2,
            ' '..='~' => 3,
            _ => 4,
        };
        used[kind] = true;
    }

    used
}

/// How many characters are tried for each position of `chars`.
fn alphabet_size(chars: &[char]) -> u32 {
    kinds(chars)
        .into_iter()
        .zip([26, 26, 10, 33, 100])
        .filter_map(|(used, size)| used.then_some(size))
        .sum()
}

/// The plain letter of a lowercase letter with an accent.
fn without_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        _ => c,
    }
}

/// The letter that a look-alike digit or symbol stands for, with `one` as
/// the letter of `1`.
fn look_alike(c: char, one: char) -> char {
    match c {
        '0' => 'o',
        '1' => one,
        '3' => 'e',
        '4' | '@' => 'a',
        '5' | '$' => 's',
        '7' => 't',
        '8' => 'b',
        '!' => 'i',
        '|' => 'l',
        _ => c,
    }
}

/// The ways to read `lower`: without accents, then with the look-alike
/// characters as letters, `1` once as `i` and once as `l`. A reading equal
/// to the one before it is left out.
fn readings(lower: &[char]) -> Vec<Vec<char>> {
    let folded: Vec<char> = lower.iter().copied().map(without_accent).collect();
    let read = |one| -> Vec<char> { folded.iter().map(|c| look_alike(*c, one)).collect() };
    let as_i = read('i');
    let as_l = read('l');
    let mut readings = Vec::with_capacity(3);
    let differs = [as_i != folded, as_l != as_i];

    readings.push(folded);
    if differs[0] {
        readings.push(as_i);
    }
    if differs[1] {
        readings.push(as_l);
    }

    readings
}

/// Whether a whole password, but for a few digits and symbols around it, is
/// a common password or a common word.
fn core(readings: &[Vec<char>]) -> Option<PasswordHint> {
    let length = readings[0].len();
    let mut starts = vec![0];
    let mut ends = vec![length];

    for reading in readings {
        if let Some(first) = reading.iter().position(char::is_ascii_lowercase) {
            starts.push(first);
        }
        if let Some(last) = reading.iter().rposition(char::is_ascii_lowercase) {
            ends.push(last + 1);
        }
    }

    let mut core = None;

    for &start in &starts {
        for &end in &ends {
            if end < start + 3 || start + length - end > MAX_AFFIX {
                continue;
            }

            for reading in readings {
                let part: String = reading[start..end].iter().collect();

                if PASSWORDS.contains(part.as_str()) {
                    return Some(PasswordHint::AvoidCommon);
                }
                if end - start >= 4 && WORDS.contains(part.as_str()) {
                    core = Some(PasswordHint::AvoidWords);
                }
            }
        }
    }

    core
}

/// The data of the user, common passwords and common words inside a
/// password.
fn words(
    chars: &[char],
    lower: &[char],
    readings: &[Vec<char>],
    user_inputs: &[&str],
) -> Vec<Match> {
    let user: HashSet<String> = user_inputs
        .iter()
        .flat_map(|input| {
            let input: String = input.chars().map(simple_lowercase).collect();

            input
                .split(|c| !is_letter_or_number(c))
                .map(|word| word.chars().map(without_accent).collect::<String>())
                .filter(|word| word.encode_utf16().count() >= 3)
                .collect::<Vec<_>>()
        })
        .collect();
    let mut matches = Vec::new();

    for (index, reading) in readings.iter().enumerate() {
        for start in 0..reading.len() {
            for end in start + 3..=reading.len().min(start + MAX_WORD_LENGTH) {
                let part: String = reading[start..end].iter().collect();
                let (bits, hint) = if user.contains(&part) {
                    (4.0, PasswordHint::AvoidPersonalInfo)
                } else if end - start < 4 {
                    continue;
                } else if PASSWORDS.contains(part.as_str()) {
                    (8.0, PasswordHint::AvoidCommon)
                } else if WORDS.contains(part.as_str()) {
                    (11.0, PasswordHint::AvoidWords)
                } else {
                    continue;
                };
                let upper = chars[start..end] != lower[start..end];

                matches.push(Match {
                    start,
                    end,
                    bits: bits + f64::from(u8::from(upper)) + f64::from(u8::from(index > 0)),
                    hint,
                });
            }
        }
    }

    matches
}

/// The dates and the years from 1900 to 2099 inside `plain`, not next to
/// another digit.
fn dates(plain: &[char]) -> Vec<Match> {
    let mut matches = Vec::new();

    for (find, bits) in [
        (date_end as fn(&[char], usize) -> Option<usize>, 15.0),
        (year_end, 7.0),
    ] {
        let mut start = 0;

        while start < plain.len() {
            let after_digit = start > 0 && plain[start - 1].is_ascii_digit();

            match find(plain, start).filter(|_| !after_digit) {
                Some(end) => {
                    matches.push(Match {
                        start,
                        end,
                        bits,
                        hint: PasswordHint::AvoidDates,
                    });
                    start = end;
                }
                None => start += 1,
            }
        }
    }

    matches
}

/// The end of the date that starts at `start`: with separators, day or year
/// first, or as eight digits, year or day first.
fn date_end(plain: &[char], start: usize) -> Option<usize> {
    const SHAPES: [&str; 12] = [
        "##-##-####",
        "##-##-##",
        "##-#-####",
        "##-#-##",
        "#-##-####",
        "#-##-##",
        "#-#-####",
        "#-#-##",
        "Y-##-##",
        "Y-##-#",
        "Y-#-##",
        "Y-#-#",
    ];

    SHAPES
        .into_iter()
        .chain(["YM#D#", "D#M#Y"])
        .find_map(|shape| shape_end(plain, start, shape))
}

/// The end of the year that starts at `start`.
fn year_end(plain: &[char], start: usize) -> Option<usize> {
    shape_end(plain, start, "Y")
}

/// The end of the text of `shape` at `start`, when no digit follows it: `#`
/// is a digit, `-` a separator, `Y` a year, and `M` and `D` the first digit
/// of a month and of a day.
fn shape_end(plain: &[char], start: usize, shape: &str) -> Option<usize> {
    let mut at = start;

    for part in shape.chars() {
        let rest = &plain[at..];
        let fits = match (part, rest) {
            ('Y', ['1', '9', a, b, ..] | ['2', '0', a, b, ..]) => {
                a.is_ascii_digit() && b.is_ascii_digit()
            }
            ('#', [c, ..]) => c.is_ascii_digit(),
            ('-', [c, ..]) => matches!(c, '-' | '/' | '.'),
            ('M', [c, ..]) => matches!(c, '0' | '1'),
            ('D', [c, ..]) => matches!(c, '0'..='3'),
            _ => false,
        };

        if !fits {
            return None;
        }

        at += if part == 'Y' { 4 } else { 1 };
    }

    (!plain.get(at).is_some_and(char::is_ascii_digit)).then_some(at)
}

/// The runs of three or more characters whose codes rise or fall by one.
fn runs(lower: &[char]) -> Vec<Match> {
    let step = |at: usize| i32::from(code(lower[at + 1])) - i32::from(code(lower[at]));
    let mut matches = Vec::new();
    let mut start = 0;

    while start + 2 < lower.len() {
        let first = step(start);
        let mut end = start + 1;

        if first.abs() == 1 {
            while end < lower.len() && step(end - 1) == first {
                end += 1;
            }
        }

        if end - start >= 3 {
            matches.push(Match {
                start,
                end,
                bits: 5.0 + log2(end - start),
                hint: PasswordHint::AvoidSequences,
            });
            start = end;
        } else {
            start += 1;
        }
    }

    matches
}

/// The runs of three or more neighboring keys of a keyboard row, in either
/// direction.
fn keyboard_runs(plain: &[char]) -> Vec<Match> {
    let mut matches = Vec::new();

    for row in KEYBOARD_ROWS {
        for line in [row.chars().collect(), row.chars().rev().collect::<Vec<_>>()] {
            let mut start = 0;

            while start + 2 < plain.len() {
                let length = line
                    .iter()
                    .position(|c| *c == plain[start])
                    .map_or(0, |at| {
                        plain[start..]
                            .iter()
                            .zip(&line[at..])
                            .take_while(|(a, b)| a == b)
                            .count()
                    });

                if length >= 3 {
                    matches.push(Match {
                        start,
                        end: start + length,
                        bits: 6.0 + log2(length),
                        hint: PasswordHint::AvoidSequences,
                    });
                    start += length;
                } else {
                    start += 1;
                }
            }
        }
    }

    matches
}

/// The characters repeated three or more times in a row, and the groups
/// repeated right after themselves, such as `abcabc`; `per_char` is the
/// worth of a character in bits.
fn repeats(lower: &[char], per_char: f64) -> Vec<Match> {
    let length = lower.len();
    let mut matches = Vec::new();
    let mut start = 0;

    while start < length {
        let count = lower[start..]
            .iter()
            .take_while(|c| **c == lower[start])
            .count();

        if count >= 3 {
            matches.push(Match {
                start,
                end: start + count,
                bits: per_char + log2(count),
                hint: PasswordHint::AvoidRepeats,
            });
        }

        start += count;
    }

    for size in 2..=length / 2 {
        // How many positions from each one on equal the position `size`
        // further.
        let mut same = vec![0; length - size + 1];

        for at in (0..length - size).rev() {
            if lower[at] == lower[at + size] {
                same[at] = same[at + 1] + 1;
            }
        }

        let group = f64::from(u32::try_from(size).unwrap_or(u32::MAX)) * per_char;

        for (start, equal) in same.iter().enumerate().take(length - size * 2 + 1) {
            let copies = 1 + equal / size;

            if copies >= 2 {
                matches.push(Match {
                    start,
                    end: start + copies * size,
                    bits: group + log2(copies),
                    hint: PasswordHint::AvoidRepeats,
                });
            }
        }
    }

    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_common_password_is_very_weak_with_symbols_around_it() {
        for password in ["password", "P@ssw0rd!", "Senha@2024"] {
            let strength = PasswordStrength::estimate(password, &[]);

            assert_eq!(strength.level, 0, "{password}");
            assert_eq!(strength.hints[0], PasswordHint::AvoidCommon, "{password}");
        }
    }

    #[test]
    fn the_data_of_the_user_makes_a_password_weaker() {
        let alone = PasswordStrength::estimate("Quixeramobim!7", &[]);
        let known = PasswordStrength::estimate("Quixeramobim!7", &["ana@quixeramobim.example"]);

        assert!(known.level < alone.level);
        assert!(known.hints.contains(&PasswordHint::AvoidPersonalInfo));
    }

    #[test]
    fn dates_leave_longer_numbers_alone() {
        let found = |text: &str| {
            let plain: Vec<char> = text.chars().collect();

            dates(&plain)
                .iter()
                .map(|found| (found.start, found.end))
                .collect::<Vec<_>>()
        };

        assert_eq!(found("x14/03/1990"), [(1, 11), (7, 11)]);
        assert_eq!(found("14031990"), [(0, 8)]);
        assert_eq!(found("114031990"), []);
    }

    #[test]
    fn labels_come_from_the_catalog() {
        let l10n = Localizations::en();
        let strength = PasswordStrength::estimate("", &[]);

        assert_eq!(strength.label(&l10n), l10n.password_very_weak());
        assert_eq!(
            PasswordHint::AddLength.label(&l10n),
            l10n.password_add_length()
        );
    }
}
