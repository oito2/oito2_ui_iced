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

//! Code blocks: the copy button, line numbers, plain text for unknown
//! languages, recoloring on a theme change, the width and golden
//! snapshots. Run with `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens
//! with `OITO2_UPDATE_GOLDENS=1`.

use oito2_ui_iced_test_utils as support;

use iced::advanced::clipboard::{Clipboard, Kind};
use iced::advanced::renderer::Headless;
use iced::{Event, Length, Point, Settings, Size, mouse};
use iced_test::runtime::user_interface::{self, UserInterface};
use iced_test::simulator::Simulator;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::tokens::{size, spacing};
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::{Element, Theme};
use oito2_ui_iced_syntax::code_block::{self, CodeBlock};
use oito2_ui_iced_syntax::font;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Copied,
}

/// The code of the golden snapshots of `oito2_ui`.
const CODE: &str = "@override
String greet(String name, {int times = 2}) {
  final text = 'Hello, $name!'; // 42
  return List.filled(times, text).join(' ');
}";

/// The simulator settings with Inter and JetBrains Mono.
fn settings() -> Settings {
    let mut settings = support::settings();
    settings
        .fonts
        .extend(font::JETBRAINS_MONO_FONTS.into_iter().map(Into::into));
    settings
}

fn block(code: &str) -> CodeBlock<'_, Message> {
    code_block::code_block(&Localizations::en(), code)
}

/// The center of the copy button of a block at the origin `width` wide.
fn copy_button_center(width: f32) -> Point {
    let half = size::BUTTON_HEIGHT / 2.0;
    Point::new(width - spacing::XS - half, spacing::XS + half)
}

#[derive(Default)]
struct Recording(Option<String>);

impl Clipboard for Recording {
    fn read(&self, _kind: Kind) -> Option<String> {
        None
    }

    fn write(&mut self, kind: Kind, contents: String) {
        assert_eq!(kind, Kind::Standard);
        self.0 = Some(contents);
    }
}

/// Clicks at `point` of `element` in a 400 by 200 window and returns what
/// was written to the clipboard and the published messages.
fn click(element: Element<'_, Message>, point: Point) -> (Option<String>, Vec<Message>) {
    // Loads the fonts of the settings into the text stack.
    let empty: Element<'_, Message> = block("").into();
    let _ = Simulator::with_settings(settings(), empty);

    let backend = std::env::var("ICED_TEST_BACKEND").ok();
    let mut renderer =
        iced_test::futures::futures::executor::block_on(<iced::Renderer as Headless>::new(
            oito2_ui_iced::font::INTER,
            iced::Pixels(16.0),
            backend.as_deref(),
        ))
        .expect("headless renderer");

    let mut ui = UserInterface::build(
        element,
        Size::new(400.0, 200.0),
        user_interface::Cache::default(),
        &mut renderer,
    );

    let mut clipboard = Recording::default();
    let mut messages = Vec::new();

    let _ = ui.update(
        &[
            Event::Mouse(mouse::Event::CursorMoved { position: point }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ],
        mouse::Cursor::Available(point),
        &mut renderer,
        &mut clipboard,
        &mut messages,
    );

    (clipboard.0, messages)
}

#[test]
fn the_copy_button_copies_the_whole_code() {
    let code = "fn main() {\n    println!(\"hi\");\n}";
    let element = block(code)
        .language("rust")
        .on_copied(Message::Copied)
        .width(300)
        .into();

    let (copied, messages) = click(element, copy_button_center(300.0));

    assert_eq!(copied.as_deref(), Some(code));
    assert_eq!(messages, vec![Message::Copied]);
}

#[test]
fn the_copy_button_can_be_hidden() {
    let element = block("print(1)")
        .copy_button(false)
        .on_copied(Message::Copied)
        .width(300)
        .into();

    let (copied, messages) = click(element, copy_button_center(300.0));

    assert_eq!(copied, None);
    assert!(messages.is_empty());
}

#[test]
fn line_numbers_count_every_line() {
    let numbered: Element<'_, Message> = block("a\nb\nc").line_numbers(true).into();
    let mut ui = Simulator::with_settings(settings(), numbered);
    assert!(ui.find("1\n2\n3").is_ok());

    let plain: Element<'_, Message> = block("a\nb\nc").into();
    let mut ui = Simulator::with_settings(settings(), plain);
    assert!(ui.find("1\n2\n3").is_err());
}

fn pixels(element: Element<'_, Message>, theme: &Theme, name: &str) -> support::Image {
    let mut ui = Simulator::with_size(settings(), (300.0, 80.0), element);
    support::pixels(&ui.snapshot(theme).expect("snapshot"), name)
}

#[test]
fn unknown_languages_show_plain_text() {
    let code = "fn main() { let x = 42; }";
    let theme = Theme::dark();

    let plain = pixels(block(code).into(), &theme, "plain");
    let unknown = pixels(
        block(code).language("no-such-language").into(),
        &theme,
        "unknown",
    );
    let plaintext = pixels(
        block(code).language("plaintext").into(),
        &theme,
        "plaintext",
    );
    let rust = pixels(block(code).language("rust").into(), &theme, "rust");

    assert!(support::difference(&plain, &unknown) == 0.0);
    assert!(support::difference(&plain, &plaintext) == 0.0);
    assert!(support::difference(&plain, &rust) > 0.0);
}

#[test]
fn code_past_the_highlight_limit_shows_plain() {
    // 25 UTF-16 code units and 26 bytes.
    let code = "fn main() { let é = 42; }";
    let theme = Theme::dark();
    let rust = |limit| {
        pixels(
            block(code)
                .language("rust")
                .max_highlight_length(limit)
                .into(),
            &theme,
            "limited",
        )
    };
    let plain = pixels(block(code).into(), &theme, "plain");

    assert!(support::difference(&plain, &rust(24)) == 0.0);
    assert!(support::difference(&plain, &rust(25)) > 0.0);
}

#[test]
fn the_block_has_room_for_its_copy_button() {
    let framed: Element<'_, Message> = iced::widget::container(block("x").padding(0))
        .id("block")
        .into();
    let mut ui = Simulator::with_settings(settings(), framed);
    let bounds = ui
        .find(iced::widget::Id::new("block"))
        .expect("block")
        .bounds();

    assert_eq!(bounds.height, size::BUTTON_HEIGHT + 2.0 * spacing::XS);
}

#[test]
fn a_theme_change_recolors_the_code() {
    let view = || block("let x = 42; // answer").language("rust").into();

    let mut ui = Simulator::with_size(settings(), (300.0, 80.0), view());
    let _ = ui.snapshot(&Theme::light()).expect("light snapshot");
    let redrawn = support::pixels(&ui.snapshot(&Theme::dark()).expect("snapshot"), "redrawn");

    let fresh = pixels(view(), &Theme::dark(), "fresh");

    assert!(support::difference(&redrawn, &fresh) == 0.0);
}

#[test]
fn the_block_is_as_wide_as_its_code_up_to_the_available_width() {
    let framed = |code| -> Element<'_, Message> {
        iced::widget::container(block(code).copy_button(false))
            .id("block")
            .into()
    };
    let long_code = "x".repeat(200);
    let short = Simulator::with_size(settings(), (400.0, 100.0), framed("x"));
    let long = Simulator::with_size(settings(), (400.0, 100.0), framed(&long_code));

    for (mut ui, expected) in [(short, None), (long, Some(400.0))] {
        let bounds = ui
            .find(iced::widget::Id::new("block"))
            .expect("block")
            .bounds();

        match expected {
            Some(width) => assert_eq!(bounds.width, width),
            None => assert!(bounds.width < 100.0, "{}", bounds.width),
        }
    }
}

