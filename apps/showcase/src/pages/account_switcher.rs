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

//! The AccountSwitcher page: the account in use and a menu to change it.

use iced::widget::container;
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::widget::account_switcher::{Account, account, account_switcher};
use oito2_ui_iced::widget::avatar::Status;
use oito2_ui_iced::widget::menu;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("account_switcher.rs");

/// One of the switchers of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switcher {
    /// The switcher of the preview.
    Preview,
    /// The compact switcher.
    Compact,
}

/// The state of the page.
#[derive(Debug, Default)]
pub struct State {
    open: Option<Switcher>,
    current: usize,
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The menu of a switcher opened, or closed when `false`.
    Open(Switcher, bool),
    /// The account at an index was chosen.
    Switch(usize),
    /// "Add account" was chosen.
    Add,
    /// "Manage accounts" was chosen.
    Manage,
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Open(switcher, open) => state.open = open.then_some(switcher),
        Message::Switch(index) => state.current = index,
        Message::Add | Message::Manage => {}
    }

    Task::none()
}

// #region accounts
/// The accounts of the examples.
fn accounts() -> [Account; 3] {
    [
        account("Ana Souza")
            .subtitle("ana@example.com")
            .status(Status::Online)
            .count(3),
        account("Design team").subtitle("design@example.com"),
        account("Personal").count(120),
    ]
}
// #endregion

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let preview = doc::example(
        ctx,
        SOURCE,
        &["accounts", "preview"],
        // #region preview
        container(
            account_switcher(&ctx.l10n, accounts(), state.current)
                .open(state.open == Some(Switcher::Preview))
                .on_open_change(|open| Message::Open(Switcher::Preview, open))
                .on_select(Message::Switch)
                .on_add(Message::Add)
                .actions([menu::item("Manage accounts").on_press(Message::Manage)]),
        )
        .width(260),
        // #endregion
    );

    let compact = doc::example(
        ctx,
        SOURCE,
        &["compact"],
        // #region compact
        account_switcher(&ctx.l10n, accounts(), state.current)
            .compact(true)
            .open(state.open == Some(Switcher::Compact))
            .on_open_change(|open| Message::Open(Switcher::Compact, open))
            .on_select(Message::Switch),
        // #endregion
    );

    doc::page(
        "AccountSwitcher",
        "The account in use, with a menu to switch to another one.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "The application keeps the index of the current account and whether the menu is \
                 open. The button fits the leading place of a navigation rail or page. `on_add` \
                 shows \"Add account\", and `actions` adds items at the end of the menu.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::account_switcher::{account, account_switcher};",
            ),
            doc::heading("Examples"),
            doc::subheading("Compact"),
            doc::prose(
                "Below 160 pixels of width, or with `compact`, only the avatar shows, with the \
                 count over its corner and the name as a tooltip.",
            ),
            compact,
            doc::heading("Keyboard"),
            doc::table(
                &["Key", "Action"],
                &[
                    vec!["Enter, Space, Down", "Open the menu."],
                    vec!["Up, Down, Home, End", "Move through the menu."],
                    vec!["Escape, Tab", "Close the menu."],
                ],
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::account_switcher::account_switcher",
                    "oito2_ui_iced::widget::account_switcher::AccountSwitcher",
                    "oito2_ui_iced::widget::account_switcher::account",
                    "oito2_ui_iced::widget::account_switcher::Account",
                ],
            ),
        ],
    )
}
