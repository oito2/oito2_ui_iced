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
//! The status bar at the bottom of a window.
//!
//! ```no_run
//! use oito2_ui_iced::widget::status_bar;
//!
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, ()> {
//! status_bar::status_bar()
//!     .start("Saved")
//!     .end("Line 12, column 4")
//!     .end("UTF-8")
//!     .into()
//! # }
//! ```

use iced::widget::text::{IntoFragment, Wrapping};
use iced::widget::{Column, Row, Space, container, rule};
use iced::{Alignment, Background, Color, Length, Padding};

use super::arrange::share;
use super::min_size::{Minimum, min_size};
use super::styled_text;
use crate::appearance;
use crate::density::{self, InputDensity};
use crate::tokens::{size, typography};
use crate::{Element, Theme};

/// The bar at the bottom of a window. See [`status_bar`].
pub struct StatusBar<'a, Message> {
    start: Vec<Element<'a, Message>>,
    end: Vec<Element<'a, Message>>,
    background: Option<Color>,
}

/// An empty status bar: a thin bar in the frame color with a line along its
/// top, for items such as the state of a document at the start and the
/// cursor position at the end.
///
/// The end items take at most half of the bar and the start ones the rest;
/// what doesn't fit is cut. With the touch density the bar shows nothing:
/// put what it says elsewhere in the application.
pub fn status_bar<'a, Message>() -> StatusBar<'a, Message> {
    StatusBar {
        start: Vec::new(),
        end: Vec::new(),
        background: None,
    }
}

/// `label` in the small label style, on one line.
fn label<'a, Message: 'a>(label: impl IntoFragment<'a>) -> Element<'a, Message> {
    styled_text(label, typography::LABEL_SMALL)
        .wrapping(Wrapping::None)
        .into()
}

impl<'a, Message: 'a> StatusBar<'a, Message> {
    /// Adds the text `item` at the start.
    #[must_use]
    pub fn start(self, item: impl IntoFragment<'a>) -> Self {
        self.start_element(label(item))
    }

    /// Adds `item`, such as an icon, at the start.
    #[must_use]
    pub fn start_element(mut self, item: impl Into<Element<'a, Message>>) -> Self {
        self.start.push(item.into());
        self
    }

    /// Adds the text `item` at the end.
    #[must_use]
    pub fn end(self, item: impl IntoFragment<'a>) -> Self {
        self.end_element(label(item))
    }

    /// Adds `item`, such as a button, at the end.
    #[must_use]
    pub fn end_element(mut self, item: impl Into<Element<'a, Message>>) -> Self {
        self.end.push(item.into());
        self
    }

    /// Sets the background, instead of the frame color.
    #[must_use]
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }
}

impl<'a, Message: 'a> From<StatusBar<'a, Message>> for Element<'a, Message> {
    fn from(bar: StatusBar<'a, Message>) -> Self {
        if density::get() == InputDensity::Touch {
            return Space::new().into();
        }

        let spacing = appearance::spacing();
        let group = |items: Vec<Element<'a, Message>>| {
            container(
                Row::with_children(items)
                    .spacing(spacing.lg)
                    .align_y(Alignment::Center),
            )
            .clip(true)
        };
        let items = share(group(bar.start), group(bar.end), spacing.lg);
        let background = bar.background;

        container(
            Column::new().push(rule::horizontal(1)).push(
                container(min_size(
                    items,
                    Minimum::None,
                    Minimum::Fixed(size::STATUS_BAR_HEIGHT - 1.0),
                ))
                .padding(Padding::from([0.0, spacing.md])),
            ),
        )
        .width(Length::Fill)
        .style(move |theme: &Theme| {
            let roles = theme.roles();

            container::Style {
                background: Some(Background::Color(background.unwrap_or(roles.chrome.frame))),
                text_color: Some(roles.on_surface_variant),
                ..container::Style::default()
            }
        })
        .into()
    }
}
