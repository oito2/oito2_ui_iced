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

//! Whether the focus shows: the keyboard modality.

use std::cell::Cell;

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay::{self, Overlay};
use iced::advanced::widget::Operation;
use iced::advanced::{Clipboard, Shell, renderer};
use iced::keyboard::key::Named;
use iced::{Event, Size, keyboard, mouse, touch};

thread_local! {
    static KEYBOARD: Cell<bool> = const { Cell::new(false) };
}

/// Whether the user is moving through the interface with the keyboard,
/// which is when focus rings and focus layers show.
///
/// It starts off. [`navigation`](super::navigation) turns it on when Tab, an
/// arrow key, Home, End, Page Up or Page Down is pressed, with or without
/// modifiers, and off when a mouse button, a touch or a pen is pressed.
/// Other keys, moving the pointer and scrolling leave it unchanged. It is
/// one value for all the windows of the thread that runs the views.
///
/// Text fields show their focus border whatever the modality.
#[must_use]
pub fn keyboard_modality() -> bool {
    KEYBOARD.get()
}

/// Turns the keyboard modality on or off, for a view without
/// [`navigation`](super::navigation) at its root.
pub fn set_keyboard_modality(on: bool) {
    KEYBOARD.set(on);
}

/// The modality `event` asks for, or `None` when it changes nothing.
fn modality_of(event: &Event) -> Option<bool> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key:
                keyboard::Key::Named(
                    Named::Tab
                    | Named::ArrowUp
                    | Named::ArrowDown
                    | Named::ArrowLeft
                    | Named::ArrowRight
                    | Named::Home
                    | Named::End
                    | Named::PageUp
                    | Named::PageDown,
                ),
            ..
        }) => Some(true),
        Event::Mouse(mouse::Event::ButtonPressed(_))
        | Event::Touch(touch::Event::FingerPressed { .. }) => Some(false),
        _ => None,
    }
}

/// Applies `event` to the modality and asks for a redraw when it changes.
pub(super) fn track<Message>(event: &Event, shell: &mut Shell<'_, Message>) {
    if let Some(on) = modality_of(event)
        && KEYBOARD.replace(on) != on
    {
        shell.request_redraw();
    }
}

/// An overlay that applies its events to the modality before its content
/// handles them.
pub(super) struct Tracked<'a, Message, Theme, Renderer> {
    content: overlay::Element<'a, Message, Theme, Renderer>,
}

impl<'a, Message, Theme, Renderer> Tracked<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    /// Wraps `content` as an overlay element.
    pub(super) fn wrap(
        content: overlay::Element<'a, Message, Theme, Renderer>,
    ) -> overlay::Element<'a, Message, Theme, Renderer> {
        overlay::Element::new(Box::new(Self { content }))
    }
}

impl<Message, Theme, Renderer> Overlay<Message, Theme, Renderer>
    for Tracked<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.content.as_overlay_mut().layout(renderer, bounds)
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        track(event, shell);
        self.content
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn overlay<'b>(
        &'b mut self,
        layout: Layout<'b>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content
            .as_overlay_mut()
            .overlay(layout, renderer)
            .map(|content| overlay::Element::new(Box::new(Tracked { content })))
    }

    fn index(&self) -> f32 {
        self.content.as_overlay().index()
    }
}
