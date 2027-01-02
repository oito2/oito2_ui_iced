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

//! An interface that stays alive between events and is rebuilt only on a
//! message or when it is outdated, as the Iced runtime does. The widgets
//! keep their state from one view to the next.

use std::time::{Duration, Instant};

use iced::advanced::clipboard::{Clipboard, Kind};
use iced::advanced::input_method::InputMethod;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::Outcome;
use iced::advanced::widget::operation::{self, Operation};
use iced::keyboard::{self, Modifiers, key::Named};
use iced::widget::Space;
use iced::{Event, Point, Rectangle, Size, mouse, touch, window};
use iced_test::Selector;
use iced_test::runtime::user_interface::{Cache, State, UserInterface};
use iced_test::selector::Bounded;
use iced_test::simulator;
use oito2_ui_iced::{Element, Theme};
use oito2_ui_iced_test_utils as support;

/// A clipboard in memory.
#[derive(Default)]
pub struct Memory(pub Option<String>);

impl Clipboard for Memory {
    fn read(&self, _kind: Kind) -> Option<String> {
        self.0.clone()
    }

    fn write(&mut self, _kind: Kind, contents: String) {
        self.0 = Some(contents);
    }
}

/// An application of the state `S` and the messages `M`.
pub struct Live<S, M: 'static> {
    pub state: S,
    /// Every message published so far.
    pub messages: Vec<M>,
    pub clipboard: Memory,
    /// The input method asked for by the last event.
    pub input_method: InputMethod,
    /// The frame that the last event asked for.
    pub redraw: window::RedrawRequest,
    view: fn(&S) -> Element<'static, M>,
    update: fn(&mut S, &M),
    ui: Option<UserInterface<'static, M, Theme, iced::Renderer>>,
    renderer: iced::Renderer,
    size: Size,
    cursor: mouse::Cursor,
}

impl<S, M> Live<S, M> {
    pub fn new(
        size: (f32, f32),
        state: S,
        view: fn(&S) -> Element<'static, M>,
        update: fn(&mut S, &M),
    ) -> Self {
        let settings = support::settings();
        // Loads the fonts of the settings.
        let _fonts = simulator::Simulator::<()>::with_settings(support::settings(), Space::new());
        let renderer =
            iced_test::futures::futures::executor::block_on(<iced::Renderer as Headless>::new(
                settings.default_font,
                settings.default_text_size,
                Some("tiny-skia"),
            ))
            .expect("the software renderer");
        let mut live = Self {
            state,
            messages: Vec::new(),
            clipboard: Memory::default(),
            input_method: InputMethod::Disabled,
            redraw: window::RedrawRequest::Wait,
            view,
            update,
            ui: None,
            renderer,
            size: size.into(),
            cursor: mouse::Cursor::Unavailable,
        };

        live.rebuild();
        live
    }

    /// Shows the view of the current state.
    pub fn rebuild(&mut self) {
        let cache = self
            .ui
            .take()
            .map_or_else(Cache::new, UserInterface::into_cache);

        self.ui = Some(UserInterface::build(
            (self.view)(&self.state),
            self.size,
            cache,
            &mut self.renderer,
        ));
    }

    /// Gives the window another size.
    pub fn resize(&mut self, size: (f32, f32)) {
        self.size = size.into();
        self.rebuild();
    }

    pub fn send(&mut self, events: impl IntoIterator<Item = Event>) {
        for event in events {
            let mut messages = Vec::new();
            let (state, _) = self.ui.as_mut().expect("the interface").update(
                &[event],
                self.cursor,
                &mut self.renderer,
                &mut self.clipboard,
                &mut messages,
            );
            if let State::Updated {
                input_method,
                redraw_request,
                ..
            } = &state
            {
                self.input_method = input_method.clone();
                self.redraw = *redraw_request;
            }

            let stale = !messages.is_empty() || matches!(state, State::Outdated);

            for message in messages {
                (self.update)(&mut self.state, &message);
                self.messages.push(message);
            }

            if stale {
                self.rebuild();
            }
        }
    }

    /// Sends every event at once; the app answers after the last one.
    pub fn batch(&mut self, events: impl IntoIterator<Item = Event>) {
        let events: Vec<Event> = events.into_iter().collect();
        let mut messages = Vec::new();
        let _ = self.ui.as_mut().expect("the interface").update(
            &events,
            self.cursor,
            &mut self.renderer,
            &mut self.clipboard,
            &mut messages,
        );

        for message in messages {
            (self.update)(&mut self.state, &message);
            self.messages.push(message);
        }

        self.rebuild();
    }

    /// Runs `operation` and the operations it chains.
    pub fn operate(&mut self, operation: impl Operation<()> + 'static) {
        let mut next: Option<Box<dyn Operation<()>>> = Some(Box::new(operation));

        while let Some(mut operation) = next.take() {
            self.ui
                .as_mut()
                .expect("the interface")
                .operate(&self.renderer, operation.as_mut());

            if let Outcome::Chain(chained) = operation.finish() {
                next = Some(chained);
            }
        }
    }

