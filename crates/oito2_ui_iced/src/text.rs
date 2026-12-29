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

//! Character properties and case mappings shared by the text rules.

use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

/// Whether `c` is a letter or a number, by its Unicode general category.
pub(crate) fn is_letter_or_number(c: char) -> bool {
    matches!(
        c.general_category_group(),
        GeneralCategoryGroup::Letter | GeneralCategoryGroup::Number
    )
}

/// The lower case of `c` in the simple Unicode mapping, always one
/// character: `İ` becomes `i`.
pub(crate) fn simple_lowercase(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// The upper case of `c` in the simple Unicode mapping, always one
/// character: a letter whose upper case is spelled with several, such as
/// `ß`, stays as it is.
pub(crate) fn simple_uppercase(c: char) -> char {
    let mut upper = c.to_uppercase();

    match (upper.next(), upper.next()) {
        (Some(only), None) => only,
        // The Greek letters with an iota subscript have a one-character
        // form with the iota beside the capital.
        _ => match c {
            '\u{1F80}'..='\u{1F87}' | '\u{1F90}'..='\u{1F97}' | '\u{1FA0}'..='\u{1FA7}' => {
                char::from_u32(c as u32 + 8).unwrap_or(c)
            }
            '\u{1FB3}' => '\u{1FBC}',
            '\u{1FC3}' => '\u{1FCC}',
            '\u{1FF3}' => '\u{1FFC}',
            _ => c,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_mappings_give_one_character() {
        assert_eq!(simple_lowercase('İ'), 'i');
        assert_eq!(simple_lowercase('Σ'), 'σ');
        assert_eq!(simple_uppercase('é'), 'É');
        assert_eq!(simple_uppercase('ß'), 'ß');
        assert_eq!(simple_uppercase('\u{1F80}'), '\u{1F88}');
    }

    #[test]
    fn letters_and_numbers_leave_marks_and_symbols_out() {
        assert!(is_letter_or_number('ç') && is_letter_or_number('½'));
        assert!(!is_letter_or_number('\u{0903}') && !is_letter_or_number('Ⓐ'));
    }
}
