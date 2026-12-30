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

//! A keyboard shortcut drawn as key caps, in the notation of the system.
//!
//! ```no_run
//! use oito2_ui_iced::shortcuts::Shortcut;
//! use oito2_ui_iced::widget::shortcut_label::shortcut_label;
//!
//! # fn view<'a>(save: &Shortcut) -> oito2_ui_iced::Element<'a, ()> {
//! shortcut_label(save).into()
//! # }
//! ```

use iced::widget::{Row, container, text};
use iced::{Alignment, Background, Border, Padding};

use super::{Minimum, min_size, styled_text};
use crate::shortcuts::{OperatingSystem, Shortcut, uses_command_key};
use crate::theme::DISABLED_CONTENT_OPACITY;
use crate::tokens::{spacing, typography};
use crate::{Element, Theme, appearance};

/// The smallest width of a key cap, in logical pixels.
pub const KEY_CAP_MIN_WIDTH: f32 = 20.0;

/// The key caps of `shortcut`: one per chord on Apple systems, such as
/// `⇧⌘K`, and one per key elsewhere, such as `Ctrl` `Shift` `K`.
#[must_use]
pub fn shortcut_label(shortcut: &Shortcut) -> ShortcutLabel {
    ShortcutLabel {
        shortcut: shortcut.clone(),
        os: OperatingSystem::current(),
        opacity: 1.0,
    }
}

/// A shortcut as key caps. See [`shortcut_label`].
#[derive(Debug, Clone)]
pub struct ShortcutLabel {
    shortcut: Shortcut,
    os: OperatingSystem,
    opacity: f32,
}

impl ShortcutLabel {
    /// Sets the system whose notation the label uses (the current one by
    /// default).
    #[must_use]
    pub fn os(mut self, os: OperatingSystem) -> Self {
        self.os = os;
        self
    }

    /// Sets whether the label belongs to something that can be used (true
    /// by default); it is dimmed otherwise.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.opacity = if enabled {
            1.0
        } else {
            DISABLED_CONTENT_OPACITY
        };
        self
    }
}

/// A key cap showing `label`, with its colors at `opacity`.
fn key_cap<'a, Message: 'a>(label: String, opacity: f32) -> Element<'a, Message> {
    let inset = appearance::spacing().xs;
    let label =
        styled_text(label, typography::LABEL_SMALL).style(move |theme: &Theme| text::Style {
            color: Some(theme.roles().on_surface_variant.scale_alpha(opacity)),
        });

    container(min_size(
        label,
        Minimum::Fixed(KEY_CAP_MIN_WIDTH - 2.0 * inset),
        Minimum::None,
    ))
    .padding(Padding::from([1.0, inset]))
    .style(move |theme: &Theme| {
        let roles = theme.roles();

        container::Style {
            background: Some(Background::Color(
                roles.surface_container_high.scale_alpha(opacity),
            )),
            border: Border::default()
                .color(roles.outline_variant.scale_alpha(opacity))
                .width(1.0)
                .rounded(appearance::shape().s),
            ..container::Style::default()
        }
    })
    .into()
}

impl<'a, Message: 'a> From<ShortcutLabel> for Element<'a, Message> {
    fn from(label: ShortcutLabel) -> Self {
        let ShortcutLabel {
            shortcut,
            os,
            opacity,
        } = label;

        let chords = shortcut.chords().iter().map(|chord| {
            let caps = if uses_command_key(os) {
                vec![chord.label(os)]
            } else {
                chord.parts(os)
            };

            Row::with_children(caps.into_iter().map(|cap| key_cap(cap, opacity)))
                .spacing(spacing::XXS)
                .align_y(Alignment::Center)
                .into()
        });

        Row::with_children(chords)
            .spacing(appearance::spacing().sm)
            .align_y(Alignment::Center)
            .into()
    }
}
