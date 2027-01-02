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

//! The FieldLabel page.

use iced::widget::{column, container};
use iced::{Element, Length, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::field_label::field_label;
use oito2_ui_iced::widget::rating::rating;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("field_label.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State {
    stars: f32,
    left: bool,
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The rating changed.
    Stars(f32),
    /// The focus left the rating.
    Left,
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Stars(stars) => state.stars = stars,
        Message::Left => state.left = true,
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let error = (state.left && state.stars == 0.0).then_some("Choose at least one star");

    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        container(
            column![
                // #region preview
                field_label("Your rating", rating(state.stars).on_change(Message::Stars))
                    .helper("How was the trip?")
                    .error(error)
                    .on_blur(Message::Left),
                field_label("Average", rating(4.0)).enabled(false),
                // #endregion
            ]
            .spacing(spacing::LG),
        )
        .width(Length::Fixed(360.0)),
    );

    doc::page(
        "FieldLabel",
        "The label of a field, above it and outside its border.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "The fields of the library have `label`, `error` and `on_blur` of their own. \
                 `field_label` gives the same label, helper and error text to any other control.",
            ),
            doc::code(ctx, "use oito2_ui_iced::widget::field_label::field_label;"),
            doc::heading("Leaving the field"),
            doc::prose(
                "`on_blur` is published when the focus leaves the control, which is when a field \
                 first shows its error. Tab to the stars and then past them without choosing any. \
                 For a control that opens a panel, `open` tells that the focus in the panel has \
                 not left the field.",
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::field_label::field_label",
                    "oito2_ui_iced::widget::field_label::FieldLabel",
                ],
            ),
        ],
    )
}
