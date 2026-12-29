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

//! Pointer or touch sizes of controls and icons.
//!
//! The setting is the [`input_density`](crate::appearance::Appearance) of the
//! [`appearance`] of the current thread; an application
//! sets both at once with [`appearance::set`].
//!
//! ```
//! use oito2_ui_iced::density::{self, InputDensity};
//!
//! density::set(InputDensity::Touch);
//! assert_eq!(density::icon_size(), 20.0);
//! density::set(InputDensity::Pointer);
//! assert_eq!(density::icon_size(), 16.0);
//! ```

pub use oito2_ui_core::InputDensity;

use crate::appearance;
use crate::tokens::{size, spacing, typography};

/// Sets the input density of the current thread and keeps the other
/// preferences. [`InputDensity::Pointer`] until set.
pub fn set(density: InputDensity) {
    appearance::set(appearance::Appearance {
        input_density: density,
        ..appearance::get()
    });
}

/// The input density of the current thread.
pub fn get() -> InputDensity {
    appearance::get().input_density
}

/// Minimum height of buttons and single-line fields at the current density:
/// 40 pixels for a pointer and for touch, more when the text scale needs it.
pub fn control_height() -> f32 {
    control_height_of(get()).max(text_height())
}

/// The least length that a tappable part inside a control takes at the
/// current density: the control height, or the tap target for touch.
pub(crate) fn slot_length() -> f32 {
    match get() {
        InputDensity::Pointer => control_height(),
        InputDensity::Touch => control_height().max(size::MIN_TOUCH_TARGET),
    }
}

/// Height that fits one line of field text at the current text scale.
fn text_height() -> f32 {
    typography::BODY_LARGE.scaled_line_height() + 2.0 * spacing::XS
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

/// Minimum height of buttons and single-line fields at `density`, at the
/// normal text scale.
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

/// The height of a title bar: [`size::TITLE_BAR_HEIGHT`], or more when the
/// title at the text scale of the current thread needs it.
pub fn title_bar_height() -> f32 {
    size::TITLE_BAR_HEIGHT.max(typography::TITLE_MEDIUM.scaled_line_height() + TITLE_BAR_MARGIN)
}

/// The height of a control in a title bar: [`size::TITLE_BAR_ITEM_HEIGHT`]
/// for a pointer, or more when a label at the text scale of the current
/// thread needs it, and the control height for touch.
#[cfg(feature = "svg")]
pub(crate) fn title_bar_item_height() -> f32 {
    match get() {
        InputDensity::Pointer => {
            size::TITLE_BAR_ITEM_HEIGHT.max(typography::LABEL_LARGE.scaled_line_height())
        }
        InputDensity::Touch => control_height(),
    }
}

/// The space a title bar keeps around the line of its title, with its
/// bottom line.
const TITLE_BAR_MARGIN: f32 = 5.0;
