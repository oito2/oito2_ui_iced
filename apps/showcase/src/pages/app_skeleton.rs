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
//! The App Skeleton page: the zones of an application in a miniature window.

use iced::widget::{column, container, row};
use iced::{Element, Length, Padding, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::theme::container::Class;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::button::icon_button;
use oito2_ui_iced::widget::command_search::command_search;
use oito2_ui_iced::widget::island::{island, page_header};
use oito2_ui_iced::widget::menu::item;
use oito2_ui_iced::widget::menu_bar::{menu, menu_bar};
use oito2_ui_iced::widget::sidebar::{self, sidebar, sidebar_toggle};
use oito2_ui_iced::widget::status_bar::status_bar;
use oito2_ui_iced::window::{Labels, header_bar};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("app_skeleton.rs");

/// The state of the page.
#[derive(Debug)]
pub struct State {
    menu: Option<usize>,
    place: &'static str,
    collapsed: bool,
    details: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            menu: None,
            place: "Today",
            collapsed: false,
            details: true,
        }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// A window button of the miniature was used.
    Window,
    /// A menu opened, or all closed.
    Menu(Option<usize>),
    /// A place of the sidebar was chosen.
    Open(&'static str),
    /// The sidebar collapsed or expanded.
    Sidebar,
    /// The context panel was shown or hidden.
    Details,
    /// Something of the miniature that does nothing was used.
    Nothing,
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Menu(open) => state.menu = open,
        Message::Open(place) => state.place = place,
        Message::Sidebar => state.collapsed = !state.collapsed,
        Message::Details => state.details = !state.details,
        Message::Window | Message::Nothing => {}
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let l10n = &ctx.l10n;

    // #region bar
    let bar = header_bar(|_| Message::Window)
        .frame()
        .start(sidebar_toggle(l10n, state.collapsed).on_press(Message::Sidebar))
        .start(
            menu_bar(l10n, state.menu, Message::Menu)
                .menu(menu("File", [item("New").on_press(Message::Nothing)]))
                .menu(menu("Edit", [item("Undo").on_press(Message::Nothing)]))
                .collapsed(false),
        )
        .title_element(command_search(l10n).on_press(Message::Nothing))
        .labels(Labels::new(l10n));
    // #endregion

    // #region sidebar
    let places = sidebar(l10n, Some(state.place), Message::Open)
        .section(sidebar::section([
            sidebar::item("Today", lucide::SUN, "Today").count(2),
            sidebar::item("Calendar", lucide::CALENDAR, "Calendar"),
        ]))
        .collapsed(state.collapsed)
        .width(180.0);
    // #endregion

    // #region content
    let (glyph, label) = if state.details {
        (lucide::PANEL_RIGHT_CLOSE, "Hide details")
    } else {
        (lucide::PANEL_RIGHT_OPEN, "Show details")
    };
    let content = island(
        page_header(state.place)
            .subtitle("2 tasks")
            .action(icon_button(glyph).tooltip(label).on_press(Message::Details)),
    )
    .padding(spacing::LG);
    let details = state
        .details
        .then(|| island("Details").padding(spacing::LG).width(140));
    // #endregion

    // #region window
    let window = container(column![
        bar,
        row![
            places,
            container(row![content, details].spacing(spacing::SM)).padding(Padding {
                right: spacing::SM,
                bottom: spacing::SM,
                ..Padding::ZERO
            }),
        ]
        .height(Length::Fill),
        status_bar().start("Synced").end("Work week"),
    ])
    .class(Class::Frame);
    // #endregion

    let preview = doc::example(
        ctx,
        SOURCE,
        &["bar", "sidebar", "content", "window"],
        container(window).height(Length::Fixed(420.0)),
    );

    doc::page(
        "App Skeleton",
        "The five zones of an application: the title bar, the sidebar, the content, the \
         context panel and the status bar.",
        [
            preview,
            doc::heading("The five zones"),
            doc::prose(
                "The title bar, the sidebar and the status bar form the frame, in one color. \
                 The content and the context panel are islands over it, a small spacing apart \
                 and away from the edges.",
            ),
            doc::table(
                &["Zone", "Widgets"],
                &[
                    vec![
                        "Title bar",
                        "`header_bar` with `frame`, `sidebar_toggle`, `menu_bar` and \
                         `command_search`",
                    ],
                    vec!["Sidebar", "`sidebar`, 220 pixels wide, 56 when collapsed"],
                    vec!["Content", "`island` with a `page_header`"],
                    vec!["Context panel", "`island`, shown on demand"],
                    vec!["Status bar", "`status_bar`, 26 pixels tall"],
                ],
            ),
            doc::heading("Narrow windows"),
            doc::prose(
                "Read the width with `iced::widget::responsive`. Below about 620 pixels, open \
                 the sidebar in a `sheet` at the start side from the toggle. The menu bar and \
                 the command search shrink to buttons by themselves.",
            ),
        ],
    )
}
