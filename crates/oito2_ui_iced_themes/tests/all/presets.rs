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

//! The names, the brightness and the contrast of the presets.

use iced::theme::Base;
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced_themes::Preset;

#[test]
fn the_theme_of_a_preset_has_its_brightness_and_contrast() {
    for preset in Preset::ALL {
        assert_eq!(Preset::from_name(preset.name()), Some(preset));
        assert_eq!(preset.brightness() == Brightness::Dark, preset.is_dark());

        for contrast in [Contrast::Standard, Contrast::High] {
            let theme = preset.theme(contrast);

            assert_eq!(theme.roles().brightness, preset.brightness());
            assert_eq!(theme.roles().high_contrast, contrast == Contrast::High);
        }
    }
}

#[test]
fn theme_names_follow_the_label_and_contrast() {
    assert_eq!(Preset::Alucard.theme(Contrast::Standard).name(), "Alucard");
    assert_eq!(
        Preset::NordDark.theme(Contrast::High).name(),
        "Nord Dark high contrast"
    );
}
