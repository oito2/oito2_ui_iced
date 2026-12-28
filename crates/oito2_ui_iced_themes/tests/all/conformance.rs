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

//! Runs the conformance vectors of the OITO2 UI specification in
//! `tests/vectors/` that belong to this crate.

use iced::Color;
use oito2_ui_iced::Theme;
use oito2_ui_iced::theme::{Brightness, Contrast, SelectionColors};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced_test_utils::conformance::{self, Suite, run};
use oito2_ui_iced_themes::Preset;
use serde_json::{Value, json};

#[test]
fn the_suites_give_their_expected_results() {
    run(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors"),
        &[
            Suite::new("schemes/presets", preset),
            Suite::new("schemes/selection", selection),
        ],
    );
}

fn preset(input: &Value) -> Value {
    let contrast = contrast(input);

    input["preset"]
        .as_str()
        .and_then(Preset::from_name)
        .map(|preset| {
            json!({
                "label": preset.label(),
                "isDark": preset.is_dark(),
                "theme": conformance::scheme(preset.theme(contrast).roles()),
            })
        })
        .into()
}

/// The selection colors over one background of a base scheme or of a preset.
fn selection(input: &Value) -> Value {
    let scheme = &input["scheme"];
    let theme = match scheme["preset"].as_str() {
        Some(name) => Preset::from_name(name).map(|preset| preset.theme(contrast(scheme))),
        None => base(scheme),
    };

    theme
        .and_then(|theme| {
            let roles = theme.roles();
            let colors =
                SelectionColors::over(member(&theme, input["background"].as_str()?)?, roles);

            Some(json!({
                "background": conformance::hex(colors.background),
                "selection": conformance::hex(colors.selection),
                "onSelection": conformance::hex(colors.on_selection),
                "focusedSelection": conformance::hex(colors.focused_selection),
                "onFocusedSelection": conformance::hex(colors.on_focused_selection),
            }))
        })
        .into()
}

fn contrast(input: &Value) -> Contrast {
    if input["highContrast"].as_bool() == Some(true) {
        Contrast::High
    } else {
        Contrast::Standard
    }
}

fn base(scheme: &Value) -> Option<Theme> {
    let brightness = match scheme["brightness"].as_str()? {
        "dark" => Brightness::Dark,
        _ => Brightness::Light,
    };
    let accent = Accent::ALL
        .into_iter()
        .find(|accent| Some(accent.name()) == scheme["accent"].as_str())?;

    Some(Theme::base(brightness, accent.color(), contrast(scheme)))
}

/// The scheme member at `path`, of those the vectors draw items on.
fn member(theme: &Theme, path: &str) -> Option<Color> {
    let roles = theme.roles();

    match path {
        "chrome.frame" => Some(roles.chrome.frame),
        "chrome.island" => Some(roles.chrome.island),
        "chrome.dialog" => Some(roles.chrome.dialog),
        "colorScheme.surface" => Some(roles.surface),
        "colorScheme.surfaceContainer" => Some(roles.surface_container),
        _ => None,
    }
}