#[test]
fn highlighted_lines_outside_the_code_are_ignored() {
    let theme = Theme::light();
    let lines = |lines: &[usize]| {
        pixels(
            block("a\nb").highlighted_lines(lines.to_vec()).into(),
            &theme,
            "lines",
        )
    };
    let none = lines(&[]);

    assert!(support::difference(&none, &lines(&[0, 3])) == 0.0);
    assert!(support::difference(&none, &lines(&[2])) > 0.0);
    assert!(support::difference(&lines(&[2]), &lines(&[2, 0, 2, 9])) == 0.0);
}

#[test]
fn highlighted_lines_keep_the_size_of_the_block() {
    let bounds = |lines: Vec<usize>| {
        let framed: Element<'_, Message> =
            iced::widget::container(block("a\nb\nc").highlighted_lines(lines))
                .id("block")
                .into();
        let mut ui = Simulator::with_settings(settings(), framed);
        ui.find(iced::widget::Id::new("block"))
            .expect("block")
            .bounds()
    };

    assert_eq!(bounds(vec![]), bounds(vec![1, 3]));
}

/// A golden snapshot of `element` in a window of `size`.
fn snapshot(element: Element<'_, Message>, size: (f32, f32), theme: &Theme, name: &str) {
    let mut ui = Simulator::with_size(settings(), size, element);
    ui.point_at(Point::new(size.0 - 1.0, size.1 - 1.0));
    let snapshot = ui.snapshot(theme).expect("snapshot");

    support::golden!(&snapshot, name);
}

fn golden_block() -> Element<'static, Message> {
    block(CODE).language("dart").line_numbers(true).into()
}

#[test]
fn code_block_light() {
    snapshot(
        golden_block(),
        (560.0, 200.0),
        &Theme::light(),
        "code_block_light",
    );
}

#[test]
fn code_block_dark() {
    snapshot(
        golden_block(),
        (560.0, 200.0),
        &Theme::dark(),
        "code_block_dark",
    );
}

/// Highlighted lines: the first and the third, and right to left.
fn highlighted() -> Element<'static, Message> {
    iced::widget::column![
        block(CODE)
            .language("dart")
            .line_numbers(true)
            .highlighted_lines([1, 3])
            .width(Length::Fill),
        block("first\nsecond")
            .highlighted_lines([2])
            .direction(ReadingDirection::RightToLeft)
            .width(Length::Fill),
    ]
    .spacing(12)
    .padding(12)
    .into()
}

#[test]
fn code_block_highlighted_lines() {
    for (theme, name) in [
        (Theme::light(), "code_block_highlighted_light"),
        (Theme::dark(), "code_block_highlighted_dark"),
    ] {
        snapshot(highlighted(), (460.0, 230.0), &theme, name);
    }
}

#[test]
fn code_block_long_line() {
    let code = "SELECT id, name, email, created_at, updated_at FROM users WHERE active = TRUE ORDER BY name;\nLIMIT 10;";
    let element = iced::widget::container(block(code).language("sql").width(Length::Fill))
        .padding(16)
        .into();

    snapshot(
        element,
        (360.0, 140.0),
        &Theme::dark(),
        "code_block_long_line",
    );
}
