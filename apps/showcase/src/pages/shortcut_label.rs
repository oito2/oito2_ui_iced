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

//! The ShortcutLabel page: keyboard shortcuts as key caps.

use iced::widget::row;
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::shortcuts::{OperatingSystem, Shortcut};
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::shortcut_label::shortcut_label;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("shortcut_label.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State;

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {}

/// Applies a message.
pub fn update(_state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {}
}

/// The page.
pub fn view<'a>(_state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    // #region preview
    let labels = ["Mod+K", "Mod+Shift+P", "Alt+Enter", "G H"]
        .iter()
        .filter_map(|text| Shortcut::parse(text).ok())
        .map(|shortcut| shortcut_label(&shortcut).into());
    // #endregion
    let preview = doc::example(ctx, SOURCE, &["preview"], row(labels).spacing(spacing::XL));

    // #region systems
    let systems = Shortcut::parse("Mod+Shift+K").ok().map(|shortcut| {
        row![
            shortcut_label(&shortcut).os(OperatingSystem::Linux),
            shortcut_label(&shortcut).os(OperatingSystem::Macos),
            shortcut_label(&shortcut).enabled(false),
        ]
        .spacing(spacing::XL)
    });
    // #endregion
    let systems = doc::example(ctx, SOURCE, &["systems"], row![systems]);

    doc::page(
        "ShortcutLabel",
        "A keyboard shortcut as key caps, in the notation of the system.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`shortcut_label` draws one cap per key on Linux and Windows, such as `Ctrl` \
                 `K`, and one cap per chord on Apple systems, such as `⌘K`. The chords of a \
                 sequence stand apart. The command palette, the command search and the \
                 shortcuts help use it.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::shortcut_label::shortcut_label;",
            ),
            doc::heading("Examples"),
            doc::subheading("Systems and disabled commands"),
            doc::prose(
                "`os` chooses the notation of another system, and `enabled(false)` dims the \
                 label of a command that can't run.",
            ),
            systems,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::shortcut_label::shortcut_label",
                    "oito2_ui_iced::widget::shortcut_label::ShortcutLabel",
                ],
            ),
        ],
    )
}
