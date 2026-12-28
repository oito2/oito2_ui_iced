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

//! The contrast helpers over `iced::Color`.

use iced::Color;
use oito2_ui_iced::theme::contrast;

#[test]
fn the_helpers_follow_the_wcag_formulas() {
    let gray = Color::from_rgb8(0x77, 0x77, 0x77);

    assert_eq!(contrast::ratio(Color::BLACK, Color::WHITE), 21.0);
    assert!((contrast::ratio(gray, Color::WHITE) - 4.478).abs() < 0.001);
    assert_eq!(contrast::foreground_for(Color::BLACK), Color::WHITE);
    assert_eq!(contrast::foreground_for(Color::WHITE), Color::BLACK);

    let ensured = contrast::ensure(gray, &[Color::WHITE], 4.5);
    assert!(contrast::ratio(ensured, Color::WHITE) >= 4.5);
    assert_eq!(contrast::ensure(gray, &[Color::WHITE], 3.0), gray);
}
