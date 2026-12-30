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
//! The StatusPage page: messages for places without content to show.

use iced::widget::container;
use iced::{Element, Length, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::widget::button;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::status_page::status_page;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("status_page.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State;

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The action was pressed.
    Add,
}

/// Applies a message.
pub fn update(_state: &mut State, message: Message, shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Add => shell.toast("Choose the files to add", InfoType::Information),
    }

    Task::none()
}

/// The page.
pub fn view<'a>(_state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        container(
            // #region preview
            status_page("No files yet")
                .icon(lucide::FOLDER_OPEN)
                .description("Files that you add show up here.")
                .action(button::filled("Add files").on_press(Message::Add)),
            // #endregion
        )
        .width(Length::Fill)
        .height(320),
    );

    let compact = doc::example(
        ctx,
        SOURCE,
        &["compact"],
        container(
            // #region compact
            status_page("No results")
                .icon(lucide::SEARCH)
                .description("Try another word.")
                .compact(true),
            // #endregion
        )
        .width(240)
        .height(200),
    );

    doc::page(
        "StatusPage",
        "A centered message for a page or a pane without content to show, such as an empty \
         folder or a failed load.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`status_page` takes a title and any of an `icon`, a `description`, actions and \
                 other `content`. It fills the space there is and scrolls what doesn't fit. \
                 Inside a page that scrolls, give it a `height`.",
            ),
            doc::code(ctx, "use oito2_ui_iced::widget::status_page::status_page;"),
            doc::heading("Examples"),
            doc::subheading("Compact"),
            doc::prose("`compact` has a smaller icon and title, for sidebars and small panes."),
            compact,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::status_page::status_page",
                    "oito2_ui_iced::widget::status_page::StatusPage",
                ],
            ),
        ],
    )
}
