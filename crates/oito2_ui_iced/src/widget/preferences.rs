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
//! Groups of settings, and the panel where a user chooses the appearance of
//! the application.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::preferences::AppearancePreferences;
//! use oito2_ui_iced::widget::preferences;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Appearance(AppearancePreferences),
//! }
//!
//! # fn view<'a>(chosen: AppearancePreferences) -> oito2_ui_iced::Element<'a, Message> {
//! preferences::appearance_panel(&Localizations::en(), chosen, Message::Appearance).into()
//! # }
//! ```

use std::rc::Rc;

use iced::widget::text::{self, Fragment, IntoFragment};
use iced::widget::{Column, Row, container, rule};
use iced::{Length, Padding};

use super::arrange::wrap;
use super::containers::{border_container, tile};
use super::controls::{color_disk, exclude_focus};
use super::segment_group::{segment, segment_group};
use super::styled_text;
use super::toggles::switch;
use super::touch_target::{is_touch, touch_target};
use crate::appearance::{self, Density, Roundness};
use crate::l10n::{AccentColor, Localizations};
use crate::preferences::{AppearancePreferences, ThemeMode};
use crate::tokens::{Accent, size, typography};
use crate::window::DecorationMode;
use crate::{Element, Theme};

/// How much wider than a large icon the accent disks are.
const DISK_EXTRA: f32 = 4.0;

/// A titled list of settings. See [`preferences_group`].
pub struct PreferencesGroup<'a, Message> {
    title: Option<Fragment<'a>>,
    rows: Vec<Element<'a, Message>>,
}

/// An empty group of settings: rows in a bordered box, separated by
/// dividers, below a heading. It fills the available width.
pub fn preferences_group<'a, Message>() -> PreferencesGroup<'a, Message> {
    PreferencesGroup {
        title: None,
        rows: Vec::new(),
    }
}

impl<'a, Message> PreferencesGroup<'a, Message> {
    /// Sets the heading.
    #[must_use]
    pub fn title(mut self, title: impl IntoFragment<'a>) -> Self {
        self.title = Some(title.into_fragment());
        self
    }

    /// Adds `row`, usually a [`preferences_row`] or a [`switch_row`].
    #[must_use]
    pub fn row(mut self, row: impl Into<Element<'a, Message>>) -> Self {
        self.rows.push(row.into());
        self
    }
}

impl<'a, Message: 'a> From<PreferencesGroup<'a, Message>> for Element<'a, Message> {
    fn from(group: PreferencesGroup<'a, Message>) -> Self {
        let spacing = appearance::spacing();
        let heading = group.title.map(|title| {
            container(styled_text(title, typography::TITLE_MEDIUM)).padding(Padding {
                left: spacing.xs,
                bottom: spacing.sm,
                ..Padding::ZERO
            })
        });
        let mut rows = Column::new().width(Length::Fill);

        for (index, row) in group.rows.into_iter().enumerate() {
            if index > 0 {
                rows = rows.push(rule::horizontal(1));
            }
            rows = rows.push(row);
        }

        // The rows stay inside the 1-pixel border.
        Column::new()
            .push(heading)
            .push(border_container(rows).padding(1).width(Length::Fill))
            .width(Length::Fill)
            .into()
    }
}

/// A setting with its control. See [`preferences_row`].
pub struct PreferencesRow<'a, Message> {
    title: Fragment<'a>,
    subtitle: Option<Fragment<'a>>,
    control: Element<'a, Message>,
}

/// A setting called `title` with `control` at the end of the row, or below
/// the title where they don't fit side by side.
pub fn preferences_row<'a, Message>(
    title: impl IntoFragment<'a>,
    control: impl Into<Element<'a, Message>>,
) -> PreferencesRow<'a, Message> {
    PreferencesRow {
        title: title.into_fragment(),
        subtitle: None,
        control: control.into(),
    }
}

impl<'a, Message> PreferencesRow<'a, Message> {
    /// Shows `subtitle`, which explains the setting, below the title.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl IntoFragment<'a>) -> Self {
        self.subtitle = Some(subtitle.into_fragment());
        self
    }
}

