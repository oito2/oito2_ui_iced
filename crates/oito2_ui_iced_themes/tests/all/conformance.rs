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

use oito2_ui_iced::theme::Contrast;
use oito2_ui_iced_test_utils::conformance::{self, Suite, run};
use oito2_ui_iced_themes::Preset;
use serde_json::{Value, json};

#[test]
fn the_suites_give_their_expected_results() {
    run(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors"),
        &[Suite::new("schemes/presets", preset).pending(2, "0-25")],
    );
}

fn preset(input: &Value) -> Value {
    let contrast = if input["highContrast"].as_bool() == Some(true) {
        Contrast::High
    } else {
        Contrast::Standard
    };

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
