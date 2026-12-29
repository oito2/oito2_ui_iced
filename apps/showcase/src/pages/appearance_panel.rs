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
//! The AppearancePanel page: the panel of the appearance settings, and groups
//! of settings of an application.

use iced::{Element, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::preferences::AppearancePreferences;
use oito2_ui_iced::widget::preferences::{
    appearance_panel, preferences_group, preferences_row, switch_row,
};
use oito2_ui_iced::widget::segment_group::{segment, segment_group};

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("appearance_panel.rs");

/// The state of the page.
#[derive(Debug, Default)]
pub struct State {
    chosen: AppearancePreferences,
    alerts: bool,
    minutes: u8,
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The appearance changed.
    Appearance(AppearancePreferences),
    /// The alerts were switched.
    Alerts(bool),
    /// The time of the alerts changed.
    Minutes(u8),
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    match message {
        // #region update
        Message::Appearance(chosen) => state.chosen = chosen,
        // #endregion
        Message::Alerts(alerts) => state.alerts = alerts,
        Message::Minutes(minutes) => state.minutes = minutes,
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let preview = doc::example(
        ctx,
        SOURCE,
        &["preview", "update"],
        // #region preview
        appearance_panel(&ctx.l10n, state.chosen, Message::Appearance).decoration(true),
        // #endregion
    );
    let group = doc::example(
        ctx,
        SOURCE,
        &["group"],
        // #region group
        preferences_group()
            .title("Alerts")
            .row(switch_row("Show alerts", state.alerts, Message::Alerts))
            .row(
                preferences_row(
                    "Time",
                    segment_group(
                        [segment(0, "On time"), segment(10, "10 minutes")],
                        Some(state.minutes),
                    )
                    .on_change(Message::Minutes),
                )
                .subtitle("When an event starts"),
            ),
        // #endregion
    );

    doc::page(
        "AppearancePanel",
        "The settings of the appearance of an application, and groups for its own settings.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "`appearance_panel` shows an `AppearancePreferences` and publishes the new one \
                 after each change. The application keeps it in its state, builds its theme \
                 from it and saves it.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::preferences::AppearancePreferences;\n\
                 use oito2_ui_iced::widget::preferences::appearance_panel;",
            ),
            doc::prose(
                "`oito2_ui_iced_settings::theme_with_preferences` gives the theme of the \
                 preferences under the settings of the system. `to_json` and `from_json` turn \
                 them into text and back; a key that is missing or unknown takes its default.",
            ),
            doc::code(
                ctx,
                "let saved = std::fs::read_to_string(path).unwrap_or_default();\n\
                 let chosen = AppearancePreferences::from_json(&saved).unwrap_or_default();\n\
                 std::fs::write(path, chosen.to_json())?;",
            ),
            doc::note(
                "`decoration` adds the choice of who draws the title bar, for applications \
                 that apply it with `WindowState::set_decoration_mode`. The panel above \
                 changes nothing: the settings of this showcase use the same panel.",
            ),
            doc::heading("Examples"),
            doc::subheading("Settings of the application"),
            doc::prose(
                "`preferences_group` holds rows below a heading. `preferences_row` puts a \
                 control at the end of the row, or below the title where there is no room, \
                 and `switch_row` toggles from the whole row. `section` adds a group to the \
                 panel.",
            ),
            group,
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::preferences::AppearancePreferences",
                    "oito2_ui_iced::preferences::ThemeMode",
                    "oito2_ui_iced::widget::preferences::appearance_panel",
                    "oito2_ui_iced::widget::preferences::AppearancePanel",
                    "oito2_ui_iced::widget::preferences::preferences_group",
                    "oito2_ui_iced::widget::preferences::PreferencesGroup",
                    "oito2_ui_iced::widget::preferences::preferences_row",
                    "oito2_ui_iced::widget::preferences::PreferencesRow",
                    "oito2_ui_iced::widget::preferences::switch_row",
                    "oito2_ui_iced_settings::with_preferences",
                    "oito2_ui_iced_settings::theme_with_preferences",
                ],
            ),
        ],
    )
}
