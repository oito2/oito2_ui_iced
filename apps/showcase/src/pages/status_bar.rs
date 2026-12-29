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
//! The StatusBar page: a bar with items at both ends.

use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::{icon, lucide};
use oito2_ui_iced::tokens::typography;
use oito2_ui_iced::widget::status_bar::status_bar;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("status_bar.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State;

/// A message of the page: it has none.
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
        // #region preview
        status_bar()
            .start_element(icon(lucide::CHECK).size(typography::FONT_SIZE_CAPTION))
            .start("Saved")
            .end("Line 12, column 4")
            .end("UTF-8"),
        // #endregion
    );

    doc::page(
        "StatusBar",
        "The thin bar at the bottom of a window, for the state of a document or a task.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "Put `status_bar` below the content of the window. `start` and `end` add texts \
                 in the small label style; `start_element` and `end_element` add anything \
                 else. The end items take at most half of the bar, and what doesn't fit is \
                 cut.",
            ),
            doc::code(ctx, "use oito2_ui_iced::widget::status_bar::status_bar;"),
            doc::note(
                "The bar shows nothing with touch sizes, so don't make it the only place of \
                 an action or of information the user needs.",
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::status_bar::status_bar",
                    "oito2_ui_iced::widget::status_bar::StatusBar",
                ],
            ),
        ],
    )
}
