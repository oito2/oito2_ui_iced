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

//! Runs the conformance vectors of the OITO2 UI specification.
//!
//! A crate copies the suites it runs to `tests/vectors/` and lists them in
//! one table of [`Suite`]s, each with the function that answers its cases
//! and the cases it does not pass yet. [`run`] fails when a case outside the
//! pending list fails, and also when a pending case passes, so the list
//! always tells what is missing.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use iced::Color;
use oito2_ui_iced::theme::{Brightness, ColorRoles};
use serde_json::{Map, Value, json};

/// Answers a case: takes its `input` and returns what the specification
/// calls `expected`.
pub type Answer = fn(&Value) -> Value;

/// The most failing cases a message describes.
const SHOWN_CASES: usize = 20;

/// The most characters of an input a message shows.
const SHOWN_INPUT: usize = 300;

/// The most differences a message describes for one case.
const SHOWN_DIFFERENCES: usize = 4;

/// A suite of the conformance vectors, or a part of its results.
pub struct Suite {
    name: &'static str,
    answer: Option<Answer>,
    part: &'static str,
    pending: Vec<Pending>,
}

/// Cases of a suite that fail until a phase of the port.
struct Pending {
    phase: u32,
    cases: BTreeSet<usize>,
}

impl Suite {
    /// The suite `name`, such as `format/bytes`, answered by `answer`.
    #[must_use]
    pub fn new(name: &'static str, answer: Answer) -> Self {
        Self {
            name,
            answer: Some(answer),
            part: "",
            pending: Vec::new(),
        }
    }

    /// The suite `name`, which nothing answers before `phase`: all its cases
    /// are pending.
    #[must_use]
    pub fn missing(name: &'static str, phase: u32) -> Self {
        Self {
            name,
            answer: None,
            part: "",
            pending: vec![Pending {
                phase,
                cases: BTreeSet::new(),
            }],
        }
    }

    /// Compares only the part of the expected result at the JSON pointer
    /// `pointer`, such as `/initials`.
    #[must_use]
    pub fn part(mut self, pointer: &'static str) -> Self {
        self.part = pointer;
        self
    }

    /// Lists the cases that fail until `phase`, by their position in the
    /// file from 0: numbers and ranges separated by commas, such as
    /// `"0-3,8"`.
    #[must_use]
    pub fn pending(mut self, phase: u32, cases: &str) -> Self {
        self.pending.push(Pending {
            phase,
            cases: parse_cases(cases),
        });
        self
    }

    /// The name of the suite and the part compared.
    fn label(&self) -> String {
        format!("{}{}", self.name, self.part)
    }

    /// Runs the suite of the vectors in `folder` and returns the problems
    /// found.
    fn check(&self, folder: &Path) -> Vec<String> {
        let label = self.label();
        let suite = read(&folder.join(format!("{}.json", self.name)));
        let cases = suite["cases"].as_array().cloned().unwrap_or_default();
        let mut problems = Vec::new();

        if suite["suite"] != self.name || cases.is_empty() {
            problems.push(format!("{label}: the file is not the suite {}", self.name));
        }

        let Some(answer) = self.answer else {
            return problems;
        };

        let tolerance = suite["tolerance"].as_f64().unwrap_or(0.0);
        let mut failing = BTreeSet::new();
        let mut unexpected = Vec::new();
        let listed: BTreeSet<usize> = self
            .pending
            .iter()
            .flat_map(|pending| pending.cases.iter().copied())
            .collect();

        for (index, case) in cases.iter().enumerate() {
            let expected = case["expected"].pointer(self.part).unwrap_or(&Value::Null);
            let actual = answer(&case["input"]);
            let mut differences = Vec::new();

            compare("", expected, &actual, tolerance, &mut differences);

            if differences.is_empty() {
                continue;
            }

            failing.insert(index);

            if !listed.contains(&index) {
                let total = differences.len();
                differences.truncate(SHOWN_DIFFERENCES);

                if total > SHOWN_DIFFERENCES {
                    differences.push(format!("and {} more", total - SHOWN_DIFFERENCES));
                }

                let input: String = case["input"]
                    .to_string()
                    .chars()
                    .take(SHOWN_INPUT)
                    .collect();

                unexpected.push(format!(
                    "  case {index} {input}\n    {}",
                    differences.join("\n    ")
                ));
            }
        }

        if !unexpected.is_empty() {
            let total = unexpected.len();
            unexpected.truncate(SHOWN_CASES);
            let fresh: BTreeSet<usize> = failing.difference(&listed).copied().collect();

            problems.push(format!(
                "{label}: {total} of {} cases fail and are not pending: \"{}\"\n{}",
                cases.len(),
                format_cases(&fresh),
                unexpected.join("\n")
            ));
        }

        for pending in &self.pending {
            let passing: BTreeSet<usize> = pending.cases.difference(&failing).copied().collect();

            if !passing.is_empty() {
                problems.push(format!(
                    "{label}: the cases \"{}\", pending for phase {}, pass or don't exist; \
                     remove them from the list",
                    format_cases(&passing),
                    pending.phase
                ));
            }
        }

        problems
    }
}

