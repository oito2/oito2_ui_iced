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

//! Paned views: a side pane and a page separated by a one-pixel divider,
//! with a handle that resizes the pane.
//!
//! The pane never shrinks below its smallest size and never leaves less
//! than the smallest page size for the page; when even the smallest pane
//! does not fit, the end is clipped. The handle follows a drag until the
//! button is released and, once focused, moves by the keyboard step with
//! the arrow keys of its axis.
//!
//! With [`PanedView::on_collapsed_change`] the user can also collapse the
//! pane: by dragging the divider below half of the smallest pane size, by
//! shrinking the pane at its smallest size with the arrow keys, or with a
//! double click, Enter or Space on the divider. The same gestures expand it
//! again. The pane slides out of view, keeps its state and its size, and
//! leaves the handle at the edge of the view.
//!
//! The pane size and whether the pane is collapsed live in the application: the
//! view shows what it is given and publishes the next size through
//! [`PanedView::on_resize`].
//!
//! ```no_run
//! use oito2_ui_iced::widget::paned_view;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Resized(f32),
//! }
//!
//! # fn view<'a>(pane_size: f32) -> oito2_ui_iced::Element<'a, Message> {
//! paned_view::paned_view(
//!     iced::widget::text("Sidebar"),
//!     iced::widget::text("Content"),
//!     pane_size,
//! )
//! .on_resize(Message::Resized)
//! .into()
//! # }
//! ```

use super::helpers::ReadingDirection;
use super::resize_handle::{DIVIDER, Outcome, Request, Sizing, Split};
use super::splitter::{Axis, DEFAULT_KEYBOARD_STEP};
use crate::Element;

/// The initial pane size an application usually starts from, in pixels.
pub const DEFAULT_PANE_SIZE: f32 = crate::tokens::layout::MASTER_PANE_SIZE;

/// The smallest pane size by default, in pixels.
pub const DEFAULT_MIN_PANE_SIZE: f32 = crate::tokens::layout::MIN_PANE_SIZE;

/// The smallest size left for the page by default, in pixels.
pub const DEFAULT_MIN_PAGE_SIZE: f32 = crate::tokens::layout::MIN_PAGE_SIZE;

/// The side of a [`PanedView`] its pane is placed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Side {
    /// The start side: left in left-to-right text, right otherwise.
    #[default]
    Start,
    /// The end side: right in left-to-right text, left otherwise.
    End,
    /// The top.
    Top,
    /// The bottom.
    Bottom,
}

impl Side {
    /// Whether the pane and the page are stacked vertically.
    pub fn is_vertical(self) -> bool {
        matches!(self, Side::Top | Side::Bottom)
    }

    /// Whether the pane comes before the page in reading order.
    fn is_first(self) -> bool {
        matches!(self, Side::Start | Side::Top)
    }
}

/// Clamps `size` between `min_pane` and the space of `available` pixels
/// left after `min_page`; the smallest pane size wins when both do not fit.
#[must_use]
pub fn clamp_pane_size(size: f32, min_pane: f32, min_page: f32, available: f32) -> f32 {
    let max = min_pane.max(available - min_page);
    size.clamp(min_pane, max)
}

/// A side pane next to a page. Built by [`paned_view`].
pub struct PanedView<'a, Message> {
    pane: Element<'a, Message>,
    page: Element<'a, Message>,
    pane_size: f32,
    side: Side,
    min_pane_size: f32,
    min_page_size: f32,
    resizable: bool,
    direction: ReadingDirection,
    keyboard_step: f32,
    collapsed: bool,
    on_resize: Option<Box<dyn Fn(f32) -> Message + 'a>>,
    on_collapsed_change: Option<Box<dyn Fn(bool) -> Message + 'a>>,
}

