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

//! WCAG contrast of Iced colors: ratios between colors and the lightness
//! search that raises a color to a target ratio against a set of backgrounds.

use iced::Color;
use oito2_ui_core::{Color as Shared, contrast};

/// Minimum ratio for normal text (WCAG AA).
pub const TEXT_AA: f32 = 4.5;
/// Minimum ratio for non-text elements (WCAG AA).
pub const NON_TEXT_AA: f32 = 3.0;
/// Minimum ratio for normal text (WCAG AAA).
pub const TEXT_AAA: f32 = 7.0;

/// `color` as the color type of `oito2_ui_core`.
fn shared(color: Color) -> Shared {
    Shared::from_f32([color.r, color.g, color.b, color.a])
}

/// `color` as an Iced color.
fn iced(color: Shared) -> Color {
    let [r, g, b, a] = color.to_f32();

    Color { r, g, b, a }
}

/// Every one of `colors` as the color type of `oito2_ui_core`.
fn all(colors: &[Color]) -> Vec<Shared> {
    colors.iter().copied().map(shared).collect()
}

/// Relative luminance of a color, ignoring its alpha. Channels at or below
/// 0.03928 are linearized by division, as in the WCAG 2.0 definition.
pub fn luminance(color: Color) -> f32 {
    contrast::luminance(shared(color)) as f32
}

/// Contrast ratio between two colors, from 1 to 21.
pub fn ratio(a: Color, b: Color) -> f32 {
    contrast::ratio(shared(a), shared(b)) as f32
}

/// Black or white, whichever contrasts more with `background`.
pub fn foreground_for(background: Color) -> Color {
    iced(contrast::foreground_for(shared(background)))
}

/// The lowest contrast ratio of `color` against `backgrounds` (21 when empty).
pub fn min_ratio(color: Color, backgrounds: &[Color]) -> f32 {
    contrast::min_ratio(shared(color), &all(backgrounds)) as f32
}

/// Returns `color` when it reaches `target` against every background;
/// otherwise the closest color in HSL lightness (steps of 0.5 %, darker
/// first, each candidate rounded to 8 bits per channel) that reaches it, or
/// black or white as a last resort.
pub fn ensure(color: Color, backgrounds: &[Color], target: f32) -> Color {
    ensure_exact(color, backgrounds, target.into())
}

/// [`ensure`] with a target that needs double precision.
pub(crate) fn ensure_exact(color: Color, backgrounds: &[Color], target: f64) -> Color {
    iced(contrast::ensure(shared(color), &all(backgrounds), target))
}

/// [`luminance`] in double precision.
pub(crate) fn luminance_exact(color: Color) -> f64 {
    contrast::luminance(shared(color))
}
