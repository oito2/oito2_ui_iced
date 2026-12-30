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

//! The ShortcutsHelp page: the searchable list of keyboard shortcuts.

use iced::widget::container;
use iced::{Element, Length, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::shortcuts::{Command, Shortcut};
use oito2_ui_iced::widget::button;
use oito2_ui_iced::widget::shortcuts_help::{shortcuts_help, shortcuts_help_dialog};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("shortcuts_help.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State {
    query: String,
    open: bool,
    dialog_query: String,
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The query of the view changed.
    Query(String),
    /// Opens the dialog.
    Open,
    /// The query of the dialog changed.
    DialogQuery(String),
    /// Closes the dialog.
    Close,
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Query(query) => state.query = query,
        // #region dialog-update
        Message::Open => {
            state.open = true;
            state.dialog_query.clear();
        }
        Message::DialogQuery(query) => state.dialog_query = query,
        Message::Close => state.open = false,
        // #endregion
    }

    Task::none()
}

/// The commands of the page.
fn commands() -> Vec<Command<()>> {
    let command = |label: &str, group: &str, keys: &str| {
        let command = Command::new(label, label, ()).with_group(group);

        match Shortcut::parse(keys) {
            Ok(shortcut) => command.with_shortcut(shortcut),
            Err(_) => command,
        }
    };

    vec![
        command("New file", "File", "Mod+N"),
        command("Open file", "File", "Mod+O").with_description("Chooses a file of this device"),
        command("Save", "File", "Mod+S").with_enabled(false),
        command("Go to the start", "Navigation", "G H"),
        command("Search", "Navigation", "Mod+K"),
        command("Keyboard shortcuts", "Help", "F1"),
    ]
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let commands = commands();
    let commands: Vec<&Command<()>> = commands.iter().collect();

    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        // #region preview
        shortcuts_help(&ctx.l10n, &commands, &state.query, Message::Query),
        // #endregion
    );

    let dialog = doc::example(
        ctx,
        SOURCE,
        &["dialog", "dialog-update"],
        container(
            // #region dialog
            shortcuts_help_dialog(
                button::outlined("Show the shortcuts").on_press(Message::Open),
                &ctx.l10n,
                state.open,
                &commands,
                &state.dialog_query,
                Message::DialogQuery,
                Message::Close,
            ),
            // #endregion
        )
        .width(Length::Fill)
        .height(420),
    );

    doc::page(
        "ShortcutsHelp",
        "The keyboard shortcuts of an app in a searchable list, in a page or in a dialog.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`shortcuts_help` lists the commands that have a shortcut under the headings \
                 of their groups, in two columns where there is room. Disabled commands stay \
                 in place, dimmed. Typing keeps the commands whose label, description, group, \
                 keywords and key names contain every word. Pass every command of the app, \
                 such as those of `CommandRegistry::commands`.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::shortcuts_help::{shortcuts_help, shortcuts_help_dialog};",
            ),
            doc::heading("Examples"),
            doc::subheading("Dialog"),
            doc::prose(
                "`shortcuts_help_dialog` wraps the root of the view and shows the list over \
                 it while `open`. The application keeps whether it is open and its query. Open \
                 it with F1.",
            ),
            dialog,
            doc::heading("Keyboard"),
            doc::table(
                &["Key", "Action"],
                &[
                    vec![
                        "Down, Up",
                        "Moves the focus from the search field to the rows, and back.",
                    ],
                    vec!["Tab", "Moves through the search field and the rows."],
                    vec![
                        "Escape",
                        "Clears the search; on an empty field or on a row, closes the dialog.",
                    ],
                ],
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::shortcuts_help::shortcuts_help",
                    "oito2_ui_iced::widget::shortcuts_help::ShortcutsHelp",
                    "oito2_ui_iced::widget::shortcuts_help::shortcuts_help_dialog",
                    "oito2_ui_iced::widget::shortcuts_help::ShortcutsHelpDialog",
                ],
            ),
        ],
    )
}
