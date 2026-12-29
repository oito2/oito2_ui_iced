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
//! The Sidebar page: sections with titles, counts and a footer, and the
//! collapsed form.

use iced::widget::{column, container, row};
use iced::{Element, Length, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::island::island;
use oito2_ui_iced::widget::sidebar::{item, section, sidebar, sidebar_toggle};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("sidebar.rs");

/// The state of the page.
#[derive(Debug)]
pub struct State {
    place: &'static str,
    collapsed: bool,
    folders: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            place: "inbox",
            collapsed: false,
            folders: true,
        }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// A place was chosen.
    Open(&'static str),
    /// The sidebar collapsed or expanded.
    Toggle,
    /// The folders were shown or hidden.
    Folders,
    /// The "+" button was pressed.
    Add,
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Open(place) => state.place = place,
        Message::Toggle => state.collapsed = !state.collapsed,
        Message::Folders => state.folders = !state.folders,
        Message::Add => shell.toast("Folder added", InfoType::Success),
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let l10n = &ctx.l10n;

    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview", "toggle"],
        container(row![
            // #region preview
            sidebar(l10n, Some(state.place), Message::Open)
                .section(section([
                    item("inbox", lucide::INBOX, "Inbox").count(3),
                    item("sent", lucide::SEND, "Sent"),
                ]))
                .section(
                    section([
                        item("work", lucide::FOLDER, "Work"),
                        item("home", lucide::FOLDER, "Home"),
                    ])
                    .title("Folders")
                    .collapsible(state.folders, Message::Folders)
                    .on_add(Message::Add),
                )
                .footer(section([item("trash", lucide::TRASH, "Trash")]))
                .collapsed(state.collapsed),
            // #endregion
            island(
                column![
                    // #region toggle
                    sidebar_toggle(l10n, state.collapsed).on_press(Message::Toggle),
                    // #endregion
                    state.place,
                ]
                .spacing(spacing::MD),
            )
            .padding(spacing::LG),
        ])
        .width(Length::Fixed(520.0))
        .height(Length::Fixed(340.0)),
    );

    doc::page(
        "Sidebar",
        "The places of an application, in sections, beside its content.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`sidebar` highlights the item with the selected id and publishes the id of \
                 the item pressed. Its sections scroll between `header`, such as a search \
                 field, and `footer`, such as the settings.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::sidebar::{item, section, sidebar, sidebar_toggle};",
            ),
            doc::prose(
                "A section may have a `title`, a `collapsible` state that the application \
                 keeps, and a \"+\" button with `on_add`. An item may have a `count`, a \
                 `selected_icon` and a `trailing` element.",
            ),
            doc::heading("Collapsed"),
            doc::prose(
                "`collapsed` shrinks the sidebar from 220 to 56 pixels, with the labels as \
                 tooltips; `collapsed_header` takes the place of the header. \
                 `sidebar_toggle` is the button for the title bar.",
            ),
            doc::note(
                "In a narrow window, leave the sidebar out of the frame and show it in a \
                 `sheet` at the start side, as this showcase does.",
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::sidebar::sidebar",
                    "oito2_ui_iced::widget::sidebar::Sidebar",
                    "oito2_ui_iced::widget::sidebar::section",
                    "oito2_ui_iced::widget::sidebar::SidebarSection",
                    "oito2_ui_iced::widget::sidebar::item",
                    "oito2_ui_iced::widget::sidebar::SidebarItem",
                    "oito2_ui_iced::widget::sidebar::sidebar_toggle",
                ],
            ),
        ],
    )
}