/// Runs `suites` with the vectors in `folder`.
///
/// # Panics
///
/// Panics with every problem found: a case that fails and is not pending, a
/// pending case that passes, a file that no suite of the table runs and a
/// suite without a file.
pub fn run(folder: &str, suites: &[Suite]) {
    let folder = Path::new(folder);
    let files: BTreeSet<String> = suites_in(folder).into_iter().collect();
    let names: BTreeSet<String> = suites.iter().map(|suite| suite.name.to_owned()).collect();

    assert_eq!(
        names,
        files,
        "the suites of the table (left) are not the files in {} (right)",
        folder.display()
    );

    let problems: Vec<String> = suites
        .iter()
        .flat_map(|suite| suite.check(folder))
        .collect();

    assert!(problems.is_empty(), "\n{}", problems.join("\n\n"));
}

/// The names of the suites in the vectors folder `folder`, sorted.
#[must_use]
pub fn suites_in(folder: &Path) -> Vec<String> {
    let mut suites = Vec::new();

    for area in entries(folder).iter().filter(|path| path.is_dir()) {
        for file in entries(area) {
            if let (Some(area), Some(name)) = (area.file_name(), file.file_stem()) {
                suites.push(format!(
                    "{}/{}",
                    area.to_string_lossy(),
                    name.to_string_lossy()
                ));
            }
        }
    }

    suites.sort();
    suites
}

/// Reads the JSON file at `path`.
///
/// # Panics
///
/// Panics when the file can't be read or is not JSON.
#[must_use]
pub fn read(path: &Path) -> Value {
    let text = fs::read_to_string(path);
    assert!(text.is_ok(), "{} can't be read", path.display());
    let value = serde_json::from_str(&text.unwrap_or_default());
    assert!(value.is_ok(), "{} is not JSON", path.display());

    value.unwrap_or_default()
}

/// The paths in the folder `path`; none when it can't be read.
fn entries(path: &Path) -> Vec<std::path::PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect()
}

/// Adds the differences between `expected` and `actual` at `path` to
/// `differences`. Objects are compared key by key and numbers by value,
/// within `tolerance`.
fn compare(
    path: &str,
    expected: &Value,
    actual: &Value,
    tolerance: f64,
    differences: &mut Vec<String>,
) {
    let equal = match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => {
            let keys: BTreeSet<&String> = expected.keys().chain(actual.keys()).collect();

            for key in keys {
                compare(
                    &format!("{path}/{key}"),
                    expected.get(key).unwrap_or(&Value::Null),
                    actual.get(key).unwrap_or(&Value::Null),
                    tolerance,
                    differences,
                );
            }

            return;
        }
        (Value::Array(expected), Value::Array(actual)) => {
            expected.len() == actual.len()
                && expected.iter().zip(actual).all(|(expected, actual)| {
                    let mut inner = Vec::new();
                    compare("", expected, actual, tolerance, &mut inner);
                    inner.is_empty()
                })
        }
        (Value::Number(expected), Value::Number(actual)) => {
            match (expected.as_f64(), actual.as_f64()) {
                (Some(expected), Some(actual)) => (expected - actual).abs() <= tolerance,
                _ => expected == actual,
            }
        }
        _ => expected == actual,
    };

    if !equal {
        let path = if path.is_empty() {
            String::new()
        } else {
            format!("{path}: ")
        };

        differences.push(format!("{path}expected {expected}, got {actual}"));
    }
}

/// Reads a list of case numbers and ranges, such as `"0-3,8"`.
fn parse_cases(text: &str) -> BTreeSet<usize> {
    let mut cases = BTreeSet::new();

    for item in text.split(',') {
        let (first, last) = item.split_once('-').unwrap_or((item, item));
        let range = first
            .trim()
            .parse::<usize>()
            .ok()
            .zip(last.trim().parse().ok());
        assert!(range.is_some(), "{item:?} is not a case number or a range");

        if let Some((first, last)) = range {
            cases.extend(first..=last);
        }
    }

    cases
}

