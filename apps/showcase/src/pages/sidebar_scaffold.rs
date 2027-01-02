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
//! The SidebarScaffold page.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length, Padding, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::theme::container::Class;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::island::island;
use oito2_ui_iced::widget::sidebar::{item, section, sidebar, sidebar_toggle};
use oito2_ui_iced::widget::sidebar_scaffold::{SidebarForm, sidebar_scaffold};
use oito2_ui_iced::widget::toggles::switch;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("sidebar_scaffold.rs");

/// The width of the example that stands for a narrow window.
const NARROW: f32 = 380.0;

/// The state of the page.
#[derive(Debug)]
pub struct State {
    place: &'static str,
    collapsed: bool,
    drawer: bool,
    narrow: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            place: "Inbox",
            collapsed: false,
            drawer: false,
            narrow: false,
        }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// A place was chosen.
    Open(&'static str),
    /// The sidebar collapsed or expanded.
    Collapse,
    /// The drawer opened or closed.
    Drawer(bool),
    /// The example became narrow or wide.
    Narrow(bool),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        // #region update
        Message::Open(place) => {
            state.place = place;
            state.drawer = false;
        }
        Message::Drawer(open) => state.drawer = open,
        // #endregion
        Message::Collapse => state.collapsed = !state.collapsed,
        Message::Narrow(narrow) => state.narrow = narrow,
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let l10n = ctx.l10n;

    // #region preview
    let window = sidebar_scaffold(
        state.drawer,
        move |_| {
            sidebar(&l10n, Some(state.place), Message::Open)
                .section(section([
                    item("Inbox", lucide::INBOX, "Inbox").count(3),
                    item("Sent", lucide::SEND, "Sent"),
                    item("Trash", lucide::TRASH, "Trash"),
                ]))
                .collapsed(state.collapsed)
        },
        |form| {
            container(island(text(state.place)).padding(spacing::LG))
                .padding(Padding {
                    top: 0.0,
                    right: spacing::SM,
                    bottom: spacing::SM,
                    left: match form {
                        SidebarForm::Inline => 0.0,
                        SidebarForm::Drawer => spacing::SM,
                    },
                })
                .into()
        },
    )
    .bar(move |form| {
        container(match form {
            SidebarForm::Inline => {
                sidebar_toggle(&l10n, state.collapsed).on_press(Message::Collapse)
            }
            SidebarForm::Drawer => sidebar_toggle(&l10n, true).on_press(Message::Drawer(true)),
        })
        .padding(spacing::XS)
        .into()
    })
    .on_close(Message::Drawer(false))
    .breakpoint(400.0);
    // #endregion

    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview", "update"],
        column![
            row![
                switch(state.narrow).on_toggle(Message::Narrow),
                "Narrow window",
            ]
            .spacing(spacing::SM)
            .align_y(Alignment::Center),
            container(Element::from(window))
                .class(Class::Frame)
                .width(if state.narrow {
                    Length::Fixed(NARROW)
                } else {
                    Length::Fixed(520.0)
                })
                .height(Length::Fixed(320.0)),
        ]
        .spacing(spacing::MD),
    );

    doc::page(
        "SidebarScaffold",
        "A window with a sidebar beside its content, or in a drawer when it is narrow.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`sidebar_scaffold` takes whether the drawer is open and two functions, for the \
                 sidebar and for the content, which get the `SidebarForm` of the window. `bar` \
                 adds a bar over both, such as the header bar with the button of the drawer.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::sidebar_scaffold::{SidebarForm, sidebar_scaffold};",
            ),
            doc::heading("The drawer"),
            doc::prose(
                "Below 620 pixels, or with touch, the sidebar goes whole to a drawer 280 pixels \
                 wide. `on_close` is published on Escape, on a click outside and when the \
                 window gets wide. Close the drawer also when an item is chosen. `breakpoint` \
                 changes the width, as in this example. The drawer covers the whole window of \
                 the application, and here the one of the showcase.",
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::sidebar_scaffold::sidebar_scaffold",
                    "oito2_ui_iced::widget::sidebar_scaffold::SidebarScaffold",
                    "oito2_ui_iced::widget::sidebar_scaffold::SidebarForm",
                ],
            ),
        ],
    )
}
