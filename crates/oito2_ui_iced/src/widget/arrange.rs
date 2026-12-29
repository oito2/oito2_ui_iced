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
//! A container whose children are placed by a function, which can also hide
//! some of them for the room there is.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Event, Length, Point, Rectangle, Size, Vector, mouse};

use crate::{Element, Theme};

/// The children of an [`Arrange`] during its layout.
pub(crate) struct Slots<'s, 'a, Message> {
    children: &'s mut [Element<'a, Message>],
    trees: &'s mut [Tree],
    renderer: &'s iced::Renderer,
}

impl<Message> Slots<'_, '_, Message> {
    /// Lays the child at `index` out in at most `max`.
    pub(crate) fn layout(&mut self, index: usize, max: Size) -> layout::Node {
        let max = Size::new(max.width.max(0.0), max.height.max(0.0));

        self.children[index].as_widget_mut().layout(
            &mut self.trees[index],
            self.renderer,
            &layout::Limits::new(Size::ZERO, max),
        )
    }
}

/// The node of a hidden child.
pub(crate) fn hidden() -> layout::Node {
    layout::Node::new(Size::ZERO)
}

type Place<'a, Message> = Box<dyn Fn(&mut Slots<'_, 'a, Message>, Size) -> layout::Node + 'a>;

/// A container whose children are placed by a function. See [`arrange`].
pub(crate) struct Arrange<'a, Message> {
    children: Vec<Element<'a, Message>>,
    width: Length,
    place: Place<'a, Message>,
}

/// Places `children` with `place`, which gets the largest size available
/// and returns a node with one child node per child, in order.
///
/// A child with an empty node is hidden: it isn't drawn, gets no events and
/// is skipped by widget operations.
pub(crate) fn arrange<'a, Message>(
    children: Vec<Element<'a, Message>>,
    width: Length,
    place: impl Fn(&mut Slots<'_, 'a, Message>, Size) -> layout::Node + 'a,
) -> Arrange<'a, Message> {
    Arrange {
        children,
        width,
        place: Box::new(place),
    }
}

/// Shows `wide` where there are at least `breakpoint` pixels of width and
/// `narrow` elsewhere.
#[cfg(feature = "svg")]
pub(crate) fn adaptive<'a, Message>(
    wide: impl Into<Element<'a, Message>>,
    narrow: impl Into<Element<'a, Message>>,
    breakpoint: f32,
) -> Arrange<'a, Message> {
    arrange(
        vec![wide.into(), narrow.into()],
        Length::Shrink,
        move |slots, max| {
            let shown = usize::from(max.width < breakpoint);
            let node = slots.layout(shown, max);
            let size = node.size();
            let nodes = if shown == 0 {
                vec![node, hidden()]
            } else {
                vec![hidden(), node]
            };

            layout::Node::with_children(size, nodes)
        },
    )
}

/// A row that fills the width, with `start` at its start and `end` at its
/// end, `gap` pixels apart at least. The end takes at most half of the
/// width and the start the rest.
pub(crate) fn share<'a, Message>(
    start: impl Into<Element<'a, Message>>,
    end: impl Into<Element<'a, Message>>,
    gap: f32,
) -> Arrange<'a, Message> {
    arrange(
        vec![start.into(), end.into()],
        Length::Fill,
        move |slots, max| {
            let end = slots.layout(1, Size::new(max.width / 2.0, max.height));
            let taken = if end.size().width > 0.0 {
                end.size().width + gap
            } else {
                0.0
            };
            let start = slots.layout(0, Size::new(max.width - taken, max.height));

            side_by_side(start, end, max.width)
        },
    )
}

/// A row that fills the width, with `start` at its start and `end` at its
/// end; where they don't fit `gap` pixels apart, the end moves below the
/// start, `line` pixels under it.
pub(crate) fn wrap<'a, Message>(
    start: impl Into<Element<'a, Message>>,
    end: impl Into<Element<'a, Message>>,
    gap: f32,
    line: f32,
) -> Arrange<'a, Message> {
    arrange(
        vec![start.into(), end.into()],
        Length::Fill,
        move |slots, max| {
            let start = slots.layout(0, max);
            let end = slots.layout(1, max);

            if start.size().width + gap + end.size().width <= max.width {
                return side_by_side(start, end, max.width);
            }

            let top = start.size().height + line;

            layout::Node::with_children(
                Size::new(max.width, top + end.size().height),
                vec![start, end.move_to(Point::new(0.0, top))],
            )
        },
    )
}

/// Two nodes at the ends of a row of `width`, centered on each other.
fn side_by_side(start: layout::Node, end: layout::Node, width: f32) -> layout::Node {
    let height = start.size().height.max(end.size().height);
    let start_top = (height - start.size().height) / 2.0;
    let end_position = Point::new(width - end.size().width, (height - end.size().height) / 2.0);

    layout::Node::with_children(
        Size::new(width, height),
        vec![
            start.move_to(Point::new(0.0, start_top)),
            end.move_to(end_position),
        ],
    )
}

/// Whether the child laid out at `layout` is shown.
fn is_shown(layout: Layout<'_>) -> bool {
    let bounds = layout.bounds();
    bounds.width > 0.0 || bounds.height > 0.0
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Arrange<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let mut slots = Slots {
            children: &mut self.children,
            trees: &mut tree.children,
            renderer,
        };

        (self.place)(&mut slots, limits.max())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let max = layout.bounds().size();

        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((child, tree), layout) in self
                .children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                if is_shown(layout) {
                    child
                        .as_widget_mut()
                        .operate(tree, layout, renderer, operation);
                } else {
                    crate::focus::release_unplaced(child, tree, renderer, max);
                }
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        for ((child, tree), layout) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .filter(|(_, layout)| is_shown(*layout))
        {
            child.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for ((child, tree), layout) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .filter(|(_, layout)| is_shown(*layout))
        {
            child
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .filter(|(_, layout)| is_shown(*layout))
            .map(|((child, tree), layout)| {
                child
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let overlays: Vec<_> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .filter(|(_, layout)| is_shown(*layout))
            .filter_map(|((child, tree), layout)| {
                child
                    .as_widget_mut()
                    .overlay(tree, layout, renderer, viewport, translation)
            })
            .collect();

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

impl<'a, Message: 'a> From<Arrange<'a, Message>> for Element<'a, Message> {
    fn from(arrange: Arrange<'a, Message>) -> Self {
        Element::new(arrange)
    }
}
