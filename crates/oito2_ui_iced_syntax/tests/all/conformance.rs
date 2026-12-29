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

use oito2_ui_iced_syntax::gitignore::{Gitignore, trim_trailing_spaces};
use oito2_ui_iced_syntax::language::LANGUAGES;
use oito2_ui_iced_syntax::role::Role;
use oito2_ui_iced_test_utils::conformance::{Suite, read, run};
use serde_json::{Value, json};

const VECTORS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors");

#[test]
fn the_suites_give_their_expected_results() {
    run(
        VECTORS,
        &[
            Suite::new("files/gitignore-match", gitignore_match),
            Suite::new("files/gitignore-trim", gitignore_trim),
            Suite::new("syntax/scope-roles", scope_role),
        ],
    );
}

#[test]
fn the_languages_are_those_of_the_specification() {
    let suite = read(&std::path::Path::new(VECTORS).join("syntax/scope-roles.json"));

    assert_eq!(suite["constants"]["languages"], json!(LANGUAGES));
}

fn text(value: &Value) -> &str {
    value.as_str().expect("a text")
}

fn flag(value: &Value) -> bool {
    value.as_bool().expect("a boolean")
}

fn gitignore_match(input: &Value) -> Value {
    let gitignore = Gitignore::parse(text(&input["text"]), flag(&input["ignoreCase"]));
    let rules: Vec<Value> = gitignore
        .rules()
        .iter()
        .map(|rule| {
            json!({
                "line": rule.line(),
                "pattern": rule.pattern(),
                "negated": rule.is_negated(),
                "directoryOnly": rule.is_directory_only(),
                "anchored": rule.is_anchored(),
                "isValid": rule.is_valid(),
            })
        })
        .collect();
    let paths: Vec<Value> = input["paths"]
        .as_array()
        .expect("paths")
        .iter()
        .map(|asked| {
            let (path, is_directory) = (text(&asked["path"]), flag(&asked["isDirectory"]));
            let found = gitignore.find(path, is_directory).map(|found| {
                let rule = &gitignore.rules()[found.index];

                json!({
                    "line": rule.line(),
                    "pattern": rule.pattern(),
                    "negated": rule.is_negated(),
                    "path": found.path,
                })
            });

            json!({
                "path": path,
                "isIgnored": gitignore.is_ignored(path, is_directory),
                "match": found,
            })
        })
        .collect();

    json!({ "rules": rules, "paths": paths })
}

fn gitignore_trim(input: &Value) -> Value {
    trim_trailing_spaces(text(&input["line"])).into()
}

fn scope_role(input: &Value) -> Value {
    Role::of_highlight_js(text(&input["scope"])).name().into()
}