    /// The bounds of what `selector` finds.
    pub fn find<Q>(&mut self, selector: Q) -> Option<Rectangle>
    where
        Q: Selector + Send,
        Q::Output: Bounded + Clone + Send,
    {
        let mut find = selector.find();

        self.ui
            .as_mut()
            .expect("the interface")
            .operate(&self.renderer, &mut operation::black_box(&mut find));

        match find.finish() {
            operation::Outcome::Some(found) => found.map(|target: Q::Output| target.bounds()),
            _ => None,
        }
    }

    pub fn point_at(&mut self, position: Point) {
        self.cursor = mouse::Cursor::Available(position);
        self.send([Event::Mouse(mouse::Event::CursorMoved { position })]);
    }

    pub fn click(&mut self, position: Point) {
        self.point_at(position);
        self.send(simulator::click());
    }

    /// Drags the left button from `from` by `by`, in small steps.
    pub fn drag(&mut self, from: Point, by: iced::Vector) {
        self.point_at(from);
        self.send([Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);

        for step in 1..=10 {
            self.point_at(from + by * (step as f32 / 10.0));
        }

        self.send([Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))]);
    }

    /// Moves a finger from `from` by `by`, in small steps; a zero `by` is
    /// a tap.
    pub fn swipe(&mut self, from: Point, by: iced::Vector) {
        let id = touch::Finger(1);
        let end = from + by;

        self.cursor = mouse::Cursor::Available(from);
        self.send([Event::Touch(touch::Event::FingerPressed {
            id,
            position: from,
        })]);

        if by != iced::Vector::ZERO {
            for step in 1..=10 {
                let position = from + by * (step as f32 / 10.0);

                self.cursor = mouse::Cursor::Available(position);
                self.send([Event::Touch(touch::Event::FingerMoved { id, position })]);
            }
        }

        self.send([Event::Touch(touch::Event::FingerLifted {
            id,
            position: end,
        })]);
        self.cursor = mouse::Cursor::Unavailable;
    }

    /// Rests a finger at `position` for `rest`, then lifts it.
    pub fn press_for(&mut self, position: Point, rest: Duration) {
        let id = touch::Finger(1);
        let now = Instant::now();

        self.cursor = mouse::Cursor::Available(position);
        self.send([Event::Touch(touch::Event::FingerPressed { id, position })]);
        self.frame(now);
        self.frame(now + rest);
        self.send([Event::Touch(touch::Event::FingerLifted { id, position })]);
        self.cursor = mouse::Cursor::Unavailable;
    }

    pub fn right_click(&mut self, position: Point) {
        self.point_at(position);
        self.send([
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
        ]);
    }

    pub fn tap(&mut self, position: Point) {
        self.swipe(position, iced::Vector::ZERO);
    }

    pub fn key(&mut self, key: Named) {
        self.send(simulator::tap_key(key, None));
    }

    /// Holds `key` down for two repeats, then releases it.
    pub fn hold(&mut self, key: Named) {
        let mut events: Vec<Event> = simulator::tap_key(key, None).collect();
        let mut repeated = events[0].clone();

        if let Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. }) = &mut repeated {
            *repeat = true;
        }

        events.splice(1..1, [repeated.clone(), repeated]);
        self.send(events);
    }

    pub fn typewrite(&mut self, text: &str) {
        let events: Vec<Event> = simulator::typewrite(text).collect();

        self.send(events);
    }

    pub fn modifiers(&mut self, modifiers: Modifiers) {
        self.send([Event::Keyboard(keyboard::Event::ModifiersChanged(
            modifiers,
        ))]);
    }

    /// Draws the frame of `now`.
    pub fn frame(&mut self, now: Instant) {
        self.send([Event::Window(window::Event::RedrawRequested(now))]);
    }

    /// The colors of the interface as it looks now, at one pixel per
    /// logical pixel.
    pub fn screenshot(&mut self, theme: &Theme) -> impl Fn(Point) -> [u8; 3] + use<S, M> {
        let style = iced::advanced::renderer::Style {
            text_color: theme.roles().on_surface,
        };
        self.ui.as_mut().expect("the interface").draw(
            &mut self.renderer,
            theme,
            &style,
            self.cursor,
        );

        let width = self.size.width as u32;
        let pixels = self.renderer.screenshot(
            Size::new(width, self.size.height as u32),
            1.0,
            theme.roles().surface,
        );

        move |point| {
            let index = (point.y as usize * width as usize + point.x as usize) * 4;

            [pixels[index], pixels[index + 1], pixels[index + 2]]
        }
    }

    /// Draws a few frames, enough for every animation to end.
    pub fn settle(&mut self) {
        for second in 1..6 {
            self.frame(Instant::now() + Duration::from_secs(second));
        }
    }
}
