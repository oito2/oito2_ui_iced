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
//! Long texts in a narrow window, at the normal and at twice the text size:
//! they end with an ellipsis inside their component. Run with
//! `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens with
//! `OITO2_UPDATE_GOLDENS=1`.

#![cfg(feature = "svg")]

use iced::Length;
use iced::widget::{column, container};
use iced_test::simulator::Simulator;
use oito2_ui_iced::appearance::{self, Appearance};
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::theme::container::Class;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::{sidebar, status_bar, steps, tab_bar};
use oito2_ui_iced::{Element, Theme};
use oito2_ui_iced_test_utils as support;

const LONG: &str = "A long label that does not fit in this window";

fn view() -> Element<'static, usize> {
    let tabs = |direction| {
        tab_bar::tab_bar(
            [
                tab_bar::tab(LONG).icon(lucide::INBOX),
                tab_bar::tab("Two"),
                tab_bar::tab(LONG),
            ],
            1,
        )
        .direction(direction)
        .on_select(|index| index)
    };

    container(
        column![
            tabs(ReadingDirection::LeftToRight),
            tabs(ReadingDirection::RightToLeft),
            steps::steps(
                [
                    steps::step(LONG).description(LONG),
                    steps::step("Two").description("Short"),
                    steps::step(LONG),
                ],
                1,
            ),
            status_bar::status_bar().start(LONG).end(LONG),
            sidebar::sidebar(&Localizations::en(), Some(0), |index: usize| index)
                .section(
                    sidebar::section([
                        sidebar::item(0, lucide::INBOX, LONG).count(1200),
                        sidebar::item(1, lucide::SEND, "Sent"),
                    ])
                    .title(LONG)
                    .collapsible(true, 0),
                )
                .footer(sidebar::section([sidebar::item(2, lucide::TRASH, LONG)])),
        ]
        .spacing(spacing::SM),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .class(Class::Background)
    .into()
}

fn snapshot(name: &str, text_scale: f32, height: f32) {
    appearance::set(Appearance {
        text_scale,
        ..Appearance::DEFAULT
    });

    let mut ui = Simulator::with_size(support::settings(), (360.0, height), view());
    let snapshot = ui.snapshot(&Theme::light()).expect("snapshot");
    appearance::set(Appearance::DEFAULT);

    support::golden!(&snapshot, name);
}

#[test]
fn long_texts_end_with_an_ellipsis() {
    snapshot("narrow_long_texts", 1.0, 480.0);
}

#[test]
fn large_long_texts_end_with_an_ellipsis() {
    snapshot("narrow_long_texts_large", 2.0, 700.0);
}
