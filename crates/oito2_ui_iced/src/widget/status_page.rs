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

//! Status pages: a centered message for a page or a pane without content
//! to show, such as an empty folder, a search without results or a failed
//! load.
//!
//! ```no_run
//! use oito2_ui_iced::widget::button;
//! use oito2_ui_iced::widget::status_page::status_page;
//!
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, ()> {
//! status_page("No files yet")
//!     .description("Files that you add show up here.")
//!     .action(button::filled("Add files").on_press(()))
//!     .into()
//! # }
//! ```

use std::borrow::Cow;

use iced::widget::text::IntoFragment;
use iced::widget::{Column, Row, Space, container, scrollable};
use iced::{Alignment, Length};

use super::styled_text;
#[cfg(feature = "svg")]
use crate::icon::{Icon, icon};
use crate::theme::text::Class as TextClass;
use crate::tokens::typography;
use crate::{Element, appearance};

/// The widest the content gets.
const MAX_WIDTH: f32 = crate::tokens::layout::STATUS_PAGE_MAX_WIDTH;

/// The widest the content of a compact page gets.
const COMPACT_MAX_WIDTH: f32 = 320.0;

/// The side of the icon.
#[cfg(feature = "svg")]
const ICON_SIZE: f32 = 64.0;

/// The side of the icon of a compact page.
#[cfg(feature = "svg")]
const COMPACT_ICON_SIZE: f32 = 32.0;

/// A centered message. See [`status_page`].
pub struct StatusPage<'a, Message> {
    title: Cow<'a, str>,
    #[cfg(feature = "svg")]
    icon: Option<Icon>,
    description: Option<Cow<'a, str>>,
    actions: Vec<Element<'a, Message>>,
    content: Option<Element<'a, Message>>,
    compact: bool,
    height: Length,
}

/// A page that shows `title` in its center, with an optional large icon
/// above it and a description, actions and other content below it. It fills
/// the space there is, and scrolls what doesn't fit.
pub fn status_page<'a, Message>(title: impl IntoFragment<'a>) -> StatusPage<'a, Message> {
    StatusPage {
        title: title.into_fragment(),
        #[cfg(feature = "svg")]
        icon: None,
        description: None,
        actions: Vec::new(),
        content: None,
        compact: false,
        height: Length::Fill,
    }
}

impl<'a, Message> StatusPage<'a, Message> {
    /// Shows `icon`, large, above the title.
    #[cfg(feature = "svg")]
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the text that explains the state or what to do.
    #[must_use]
    pub fn description(mut self, description: impl IntoFragment<'a>) -> Self {
        self.description = Some(description.into_fragment());
        self
    }

    /// Adds `action`, such as a "Retry" button, below the description.
    #[must_use]
    pub fn action(mut self, action: impl Into<Element<'a, Message>>) -> Self {
        self.actions.push(action.into());
        self
    }

    /// Sets extra content below the actions.
    #[must_use]
    pub fn content(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets whether the icon, the title and the spacing are smaller, for
    /// sidebars and small panes.
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Sets the height ([`Length::Fill`] by default). Inside content that
    /// scrolls vertically, use a fixed height or [`Length::Shrink`].
    #[must_use]
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
}

impl<'a, Message: 'a> From<StatusPage<'a, Message>> for Element<'a, Message> {
    fn from(page: StatusPage<'a, Message>) -> Self {
        let spacing = appearance::spacing();
        let (gap, max_width, title_style, description_style) = if page.compact {
            (
                spacing.md,
                COMPACT_MAX_WIDTH,
                typography::TITLE_MEDIUM,
                typography::BODY_SMALL,
            )
        } else {
            (
                spacing.xl,
                MAX_WIDTH,
                typography::HEADLINE_SMALL,
                typography::BODY_MEDIUM,
            )
        };

        let mut column = Column::new().align_x(Alignment::Center);

        #[cfg(feature = "svg")]
        if let Some(glyph) = page.icon {
            let size = if page.compact {
                COMPACT_ICON_SIZE
            } else {
                ICON_SIZE
            };

            column = column
                .push(
                    container(icon(glyph).size(size)).style(|theme: &crate::Theme| {
                        container::Style {
                            text_color: Some(theme.roles().on_surface_variant),
                            ..container::Style::default()
                        }
                    }),
                )
                .push(Space::new().height(gap));
        }

        column = column.push(styled_text(page.title, title_style).align_x(Alignment::Center));

        if let Some(description) = page.description {
            column = column.push(Space::new().height(spacing.sm)).push(
                styled_text(description, description_style)
                    .class(TextClass::Variant)
                    .align_x(Alignment::Center),
            );
        }

        if !page.actions.is_empty() {
            column = column.push(Space::new().height(gap)).push(
                Row::with_children(page.actions)
                    .spacing(spacing.sm)
                    .align_y(Alignment::Center)
                    .wrap()
                    .vertical_spacing(spacing.sm)
                    .align_x(Alignment::Center),
            );
        }

        if let Some(content) = page.content {
            column = column.push(Space::new().height(spacing.md)).push(content);
        }

        let centered = container(container(column).max_width(max_width))
            .padding(gap)
            .center_x(Length::Fill);

        container(scrollable(centered).width(Length::Fill))
            .center_y(page.height)
            .width(Length::Fill)
            .into()
    }
}
