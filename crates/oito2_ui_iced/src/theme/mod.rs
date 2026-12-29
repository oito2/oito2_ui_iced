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

//! The OITO2 [`Theme`]: resolved color roles plus the style catalogs of the
//! native Iced widgets.
//!
//! Every catalog exposes its classes as an enum with the OITO2 variants and a
//! `Custom` variant that holds a styling closure, so the `style` builder of
//! each widget keeps working.

pub mod button;
pub mod checkbox;
pub mod container;
pub mod contrast;
pub mod float;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod menu;
pub mod pane_grid;
pub mod pick_list;
pub mod progress_bar;
#[cfg(feature = "qr_code")]
pub mod qr_code;
pub mod radio;
mod roles;
pub mod rule;
pub mod scrollable;
pub(crate) mod selection;
pub mod slider;
#[cfg(feature = "svg")]
pub mod svg;
pub mod table;
pub mod text;
pub mod text_editor;
pub mod text_input;
pub mod toggler;

use std::sync::Arc;

use iced::theme::{self as iced_theme, Base, Mode, Style};
use iced::{Color, color};

use crate::appearance::{Appearance, Density, InputDensity, Roundness, Shape, Spacing};
use crate::tokens::{Accent, opacity};

pub use roles::{
    ChromeColors, ColorRoles, FamilyColors, Palette, SemanticColors, SyntaxColors, tonal_spot,
};
pub use selection::SelectionColors;

/// Hover state layer opacity.
pub const HOVER_OPACITY: f32 = opacity::HOVER;
/// Pressed state layer opacity.
pub const PRESSED_OPACITY: f32 = opacity::PRESSED;
/// Opacity of the background of a disabled control.
pub const DISABLED_CONTAINER_OPACITY: f32 = 0.12;
/// Opacity of the content of a disabled control.
pub const DISABLED_CONTENT_OPACITY: f32 = opacity::DISABLED_CONTENT;
/// Opacity of the primary color behind selected text.
pub const SELECTION_OPACITY: f32 = 0.35;

/// Light or dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Brightness {
    /// Dark text on light surfaces.
    #[default]
    Light,
    /// Light text on dark surfaces.
    Dark,
}

/// The contrast level of a theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Contrast {
    /// Text reaches 4.5:1 and control borders 3:1 against every surface.
    #[default]
    Standard,
    /// Text reaches 7:1 and control borders 4.5:1 against every surface;
    /// dividers take the control border color.
    High,
}

/// The OITO2 theme. Cheap to clone: the resolved roles are shared.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    inner: Arc<Inner>,
}

#[derive(Debug, PartialEq)]
struct Inner {
    name: String,
    roles: ColorRoles,
    appearance: Appearance,
}

impl Theme {
    /// The base theme for a brightness and an accent, at standard contrast.
    pub fn new(brightness: Brightness, accent: Accent) -> Self {
        Self::base(brightness, accent.color(), Contrast::Standard).with_name(base_name(
            accent.name(),
            brightness,
            Contrast::Standard,
        ))
    }

    /// The base theme for a brightness, any accent color and a contrast
    /// level, such as the accent color of the desktop.
    pub fn base(brightness: Brightness, accent: Color, contrast: Contrast) -> Self {
        let [r, g, b, _] = accent.into_rgba8();
        let name = base_name(&format!("#{r:02X}{g:02X}{b:02X}"), brightness, contrast);

        Self::from_roles(name, ColorRoles::base(brightness, accent, contrast))
    }

    /// The theme of a palette, such as a preset color theme, resolved at a
    /// contrast level.
    pub fn from_palette(name: impl Into<String>, palette: &Palette, contrast: Contrast) -> Self {
        Self::from_roles(name, ColorRoles::resolve(palette, contrast))
    }

    /// The theme of already resolved roles.
    pub fn from_roles(name: impl Into<String>, roles: ColorRoles) -> Self {
        Self {
            inner: Arc::new(Inner {
                name: name.into(),
                roles,
                appearance: Appearance::DEFAULT,
            }),
        }
    }

    /// The light theme with the fallback accent.
    pub fn light() -> Self {
        Self::new(Brightness::Light, Accent::default())
    }

    /// The dark theme with the fallback accent.
    pub fn dark() -> Self {
        Self::new(Brightness::Dark, Accent::default())
    }

    /// Returns the theme with another name.
    pub fn with_name(self, name: impl Into<String>) -> Self {
        let inner = &self.inner;

        Self {
            inner: Arc::new(Inner {
                name: name.into(),
                roles: inner.roles,
                appearance: inner.appearance,
            }),
        }
    }

    /// Returns the theme with other appearance preferences.
    pub fn with_appearance(self, appearance: Appearance) -> Self {
        let inner = &self.inner;

        Self {
            inner: Arc::new(Inner {
                name: inner.name.clone(),
                roles: inner.roles,
                appearance,
            }),
        }
    }

    /// Returns the theme with another roundness of its corners.
    pub fn with_roundness(self, roundness: Roundness) -> Self {
        let appearance = self.appearance();

        self.with_appearance(Appearance {
            roundness,
            ..appearance
        })
    }

