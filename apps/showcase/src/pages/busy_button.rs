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
//! The BusyButton page: buttons whose action is running.

use iced::widget::row;
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::busy::{busy_button, busy_label};
use oito2_ui_iced::widget::{button, toggles};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("busy_button.rs");

/// The state of the page.
#[derive(Debug)]
pub struct State {
    busy: bool,
}

impl Default for State {
    fn default() -> Self {
        Self { busy: true }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The buttons became busy, or idle again.
    Busy(bool),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Busy(busy) => state.busy = busy,
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let busy = state.busy;

    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        row![
            toggles::switch(busy).on_toggle(Message::Busy),
            // #region preview
            button::filled("Save")
                .icon(lucide::SAVE)
                .busy(busy)
                .on_press(Message::Busy(true)),
            button::outlined("Send")
                .busy(busy)
                .on_press(Message::Busy(true)),
            button::icon_button(lucide::REFRESH_CW)
                .tooltip("Refresh")
                .busy(busy)
                .on_press(Message::Busy(true)),
            // #endregion
        ]
        .align_y(iced::Alignment::Center)
        .spacing(spacing::MD),
    );

    let custom = doc::example(
        ctx,
        SOURCE,
        &["custom"],
        // #region custom
        busy_button(
            busy,
            button::button(busy_label(busy, "Any button")).on_press(Message::Busy(true)),
        ),
        // #endregion
    );

    doc::page(
        "BusyButton",
        "The busy state of a button: its action is running, so presses do nothing and a \
         spinner shows.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "Every button has `busy`. While it is true, a spinner takes the place of the \
                 icon, or of the label without one, and the pointer, touch, Enter and Space do \
                 nothing. The button keeps its colors, its size and its focus, unlike a \
                 disabled one.",
            ),
            doc::code(ctx, "use oito2_ui_iced::widget::{busy, button};"),
            doc::heading("Examples"),
            doc::subheading("Other buttons"),
            doc::prose(
                "`busy_button` around a button ignores the presses, and `busy_label` around \
                 its icon or its label shows the spinner.",
            ),
            custom,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::busy::busy_button",
                    "oito2_ui_iced::widget::busy::busy_label",
                ],
            ),
        ],
    )
}
