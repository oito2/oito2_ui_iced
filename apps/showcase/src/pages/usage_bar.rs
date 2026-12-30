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

//! The UsageBar page: how much of a quota is in use.

use iced::widget::{column, row};
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::slider;
use oito2_ui_iced::widget::usage_bar::{usage_bar, usage_bar_bytes};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("usage_bar.rs");

/// The size of the drive of the example, in bytes.
const TOTAL: u64 = 15_000_000_000;

/// The state of the page.
#[derive(Debug)]
pub struct State {
    share: f32,
}

impl Default for State {
    fn default() -> Self {
        Self { share: 0.75 }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The share of the drive in use changed.
    Share(f32),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        Message::Share(share) => state.share = share,
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let used = (TOTAL as f64 * f64::from(state.share)) as u64;

    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview"],
        column![
            slider::slider(state.share)
                .range(0.0, 1.2)
                .on_change(Message::Share),
            // #region preview
            usage_bar_bytes(&ctx.l10n, used, TOTAL).title("Storage"),
            // #endregion
        ]
        .spacing(spacing::LG)
        .width(320),
    );

    let labels = doc::example(
        ctx,
        SOURCE,
        &["labels"],
        // #region labels
        column![
            usage_bar(&ctx.l10n, 0.42).title("Memory"),
            usage_bar(&ctx.l10n, 3.0).total(5.0).title("Projects"),
            usage_bar(&ctx.l10n, 0.95)
                .title("Battery")
                .label("Charge soon"),
        ]
        .spacing(spacing::LG)
        .width(320),
        // #endregion
    );

    let compact = doc::example(
        ctx,
        SOURCE,
        &["compact"],
        // #region compact
        row![usage_bar(&ctx.l10n, 0.8).title("Drive").compact(true)].width(160),
        // #endregion
    );

    doc::page(
        "UsageBar",
        "A bar that shows how much of a quota is in use, such as the storage of an account.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "The bar and its label take the warning tone from 70% of the total and the \
                 danger tone from 90%; `warning_at` and `danger_at` change the limits. Over \
                 the quota the bar stays full. `usage_bar_bytes` writes sizes, in the units \
                 of `units`.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::usage_bar::{usage_bar, usage_bar_bytes};",
            ),
            doc::heading("Examples"),
            doc::subheading("Labels"),
            doc::prose(
                "`usage_bar` takes a fraction and shows a percentage, or an amount of the \
                 `total`. `format` writes the amounts and `label` replaces them.",
            ),
            labels,
            doc::subheading("Compact"),
            doc::prose("`compact` is for navigation rails and side panes."),
            compact,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::usage_bar::usage_bar",
                    "oito2_ui_iced::widget::usage_bar::usage_bar_bytes",
                    "oito2_ui_iced::widget::usage_bar::UsageBar",
                ],
            ),
        ],
    )
}