impl<'a, Message: 'a> From<PreferencesRow<'a, Message>> for Element<'a, Message> {
    fn from(row: PreferencesRow<'a, Message>) -> Self {
        let spacing = appearance::spacing();
        let texts = Column::new()
            .push(styled_text(row.title, typography::BODY_LARGE))
            .push(row.subtitle.map(|subtitle| {
                styled_text(subtitle, typography::BODY_SMALL).style(|theme: &Theme| text::Style {
                    color: Some(theme.roles().on_surface_variant),
                })
            }));

        container(wrap(texts, row.control, spacing.lg, spacing.sm))
            .padding(Padding::from([spacing.md, spacing.lg]))
            .width(Length::Fill)
            .into()
    }
}

/// A setting called `title` that is on or off. The whole row toggles the
/// switch at its end and is one stop of the Tab key; `on_toggle` gets the
/// new state.
pub fn switch_row<'a, Message: Clone + 'a>(
    title: impl IntoFragment<'a>,
    on: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    let message = on_toggle(!on);

    tile()
        .title(title)
        .trailing(exclude_focus(switch(on).on_toggle(on_toggle)))
        .on_press(message)
        .into()
}

/// The accent as the texts name it.
fn accent_color(accent: Accent) -> AccentColor {
    match accent {
        Accent::Blue => AccentColor::Blue,
        Accent::Cyan => AccentColor::Cyan,
        Accent::Green => AccentColor::Green,
        Accent::Orange => AccentColor::Orange,
        Accent::Purple => AccentColor::Purple,
        Accent::Pink => AccentColor::Pink,
    }
}

/// The panel of the appearance settings. See [`appearance_panel`].
pub struct AppearancePanel<'a, Message> {
    localizations: Localizations,
    preferences: AppearancePreferences,
    on_change: Rc<dyn Fn(AppearancePreferences) -> Message + 'a>,
    decoration: bool,
    sections: Vec<Element<'a, Message>>,
}

/// The settings of the appearance of an application: the light or dark
/// style, high contrast, the accent color, the corners and the spacing, in
/// the language of `localizations`. Each change publishes `on_change` with
/// the new preferences; the application applies and saves them.
///
/// With the touch density, which has a fixed spacing, the spacing isn't
/// offered. The panel doesn't scroll by itself.
pub fn appearance_panel<'a, Message>(
    localizations: &Localizations,
    preferences: AppearancePreferences,
    on_change: impl Fn(AppearancePreferences) -> Message + 'a,
) -> AppearancePanel<'a, Message> {
    AppearancePanel {
        localizations: *localizations,
        preferences,
        on_change: Rc::new(on_change),
        decoration: false,
        sections: Vec::new(),
    }
}

impl<'a, Message> AppearancePanel<'a, Message> {
    /// Sets whether the panel offers who draws the decoration of the window
    /// (false by default), for applications that apply that choice.
    #[must_use]
    pub fn decoration(mut self, decoration: bool) -> Self {
        self.decoration = decoration;
        self
    }

    /// Adds `section`, usually a [`preferences_group`], after the settings
    /// of the panel.
    #[must_use]
    pub fn section(mut self, section: impl Into<Element<'a, Message>>) -> Self {
        self.sections.push(section.into());
        self
    }
}

impl<'a, Message: Clone + 'a> From<AppearancePanel<'a, Message>> for Element<'a, Message> {
    fn from(panel: AppearancePanel<'a, Message>) -> Self {
        let strings = panel.localizations;
        let current = panel.preferences;
        let spacing = appearance::spacing();
        let on_change = panel.on_change;

        /// A setting with one segment per choice.
        fn choice<'a, T: Clone + PartialEq + 'a, Message: Clone + 'a>(
            title: &'static str,
            choices: impl IntoIterator<Item = (T, &'static str)>,
            selected: T,
            on_change: &Rc<dyn Fn(AppearancePreferences) -> Message + 'a>,
            apply: impl Fn(T) -> AppearancePreferences + 'a,
        ) -> PreferencesRow<'a, Message> {
            let on_change = Rc::clone(on_change);

            preferences_row(
                title,
                segment_group(
                    choices
                        .into_iter()
                        .map(|(value, label)| segment(value, label)),
                    Some(selected),
                )
                .on_change(move |value| on_change(apply(value))),
            )
        }

