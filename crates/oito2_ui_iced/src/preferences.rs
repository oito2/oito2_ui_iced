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
//! The appearance a user chooses for an application, with its JSON form.
//!
//! ```
//! use oito2_ui_iced::preferences::{AppearancePreferences, ThemeMode};
//!
//! let preferences = AppearancePreferences {
//!     theme_mode: ThemeMode::Dark,
//!     ..AppearancePreferences::default()
//! };
//! let saved = preferences.to_json();
//!
//! assert_eq!(AppearancePreferences::from_json(&saved), Some(preferences));
//! ```

use serde_json::{Map, Value};

use crate::appearance::{Density, Roundness};
use crate::tokens::Accent;
use crate::window::DecorationMode;

/// The light or dark style of an application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeMode {
    /// The style of the system.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl ThemeMode {
    /// Every mode, in declaration order.
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// The name in the JSON form: `system`, `light` or `dark`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// The appearance a user chooses for an application. The default follows
/// the system, with the blue accent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AppearancePreferences {
    /// The light or dark style.
    pub theme_mode: ThemeMode,
    /// Whether to use the high contrast colors even when the system
    /// doesn't ask for them.
    pub high_contrast: bool,
    /// The accent color, used when the system one isn't.
    pub accent: Accent,
    /// Whether the accent color of the system, when it has one, comes
    /// before [`accent`](Self::accent).
    pub follow_system_accent: bool,
    /// How round the corners are, or `None` for the system preference.
    pub roundness: Option<Roundness>,
    /// The spacing density, or `None` for the system preference.
    pub density: Option<Density>,
    /// Who draws the decoration of the window.
    pub decoration: DecorationMode,
}

/// The names of the roundness levels in the JSON form.
const ROUNDNESS: [(Roundness, &str); 3] = [
    (Roundness::Round, "round"),
    (Roundness::SlightlyRound, "slightlyRound"),
    (Roundness::Square, "square"),
];

/// The names of the densities in the JSON form.
const DENSITY: [(Density, &str); 3] = [
    (Density::Compact, "compact"),
    (Density::Standard, "standard"),
    (Density::Spacious, "spacious"),
];

/// The value called `name` in `names`.
fn by_name<T: Copy>(names: &[(T, &str)], name: Option<&Value>) -> Option<T> {
    let name = name?.as_str()?;

    names
        .iter()
        .find(|(_, candidate)| *candidate == name)
        .map(|(value, _)| *value)
}

/// The name of `value` in `names`, or null.
fn name_of<T: PartialEq>(names: &[(T, &str)], value: Option<T>) -> Value {
    value
        .and_then(|value| names.iter().find(|(candidate, _)| *candidate == value))
        .map_or(Value::Null, |(_, name)| Value::from(*name))
}

impl AppearancePreferences {
    /// Reads the preferences from the JSON object `json`, or returns `None`
    /// when it isn't one. A key that is missing or has an unknown value
    /// takes its default, and other keys are ignored.
    #[must_use]
    pub fn from_json(json: &str) -> Option<Self> {
        let Ok(Value::Object(object)) = serde_json::from_str(json) else {
            return None;
        };
        let flag = |key: &str| object.get(key).and_then(Value::as_bool);

        Some(Self {
            theme_mode: by_name(
                &ThemeMode::ALL.map(|mode| (mode, mode.name())),
                object.get("themeMode"),
            )
            .unwrap_or_default(),
            high_contrast: flag("highContrast").unwrap_or_default(),
            accent: by_name(
                &Accent::ALL.map(|accent| (accent, accent.name())),
                object.get("accent"),
            )
            .unwrap_or_default(),
            follow_system_accent: flag("followSystemAccent").unwrap_or_default(),
            roundness: by_name(&ROUNDNESS, object.get("roundness")),
            density: by_name(&DENSITY, object.get("density")),
            decoration: by_name(
                &DecorationMode::ALL.map(|mode| (mode, mode.as_str())),
                object.get("decoration"),
            )
            .unwrap_or_default(),
        })
    }

    /// Writes the preferences as a JSON object that
    /// [`from_json`](Self::from_json) reads back. A preference left to the
    /// system is null.
    #[must_use]
    pub fn to_json(&self) -> String {
        let entries = [
            ("themeMode", Value::from(self.theme_mode.name())),
            ("highContrast", Value::from(self.high_contrast)),
            ("accent", Value::from(self.accent.name())),
            ("followSystemAccent", Value::from(self.follow_system_accent)),
            ("roundness", name_of(&ROUNDNESS, self.roundness)),
            ("density", name_of(&DENSITY, self.density)),
            ("decoration", Value::from(self.decoration.as_str())),
        ];

        Value::Object(Map::from_iter(
            entries.map(|(key, value)| (key.to_owned(), value)),
        ))
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preference_survives_a_round_trip() {
        let preferences = AppearancePreferences {
            theme_mode: ThemeMode::Light,
            high_contrast: true,
            accent: Accent::Purple,
            follow_system_accent: true,
            roundness: Some(Roundness::SlightlyRound),
            density: Some(Density::Spacious),
            decoration: DecorationMode::ServerSide,
        };

        assert_eq!(
            AppearancePreferences::from_json(&preferences.to_json()),
            Some(preferences)
        );
    }

    #[test]
    fn missing_keys_and_unknown_values_take_their_defaults() {
        assert_eq!(
            AppearancePreferences::from_json("{}"),
            Some(AppearancePreferences::default())
        );
        assert_eq!(
            AppearancePreferences::from_json(
                r#"{"themeMode": "sepia", "highContrast": "yes", "accent": 3, "density": "tight",
                    "decoration": "clientSide", "other": []}"#
            ),
            Some(AppearancePreferences {
                decoration: DecorationMode::ClientSide,
                ..AppearancePreferences::default()
            })
        );
    }

    #[test]
    fn text_that_is_not_an_object_is_refused() {
        for text in ["", "{", "[]", "null", "\"dark\""] {
            assert_eq!(AppearancePreferences::from_json(text), None, "{text}");
        }
    }
}
