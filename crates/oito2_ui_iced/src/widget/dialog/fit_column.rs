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

//! The column of a dialog, whose content yields height to the other parts.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Event, Length, Point, Rectangle, Size, Vector, mouse};

use crate::{Element, Theme};

/// A column that lays out every child but the flexible one first and gives
/// the flexible child the height left, so the children after it always show.
pub(in crate::widget) struct FitColumn<'a, Message> {
    children: Vec<Element<'a, Message>>,
    flexible: usize,
}

impl<'a, Message> FitColumn<'a, Message> {
    /// A column of `children`, where the one at `flexible` takes the height
    /// left by the others.
    pub(in crate::widget) fn new(children: Vec<Element<'a, Message>>, flexible: usize) -> Self {
        Self { children, flexible }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for FitColumn<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        self.children
            .iter()
            .fold(Size::new(Length::Shrink, Length::Shrink), |size, child| {
                let child = child.as_widget().size_hint();

                Size::new(
                    size.width.enclose(child.width),
                    size.height.enclose(child.height),
                )
            })
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = Widget::<Message, Theme, iced::Renderer>::size(self);
        let limits = limits.width(size.width).height(size.height);
        let compression = limits.compression();
        let max = limits.max();

        // While the width is compressed, the children that fill it take the
        // width of the widest other child.
        let width = if compression.width {
            self.children
                .iter_mut()
                .zip(&mut tree.children)
                .filter(|(child, _)| child.as_widget().size().width.fill_factor() == 0)
                .map(|(child, tree)| {
                    child
                        .as_widget_mut()
                        .layout(
                            tree,
                            renderer,
                            &layout::Limits::with_compression(Size::ZERO, max, compression),
                        )
                        .size()
                        .width
                })
                .fold(0.0, f32::max)
        } else {
            max.width
        };

        let mut nodes = vec![layout::Node::default(); self.children.len()];
        let mut left = max.height;
        let order = (0..self.children.len())
            .filter(|index| *index != self.flexible)
            .chain([self.flexible]);

        for index in order {
            let (Some(child), Some(tree)) =
                (self.children.get_mut(index), tree.children.get_mut(index))
            else {
                continue;
            };
            let size = child.as_widget().size();
            let fills = index == self.flexible
                && size.height.fill_factor() != 0
                && !compression.height
                && left.is_finite();
            let max_width = if size.width.fill_factor() == 0 {
                max.width
            } else {
                width
            };

            let node = child.as_widget_mut().layout(
                tree,
                renderer,
                &layout::Limits::with_compression(
                    Size::new(0.0, if fills { left } else { 0.0 }),
                    Size::new(max_width, left),
                    Size::new(false, compression.height),
                ),
            );

            left = (left - node.size().height).max(0.0);
            nodes[index] = node;
        }

        let mut intrinsic = Size::ZERO;

        for node in &mut nodes {
            node.move_to_mut(Point::new(0.0, intrinsic.height));
            intrinsic.width = intrinsic.width.max(node.size().width);
            intrinsic.height += node.size().height;
        }

        layout::Node::with_children(limits.resolve(size.width, size.height, intrinsic), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((child, state), child_layout) in self
                .children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                child
                    .as_widget_mut()
                    .operate(state, child_layout, renderer, operation);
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
        for ((child, state), child_layout) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                state,
                event,
                child_layout,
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
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for ((child, state), child_layout) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            child.as_widget().draw(
                state,
                renderer,
                theme,
                style,
                child_layout,
                cursor,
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
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, state), child_layout)| {
                child
                    .as_widget()
                    .mouse_interaction(state, child_layout, cursor, viewport, renderer)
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
        overlay::from_children(
            &mut self.children,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