        let toggle =
            |title: &'static str,
             on: bool,
             apply: fn(AppearancePreferences, bool) -> AppearancePreferences| {
                let on_change = Rc::clone(&on_change);
                switch_row(title, on, move |on| on_change(apply(current, on)))
            };

        let style = preferences_group()
            .title(strings.appearance_style())
            .row(choice(
                strings.appearance_mode(),
                [
                    (ThemeMode::System, strings.appearance_system()),
                    (ThemeMode::Light, strings.appearance_light()),
                    (ThemeMode::Dark, strings.appearance_dark()),
                ],
                current.theme_mode,
                &on_change,
                move |theme_mode| AppearancePreferences {
                    theme_mode,
                    ..current
                },
            ))
            .row(toggle(
                strings.appearance_high_contrast(),
                current.high_contrast,
                |current, high_contrast| AppearancePreferences {
                    high_contrast,
                    ..current
                },
            ));

        // With the touch density each disk has a tap target that keeps it
        // apart from the others.
        let gap = if is_touch() { 0.0 } else { spacing.md };
        let disks = Row::with_children(Accent::ALL.map(|accent| {
            touch_target(
                color_disk(accent.color(), strings.accent_name(accent_color(accent)))
                    .size(size::ICON_SIZE_LARGE + DISK_EXTRA)
                    .selected(current.accent == accent)
                    .on_press(on_change(AppearancePreferences { accent, ..current })),
            )
            .into()
        }))
        .spacing(gap)
        .wrap()
        .vertical_spacing(gap);
        let accent = preferences_group()
            .title(strings.appearance_accent_color())
            .row(container(disks).padding(spacing.lg).width(Length::Fill))
            .row(toggle(
                strings.appearance_system_accent(),
                current.follow_system_accent,
                |current, follow_system_accent| AppearancePreferences {
                    follow_system_accent,
                    ..current
                },
            ));

        let mut shapes = preferences_group()
            .title(strings.appearance_shapes())
            .row(choice(
                strings.appearance_corners(),
                [
                    (None, strings.appearance_system()),
                    (Some(Roundness::Round), strings.appearance_round()),
                    (
                        Some(Roundness::SlightlyRound),
                        strings.appearance_slightly_round(),
                    ),
                    (Some(Roundness::Square), strings.appearance_square()),
                ],
                current.roundness,
                &on_change,
                move |roundness| AppearancePreferences {
                    roundness,
                    ..current
                },
            ));

        if !is_touch() {
            shapes = shapes.row(choice(
                strings.appearance_spacing(),
                [
                    (None, strings.appearance_system()),
                    (Some(Density::Compact), strings.appearance_compact()),
                    (Some(Density::Standard), strings.appearance_standard()),
                    (Some(Density::Spacious), strings.appearance_spacious()),
                ],
                current.density,
                &on_change,
                move |density| AppearancePreferences { density, ..current },
            ));
        }

        let window = panel.decoration.then(|| {
            preferences_group()
                .title(strings.appearance_window())
                .row(choice(
                    strings.appearance_decoration(),
                    [
                        (DecorationMode::Auto, strings.appearance_automatic()),
                        (
                            DecorationMode::ClientSide,
                            strings.appearance_decoration_app(),
                        ),
                        (
                            DecorationMode::ServerSide,
                            strings.appearance_decoration_system(),
                        ),
                    ],
                    current.decoration,
                    &on_change,
                    move |decoration| AppearancePreferences {
                        decoration,
                        ..current
                    },
                ))
        });

        let mut column = Column::new()
            .push(style)
            .push(accent)
            .push(shapes)
            .push(window)
            .spacing(spacing.xl)
            .width(Length::Fill);

        for section in panel.sections {
            column = column.push(section);
        }

        column.into()
    }
}
