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
//! The Island page: a card with a page header, and two islands side by side.

use iced::widget::{column, container, row};
use iced::{Element, Length, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::theme::container::Class;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::button::icon_button;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::island::{island, page_header};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("island.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State;

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The action of the header was used.
    Added,
}

/// Applies a message.
pub fn update(_state: &mut State, message: Message, shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Added => shell.toast("Task added", InfoType::Success),
    }

    Task::none()
}

/// `content` over the frame color of a window.
fn frame<'a>(content: impl Into<Element<'a, Message, Theme>>) -> Element<'a, Message, Theme> {
    container(content)
        .padding(spacing::SM)
        .width(Length::Fill)
        .height(Length::Fixed(200.0))
        .class(Class::Frame)
        .into()
}

/// The page.
pub fn view<'a>(_state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        frame(
            // #region preview
            island(
                column![
                    page_header("Today").subtitle("2 tasks").action(
                        icon_button(lucide::PLUS)
                            .tooltip("Add a task")
                            .on_press(Message::Added),
                    ),
                    "Water the plants",
                    "Call the bank",
                ]
                .spacing(spacing::MD),
            )
            .padding(spacing::LG),
            // #endregion
        ),
    );

    let pair = doc::example(
        ctx,
        SOURCE,
        &["pair"],
        frame(
            // #region pair
            row![
                island("Content").padding(spacing::LG),
                island("Details").padding(spacing::LG).width(180),
            ]
            .spacing(spacing::SM),
            // #endregion
        ),
    );

    doc::page(
        "Island",
        "A card of content over the frame of a window, and the header that names it.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "An application in the frame and islands layout draws its title bar, sidebar \
                 and status bar in the frame color, `Class::Frame`, and puts its content on \
                 islands. `island` fills the room it gets; `width`, `height`, `padding` and \
                 `color` change that.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::island::{island, page_header};",
            ),
            doc::prose(
                "`page_header` shows the title of a page with `subtitle` below it, `leading` \
                 before it, such as a back button, and any `action` at the end.",
            ),
            doc::note(
                "The outline of an island shows only at high contrast; at the standard \
                 contrast the color alone sets it apart from the frame.",
            ),
            doc::heading("Examples"),
            doc::subheading("Side by side"),
            doc::prose("Leave the small spacing between islands and around them."),
            pair,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::island::island",
                    "oito2_ui_iced::widget::island::Island",
                    "oito2_ui_iced::widget::island::page_header",
                    "oito2_ui_iced::widget::island::PageHeader",
                ],
            ),
        ],
    )
}
