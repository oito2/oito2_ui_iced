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

//! Scrolls lists so that the row with the highlight shows.

use iced::advanced::widget::Id;
use iced::advanced::widget::operation::{self, Operation};
use iced::{Rectangle, Vector};

/// Reads the bounds, the bounds of the content and the scrolled distance of
/// the first scrollable of a composition.
#[derive(Default)]
pub(crate) struct FindScroll {
    pub(crate) found: Option<(Rectangle, Rectangle, Vector)>,
}

impl Operation for FindScroll {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn operation::Scrollable,
    ) {
        self.found
            .get_or_insert((bounds, content_bounds, translation));
    }
}

/// Scrolls the first scrollable of a composition to a vertical offset.
pub(crate) struct ScrollTo {
    offset: f32,
    done: bool,
}

impl ScrollTo {
    /// An operation that scrolls to `offset`.
    pub(crate) fn new(offset: f32) -> Self {
        Self {
            offset,
            done: false,
        }
    }
}

impl Operation for ScrollTo {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        _translation: Vector,
        state: &mut dyn operation::Scrollable,
    ) {
        if !self.done {
            self.done = true;
            state.scroll_to(operation::scrollable::AbsoluteOffset {
                x: None,
                y: Some(self.offset),
            });
        }
    }
}

/// The offset that shows the row at `row` (relative to the list content)
/// inside a viewport `height` tall scrolled to `scrolled`, or `None` when
/// the row is already visible.
pub(crate) fn reveal_offset(
    row_top: f32,
    row_height: f32,
    scrolled: f32,
    height: f32,
) -> Option<f32> {
    if row_top < scrolled {
        Some(row_top)
    } else if row_top + row_height > scrolled + height {
        Some(row_top + row_height - height)
    } else {
        None
    }
}
