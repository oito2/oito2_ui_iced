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

//! The tokens in the types of Iced, and the colors written by hand.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use iced::font::Weight;
use oito2_ui_iced::animation;
use oito2_ui_iced::tokens::{motion, radius, size, typography};

#[test]
fn the_type_scale_has_its_line_heights_in_pixels() {
    let styles = [
        (typography::TITLE_LARGE, 22.0, 27.94, Weight::Semibold),
        (typography::TITLE_MEDIUM, 15.0, 22.0, Weight::Semibold),
        (typography::BODY_LARGE, 16.0, 24.0, Weight::Normal),
        (typography::BODY_SMALL, 13.0, 18.0, Weight::Normal),
        (typography::LABEL_SMALL, 12.0, 16.0, Weight::Medium),
    ];

    for (style, size, line_height, weight) in styles {
        assert_eq!(style.size, size);
        assert!((style.line_height - line_height).abs() < 0.001, "{style:?}");
        assert_eq!(style.weight, weight);
    }
}

#[test]
fn the_sizes_and_durations_are_those_of_the_product() {
    assert_eq!((size::BUTTON_HEIGHT, size::TITLE_BAR_HEIGHT), (40.0, 40.0));
    assert_eq!((size::ICON_SIZE, size::ICON_SIZE_LARGE), (16.0, 20.0));
    assert_eq!((radius::ROUND_XS, radius::ROUND_FULL), (4.0, 9999.0));
    assert_eq!(motion::DURATION_NORMAL, Duration::from_millis(160));
    assert!((animation::standard(0.2) - 0.5).abs() < 0.01);
}

/// The files that write colors by hand, with how many: the native window
/// buttons, the marks of the color picker and full transparency.
const LITERAL_COLORS: [(&str, usize); 3] = [
    ("oito2_ui_iced/src/theme/mod.rs", 1),
    ("oito2_ui_iced/src/widget/color_picker.rs", 2),
    ("oito2_ui_iced/src/window/control.rs", 7),
];

#[test]
fn colors_come_from_the_tokens() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the folder of the crates");
    let mut files = Vec::new();

    for entry in fs::read_dir(crates).expect("the crates").flatten() {
        let name = entry.file_name();

        if name != "oito2_ui_iced_themes" && name != "oito2_ui_iced_test_utils" {
            sources(&entry.path().join("src"), &mut files);
        }
    }

    let mut found: Vec<(String, usize)> = files
        .iter()
        .map(|file| {
            let path = file.strip_prefix(crates).expect("a file of the crates");
            let path = path.to_string_lossy().replace('\\', "/");

            (
                path,
                literal_colors(&fs::read_to_string(file).expect("a source")),
            )
        })
        .filter(|(_, count)| *count > 0)
        .collect();
    found.sort();

    let expected = LITERAL_COLORS.map(|(path, count)| (path.to_owned(), count));
    assert_eq!(found, expected);
}

/// Adds the Rust files under `folder` to `files`.
fn sources(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();

        if path.is_dir() {
            sources(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

/// How many lines of `source` build a color from a literal, outside the
/// comments and the unit tests at its end.
fn literal_colors(source: &str) -> usize {
    source
        .lines()
        .take_while(|line| *line != "#[cfg(test)]")
        .filter(|line| !line.trim_start().starts_with("//"))
        .filter(|line| {
            ["from_rgb8(", "from_rgba8(", "color!("].iter().any(|call| {
                line.split_once(call)
                    .is_some_and(|(_, rest)| rest.starts_with(|first: char| first.is_ascii_digit()))
            })
        })
        .count()
}
