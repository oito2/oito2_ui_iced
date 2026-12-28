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

//! Localized strings: the lookup of the locale and the keys of the strings.

use oito2_ui_iced::date::Date;
use oito2_ui_iced::l10n::{Locale, Localizations};

#[test]
fn locale_lookup_follows_the_language_code() {
    for tag in ["pt", "pt-BR", "pt_BR", "pt_PT", "PT-br"] {
        assert_eq!(
            Localizations::for_locale(tag).locale(),
            Locale::PtBr,
            "{tag}"
        );
    }

    for tag in ["en", "en-US", "de", "xx", ""] {
        assert_eq!(Localizations::for_locale(tag).locale(), Locale::En, "{tag}");
    }
}

#[test]
fn a_full_date_names_the_weekday_and_the_month() {
    let date = Date::new(2026, 11, 9).expect("date");

    assert_eq!(
        Localizations::en().full_date(date),
        "Monday, November 9, 2026"
    );
    assert_eq!(
        Localizations::pt_br().full_date(date),
        "segunda-feira, 9 de novembro de 2026"
    );
}
