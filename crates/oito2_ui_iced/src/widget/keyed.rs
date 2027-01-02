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

//! A row or column whose children keep their state when they move.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Event, Length, Rectangle, Size, Vector, mouse};

use crate::{Element, Theme};

/// Wraps `content`, a widget with one child per key of `keys`, in the same
/// order. Between two views the state of each child, such as its focus,
/// follows its key instead of its position. The keys are unique.
pub(crate) fn keyed<'a, K, Message>(
    keys: Vec<K>,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message>
where
    K: Clone + PartialEq + 'static,
    Message: 'a,
{
    Element::new(Keyed {
        keys,
        content: content.into(),
    })
}

/// The widget built by [`keyed`].
struct Keyed<'a, K, Message> {
    keys: Vec<K>,
    content: Element<'a, Message>,
}

/// Puts `items`, which belong to the keys `old`, in the order of `new`, with
/// an item of `empty` for each key that `old` does not have.
fn rearrange<K: PartialEq, T>(
    items: Vec<T>,
    old: &[K],
    new: &[K],
    empty: impl Fn() -> T,
) -> Vec<T> {
    let mut items: Vec<Option<T>> = items.into_iter().map(Some).collect();

    new.iter()
        .map(|key| {
            old.iter()
                .position(|known| known == key)
                .and_then(|index| items.get_mut(index).and_then(Option::take))
                .unwrap_or_else(&empty)
        })
        .collect()
}

impl<K, Message> Widget<Message, Theme, iced::Renderer> for Keyed<'_, K, Message>
where
    K: Clone + PartialEq + 'static,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Vec<K>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(self.keys.clone())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let keys = tree.state.downcast_mut::<Vec<K>>();

        if *keys != self.keys {
            if let Some(content) = tree.children.first_mut() {
                let children = std::mem::take(&mut content.children);
                content.children = rearrange(children, keys, &self.keys, Tree::empty);
            }
            keys.clone_from(&self.keys);
        }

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
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_follow_their_keys() {
        let moved = rearrange(vec!["one", "two", "three"], &[1, 2, 3], &[3, 4, 1], || "");

        assert_eq!(moved, ["three", "", "one"]);
    }
}
