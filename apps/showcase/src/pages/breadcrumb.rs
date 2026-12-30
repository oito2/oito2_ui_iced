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

//! The Breadcrumb page: the path to the current location.

use iced::widget::{column, container, text};
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::theme::text::Class as TextClass;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::breadcrumb::{breadcrumb, item};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("breadcrumb.rs");

/// The folder the page starts in.
const START: &str = "Home/Documents/Projects/Reports";

/// The state of the page.
#[derive(Debug)]
pub struct State {
    path: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            path: START.to_owned(),
        }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The segment at an index was chosen.
    Open(usize),
    /// A path was typed.
    Go(String),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Open(index) => {
            let segments: Vec<&str> = state.path.split('/').take(index + 1).collect();
            state.path = segments.join("/");
        }
        Message::Go(path) => {
            let segments: Vec<&str> = path.split('/').filter(|name| !name.is_empty()).collect();
            state.path = if segments.is_empty() {
                START.to_owned()
            } else {
                segments.join("/")
            };
        }
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        column![
            // #region preview
            breadcrumb(
                &ctx.l10n,
                state.path.split('/').enumerate().map(|(index, name)| {
                    if index == 0 {
                        item(name).icon(lucide::HOUSE)
                    } else {
                        item(name)
                    }
                }),
            )
            .on_select(Message::Open)
            .on_submit(Message::Go),
            // #endregion
            text(&state.path).class(TextClass::Variant),
        ]
        .spacing(spacing::LG),
    );

    let narrow = doc::example(
        ctx,
        SOURCE,
        &["narrow"],
        // #region narrow
        container(
            breadcrumb(
                &ctx.l10n,
                ["Home", "Documents", "Projects", "Reports", "2026"].map(item),
            )
            .on_select(Message::Open),
        )
        .width(260),
        // #endregion
    );

    doc::page(
        "Breadcrumb",
        "The path from the root to the current location, with a button for each step.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`on_select` gets the index of the chosen segment; the last one is the current \
                 location and is plain text. With `on_submit`, the edit button and a click on \
                 the empty area turn the bar into a text field with the `path`.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::breadcrumb::{breadcrumb, item};",
            ),
            doc::heading("Examples"),
            doc::subheading("Narrow"),
            doc::prose(
                "Where the segments don't fit, the ones after the first move into the menu of \
                 a \u{2026} button, as few as needed.",
            ),
            narrow,
            doc::heading("Keyboard"),
            doc::table(
                &["Key", "Action"],
                &[
                    vec!["Left, Right", "Move between the buttons."],
                    vec!["Enter, Space", "Activate the button."],
                    vec!["Enter, in the field", "Submits the path."],
                    vec!["Escape, in the field", "Cancels the edit."],
                ],
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::breadcrumb::breadcrumb",
                    "oito2_ui_iced::widget::breadcrumb::Breadcrumb",
                    "oito2_ui_iced::widget::breadcrumb::item",
                    "oito2_ui_iced::widget::breadcrumb::BreadcrumbItem",
                    "oito2_ui_iced::widget::breadcrumb::collapse",
                ],
            ),
        ],
    )
}
