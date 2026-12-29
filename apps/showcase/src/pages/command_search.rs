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
//! The CommandSearch page: the button that opens the command palette.

use iced::widget::container;
use iced::{Element, Task};

use crate::catalog::Action;
use crate::catalog::Shell;
use crate::doc::{self, Context};
use oito2_ui_iced::Theme;
use oito2_ui_iced::shortcuts::Shortcut;
use oito2_ui_iced::widget::command_search::command_search;

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("command_search.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State;

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// A button was pressed.
    Open,
}

/// Applies a message.
pub fn update(_state: &mut State, message: Message, shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Open => shell.request(Action::OpenPalette),
    }

    Task::none()
}

/// The page.
pub fn view<'a>(_state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let l10n = &ctx.l10n;

    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        // #region preview
        command_search(l10n).on_press(Message::Open),
        // #endregion
    );
    let custom = doc::example(
        ctx,
        SOURCE,
        &["custom"],
        // #region custom
        command_search(l10n)
            .hint("Go to a file")
            .shortcut(Shortcut::parse("Mod+P").ok())
            .on_press(Message::Open),
        // #endregion
    );
    let compact = doc::example(
        ctx,
        SOURCE,
        &["compact"],
        // #region compact
        container(command_search(l10n).on_press(Message::Open)).width(120),
        // #endregion
    );

    doc::page(
        "CommandSearch",
        "A button in the look of a search field that opens the command palette.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "Put `command_search` in the middle of a header bar with `title_element`, and \
                 open a `command_palette` on its message. The keys it shows are a label: the \
                 command registry of the application answers to them.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::command_search::command_search;",
            ),
            doc::heading("Examples"),
            doc::subheading("Hint and keys"),
            doc::prose("`hint` and `shortcut` replace the localized text and the keys."),
            custom,
            doc::subheading("Little room"),
            doc::prose(
                "With less than 160 pixels, and with touch sizes, the button shows only its \
                 icon, with the hint as its tooltip.",
            ),
            compact,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::command_search::command_search",
                    "oito2_ui_iced::widget::command_search::CommandSearch",
                ],
            ),
        ],
    )
}
