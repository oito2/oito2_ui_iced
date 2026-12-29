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
//! The content panels of a window frame.
//!
//! An [`Island`] is a card of content over the frame of the window, such as
//! the main content or a context panel. A [`PageHeader`] at its top names
//! the page.
//!
//! ```no_run
//! use oito2_ui_iced::widget::island;
//!
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, ()> {
//! island::island(iced::widget::column![
//!     island::page_header("Inbox").subtitle("3 unread"),
//!     "Content",
//! ])
//! .padding(16)
//! .into()
//! # }
//! ```

use iced::widget::text::{self, Fragment, IntoFragment, Wrapping};
use iced::widget::{Column, Row, container};
use iced::{Alignment, Background, Color, Length, Padding};

use super::styled_text;
use crate::appearance;
use crate::theme::container::Class;
use crate::tokens::typography;
use crate::{Element, Theme};

/// A card of content over the window frame. See [`island`].
pub struct Island<'a, Message> {
    content: Element<'a, Message>,
    padding: Padding,
    color: Option<Color>,
    width: Length,
    height: Length,
}

/// A card around `content` in the island color of the theme, with the small
/// radius and an outline that shows only at high contrast. It fills the
/// room it gets.
///
/// Islands sit on the frame color, apart from each other and from the edges
/// of the window by a gap the application chooses, usually the small
/// spacing.
pub fn island<'a, Message>(content: impl Into<Element<'a, Message>>) -> Island<'a, Message> {
    Island {
        content: content.into(),
        padding: Padding::ZERO,
        color: None,
        width: Length::Fill,
        height: Length::Fill,
    }
}

impl<Message> Island<'_, Message> {
    /// Sets the space around the content (none by default).
    #[must_use]
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the background, instead of the island color.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the width.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height.
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
}

impl<'a, Message: 'a> From<Island<'a, Message>> for Element<'a, Message> {
    fn from(island: Island<'a, Message>) -> Self {
        let color = island.color;

        // The content stays inside the 1-pixel outline.
        container(
            container(island.content)
                .padding(island.padding)
                .width(island.width)
                .height(island.height)
                .clip(true),
        )
        .padding(1)
        .width(island.width)
        .height(island.height)
        .style(move |theme: &Theme| {
            let mut style = <Theme as container::Catalog>::style(theme, &Class::Island);

            if let Some(color) = color {
                style.background = Some(Background::Color(color));
                if theme.roles().chrome.island_outline == theme.roles().chrome.island {
                    style.border.color = color;
                }
            }

            style
        })
        .into()
    }
}

/// The title of a page, with its actions. See [`page_header`].
pub struct PageHeader<'a, Message> {
    title: Fragment<'a>,
    subtitle: Option<Fragment<'a>>,
    leading: Option<Element<'a, Message>>,
    actions: Vec<Element<'a, Message>>,
}

/// The header of a page inside an island: `title` in the large title style,
/// with an optional line below it and actions at the end.
pub fn page_header<'a, Message>(title: impl IntoFragment<'a>) -> PageHeader<'a, Message> {
    PageHeader {
        title: title.into_fragment(),
        subtitle: None,
        leading: None,
        actions: Vec::new(),
    }
}

impl<'a, Message> PageHeader<'a, Message> {
    /// Shows `subtitle`, such as a date or a count, below the title.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl IntoFragment<'a>) -> Self {
        self.subtitle = Some(subtitle.into_fragment());
        self
    }

    /// Places `leading`, such as a back button, before the title.
    #[must_use]
    pub fn leading(mut self, leading: impl Into<Element<'a, Message>>) -> Self {
        self.leading = Some(leading.into());
        self
    }

    /// Adds `action`, such as a button, at the end.
    #[must_use]
    pub fn action(mut self, action: impl Into<Element<'a, Message>>) -> Self {
        self.actions.push(action.into());
        self
    }
}

impl<'a, Message: 'a> From<PageHeader<'a, Message>> for Element<'a, Message> {
    fn from(header: PageHeader<'a, Message>) -> Self {
        let texts = Column::new()
            .push(styled_text(header.title, typography::TITLE_LARGE).wrapping(Wrapping::None))
            .push(header.subtitle.map(|subtitle| {
                styled_text(subtitle, typography::BODY_SMALL)
                    .wrapping(Wrapping::None)
                    .style(|theme: &Theme| text::Style {
                        color: Some(theme.roles().on_surface_variant),
                    })
            }));
        let actions = (!header.actions.is_empty()).then(|| {
            Row::with_children(header.actions)
                .spacing(appearance::spacing().sm)
                .align_y(Alignment::Center)
        });

        Row::new()
            .push(header.leading)
            .push(container(texts).width(Length::Fill).clip(true))
            .push(actions)
            .spacing(appearance::spacing().md)
            .align_y(Alignment::Center)
            .into()
    }
}
