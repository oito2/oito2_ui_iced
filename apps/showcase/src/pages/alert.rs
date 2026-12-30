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
//! The Alert page: message boxes with actions, and stacks of them.

use iced::widget::{column, container};
use iced::{Element, Length, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::alert::{alert, alert_stack};
use oito2_ui_iced::widget::button;
use oito2_ui_iced::widget::info::InfoType;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("alert.rs");

/// The width of the example alerts.
const WIDTH: f32 = 440.0;

/// The state of the page.
#[derive(Debug)]
pub struct State {
    /// The key and the kind of each alert of the stack.
    alerts: Vec<(usize, InfoType)>,
    next: usize,
    expanded: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            alerts: InfoType::ALL.into_iter().enumerate().collect(),
            next: InfoType::ALL.len(),
            expanded: false,
        }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// An action was pressed.
    Retry,
    /// An alert was added to the stack.
    Added,
    /// The alert with this key was dismissed.
    Dismissed(usize),
    /// The stack was expanded or collapsed.
    Expanded(bool),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Retry => shell.toast("Trying again", InfoType::Information),
        Message::Added => {
            let kind = InfoType::ALL[state.next % InfoType::ALL.len()];

            state.alerts.push((state.next, kind));
            state.next += 1;
        }
        Message::Dismissed(key) => state.alerts.retain(|(other, _)| *other != key),
        Message::Expanded(expanded) => state.expanded = expanded,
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
        container(
            // #region preview
            alert(InfoType::Danger)
                .title("Sync failed")
                .message("The server did not answer. Your changes are kept on this device.")
                .action("Retry", Message::Retry),
            // #endregion
        )
        .width(Length::Fixed(WIDTH)),
    );

    let compact = doc::example(
        ctx,
        SOURCE,
        &["compact"],
        container(
            // #region compact
            alert(InfoType::Information)
                .title("Update available")
                .compact(true)
                .action("Restart", Message::Retry),
            // #endregion
        )
        .width(Length::Fixed(WIDTH)),
    );

    let stack = {
        // #region stack
        let alerts = state.alerts.iter().map(|(key, kind)| {
            let alert = alert(*kind)
                .title(kind.label(l10n))
                .message(format!("The message number {}.", key + 1))
                .on_dismiss(l10n, Message::Dismissed(*key));

            (*key, alert)
        });

        alert_stack(l10n, alerts)
            .expanded(state.expanded)
            .on_expand(Message::Expanded)
        // #endregion
    };
    let stack = doc::example(
        ctx,
        SOURCE,
        &["stack"],
        column![
            button::outlined("Add an alert").on_press(Message::Added),
            stack
        ]
        .spacing(spacing::MD)
        .width(Length::Fixed(WIDTH)),
    );

    doc::page(
        "Alert",
        "A message box with actions and a dismiss button, and a stack that shows the most \
         urgent ones first.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`alert` takes an `InfoType`, which picks the icon and the tint, and any of a \
                 `title`, a `message` and actions. `action` adds a text button in the color of \
                 the kind, and `action_element` any other element. With `on_dismiss`, the alert \
                 has a dismiss button.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::alert::{alert, alert_stack};\n\
                 use oito2_ui_iced::widget::info::InfoType;",
            ),
            doc::heading("Examples"),
            doc::subheading("Compact"),
            doc::prose("`compact` puts everything on one row, with less padding."),
            compact,
            doc::subheading("Stack"),
            doc::prose(
                "`alert_stack` takes alerts with a key each, in the order they were added. It \
                 sorts them by urgency and shows three, or `max_visible`; the button below \
                 counts the others. Added alerts grow in and removed ones shrink out. The \
                 application keeps whether the stack is `expanded`.",
            ),
            stack,
            doc::note(
                "While an alert shrinks out, it shows its title and its message, but not its \
                 actions. Iced 0.14 cannot fade a widget, so the change is only in the height.",
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::alert::alert",
                    "oito2_ui_iced::widget::alert::Alert",
                    "oito2_ui_iced::widget::alert::alert_stack",
                    "oito2_ui_iced::widget::alert::AlertStack",
                ],
            ),
        ],
    )
}
