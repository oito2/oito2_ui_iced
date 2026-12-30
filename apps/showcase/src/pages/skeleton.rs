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
//! The Skeleton page: placeholders shown while content loads.

use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::tokens::{spacing, typography};
use oito2_ui_iced::widget::{avatar, skeleton, styled_text, toggles};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("skeleton.rs");

/// The width of the examples.
const WIDTH: f32 = 360.0;

/// The state of the page.
#[derive(Debug)]
pub struct State {
    loading: bool,
}

impl Default for State {
    fn default() -> Self {
        Self { loading: true }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The content started to load, or was loaded.
    Loading(bool),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Loading(loading) => state.loading = loading,
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        container(
            column![
                // #region preview
                skeleton::rectangle(120.0),
                row![skeleton::circle(40.0), skeleton::text(3)].spacing(spacing::MD),
                // #endregion
            ]
            .spacing(spacing::MD),
        )
        .width(Length::Fixed(WIDTH)),
    );

    let switcher = {
        // #region switcher
        skeleton::switcher(
            state.loading,
            row![skeleton::circle(40.0), skeleton::text(2)].spacing(spacing::MD),
            row![
                avatar::avatar().name("Ana Souza"),
                column![
                    styled_text("Ana Souza", typography::TITLE_SMALL),
                    styled_text("Design", typography::BODY_SMALL),
                ],
            ]
            .spacing(spacing::MD)
            .align_y(Alignment::Center),
        )
        // #endregion
    };
    let switcher = doc::example(
        ctx,
        SOURCE,
        &["switcher"],
        column![
            row![
                toggles::switch(state.loading).on_toggle(Message::Loading),
                styled_text("Loading", typography::BODY_MEDIUM),
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            switcher,
        ]
        .spacing(spacing::LG)
        .width(Length::Fixed(WIDTH)),
    );

    doc::page(
        "Skeleton",
        "Placeholder shapes shown while content loads, and the change from them to the \
         content.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`text`, `circle` and `rectangle` are shapes to lay out like the content they \
                 stand for. All of them fade with the same pulse, which stands still with \
                 reduced motion.",
            ),
            doc::code(ctx, "use oito2_ui_iced::widget::skeleton;"),
            doc::heading("Examples"),
            doc::subheading("Switcher"),
            doc::prose(
                "`switcher` shows the skeletons while it is loading and the content after \
                 that. The content gets neither events nor focus while it is hidden.",
            ),
            switcher,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::skeleton::text",
                    "oito2_ui_iced::widget::skeleton::circle",
                    "oito2_ui_iced::widget::skeleton::rectangle",
                    "oito2_ui_iced::widget::skeleton::Skeleton",
                    "oito2_ui_iced::widget::skeleton::switcher",
                ],
            ),
        ],
    )
}
