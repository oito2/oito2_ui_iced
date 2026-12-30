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

//! A busy state for any button: its action is running, so presses do
//! nothing and a spinner shows in place of its icon or label, while its
//! look, its size and its focus stay.
//!
//! A [`Button`](super::button::Button) and an
//! [`IconButton`](super::button::IconButton) have it built in, as their
//! `busy` method. [`busy_button`] and [`busy_label`] give it to other
//! buttons.
//!
//! ```no_run
//! use oito2_ui_iced::widget::busy::{busy_button, busy_label};
//! use oito2_ui_iced::widget::button;
//!
//! # fn view<'a>(saving: bool) -> oito2_ui_iced::Element<'a, ()> {
//! busy_button(
//!     saving,
//!     button::button(busy_label(saving, "Save")).on_press(()),
//! )
//! .into()
//! # }
//! ```

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element as IcedElement, Event, Length, Rectangle, Size, Vector, mouse, touch};

use super::progress;
use crate::{Element, Theme, density, focus};

/// The ring thickness of the spinner.
const STROKE_WIDTH: f32 = 2.0;

/// A button that can be busy. See [`busy_button`].
pub struct BusyButton<'a, Message> {
    content: Element<'a, Message>,
    busy: bool,
}

/// Shows `content`, a button, and while `busy` ignores the pointer, touch,
/// Enter and Space on it. The button keeps its colors and its place in the
/// focus traversal, and the pointer shows progress over it.
pub fn busy_button<'a, Message>(
    busy: bool,
    content: impl Into<Element<'a, Message>>,
) -> BusyButton<'a, Message> {
    BusyButton {
        content: content.into(),
        busy,
    }
}

/// Whether `event` presses Enter or Space.
fn activates(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Enter | Named::Space),
            ..
        })
    )
}

/// Whether `event` presses a button of the pointer or a finger.
fn presses(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

impl<Message> Widget<Message, Theme, iced::Renderer> for BusyButton<'_, Message> {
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
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);

        layout::Node::with_children(content.size(), vec![content])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(content_layout) = layout.children().next() {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                content_layout,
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
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let Some(content_layout) = layout.children().next() else {
            return;
        };

        if self.busy {
            if presses(event) && cursor.is_over(layout.bounds()) {
                shell.capture_event();
                return;
            }

            if activates(event) {
                let focused = focus::run(
                    &mut self.content,
                    &mut tree.children[0],
                    content_layout,
                    renderer,
                    focus::operations::has_focus(),
                );

                if focused == Some(true) {
                    shell.capture_event();
                }
                return;
            }
        }

        // A button that was pressed when it became busy still gets the
        // release, away from it.
        let cursor = if self.busy {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            content_layout,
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
        if let Some(content_layout) = layout.children().next() {
            let cursor = if self.busy {
                mouse::Cursor::Unavailable
            } else {
                cursor
            };

            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content_layout,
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
        if self.busy {
            return if cursor.is_over(layout.bounds()) {
                mouse::Interaction::Progress
            } else {
                mouse::Interaction::None
            };
        }

        layout
            .children()
            .next()
            .map(|content_layout| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    content_layout,
                    cursor,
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
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<BusyButton<'a, Message>> for Element<'a, Message> {
    fn from(button: BusyButton<'a, Message>) -> Self {
        IcedElement::new(button)
    }
}

/// The icon or label of a button, with a spinner in its place while busy.
/// See [`busy_label`].
pub struct BusyLabel<'a, Message> {
    content: Element<'a, Message>,
    spinner: Element<'a, Message>,
    busy: bool,
}

/// Shows `content`, the icon or the label of a button, and while `busy` a
/// spinner in the same color centered in its place. The content still takes
/// its room, so the button keeps its size.
pub fn busy_label<'a, Message: 'a>(
    busy: bool,
    content: impl Into<Element<'a, Message>>,
) -> BusyLabel<'a, Message> {
    BusyLabel {
        content: content.into(),
        spinner: progress::circular_indeterminate()
            .size((density::icon_size() - 2.0).clamp(10.0, 20.0))
            .stroke_width(STROKE_WIDTH)
            .text_color(true)
            .into(),
        busy,
    }
}

impl<Message> BusyLabel<'_, Message> {
    /// The index of the child that shows: the content or the spinner.
    fn shown(&self) -> usize {
        usize::from(self.busy)
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for BusyLabel<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.spinner)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.content, &self.spinner]);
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
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let size = content.size();
        let spinner = self.spinner.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::INFINITE),
        );
        let offset = Vector::new(
            (size.width - spinner.size().width) / 2.0,
            (size.height - spinner.size().height) / 2.0,
        );

        layout::Node::with_children(size, vec![content, spinner.translate(offset)])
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
        let index = self.shown();
        let shown = if self.busy {
            &mut self.spinner
        } else {
            &mut self.content
        };

        if let Some(child_layout) = layout.children().nth(index) {
            shown.as_widget_mut().update(
                &mut tree.children[index],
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

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(content_layout) = layout.children().next() {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                content_layout,
                renderer,
                operation,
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
        let index = self.shown();
        let shown = if self.busy {
            &self.spinner
        } else {
            &self.content
        };

        if let Some(child_layout) = layout.children().nth(index) {
            shown.as_widget().draw(
                &tree.children[index],
                renderer,
                theme,
                style,
                child_layout,
                cursor,
                viewport,
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        if self.busy {
            return None;
        }

        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<BusyLabel<'a, Message>> for Element<'a, Message> {
    fn from(label: BusyLabel<'a, Message>) -> Self {
        IcedElement::new(label)
    }
}
