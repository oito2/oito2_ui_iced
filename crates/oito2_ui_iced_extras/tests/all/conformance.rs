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

use oito2_ui_iced_extras::qr_code::{self, ErrorLevel};
use oito2_ui_iced_test_utils::conformance::{Suite, run};
use serde_json::{Value, json};

#[test]
fn the_suites_give_their_expected_results() {
    run(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors"),
        &[Suite::new("qr/encode", encode)],
    );
}

fn encode(input: &Value) -> Value {
    let data = input["data"].as_str().expect("a text");
    let level = ErrorLevel::ALL
        .into_iter()
        .find(|level| input["errorLevel"] == level.name())
        .expect("an error level");

    match qr_code::modules(data, level) {
        Ok(modules) => {
            let rows: Vec<String> = modules
                .rows()
                .map(|row| {
                    row.iter()
                        .map(|&dark| if dark { '1' } else { '0' })
                        .collect()
                })
                .collect();

            json!({ "moduleCount": modules.count(), "rows": rows })
        }
        Err(_) => json!({ "error": "tooLong" }),
    }
}
