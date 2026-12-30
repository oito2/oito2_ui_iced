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

//! The Sparkline page: small static charts.

use iced::widget::{column, text};
use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::theme::text::Class as TextClass;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::sparkline::{self, SparklineStats, SparklineType, sparkline};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("sparkline.rs");

/// The values of the examples.
const SPEEDS: [f64; 12] = [3.1, 4.0, 3.6, 5.2, 6.8, 6.1, 7.4, 5.9, 4.8, 6.3, 8.0, 7.2];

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
        column![
            sparkline(SPEEDS).show_last(true),
            sparkline(SPEEDS)
                .kind(SparklineType::Area)
                .tone(InfoType::Success),
            sparkline([3.0, -2.0, 4.0, 1.0, -4.0, 2.0, 5.0, -1.0])
                .kind(SparklineType::Bars)
                .tone(InfoType::Warning),
        ]
        .spacing(spacing::LG)
        .width(240),
        // #endregion
    );

    // #region summary
    let stats = SparklineStats::of(&SPEEDS);
    let summary = sparkline::describe(
        stats.as_ref(),
        sparkline::DEFAULT_TREND_THRESHOLD,
        &ctx.l10n,
    );
    let summary = column![
        sparkline(SPEEDS).show_min(true).show_max(true),
        text(summary).class(TextClass::Variant),
    ];
    // #endregion
    let summary = doc::example(
        ctx,
        SOURCE,
        &["summary"],
        summary.spacing(spacing::SM).width(320),
    );

    doc::page(
        "Sparkline",
        "A small static chart of a series of numbers, as a line, an area or bars.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "The values are evenly spaced, oldest first. The range goes from the lowest to \
                 the highest value, or from `min` to `max`; bars include zero. A value that is \
                 not finite is a gap. `show_min`, `show_max` and `show_last` mark values with \
                 a dot.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::sparkline::{SparklineType, sparkline};",
            ),
            doc::heading("Examples"),
            doc::subheading("In words"),
            doc::prose(
                "`SparklineStats` has the lowest, the highest and the last value and the trend, \
                 and `describe` writes them.",
            ),
            summary,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::sparkline::sparkline",
                    "oito2_ui_iced::widget::sparkline::Sparkline",
                    "oito2_ui_iced::widget::sparkline::SparklineType",
                    "oito2_ui_iced::widget::sparkline::SparklineStats",
                    "oito2_ui_iced::widget::sparkline::describe",
                ],
            ),
        ],
    )
}
