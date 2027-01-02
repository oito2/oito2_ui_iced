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

//! The label of a field, above it and outside its border, with a helper
//! or error text below it.
//!
//! The fields of this crate have a `label` and an `error` of their own;
//! [`field_label`] gives the same look to any other control.
//!
//! ```no_run
//! use oito2_ui_iced::widget::field_label::field_label;
//! use oito2_ui_iced::widget::toggles;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Sync(bool),
//!     SyncLeft,
//! }
//!
//! # fn view<'a>(sync: bool, error: Option<&'a str>) -> oito2_ui_iced::Element<'a, Message> {
//! field_label("Synchronization", toggles::switch(sync).on_toggle(Message::Sync))
//!     .error(error)
//!     .on_blur(Message::SyncLeft)
//!     .into()
//! # }
//! ```

use std::borrow::Cow;

use iced::widget::text::{self, IntoFragment};
use iced::widget::{Column, container};
use iced::{Element as IcedElement, Length};

use super::focus_watch::FocusWatch;
use super::helpers::ReadingDirection;
use super::styled_text;
use crate::theme::DISABLED_CONTENT_OPACITY;
use crate::theme::text::Class as TextClass;
use crate::tokens::typography;
use crate::{Element, Theme, appearance};

/// A label above a field. See [`field_label`].
pub struct FieldLabel<'a, Message> {
    label: Option<Cow<'a, str>>,
    field: Element<'a, Message>,
    helper: Option<Cow<'a, str>>,
    error: Option<Cow<'a, str>>,
    enabled: bool,
    on_blur: Option<Message>,
    open: bool,
    direction: ReadingDirection,
    width: Length,
}

/// Shows `label` above `field`, as wide as the field.
pub fn field_label<'a, Message: Clone + 'a>(
    label: impl IntoFragment<'a>,
    field: impl Into<Element<'a, Message>>,
) -> FieldLabel<'a, Message> {
    surround(Some(label.into_fragment()), field)
}

/// A [`field_label`] whose label may be missing.
pub(crate) fn surround<'a, Message: Clone + 'a>(
    label: Option<Cow<'a, str>>,
    field: impl Into<Element<'a, Message>>,
) -> FieldLabel<'a, Message> {
    FieldLabel {
        label,
        field: field.into(),
        helper: None,
        error: None,
        enabled: true,
        on_blur: None,
        open: false,
        direction: ReadingDirection::LeftToRight,
        width: Length::Shrink,
    }
}

impl<'a, Message: Clone + 'a> FieldLabel<'a, Message> {
    /// Shows `helper` below the field while it has no error.
    #[must_use]
    pub fn helper(mut self, helper: impl IntoFragment<'a>) -> Self {
        self.helper = Some(helper.into_fragment());
        self
    }

    /// Sets the helper, or removes it with `None`.
    pub(crate) fn helper_maybe(mut self, helper: Option<Cow<'a, str>>) -> Self {
        self.helper = helper;
        self
    }

    /// Shows `error` below the field, in place of the helper. `None` clears
    /// it.
    #[must_use]
    pub fn error(mut self, error: Option<impl IntoFragment<'a>>) -> Self {
        self.error = error.map(IntoFragment::into_fragment);
        self
    }

    /// Sets whether the field is enabled (true by default); the label of a
    /// disabled field is dimmed.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets the message published when the focus leaves the field.
    #[must_use]
    pub fn on_blur(mut self, message: Message) -> Self {
        self.on_blur = Some(message);
        self
    }

    /// Sets the blur message, or removes it with `None`.
    pub(crate) fn on_blur_maybe(mut self, message: Option<Message>) -> Self {
        self.on_blur = message;
        self
    }

    /// Sets whether a panel of the field is open (false by default): the
    /// focus has not left the field while it is in the panel.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the reading direction (left to right by default), which aligns
    /// the texts with the start of the field.
    #[must_use]
    pub fn direction(mut self, direction: ReadingDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets the width (the width of the field by default).
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

impl<'a, Message: Clone + 'a> From<FieldLabel<'a, Message>> for Element<'a, Message> {
    fn from(label: FieldLabel<'a, Message>) -> Self {
        let spacing = appearance::spacing();
        let enabled = label.enabled;

        let field = match label.on_blur {
            Some(on_blur) => IcedElement::new(FocusWatch {
                content: label.field,
                on_blur,
                held: label.open,
            }),
            None => label.field,
        };
        let above = label.label.map(|text| {
            styled_text(text, typography::LABEL_LARGE).style(move |theme: &Theme| {
                let color = theme.roles().on_surface;

                text::Style {
                    color: Some(if enabled {
                        color
                    } else {
                        color.scale_alpha(DISABLED_CONTENT_OPACITY)
                    }),
                }
            })
        });
        let below = match (label.error, label.helper) {
            (Some(error), _) => Some((error, TextClass::Error)),
            (None, Some(helper)) => Some((helper, TextClass::Variant)),
            (None, None) => None,
        }
        .map(|(text, class)| {
            container(styled_text(text, typography::BODY_SMALL).class(class))
                .padding([0.0, spacing.md])
        });

        Column::new()
            .spacing(spacing.xs)
            .width(label.width)
            .align_x(label.direction.start())
            .push(above)
            .push(field)
            .push(below)
            .into()
    }
}
