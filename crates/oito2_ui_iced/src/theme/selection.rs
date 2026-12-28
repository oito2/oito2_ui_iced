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

//! The colors of the selected and focused items of a collection.

use iced::Color;

use super::Contrast;
use super::contrast::{self};
use super::roles::{ColorRoles, text_target};

/// The colors of a selected or focused item of a collection, a sidebar or a
/// navigation bar over one background.
///
/// `selection` is the primary text color at the opacity of a selected item
/// over the background; it is also the background of a focused item that is
/// not selected. `focused_selection` adds the focus layer of the same color.
/// The text colors reach 4.5:1 against them, or 7:1 at high contrast.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SelectionColors {
    /// The background the item sits on.
    pub background: Color,
    /// Background of a selected item, and of a focused item that is not
    /// selected.
    pub selection: Color,
    /// Text and icons on `selection`.
    pub on_selection: Color,
    /// Background of a selected item that has the keyboard focus.
    pub focused_selection: Color,
    /// Text and icons on `focused_selection`.
    pub on_focused_selection: Color,
}

impl SelectionColors {
    /// The selection colors of the scheme `roles` over `background`.
    pub fn over(background: Color, roles: &ColorRoles) -> Self {
        let contrast = if roles.high_contrast {
            Contrast::High
        } else {
            Contrast::Standard
        };

        Self::new(background, roles.semantic.primary_text, contrast)
    }

    /// The background of an item that is `selected` and `focused`, or `None`
    /// for an item that is neither.
    #[must_use]
    pub fn fill(&self, selected: bool, focused: bool) -> Option<Color> {
        match (selected, focused) {
            (true, true) => Some(self.focused_selection),
            (true, false) | (false, true) => Some(self.selection),
            (false, false) => None,
        }
    }

    /// The text and icon color of an item that is `selected` and `focused`,
    /// or `otherwise` for an item that is neither.
    #[must_use]
    pub fn foreground(&self, selected: bool, focused: bool, otherwise: Color) -> Color {
        match (selected, focused) {
            (true, true) => self.on_focused_selection,
            (true, false) | (false, true) => self.on_selection,
            (false, false) => otherwise,
        }
    }

    /// The selection colors of `primary_text` over `background`.
    pub(super) fn new(background: Color, primary_text: Color, contrast: Contrast) -> Self {
        use oito2_ui::tokens::opacity;

        let target = text_target(contrast);
        let selection = quantized(over(primary_text, opacity::SELECTED, background));
        let focused_selection = quantized(over(primary_text, opacity::FOCUS, selection));

        Self {
            background,
            selection,
            on_selection: contrast::ensure(primary_text, &[selection], target),
            focused_selection,
            on_focused_selection: contrast::ensure(primary_text, &[focused_selection], target),
        }
    }
}

/// The layer that gives the [`SelectionColors::fill`] of an item over any
/// background: the primary text color of `roles` at the opacity of a selected
/// item, once more with the keyboard focus on it.
pub(crate) fn layer(roles: &ColorRoles, selected: bool, focused: bool) -> Option<Color> {
    use oito2_ui::tokens::opacity;

    let selection = if selected { opacity::SELECTED } else { 0.0 };
    let focus = if focused { opacity::FOCUS } else { 0.0 };
    let alpha = 1.0 - (1.0 - selection) * (1.0 - focus);

    (alpha > 0.0).then(|| roles.semantic.primary_text.scale_alpha(alpha as f32))
}

/// `color` at `opacity` over the opaque `background`.
pub(super) fn over(color: Color, opacity: f64, background: Color) -> Color {
    let channel = |color: f32, background: f32| {
        (opacity * f64::from(color) + (1.0 - opacity) * f64::from(background)) as f32
    };

    Color::from_rgb(
        channel(color.r, background.r),
        channel(color.g, background.g),
        channel(color.b, background.b),
    )
}

/// `color` with 8 bits per channel.
fn quantized(color: Color) -> Color {
    let [r, g, b, _] = color.into_rgba8();

    Color::from_rgb8(r, g, b)
}
