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
//! The StatusPill page: compact labels for the state of an item.

use iced::widget::row;
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::status_pill::status_pill;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("status_pill.rs");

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
    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        row![
            // #region preview
            status_pill("Draft"),
            status_pill("Synced")
                .kind(InfoType::Success)
                .tooltip("Last sync: 2 minutes ago"),
            status_pill("Offline")
                .kind(InfoType::Danger)
                .icon(lucide::X),
            status_pill("Syncing")
                .kind(InfoType::Information)
                .busy(true),
            // #endregion
        ]
        .spacing(spacing::SM),
    );

    doc::page(
        "StatusPill",
        "A compact rounded label for the state of an item, with a dot, an icon or a spinner.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`status_pill` is neutral until `kind` tints it. `icon` replaces the dot, and \
                 `busy` shows a spinner in its place. `tooltip` adds details, such as the time \
                 of the last sync.",
            ),
            doc::code(ctx, "use oito2_ui_iced::widget::status_pill::status_pill;"),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::status_pill::status_pill",
                    "oito2_ui_iced::widget::status_pill::StatusPill",
                ],
            ),
        ],
    )
}