/// Writes `cases` in the form [`parse_cases`] reads.
fn format_cases(cases: &BTreeSet<usize>) -> String {
    let mut ranges: Vec<(usize, usize)> = Vec::new();

    for &case in cases {
        match ranges.last_mut() {
            Some((_, last)) if *last + 1 == case => *last = case,
            _ => ranges.push((case, case)),
        }
    }

    ranges
        .iter()
        .map(|(first, last)| {
            if first == last {
                first.to_string()
            } else {
                format!("{first}-{last}")
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// `color` as the vectors write it: `#RRGGBB`, with the alpha at the end
/// when it is translucent.
#[must_use]
pub fn hex(color: Color) -> String {
    let [r, g, b, a] = color.into_rgba8();

    if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

/// The color roles of a theme as the `schemes` suites write them.
#[must_use]
pub fn scheme(roles: &ColorRoles) -> Value {
    let mut scheme = Map::new();

    for (path, color) in colors(roles) {
        let color = Value::from(hex(color));

        match path.split_once('.') {
            Some((group, name)) => {
                scheme.entry(group).or_insert_with(|| json!({}))[name] = color;
            }
            None => {
                scheme.insert(path.to_owned(), color);
            }
        }
    }

    let brightness = match roles.brightness {
        Brightness::Light => "light",
        Brightness::Dark => "dark",
    };

    scheme.insert("brightness".to_owned(), brightness.into());
    scheme.insert("highContrast".to_owned(), roles.high_contrast.into());

    Value::Object(scheme)
}

/// Every color role, with its path in the vectors.
fn colors(roles: &ColorRoles) -> Vec<(&'static str, Color)> {
    vec![
        ("colorScheme.primary", roles.primary),
        ("colorScheme.onPrimary", roles.on_primary),
        ("colorScheme.primaryContainer", roles.primary_container),
        ("colorScheme.onPrimaryContainer", roles.on_primary_container),
        ("colorScheme.primaryFixed", roles.primary_fixed),
        ("colorScheme.primaryFixedDim", roles.primary_fixed_dim),
        ("colorScheme.onPrimaryFixed", roles.on_primary_fixed),
        (
            "colorScheme.onPrimaryFixedVariant",
            roles.on_primary_fixed_variant,
        ),
        ("colorScheme.secondary", roles.secondary),
        ("colorScheme.onSecondary", roles.on_secondary),
        ("colorScheme.secondaryContainer", roles.secondary_container),
        (
            "colorScheme.onSecondaryContainer",
            roles.on_secondary_container,
        ),
        ("colorScheme.secondaryFixed", roles.secondary_fixed),
        ("colorScheme.secondaryFixedDim", roles.secondary_fixed_dim),
        ("colorScheme.onSecondaryFixed", roles.on_secondary_fixed),
        (
            "colorScheme.onSecondaryFixedVariant",
            roles.on_secondary_fixed_variant,
        ),
        ("colorScheme.tertiary", roles.tertiary),
        ("colorScheme.onTertiary", roles.on_tertiary),
        ("colorScheme.tertiaryContainer", roles.tertiary_container),
        (
            "colorScheme.onTertiaryContainer",
            roles.on_tertiary_container,
        ),
        ("colorScheme.tertiaryFixed", roles.tertiary_fixed),
        ("colorScheme.tertiaryFixedDim", roles.tertiary_fixed_dim),
        ("colorScheme.onTertiaryFixed", roles.on_tertiary_fixed),
        (
            "colorScheme.onTertiaryFixedVariant",
            roles.on_tertiary_fixed_variant,
        ),
        ("colorScheme.error", roles.error),
        ("colorScheme.onError", roles.on_error),
        ("colorScheme.errorContainer", roles.error_container),
        ("colorScheme.onErrorContainer", roles.on_error_container),
        ("colorScheme.surface", roles.surface),
        ("colorScheme.onSurface", roles.on_surface),
        ("colorScheme.surfaceDim", roles.surface_dim),
        ("colorScheme.surfaceBright", roles.surface_bright),
        (
            "colorScheme.surfaceContainerLowest",
            roles.surface_container_lowest,
        ),
        (
            "colorScheme.surfaceContainerLow",
            roles.surface_container_low,
        ),
        ("colorScheme.surfaceContainer", roles.surface_container),
        (
            "colorScheme.surfaceContainerHigh",
            roles.surface_container_high,
        ),
        (
            "colorScheme.surfaceContainerHighest",
            roles.surface_container_highest,
        ),
        ("colorScheme.onSurfaceVariant", roles.on_surface_variant),
        ("colorScheme.outline", roles.outline),
        ("colorScheme.outlineVariant", roles.outline_variant),
        ("colorScheme.shadow", roles.shadow),
        ("colorScheme.scrim", roles.scrim),
        ("colorScheme.inverseSurface", roles.inverse_surface),
        ("colorScheme.onInverseSurface", roles.on_inverse_surface),
        ("colorScheme.inversePrimary", roles.inverse_primary),
        ("colorScheme.surfaceTint", roles.surface_tint),
        ("background", roles.background),
        ("chrome.background", roles.chrome.background),
        ("chrome.sidebar", roles.chrome.sidebar),
        ("chrome.mainbar", roles.chrome.mainbar),
        ("chrome.titleBar", roles.chrome.title_bar),
        ("chrome.dialog", roles.chrome.dialog),
        ("chrome.frame", roles.chrome.frame),
        ("chrome.island", roles.chrome.island),
        ("chrome.selection", roles.chrome.selection),
        ("chrome.onSelection", roles.chrome.on_selection),
        ("chrome.islandOutline", roles.chrome.island_outline),
        ("semantic.primaryText", roles.semantic.primary_text),
        ("semantic.errorText", roles.semantic.error_text),
        ("semantic.success", roles.semantic.success),
        ("semantic.warning", roles.semantic.warning),
        ("semantic.info", roles.semantic.info),
        ("semantic.link", roles.semantic.link),
        ("syntax.foreground", roles.syntax.foreground),
        ("syntax.comment", roles.syntax.comment),
        ("syntax.keyword", roles.syntax.keyword),
        ("syntax.string", roles.syntax.string),
        ("syntax.number", roles.syntax.number),
        ("syntax.function", roles.syntax.function),
        ("syntax.type", roles.syntax.r#type),
        ("syntax.tag", roles.syntax.tag),
        ("syntax.attribute", roles.syntax.attribute),
        ("syntax.constant", roles.syntax.constant),
        ("syntax.invalid", roles.syntax.invalid),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes a suite of the squares of 0 to 3 to a folder named `name` and
    /// returns the folder.
    fn folder(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("oito2-conformance-{name}"));
        let cases: Vec<Value> = (0..4)
            .map(|n| json!({ "input": n, "expected": { "square": n * n } }))
            .collect();
        let suite = json!({ "suite": "math/square", "cases": cases });

        fs::create_dir_all(folder.join("math")).expect("create the folder");
        fs::write(folder.join("math/square.json"), suite.to_string()).expect("write the suite");
        folder
    }

    fn square(input: &Value) -> Value {
        json!({ "square": input.as_f64().map(|n| n * n) })
    }

    /// Right for 0 and 2 only.
    fn double(input: &Value) -> Value {
        json!({ "square": input.as_f64().map(|n| n * 2.0) })
    }

    #[test]
    fn a_suite_passes_when_only_its_pending_cases_fail() {
        let folder = folder("passes");
        let folder = folder.to_str().expect("a UTF-8 path");

        run(folder, &[Suite::new("math/square", square)]);
        run(
            folder,
            &[Suite::new("math/square", double).pending(5, "1,3")],
        );
        run(folder, &[Suite::missing("math/square", 5)]);
    }

    #[test]
    fn a_failing_case_outside_the_list_is_a_problem() {
        let problems = Suite::new("math/square", double)
            .pending(5, "3")
            .check(&folder("fails"));

        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("not pending: \"1\""), "{problems:?}");
        assert!(
            problems[0].contains("/square: expected 1, got 2.0"),
            "{problems:?}"
        );
    }

    #[test]
    fn a_pending_case_that_passes_is_a_problem() {
        let problems = Suite::new("math/square", double)
            .pending(5, "0-3")
            .check(&folder("stale"));

        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("\"0,2\", pending for phase 5"));
    }

    #[test]
    #[should_panic(expected = "are not the files")]
    fn a_file_that_no_suite_runs_is_a_problem() {
        run(folder("unlisted").to_str().expect("a UTF-8 path"), &[]);
    }

    #[test]
    fn a_part_compares_one_field() {
        let suite = Suite::new("math/square", |input| json!(input.as_f64().map(|n| n * n)));

        assert!(suite.part("/square").check(&folder("part")).is_empty());
    }

    #[test]
    fn case_lists_are_written_as_they_are_read() {
        for text in ["0", "0-3,8", "1,3,5-6"] {
            assert_eq!(format_cases(&parse_cases(text)), text);
        }
    }
}
