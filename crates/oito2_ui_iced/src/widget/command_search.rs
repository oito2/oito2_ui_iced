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
//! The button of a title bar that opens the
//! [command palette](super::command_palette).
//!
//! ```no_run
//! # #[cfg(feature = "svg")]
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, ()> {
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::command_search::command_search;
//!
//! command_search(&Localizations::en()).on_press(()).into()
//! # }
//! ```

/// The largest width of a command search button.
pub const MAX_WIDTH: f32 = crate::tokens::layout::COMMAND_SEARCH_MAX_WIDTH;

/// The width below which a command search button shows only its icon.
pub const COMPACT_WIDTH: f32 = crate::tokens::layout::COMMAND_SEARCH_MIN_WIDTH;

#[cfg(feature = "svg")]
pub use self::button::{CommandSearch, command_search};

#[cfg(feature = "svg")]
mod button {
    use std::borrow::Cow;

    use iced::advanced::widget::Id;
    use iced::widget::button::Status;
    use iced::widget::text::{self, IntoFragment, Wrapping};
    use iced::widget::{Row, container};
    use iced::{Alignment, Background, Border, Length, Padding};

    use super::{COMPACT_WIDTH, MAX_WIDTH};
    use crate::appearance;
    use crate::density::{self, InputDensity};
    use crate::icon::{icon, lucide};
    use crate::l10n::Localizations;
    use crate::shortcuts::{OperatingSystem, Shortcut};
    use crate::theme::{
        DISABLED_CONTENT_OPACITY, HOVER_OPACITY, PRESSED_OPACITY, button, state_layer,
    };
    use crate::tokens::typography;
    use crate::widget::arrange::adaptive;
    use crate::widget::button::icon_button;
    use crate::widget::shortcut_label::shortcut_label;
    use crate::widget::{focusable, styled_text};
    use crate::{Element, Theme};

    /// The button that opens the command palette. See [`command_search`].
    pub struct CommandSearch<'a, Message> {
        hint: Cow<'a, str>,
        shortcut: Option<Shortcut>,
        os: OperatingSystem,
        on_press: Option<Message>,
        id: Option<Id>,
    }

    /// A button that looks like a search field, with the localized "Search
    /// or run a command" hint and the keys that open the palette, Ctrl+K or
    /// Command+K. Put it in the middle of a title bar.
    ///
    /// It is up to [`MAX_WIDTH`] wide. With less than [`COMPACT_WIDTH`], and
    /// with the touch density, it is an icon button with the hint as its
    /// tooltip. Without [`CommandSearch::on_press`] it is disabled.
    pub fn command_search<'a, Message>(
        localizations: &Localizations,
    ) -> CommandSearch<'a, Message> {
        CommandSearch {
            hint: Cow::Borrowed(localizations.search_or_run_command()),
            shortcut: Shortcut::parse("Mod+K").ok(),
            os: OperatingSystem::current(),
            on_press: None,
            id: None,
        }
    }

    impl<'a, Message> CommandSearch<'a, Message> {
        /// Replaces the localized hint.
        #[must_use]
        pub fn hint(mut self, hint: impl IntoFragment<'a>) -> Self {
            self.hint = hint.into_fragment();
            self
        }

        /// Sets the keys shown at the end, or shows none with `None`.
        #[must_use]
        pub fn shortcut(mut self, shortcut: Option<Shortcut>) -> Self {
            self.shortcut = shortcut;
            self
        }

        /// Sets the system whose key names are shown (the running one by
        /// default).
        #[must_use]
        pub fn operating_system(mut self, os: OperatingSystem) -> Self {
            self.os = os;
            self
        }

        /// Sets the message published on a click, Enter or Space, which
        /// opens the palette.
        #[must_use]
        pub fn on_press(mut self, message: Message) -> Self {
            self.on_press = Some(message);
            self
        }

        /// Sets the widget [`Id`].
        #[must_use]
        pub fn id(mut self, id: impl Into<Id>) -> Self {
            self.id = Some(id.into());
            self
        }
    }

    /// The style of the button: a pill in the island color with an outline.
    fn style(theme: &Theme, status: Status) -> iced::widget::button::Style {
        let roles = theme.roles();
        let background = match status {
            Status::Active | Status::Disabled => roles.chrome.island,
            Status::Hovered => state_layer(roles.chrome.island, roles.on_surface, HOVER_OPACITY),
            Status::Pressed => state_layer(roles.chrome.island, roles.on_surface, PRESSED_OPACITY),
        };

        iced::widget::button::Style {
            background: Some(Background::Color(background)),
            text_color: if status == Status::Disabled {
                roles.on_surface.scale_alpha(DISABLED_CONTENT_OPACITY)
            } else {
                roles.on_surface_variant
            },
            border: Border::default()
                .color(roles.outline_variant)
                .width(1.0)
                .rounded(theme.shape().full),
            ..iced::widget::button::Style::default()
        }
    }

    impl<'a, Message: Clone + 'a> From<CommandSearch<'a, Message>> for Element<'a, Message> {
        fn from(search: CommandSearch<'a, Message>) -> Self {
            let spacing = appearance::spacing();
            let mut compact = icon_button(lucide::SEARCH)
                .in_title_bar()
                .tooltip(search.hint.clone())
                .on_press_maybe(search.on_press.clone());

            if let Some(id) = &search.id {
                compact = compact.id(id.clone());
            }

            if density::get() == InputDensity::Touch {
                return compact.into();
            }

            let hint = styled_text(search.hint, typography::BODY_MEDIUM)
                .wrapping(Wrapping::None)
                .style(|_: &Theme| text::Style { color: None });
            let content = Row::new()
                .push(icon(lucide::SEARCH))
                .push(container(hint).width(Length::Fill).clip(true))
                .push(
                    search
                        .shortcut
                        .as_ref()
                        .map(|shortcut| shortcut_label(shortcut).os(search.os)),
                )
                .spacing(spacing.sm)
                .align_y(Alignment::Center);

            let native = iced::widget::Button::new(
                container(content)
                    .width(Length::Fill)
                    .center_y(Length::Fill),
            )
            .padding(Padding {
                left: spacing.md,
                right: spacing.sm,
                ..Padding::ZERO
            })
            .width(Length::Fill)
            .height(density::title_bar_item_height())
            .class(button::Class::Custom(Box::new(style)))
            .on_press_maybe(search.on_press.clone());

            let mut full = focusable(native)
                .radius(appearance::shape().full)
                .enabled(search.on_press.is_some());

            if let Some(message) = search.on_press {
                full = full.on_activate(message);
            }

            if let Some(id) = search.id {
                full = full.id(id);
            }

            adaptive(container(full).max_width(MAX_WIDTH), compact, COMPACT_WIDTH).into()
        }
    }
}
