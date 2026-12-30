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

//! Status pills: compact rounded labels for the state of an item, such as
//! "Synced" or "Offline".
//!
//! ```no_run
//! use oito2_ui_iced::widget::info::InfoType;
//! use oito2_ui_iced::widget::status_pill::status_pill;
//!
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, ()> {
//! status_pill("Synced")
//!     .kind(InfoType::Success)
//!     .tooltip("Last sync: 2 minutes ago")
//!     .into()
//! # }
//! ```

use std::borrow::Cow;

use iced::widget::text::{IntoFragment, Wrapping};
use iced::widget::{Space, container, row};
use iced::{Alignment, Border, Color, Padding};

use super::info::{BADGE_TINT_OPACITY, InfoType};
use super::{progress, styled_text, tooltip};
#[cfg(feature = "svg")]
use crate::icon::{Icon, icon};
use crate::tokens::{spacing, typography};
use crate::{Element, Theme, appearance};

/// The side of the place of the dot, the icon or the spinner.
const LEADING_SIZE: f32 = 14.0;

/// The diameter of the dot.
const DOT_SIZE: f32 = 8.0;

/// The diameter of the spinner.
const SPINNER_SIZE: f32 = 10.0;

/// A rounded label for a state. See [`status_pill`].
pub struct StatusPill<'a> {
    label: Cow<'a, str>,
    kind: Option<InfoType>,
    #[cfg(feature = "svg")]
    icon: Option<Icon>,
    busy: bool,
    tooltip: Option<Cow<'a, str>>,
}

/// A pill with a dot and `label` on one line, cut where it doesn't fit. It
/// is neutral, in the surface tones, until it has a
/// [kind](StatusPill::kind).
pub fn status_pill<'a>(label: impl IntoFragment<'a>) -> StatusPill<'a> {
    StatusPill {
        label: label.into_fragment(),
        kind: None,
        #[cfg(feature = "svg")]
        icon: None,
        busy: false,
        tooltip: None,
    }
}

impl<'a> StatusPill<'a> {
    /// Tints the pill with the color of `kind`.
    #[must_use]
    pub fn kind(mut self, kind: InfoType) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Shows `icon` in place of the dot.
    #[cfg(feature = "svg")]
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets whether the state is in progress: a spinner takes the place of
    /// the dot or the icon.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Shows `label`, such as the time of the last sync, below the pill
    /// while the pointer rests on it.
    #[must_use]
    pub fn tooltip(mut self, label: impl IntoFragment<'a>) -> Self {
        self.tooltip = Some(label.into_fragment());
        self
    }
}

/// The background and the foreground of a pill of `kind`.
fn colors(kind: Option<InfoType>, theme: &Theme) -> (Color, Color) {
    let roles = theme.roles();

    match kind {
        Some(kind) => kind.colors(roles, BADGE_TINT_OPACITY),
        None => (roles.surface_container_highest, roles.on_surface_variant),
    }
}

/// A dot in the foreground color of `kind`.
fn dot<'a, Message: 'a>(kind: Option<InfoType>) -> Element<'a, Message> {
    container(Space::new().width(DOT_SIZE).height(DOT_SIZE))
        .style(move |theme: &Theme| container::Style {
            background: Some(colors(kind, theme).1.into()),
            border: Border::default().rounded(DOT_SIZE / 2.0),
            ..container::Style::default()
        })
        .into()
}

impl<'a, Message: 'a> From<StatusPill<'a>> for Element<'a, Message> {
    fn from(pill: StatusPill<'a>) -> Self {
        let kind = pill.kind;
        let gap = appearance::spacing();

        #[cfg(feature = "svg")]
        let mark = pill
            .icon
            .map_or_else(|| dot(kind), |glyph| icon(glyph).size(LEADING_SIZE).into());
        #[cfg(not(feature = "svg"))]
        let mark = dot(kind);

        let leading: Element<'a, Message> = if pill.busy {
            progress::circular_indeterminate()
                .size(SPINNER_SIZE)
                .stroke_width(2.0)
                .text_color(true)
                .into()
        } else {
            mark
        };
        let label = styled_text(pill.label, typography::LABEL_MEDIUM)
            .font(crate::font::inter(iced::font::Weight::Semibold))
            .wrapping(Wrapping::None);

        let pill_content = container(
            row![
                container(leading)
                    .center_x(LEADING_SIZE)
                    .center_y(LEADING_SIZE),
                container(label).clip(true),
            ]
            .spacing(gap.xs + 2.0)
            .align_y(Alignment::Center),
        )
        .padding(Padding {
            top: spacing::XXS,
            right: gap.sm + 2.0,
            bottom: spacing::XXS,
            left: gap.sm,
        })
        .style(move |theme: &Theme| {
            let (background, foreground) = colors(kind, theme);

            container::Style {
                text_color: Some(foreground),
                background: Some(background.into()),
                border: Border::default().rounded(appearance::shape().full),
                ..container::Style::default()
            }
        });

        match pill.tooltip {
            Some(label) => tooltip(pill_content, label).into(),
            None => pill_content.into(),
        }
    }
}
