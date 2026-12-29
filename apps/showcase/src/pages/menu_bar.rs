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
//! The MenuBar page: menus with shortcuts and submenus, and the collapsed
//! form.

use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::menu::{item, separator, submenu};
use oito2_ui_iced::widget::menu_bar::{menu, menu_bar};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("menu_bar.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State {
    open: Option<usize>,
    collapsed_open: Option<usize>,
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// A menu of the preview opened, or all closed.
    Open(Option<usize>),
    /// The collapsed bar opened or closed.
    OpenCollapsed(Option<usize>),
    /// An item was chosen.
    Action(&'static str),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Open(open) => state.open = open,
        Message::OpenCollapsed(open) => state.collapsed_open = open,
        Message::Action(action) => shell.toast(action, InfoType::Success),
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let l10n = &ctx.l10n;

    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        // #region preview
        menu_bar(l10n, state.open, Message::Open)
            .menu(menu(
                "File",
                [
                    item("New")
                        .icon(lucide::FILE_PLUS)
                        .shortcut("Ctrl+N")
                        .on_press(Message::Action("New file")),
                    submenu(
                        "Open recent",
                        [
                            item("Report.odt").on_press(Message::Action("Report.odt")),
                            item("Budget.ods").on_press(Message::Action("Budget.ods")),
                        ],
                    )
                    .icon(lucide::FOLDER_OPEN),
                    separator(),
                    item("Print"),
                ],
            ))
            .menu(menu(
                "Edit",
                [
                    item("Undo")
                        .shortcut("Ctrl+Z")
                        .on_press(Message::Action("Undone")),
                    item("Redo").shortcut("Ctrl+Shift+Z"),
                ],
            ))
            .collapsed(false),
        // #endregion
    );
    let collapsed = doc::example(
        ctx,
        SOURCE,
        &["collapsed"],
        // #region collapsed
        menu_bar(l10n, state.collapsed_open, Message::OpenCollapsed)
            .menu(menu(
                "File",
                [item("New").on_press(Message::Action("New file"))],
            ))
            .menu(menu(
                "Edit",
                [item("Undo").on_press(Message::Action("Undone"))],
            ))
            .collapsed(true),
        // #endregion
    );

    doc::page(
        "MenuBar",
        "The menus of an application in a row of buttons, for the start of its title bar.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`menu_bar` shows one button per `menu`. The application keeps the index of \
                 the open one, which `on_open` changes. While a menu is open, the pointer over \
                 another button opens its menu.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::menu::{item, separator, submenu};\n\
                 use oito2_ui_iced::widget::menu_bar::{menu, menu_bar};",
            ),
            doc::prose(
                "The items are those of the `menu` module. `shortcut` shows the keys of a \
                 command, which the application answers to, and `submenu` opens another menu \
                 beside its item.",
            ),
            doc::heading("Examples"),
            doc::subheading("Collapsed"),
            doc::prose(
                "With less than 600 pixels of room, and with touch sizes, the bar becomes one \
                 button with every menu as a submenu. `collapsed` sets the form.",
            ),
            collapsed,
            doc::heading("Keyboard"),
            doc::table(
                &["Key", "Action"],
                &[
                    vec!["Enter, Space", "Opens the focused menu or the chosen item."],
                    vec!["Up, Down", "Move between the items."],
                    vec![
                        "Right",
                        "Opens the submenu of the item, or the next menu of the bar.",
                    ],
                    vec!["Left", "Closes the submenu, or opens the previous menu."],
                    vec!["Escape", "Closes the submenu, then the menu."],
                ],
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::menu_bar::menu_bar",
                    "oito2_ui_iced::widget::menu_bar::MenuBar",
                    "oito2_ui_iced::widget::menu_bar::menu",
                    "oito2_ui_iced::widget::menu::submenu",
                    "oito2_ui_iced::widget::menu::Item",
                ],
            ),
        ],
    )
}
