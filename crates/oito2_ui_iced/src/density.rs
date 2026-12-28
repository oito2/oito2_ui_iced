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

//! The density of the controls: pointer or touch sizes.
//!
//! Iced lays widgets out without the theme, so the OITO2 widgets read the
//! density from this module while they measure themselves. The setting
//! belongs to the current thread, the one that builds and lays out the
//! view; an application calls [`set`] with the density of its
//! [`Theme`](crate::Theme) at the start of its `view`, so both always agree.
//!
//! ```
//! use oito2_ui_iced::density::{self, InputDensity};
//!
//! density::set(InputDensity::Touch);
//! assert_eq!(density::icon_size(), 20.0);
//! density::set(InputDensity::Pointer);
//! assert_eq!(density::icon_size(), 16.0);
//! ```

use std::cell::Cell;

pub use oito2_ui_core::InputDensity;

use crate::tokens::size;

thread_local! {
    static DENSITY: Cell<InputDensity> = const { Cell::new(InputDensity::Pointer) };
}

/// Sets the density the widgets built and laid out on the current thread
/// use. [`InputDensity::Pointer`] until set.
pub fn set(density: InputDensity) {
    DENSITY.with(|cell| cell.set(density));
}

/// The density of the current thread.
pub fn get() -> InputDensity {
    DENSITY.with(Cell::get)
}

/// Minimum height of buttons and single-line fields at the current density:
/// 40 pixels for a pointer and for touch.
pub fn control_height() -> f32 {
    control_height_of(get())
}

/// Size of the icons inside controls at the current density: 16 pixels for
/// a pointer, 20 for touch.
pub fn icon_size() -> f32 {
    icon_size_of(get())
}

/// Size of the icons of navigation destinations at the current density: 20
/// pixels for a pointer, 24 for touch.
pub fn navigation_icon_size() -> f32 {
    match get() {
        InputDensity::Pointer => size::ICON_SIZE_LARGE,
        InputDensity::Touch => size::ICON_SIZE_TOUCH,
    }
}

/// Minimum height of buttons and single-line fields at `density`.
pub const fn control_height_of(density: InputDensity) -> f32 {
    match density {
        InputDensity::Pointer => size::BUTTON_HEIGHT,
        InputDensity::Touch => size::TOUCH_BUTTON_HEIGHT,
    }
}

/// Size of the icons inside controls at `density`.
pub const fn icon_size_of(density: InputDensity) -> f32 {
    match density {
        InputDensity::Pointer => size::ICON_SIZE,
        InputDensity::Touch => size::ICON_SIZE_LARGE,
    }
}