/// A view splitting its area between `pane`, `pane_size` pixels wide on the
/// start side, and `page`. Without [`PanedView::on_resize`] and
/// [`PanedView::on_collapsed_change`] the divider has no handle.
pub fn paned_view<'a, Message>(
    pane: impl Into<Element<'a, Message>>,
    page: impl Into<Element<'a, Message>>,
    pane_size: f32,
) -> PanedView<'a, Message> {
    PanedView {
        pane: pane.into(),
        page: page.into(),
        pane_size,
        side: Side::Start,
        min_pane_size: DEFAULT_MIN_PANE_SIZE,
        min_page_size: DEFAULT_MIN_PAGE_SIZE,
        resizable: true,
        direction: ReadingDirection::default(),
        keyboard_step: DEFAULT_KEYBOARD_STEP,
        collapsed: false,
        on_resize: None,
        on_collapsed_change: None,
    }
}

impl<'a, Message> PanedView<'a, Message> {
    /// Which side the pane is on; [`Side::Start`] by default.
    #[must_use]
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// The smallest pane size; defaults to [`DEFAULT_MIN_PANE_SIZE`].
    #[must_use]
    pub fn min_pane_size(mut self, size: f32) -> Self {
        self.min_pane_size = size.max(0.0);
        self
    }

    /// The smallest size left for the page; defaults to
    /// [`DEFAULT_MIN_PAGE_SIZE`].
    #[must_use]
    pub fn min_page_size(mut self, size: f32) -> Self {
        self.min_page_size = size.max(0.0);
        self
    }

    /// Whether the divider can be moved (true by default); a fixed divider
    /// has no handle.
    #[must_use]
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// The reading direction: the start side is on the right in
    /// right-to-left text.
    #[must_use]
    pub fn direction(mut self, direction: ReadingDirection) -> Self {
        self.direction = direction;
        self
    }

    /// How far one arrow key press moves the divider; defaults to
    /// [`DEFAULT_KEYBOARD_STEP`].
    #[must_use]
    pub fn keyboard_step(mut self, step: f32) -> Self {
        self.keyboard_step = step;
        self
    }

    /// Publishes the new pane size while the divider is moved.
    #[must_use]
    pub fn on_resize(mut self, on_resize: impl Fn(f32) -> Message + 'a) -> Self {
        self.on_resize = Some(Box::new(on_resize));
        self
    }

    /// Whether the pane is out of view (false by default); it slides when
    /// this changes.
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Lets the user collapse and expand the pane with the divider, and
    /// publishes the state to pass back through [`Self::collapsed`].
    #[must_use]
    pub fn on_collapsed_change(
        mut self,
        on_collapsed_change: impl Fn(bool) -> Message + 'a,
    ) -> Self {
        self.on_collapsed_change = Some(Box::new(on_collapsed_change));
        self
    }
}

/// The sizing of a [`PanedView`].
struct PaneSizing<'a, Message> {
    size: f32,
    first: bool,
    min_pane: f32,
    min_page: f32,
    available: f32,
    collapsed: bool,
    on_resize: Option<Box<dyn Fn(f32) -> Message + 'a>>,
    on_collapsed_change: Option<Box<dyn Fn(bool) -> Message + 'a>>,
}

