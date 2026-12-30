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

//! The ShortcutRecorder page: a field that records a shortcut.

use iced::widget::{column, text};
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::shortcuts::Shortcut;
use oito2_ui_iced::theme::text::Class as TextClass;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::shortcut_recorder::shortcut_recorder;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("shortcut_recorder.rs");

/// The state of the page.
#[derive(Debug)]
pub struct State {
    search: Option<Shortcut>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            search: Shortcut::parse("Mod+Shift+K").ok(),
        }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// A shortcut was recorded, or cleared.
    Search(Option<Shortcut>),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        // #region update
        Message::Search(shortcut) => state.search = shortcut,
        // #endregion
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview", "update"],
        column![
            text("Shortcut of the search").class(TextClass::Variant),
            // #region preview
            shortcut_recorder(&ctx.l10n, state.search.as_ref()).on_change(Message::Search),
            // #endregion
        ]
        .spacing(spacing::SM),
    );

    let disabled = doc::example(
        ctx,
        SOURCE,
        &["disabled"],
        // #region disabled
        shortcut_recorder(&ctx.l10n, state.search.as_ref()),
        // #endregion
    );

    doc::page(
        "ShortcutRecorder",
        "A field that records a keyboard shortcut, for the keyboard settings of an app.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "While it records, the next key with its modifiers becomes the shortcut, and \
                 the keys reach nothing else. Command on Apple systems and Control elsewhere \
                 are recorded as `Mod`, so the shortcut works on every system. The application \
                 keeps the shortcut; `conflicts` tells whether it clashes with those of other \
                 commands.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::shortcut_recorder::shortcut_recorder;",
            ),
            doc::heading("Examples"),
            doc::subheading("Disabled"),
            doc::prose("Without `on_change` the recorder is disabled."),
            disabled,
            doc::heading("Keyboard"),
            doc::table(
                &["Key", "Action"],
                &[
                    vec!["Enter, Space", "Starts recording."],
                    vec!["Escape", "While recording, cancels."],
                    vec![
                        "Backspace, Delete",
                        "While recording, without modifiers, clears the shortcut.",
                    ],
                    vec!["Any other key", "While recording, becomes the shortcut."],
                ],
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::shortcut_recorder::shortcut_recorder",
                    "oito2_ui_iced::widget::shortcut_recorder::ShortcutRecorder",
                    "oito2_ui_iced::shortcuts::conflicts",
                ],
            ),
        ],
    )
}
