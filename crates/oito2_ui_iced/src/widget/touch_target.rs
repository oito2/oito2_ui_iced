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

//! The area of a control that answers to taps, larger than the control with
//! the touch [`density`].

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, mouse, touch};

use crate::density::{self, InputDensity};
use crate::tokens::size;

/// The area that answers to taps on a control drawn at `size`: with `touch`,
/// at least [`size::MIN_TOUCH_TARGET`] on each side; for a pointer, the
/// control itself.
#[must_use]
pub fn tap_target(control: Size, touch: bool) -> Size {
    if touch {
        Size::new(
            control.width.max(size::MIN_TOUCH_TARGET),
            control.height.max(size::MIN_TOUCH_TARGET),
        )
    } else {
        control
    }
}

/// Gives `content` a tap target of at least 48 pixels on each side with the
/// touch density: the content keeps its size, centered in the target, and a
/// tap in the margin around it goes to its nearest point. For a pointer the
/// content stays as it is.
///
/// The controls of this crate already have their targets.
pub fn touch_target<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> TouchTarget<'a, Message, Theme, Renderer> {
    TouchTarget {
        content: content.into(),
        inset: 0.0,
        yields_focus: false,
    }
}

/// A control in its tap target. See [`touch_target`].
pub struct TouchTarget<'a, Message, Theme = crate::Theme, Renderer = iced::Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    inset: f32,
    yields_focus: bool,
}

impl<Message, Theme, Renderer> TouchTarget<'_, Message, Theme, Renderer> {
    /// Sets how far inside the content its interactive part starts, so a
    /// tap on the edge of the content also moves into that part.
    pub(crate) fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    /// Takes the focus from the content on a press that another widget
    /// captured, which a content that stops at captured events misses.
    pub(crate) fn yields_focus(mut self) -> Self {
        self.yields_focus = true;
        self
    }

    /// The cursor for the content, laid out at `control` in `target`.
    fn cursor(
        &self,
        cursor: mouse::Cursor,
        target: Rectangle,
        control: Rectangle,
    ) -> mouse::Cursor {
        if is_touch() {
            redirect(cursor, target, control.shrink(self.inset))
        } else {
            cursor
        }
    }
}

/// Whether controls have the targets of the touch density.
pub(crate) fn is_touch() -> bool {
    density::get() == InputDensity::Touch
}

/// Places the laid out `control` in the center of its tap target, as large
/// as `limits` allow.
pub(crate) fn place(control: layout::Node, limits: &layout::Limits) -> layout::Node {
    let drawn = control.size();
    let target = tap_target(drawn, is_touch());
    let max = limits.max();
    let target = Size::new(
        target.width.min(max.width).max(drawn.width),
        target.height.min(max.height).max(drawn.height),
    );
    let control = control.move_to(Point::new(
        (target.width - drawn.width) / 2.0,
        (target.height - drawn.height) / 2.0,
    ));

    layout::Node::with_children(target, vec![control])
}

/// Moves a `cursor` in the margin of `target` to the nearest point inside
/// `control`.
pub(crate) fn redirect(
    cursor: mouse::Cursor,
    target: Rectangle,
    control: Rectangle,
) -> mouse::Cursor {
    match cursor {
        mouse::Cursor::Available(position)
            if target.contains(position) && !control.contains(position) =>
        {
            // The far edges are outside a rectangle.
            let inside = |value: f32, start: f32, length: f32| {
                value.min(start + length - EDGE.min(length)).max(start)
            };

            mouse::Cursor::Available(Point::new(
                inside(position.x, control.x, control.width),
                inside(position.y, control.y, control.height),
            ))
        }
        _ => cursor,
    }
}

/// How far inside the far edges of a control a redirected cursor lands.
const EDGE: f32 = 0.5;

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for TouchTarget<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let control = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);

        place(control, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(control) = layout.children().next() {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                control,
                renderer,
                operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Some(control) = layout.children().next() {
            let cursor = self.cursor(cursor, layout.bounds(), control.bounds());

            if self.yields_focus
                && shell.is_event_captured()
                && matches!(
                    event,
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                        | Event::Touch(touch::Event::FingerPressed { .. })
                )
            {
                crate::focus::release(&mut self.content, &mut tree.children[0], control, renderer);
            }

            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                control,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(control) = layout.children().next() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                control,
                self.cursor(cursor, layout.bounds(), control.bounds()),
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map(|control| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    control,
                    self.cursor(cursor, layout.bounds(), control.bounds()),
                    viewport,
                    renderer,
                )
            })
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<TouchTarget<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    fn from(target: TouchTarget<'a, Message, Theme, Renderer>) -> Self {
        Element::new(target)
    }
}