impl<Message> PaneSizing<'_, Message> {
    /// The pane size within the limits of the current space.
    fn clamped(&self, size: f32) -> f32 {
        clamp_pane_size(size, self.min_pane, self.min_page, self.available)
    }

    /// Sets the size to `size` within the limits; returns the message of a
    /// change.
    fn resize(&mut self, size: f32) -> Option<Message> {
        let on_resize = self.on_resize.as_ref()?;
        let current = self.clamped(self.size);
        let next = self.clamped(size);

        self.size = next;
        (next != current).then(|| on_resize(next))
    }

    /// Collapses or expands the pane; returns the message of a change.
    fn set_collapsed(&mut self, collapsed: bool) -> Option<Message> {
        let on_collapsed_change = self.on_collapsed_change.as_ref()?;

        if self.collapsed == collapsed {
            return None;
        }

        self.collapsed = collapsed;
        Some(on_collapsed_change(collapsed))
    }

    /// Drags the divider to the pane size `dragged`, before the limits.
    fn drag_to(&mut self, dragged: f32) -> Vec<Message> {
        let below = self.on_collapsed_change.is_some() && dragged < self.min_pane / 2.0;

        match (self.collapsed, below) {
            (true, false) if self.on_collapsed_change.is_some() => self
                .resize(dragged)
                .into_iter()
                .chain(self.set_collapsed(false))
                .collect(),
            (true, _) => Vec::new(),
            (false, true) => self.set_collapsed(true).into_iter().collect(),
            (false, false) => self.resize(dragged).into_iter().collect(),
        }
    }

    /// Grows the pane by `growth` with the keyboard.
    fn step(&mut self, growth: f32) -> Vec<Message> {
        let current = self.clamped(self.size);
        let message = if self.collapsed {
            if growth > 0.0 {
                self.set_collapsed(false)
            } else {
                None
            }
        } else if growth < 0.0 && current <= self.min_pane && self.on_collapsed_change.is_some() {
            self.set_collapsed(true)
        } else {
            self.resize(current + growth)
        };

        message.into_iter().collect()
    }
}

impl<Message> Sizing<Message> for PaneSizing<'_, Message> {
    fn sizes(&mut self, extent: f32) -> Vec<f32> {
        self.available = extent;
        let pane = self.clamped(self.size);
        let page = (extent - pane - DIVIDER).max(0.0);

        if self.first {
            vec![pane, page]
        } else {
            vec![page, pane]
        }
    }

    fn collapse(&self) -> Option<(usize, bool)> {
        Some((usize::from(!self.first), self.collapsed))
    }

    fn apply(
        &mut self,
        _divider: usize,
        request: Request,
        dragged: &mut Option<f32>,
    ) -> Outcome<Message> {
        let growth = |delta: f32| if self.first { delta } else { -delta };
        let messages = match request {
            Request::Move(delta) => {
                let start = dragged.unwrap_or_else(|| {
                    if self.collapsed {
                        0.0
                    } else {
                        self.clamped(self.size)
                    }
                });
                let size = start + growth(delta);

                *dragged = Some(size);
                self.drag_to(size)
            }
            Request::Step(delta) => self.step(growth(delta)),
            Request::Toggle if self.on_collapsed_change.is_some() => {
                self.set_collapsed(!self.collapsed).into_iter().collect()
            }
            Request::Toggle | Request::Home | Request::End => return Outcome::Ignored,
        };

        if messages.is_empty() {
            Outcome::Unchanged
        } else {
            Outcome::Changed(messages)
        }
    }
}

impl<'a, Message: 'a> From<PanedView<'a, Message>> for Element<'a, Message> {
    fn from(view: PanedView<'a, Message>) -> Self {
        let first = view.side.is_first();
        let axis = if view.side.is_vertical() {
            Axis::Vertical
        } else {
            Axis::Horizontal
        };
        let children = if first {
            vec![view.pane, view.page]
        } else {
            vec![view.page, view.pane]
        };
        let resizable = view.resizable
            && (view.on_collapsed_change.is_some()
                || (view.on_resize.is_some() && !view.collapsed));

        Split::new(
            children,
            axis,
            view.direction == ReadingDirection::RightToLeft,
            resizable,
            view.keyboard_step,
            PaneSizing {
                size: view.pane_size,
                first,
                min_pane: view.min_pane_size,
                min_page: view.min_page_size,
                available: 0.0,
                collapsed: view.collapsed,
                on_resize: view.on_resize,
                on_collapsed_change: view.on_collapsed_change,
            },
        )
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pane_leaves_the_smallest_page_size() {
        assert_eq!(clamp_pane_size(300.0, 200.0, 400.0, 1000.0), 300.0);
        assert_eq!(clamp_pane_size(100.0, 200.0, 400.0, 1000.0), 200.0);
        assert_eq!(clamp_pane_size(900.0, 200.0, 400.0, 1000.0), 600.0);
        assert_eq!(clamp_pane_size(900.0, 200.0, 400.0, 300.0), 200.0);
    }
}
