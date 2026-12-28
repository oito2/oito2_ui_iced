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

use oito2_ui_iced_files::file::{File, TypeGroup, matches_types};
use oito2_ui_iced_test_utils::conformance::{Suite, run};
use serde_json::Value;

#[test]
fn the_suites_give_their_expected_results() {
    run(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors"),
        &[Suite::new("files/accept", accept).pending(5, "9,22-23")],
    );
}

fn texts(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .expect("a list")
        .iter()
        .map(|text| text.as_str().expect("a text"))
        .collect()
}

fn accept(input: &Value) -> Value {
    let mut file = File::new(input["name"].as_str().expect("a name"), 0);
    file.mime_type = input["mimeType"].as_str().map(str::to_owned);

    let groups: Vec<TypeGroup> = input["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .map(|group| {
            TypeGroup::new()
                .extensions(texts(&group["extensions"]))
                .mime_types(texts(&group["mimeTypes"]))
        })
        .collect();

    matches_types(&file, &groups).into()
}
