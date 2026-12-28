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

//! The appearance preferences the widgets follow: corner roundness, spacing
//! density, pointer or touch sizes, reduced motion and the text scale.
//!
//! A [`Theme`](crate::Theme) carries an [`Appearance`], but Iced builds and
//! lays widgets out without the theme, so the widgets read the preferences
//! from this module. The setting belongs to the current thread, the one
//! that builds and lays out the view; an application calls [`set`] with the
//! appearance of its theme at the start of its `view`, so both always agree:
//!
//! ```
//! use oito2_ui_iced::Theme;
//! use oito2_ui_iced::appearance::{self, Density, Roundness};
//!
//! let theme = Theme::light()
//!     .with_roundness(Roundness::Square)
//!     .with_density(Density::Compact);
//! appearance::set(theme.appearance());
//!
//! assert_eq!(appearance::shape().m, 2.0);
//! assert_eq!(appearance::spacing().lg, 8.0);
//! # appearance::set(appearance::Appearance::default());
//! ```

use std::cell::Cell;

pub use oito2_ui_core::{Density, InputDensity, Roundness};

use crate::tokens::{density, radius};

/// The preferences that change the shape, the spacing, the sizes, the motion
/// and the text of every widget.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Appearance {
    /// How round the corners are.
    pub roundness: Roundness,
    /// How much space the widgets leave inside and around their content. Not
    /// used with [`InputDensity::Touch`], which always has the standard
    /// spacing.
    pub density: Density,
    /// Pointer or touch sizes for controls, icons and targets.
    pub input_density: InputDensity,
    /// Whether the animations jump to their end.
    pub reduce_motion: bool,
    /// Factor applied to the size and the line height of every text.
    pub text_scale: f32,
}

impl Default for Appearance {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Appearance {
    /// Round corners, the standard spacing, pointer sizes, motion and text
    /// at its own size.
    pub const DEFAULT: Self = Self {
        roundness: Roundness::Round,
        density: Density::Standard,
        input_density: InputDensity::Pointer,
        reduce_motion: false,
        text_scale: 1.0,
    };

    /// The corner radii of the roundness.
    pub const fn shape(&self) -> Shape {
        Shape::of(self.roundness)
    }

    /// The spacing scale of the density, or the standard one for touch.
    pub const fn spacing(&self) -> Spacing {
        match self.input_density {
            InputDensity::Pointer => Spacing::of(self.density),
            InputDensity::Touch => Spacing::of(Density::Standard),
        }
    }
}

/// The corner radii of one [`Roundness`], in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Check boxes, menus and other very small marks.
    pub xs: f32,
    /// Fields, navigation items, rows, chips and tooltips.
    pub s: f32,
    /// Cards, popovers, dialogs and sheets.
    pub m: f32,
    /// Large surfaces of the application.
    pub l: f32,
    /// Buttons, groups and badges: a pill when the corners are round.
    pub full: f32,
}

impl Shape {
    /// The radii of `roundness`.
    pub const fn of(roundness: Roundness) -> Self {
        match roundness {
            Roundness::Round => Self {
                xs: radius::ROUND_XS,
                s: radius::ROUND_S,
                m: radius::ROUND_M,
                l: radius::ROUND_L,
                full: radius::ROUND_FULL,
            },
            Roundness::SlightlyRound => Self {
                xs: radius::SLIGHTLY_ROUND_XS,
                s: radius::SLIGHTLY_ROUND_S,
                m: radius::SLIGHTLY_ROUND_M,
                l: radius::SLIGHTLY_ROUND_L,
                full: radius::SLIGHTLY_ROUND_FULL,
            },
            Roundness::Square => Self {
                xs: radius::SQUARE_XS,
                s: radius::SQUARE_S,
                m: radius::SQUARE_M,
                l: radius::SQUARE_L,
                full: radius::SQUARE_FULL,
            },
        }
    }
}

/// The spacing scale of one [`Density`], in logical pixels. The 2-pixel
/// step and the page margin of [`tokens::spacing`](crate::tokens::spacing)
/// are the same at every density.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spacing {
    /// Extra small: 4 at the standard density.
    pub xs: f32,
    /// Small: 8 at the standard density.
    pub sm: f32,
    /// Medium: 12 at the standard density.
    pub md: f32,
    /// Large: 16 at the standard density.
    pub lg: f32,
    /// Extra large: 24 at the standard density.
    pub xl: f32,
    /// Twice extra large: 32 at the standard density.
    pub xxl: f32,
    /// The largest step: 48 at the standard density.
    pub xxxl: f32,
}

impl Spacing {
    /// The scale of `density`.
    pub const fn of(density: Density) -> Self {
        match density {
            Density::Compact => Self {
                xs: density::COMPACT_XS,
                sm: density::COMPACT_SM,
                md: density::COMPACT_MD,
                lg: density::COMPACT_LG,
                xl: density::COMPACT_XL,
                xxl: density::COMPACT_XXL,
                xxxl: density::COMPACT_XXXL,
            },
            Density::Standard => Self {
                xs: density::STANDARD_XS,
                sm: density::STANDARD_SM,
                md: density::STANDARD_MD,
                lg: density::STANDARD_LG,
                xl: density::STANDARD_XL,
                xxl: density::STANDARD_XXL,
                xxxl: density::STANDARD_XXXL,
            },
            Density::Spacious => Self {
                xs: density::SPACIOUS_XS,
                sm: density::SPACIOUS_SM,
                md: density::SPACIOUS_MD,
                lg: density::SPACIOUS_LG,
                xl: density::SPACIOUS_XL,
                xxl: density::SPACIOUS_XXL,
                xxxl: density::SPACIOUS_XXXL,
            },
        }
    }
}

thread_local! {
    static APPEARANCE: Cell<Appearance> = const { Cell::new(Appearance::DEFAULT) };
}

/// Sets the preferences the widgets built and laid out on the current thread
/// follow. [`Appearance::DEFAULT`] until set.
pub fn set(appearance: Appearance) {
    APPEARANCE.with(|cell| cell.set(appearance));
}

/// The preferences of the current thread.
pub fn get() -> Appearance {
    APPEARANCE.with(Cell::get)
}

/// The corner radii of the current thread.
pub fn shape() -> Shape {
    get().shape()
}

/// The spacing scale of the current thread.
pub fn spacing() -> Spacing {
    get().spacing()
}

/// Whether the animations of the current thread jump to their end.
pub fn reduce_motion() -> bool {
    get().reduce_motion
}

/// The text scale of the current thread; 1 when it is not a positive number.
pub fn text_scale() -> f32 {
    let scale = get().text_scale;

    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}
