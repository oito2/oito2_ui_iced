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

//! The PropertyList page: labels and values in two columns.

use iced::widget::container;
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::property_list::{
    group, grouped_property_list, property, property_element, property_list,
};
use oito2_ui_iced::widget::status_pill::status_pill;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("property_list.rs");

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
        // #region preview
        grouped_property_list(
            &ctx.l10n,
            [
                group([
                    property("Name", "report.pdf"),
                    property("Size", "2.4 MB"),
                    property("Location", "/home/ana/report.pdf").copyable(true),
                ])
                .heading("General"),
                group([
                    property_element("State", status_pill("Synced").kind(InfoType::Success)),
                    property("Owner", "Ana"),
                ])
                .heading("Sharing"),
            ],
        ),
        // #endregion
    );

    let narrow = doc::example(
        ctx,
        SOURCE,
        &["narrow"],
        // #region narrow
        container(property_list(
            &ctx.l10n,
            [
                property("Name", "report.pdf"),
                property("Location", "/home/ana/report.pdf").copyable(true),
            ],
        ))
        .width(240),
        // #endregion
    );

    doc::page(
        "PropertyList",
        "Labels and values in two aligned columns, such as the details of a file.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "The labels take a column as wide as the widest of them, up to 40% of the \
                 width. `copyable` adds a button that copies the value; it shows while the \
                 pointer is over the row or it has the focus, and always with touch. A \
                 `property_element` shows any element, and `copy_text` gives the text to copy.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::property_list::{property, property_list};",
            ),
            doc::heading("Examples"),
            doc::subheading("Narrow"),
            doc::prose(
                "Below 360 pixels, or the width of `stacked_below`, each label sits above its \
                 value.",
            ),
            narrow,
            doc::heading("Keyboard"),
            doc::table(
                &["Key", "Action"],
                &[
                    vec!["Tab", "Moves through the copy buttons."],
                    vec!["Enter, Space", "Copies the value."],
                ],
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::property_list::property_list",
                    "oito2_ui_iced::widget::property_list::grouped_property_list",
                    "oito2_ui_iced::widget::property_list::PropertyList",
                    "oito2_ui_iced::widget::property_list::property",
                    "oito2_ui_iced::widget::property_list::property_element",
                    "oito2_ui_iced::widget::property_list::Property",
                    "oito2_ui_iced::widget::property_list::group",
                ],
            ),
        ],
    )
}
