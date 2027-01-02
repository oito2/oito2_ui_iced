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

//! The box of a text field: the padding, the text size and the outline of the
//! native text input, with the elements drawn over its ends.

use iced::widget::text::LineHeight;
use iced::widget::{Row, Space, Stack, container, text_input};
use iced::{Length, Padding};

use super::helpers::ReadingDirection;
use super::touch_target::touch_target;
use crate::theme::text_input::Class;
use crate::tokens::typography;
use crate::{Element, Theme, appearance, density};

/// The text style of the value of a field: body large.
pub(crate) const VALUE_STYLE: typography::TextStyle = typography::BODY_LARGE;

/// The vertical padding that centers one line of the value in the control
/// height of the current density.
pub(crate) fn vertical_padding() -> f32 {
    ((density::control_height() - VALUE_STYLE.scaled_line_height()) / 2.0).max(0.0)
}

/// The left and right padding of an input with `leading` pixels of elements
/// over its start and `trailing` buttons over its end.
pub(crate) fn sides(leading: f32, trailing: usize, direction: ReadingDirection) -> (f32, f32) {
    let start = if leading > 0.0 {
        leading
    } else {
        appearance::spacing().md
    };
    let end = if trailing == 0 {
        appearance::spacing().md
    } else {
        density::slot_length() * trailing as f32
    };

    if direction.is_rtl() {
        (end, start)
    } else {
        (start, end)
    }
}

/// `input` as tall as the control height of the density, with `left` and
/// `right` pixels at its sides, outlined as an error when `error`.
pub(crate) fn sized<'a, Message: Clone + 'a>(
    input: text_input::TextInput<'a, Message, Theme>,
    (left, right): (f32, f32),
    error: bool,
) -> text_input::TextInput<'a, Message, Theme> {
    let vertical = vertical_padding();

    input
        .padding(Padding {
            top: vertical,
            bottom: vertical,
            left,
            right,
        })
        .size(VALUE_STYLE.scaled_size())
        .line_height(LineHeight::Absolute(
            VALUE_STYLE.scaled_line_height().into(),
        ))
        .width(Length::Fill)
        .class(if error { Class::Error } else { Class::Default })
}

/// `input` with `leading` in a square box over its start and each of
/// `trailing` in a box over its end.
pub(crate) fn framed<'a, Message: 'a>(
    input: impl Into<Element<'a, Message>>,
    leading: Option<Element<'a, Message>>,
    trailing: Vec<Element<'a, Message>>,
    direction: ReadingDirection,
) -> Element<'a, Message> {
    let height = density::control_height();
    let boxed = |content: Element<'a, Message>, width: f32| -> Element<'a, Message> {
        container(content)
            .center_x(Length::Fixed(width))
            .center_y(Length::Fixed(height))
            .into()
    };

    let mut decorations: Vec<Element<'a, Message>> = leading
        .map(|leading| boxed(leading, height))
        .into_iter()
        .collect();
    decorations.push(Space::new().width(Length::Fill).into());
    decorations.extend(
        trailing
            .into_iter()
            .map(|element| boxed(element, density::slot_length())),
    );

    let decorations =
        Row::with_children(direction.arrange(decorations)).height(Length::Fixed(height));

    touch_target(
        Stack::new()
            .push(input)
            .push(decorations)
            .width(Length::Fill),
    )
    .yields_focus()
    .into()
}

/// The control of a field: `input` [`sized`] and [`framed`], with `leading`
/// pixels of free room at its start for an element drawn over it.
#[cfg(feature = "svg")]
pub(crate) fn control<'a, Message: Clone + 'a>(
    input: text_input::TextInput<'a, Message, Theme>,
    leading: f32,
    trailing: Vec<Element<'a, Message>>,
    error: bool,
    direction: ReadingDirection,
) -> Element<'a, Message> {
    let input = sized(input, sides(leading, trailing.len(), direction), error);

    framed(input, None, trailing, direction)
}