    /// Returns the theme with another density of its spacing.
    pub fn with_density(self, density: Density) -> Self {
        let appearance = self.appearance();

        self.with_appearance(Appearance {
            density,
            ..appearance
        })
    }

    /// Returns the theme with another input density: pointer or touch sizes
    /// for controls and icons.
    pub fn with_input_density(self, input_density: InputDensity) -> Self {
        let appearance = self.appearance();

        self.with_appearance(Appearance {
            input_density,
            ..appearance
        })
    }

    /// Returns the theme with or without reduced motion.
    pub fn with_reduce_motion(self, reduce_motion: bool) -> Self {
        let appearance = self.appearance();

        self.with_appearance(Appearance {
            reduce_motion,
            ..appearance
        })
    }

    /// Returns the theme with another text scale.
    pub fn with_text_scale(self, text_scale: f32) -> Self {
        let appearance = self.appearance();

        self.with_appearance(Appearance {
            text_scale,
            ..appearance
        })
    }

    /// The brightness of the theme.
    pub fn brightness(&self) -> Brightness {
        self.inner.roles.brightness
    }

    /// The contrast level of the theme.
    pub fn contrast(&self) -> Contrast {
        if self.inner.roles.high_contrast {
            Contrast::High
        } else {
            Contrast::Standard
        }
    }

    /// The appearance preferences of the theme. An application passes them to
    /// [`appearance::set`](crate::appearance::set) at the start of its view.
    pub fn appearance(&self) -> Appearance {
        self.inner.appearance
    }

    /// The corner radii of the theme.
    pub fn shape(&self) -> Shape {
        self.inner.appearance.shape()
    }

    /// The spacing scale of the theme.
    pub fn spacing(&self) -> Spacing {
        self.inner.appearance.spacing()
    }

    /// The resolved color roles.
    pub fn roles(&self) -> &ColorRoles {
        &self.inner.roles
    }

    /// Minimum height of buttons and single-line fields at the normal text
    /// scale; [`density::control_height`](crate::density::control_height)
    /// follows the text scale.
    pub fn control_height(&self) -> f32 {
        crate::density::control_height_of(self.inner.appearance.input_density)
    }

    /// Size of icons inside controls.
    pub fn icon_size(&self) -> f32 {
        crate::density::icon_size_of(self.inner.appearance.input_density)
    }

    /// Color of the focus ring drawn around a focused control.
    pub fn focus_ring(&self) -> Color {
        self.inner.roles.indicator()
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

/// The name of a base theme: "oito2 <accent> <light|dark>", with " high
/// contrast" appended at the high contrast level.
fn base_name(accent: &str, brightness: Brightness, contrast: Contrast) -> String {
    let mode = match brightness {
        Brightness::Light => "light",
        Brightness::Dark => "dark",
    };
    let contrast = match contrast {
        Contrast::Standard => "",
        Contrast::High => " high contrast",
    };

    format!("oito2 {accent} {mode}{contrast}")
}

impl Base for Theme {
    fn default(preference: Mode) -> Self {
        match preference {
            Mode::Dark => Self::dark(),
            Mode::Light | Mode::None => Self::light(),
        }
    }

    fn mode(&self) -> Mode {
        match self.inner.roles.brightness {
            Brightness::Light => Mode::Light,
            Brightness::Dark => Mode::Dark,
        }
    }

    fn base(&self) -> Style {
        Style {
            background_color: self.inner.roles.background,
            text_color: self.inner.roles.on_surface,
        }
    }

    fn palette(&self) -> Option<iced_theme::Palette> {
        let roles = &self.inner.roles;

        Some(iced_theme::Palette {
            background: roles.background,
            text: roles.on_surface,
            primary: roles.primary,
            success: roles.semantic.success,
            warning: roles.semantic.warning,
            danger: roles.error,
        })
    }

    fn name(&self) -> &str {
        &self.inner.name
    }
}

/// Paints `layer` over `base` with the given opacity. Over a fully
/// transparent base the result is `layer` with that opacity.
pub fn state_layer(base: Color, layer: Color, opacity: f32) -> Color {
    let top = opacity * layer.a;
    let bottom = base.a * (1.0 - top);
    let alpha = top + bottom;

    if alpha <= 0.0 {
        return TRANSPARENT;
    }

    let channel = |base: f32, layer: f32| (layer * top + base * bottom) / alpha;

    Color {
        r: channel(base.r, layer.r),
        g: channel(base.g, layer.g),
        b: channel(base.b, layer.b),
        a: alpha,
    }
}

/// Fully transparent black.
pub const TRANSPARENT: Color = color!(0x000000, 0.0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_layer_over_nothing_keeps_its_color() {
        let layer = state_layer(TRANSPARENT, Color::WHITE, 0.08);

        assert_eq!(
            layer,
            Color {
                a: 0.08,
                ..Color::WHITE
            }
        );
        assert_eq!(state_layer(TRANSPARENT, Color::WHITE, 0.0), TRANSPARENT);
    }

    #[test]
    fn a_state_layer_over_an_opaque_color_mixes_both() {
        let layer = state_layer(Color::BLACK, Color::WHITE, 0.25);

        assert_eq!(layer, Color::from_rgb(0.25, 0.25, 0.25));
    }
}
