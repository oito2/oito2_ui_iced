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

use oito2_ui_iced::l10n::{Localizations, MaterialStrings, Strings};

#[test]
fn every_key_has_a_text_in_both_locales() {
    for l in [Localizations::en(), Localizations::pt_br()] {
        for key in Strings::KEYS {
            assert!(l.get(key).is_some_and(|text| !text.is_empty()), "{key}");
        }

        for key in MaterialStrings::KEYS {
            assert!(
                l.material.get(key).is_some_and(|text| !text.is_empty()),
                "{key}"
            );
        }
    }

    assert_eq!(Localizations::en().get("close"), Some("Close"));
    assert_eq!(Localizations::pt_br().get("close"), Some("Fechar"));
}

#[test]
fn locale_lookup_follows_the_language_code() {
    for tag in ["pt", "pt-BR", "pt_BR", "pt_PT", "PT-br"] {
        assert_eq!(Localizations::for_locale(tag).locale_name, "pt_BR", "{tag}");
    }

    for tag in ["en", "en-US", "de", "xx", ""] {
        assert_eq!(Localizations::for_locale(tag).locale_name, "en", "{tag}");
    }
}
