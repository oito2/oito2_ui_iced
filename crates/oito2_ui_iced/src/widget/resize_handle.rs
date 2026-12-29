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

//! Draggable handles that resize panes, and the widget that lays panes out
//! along an axis with a one-pixel divider and a resize handle between each
//! two.
//!
//! A handle is as thick as the small spacing of the density across the axis, centered on its
//! divider, and fills the other direction. It shows the resize cursor while
//! hovered or dragged, takes part in focus traversal, moves by a keyboard
//! step on the arrow keys of its axis and reports Enter, Space, a double
//! click, Home and End. Its line is drawn in the primary text color while
//! hovered, dragged or focused, two pixels thick while focused, and in the
//! `outline_variant` role otherwise.

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse::click;
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::operation::{self, Operation};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay};
use iced::keyboard::{self, key::Named};
use iced::mouse;
use iced::time::Instant;
use iced::{Color, Event, Length, Point, Rectangle, Size, Vector, window};

use super::helpers::TOUCH_SLOP;
use super::splitter::Axis;
use crate::animation::{motion_duration, standard};
use crate::appearance;
use crate::tokens::motion;
use crate::{Element, Theme};

/// Thickness of the divider between two panes.
pub(crate) const DIVIDER: f32 = 1.0;

/// Thickness of the handle line while focused.
const FOCUSED_LINE: f32 = 2.0;

/// What a handle asks its owner to do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Request {
    /// Drags the divider by the given pixels toward the end of the axis in
    /// screen coordinates: right for a horizontal axis, down for a vertical
    /// one.
    Move(f32),
    /// Moves the divider like [`Request::Move`], by an arrow key press.
    Step(f32),
    /// Collapses or restores a pane: Enter, Space or a double click.
    Toggle,
    /// Moves the divider to the start limit: the Home key.
    Home,
    /// Moves the divider to the end limit: the End key.
    End,
}

/// How the owner of a handle handled a [`Request`].
pub(crate) enum Outcome<Message> {
    /// The request does not apply; a key press stays available to others.
    Ignored,
    /// The request applies but changed nothing.
    Unchanged,
    /// The request changed the sizes; the messages report them.
    Changed(Vec<Message>),
}

/// The interaction state of one handle.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Handle {
    focused: bool,
    drag: Option<f32>,
    /// The size the owner keeps for the current drag, before its limits.
    dragged: Option<f32>,
    last_click: Option<click::Click>,
    drawn: Option<(bool, bool)>,
}

impl operation::Focusable for Handle {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

/// The coordinate of `point` along `axis`.
fn along(axis: Axis, point: Point) -> f32 {
    match axis {
        Axis::Horizontal => point.x,
        Axis::Vertical => point.y,
    }
}

impl Handle {
    /// Whether the line shows the focus: focused with the keyboard.
    fn shows_focus(&self) -> bool {
        self.focused && crate::focus::keyboard_modality()
    }

    /// Whether the line is highlighted: hovered, dragged or showing the
    /// focus.
    fn highlighted(&self, bounds: Rectangle, cursor: mouse::Cursor) -> bool {
        self.shows_focus() || self.drag.is_some() || cursor.is_over(bounds)
    }

    /// Whether a drag is in progress.
    pub(crate) fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Removes the focus and ends any drag.
    pub(crate) fn reset(&mut self) {
        self.focused = false;
        self.drag = None;
        self.dragged = None;
    }

    /// Handles `event` for a handle at `bounds` moving along `axis`.
    ///
    /// A press on the handle starts a drag and captures the event; while
    /// dragging, every pointer movement is captured and reported as a
    /// [`Request::Move`] until the button is released, wherever the pointer
    /// is. A press elsewhere removes the focus. Key presses on the focused
    /// handle become requests and are left for the owner to capture.
    pub(crate) fn update<Message>(
        &mut self,
        axis: Axis,
        bounds: Rectangle,
        keyboard_step: f32,
        event: &Event,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) -> Option<Request> {
        let request = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(position) = cursor
                    .position_over(bounds)
                    .filter(|_| !shell.is_event_captured())
                {
                    self.drag = Some(along(axis, position));
                    self.dragged = None;
                    let click = click::Click::new(position, mouse::Button::Left, self.last_click);
                    self.last_click = Some(click);
                    shell.capture_event();

                    (click.kind() == click::Kind::Double).then_some(Request::Toggle)
                } else {
                    self.focused = false;
                    None
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(_)) => {
                if !cursor.is_over(bounds) {
                    self.focused = false;
                }
                None
            }
            // The cursor follows the scrolling around the handle, as the
            // position of the press did.
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                match (self.drag, cursor.land().position()) {
                    (Some(last), Some(position)) => {
                        let current = along(axis, position);
                        if self
                            .last_click
                            .is_some_and(|click| click.position().distance(position) > TOUCH_SLOP)
                        {
                            // A drag is not the first click of a double click.
                            self.last_click = None;
                        }
                        self.drag = Some(current);
                        shell.capture_event();

                        (current != last).then_some(Request::Move(current - last))
                    }
                    _ => None,
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                self.dragged = None;
                if self.drag.take().is_some() {
                    shell.capture_event();
                }
                None
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(named),
                modifiers,
                repeat,
                ..
            }) if self.focused && modifiers.is_empty() && !shell.is_event_captured() => {
                match key_request(axis, *named, keyboard_step) {
                    // A key held down toggles once.
                    Some(Request::Toggle) if *repeat => {
                        shell.capture_event();
                        None
                    }
                    request => request,
                }
            }
            _ => None,
        };

        let drawn = (self.highlighted(bounds, cursor), self.shows_focus());

        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.drawn = Some(drawn);
        } else if self.drawn.is_some_and(|previous| previous != drawn) {
            shell.request_redraw();
        }

        request
    }
}

/// The request of the named key on a focused handle moving along `axis`.
fn key_request(axis: Axis, key: Named, step: f32) -> Option<Request> {
    match (axis, key) {
        (Axis::Horizontal, Named::ArrowRight) | (Axis::Vertical, Named::ArrowDown) => {
            Some(Request::Step(step))
        }
        (Axis::Horizontal, Named::ArrowLeft) | (Axis::Vertical, Named::ArrowUp) => {
            Some(Request::Step(-step))
        }
        (_, Named::Enter | Named::Space) => Some(Request::Toggle),
        (_, Named::Home) => Some(Request::Home),
        (_, Named::End) => Some(Request::End),
        _ => None,
    }
}

/// The resize cursor of a handle moving along `axis`.
pub(crate) fn interaction(axis: Axis) -> mouse::Interaction {
    match axis {
        Axis::Horizontal => mouse::Interaction::ResizingHorizontally,
        Axis::Vertical => mouse::Interaction::ResizingVertically,
    }
}

/// A one-pixel divider starting at `start` along `axis`, across `bounds`.
fn divider_bounds(axis: Axis, bounds: Rectangle, start: f32, thickness: f32) -> Rectangle {
    match axis {
        Axis::Horizontal => Rectangle::new(
            Point::new(bounds.x + start, bounds.y),
            Size::new(thickness, bounds.height),
        ),
        Axis::Vertical => Rectangle::new(
            Point::new(bounds.x, bounds.y + start),
            Size::new(bounds.width, thickness),
        ),
    }
}

/// The handle of the divider starting at `start`: as thick as the small spacing,
/// centered on the divider. With `inside`, a handle that would cross an edge
/// of `bounds` moves inside it.
fn handle_bounds(axis: Axis, bounds: Rectangle, start: f32, inside: bool) -> Rectangle {
    let thickness = appearance::spacing().sm;
    let start = start + DIVIDER / 2.0 - thickness / 2.0;
    let start = if inside {
        start.min(extent_of(axis, bounds) - thickness).max(0.0)
    } else {
        start
    };

    divider_bounds(axis, bounds, start, thickness)
}

/// The length of `bounds` along `axis`.
fn extent_of(axis: Axis, bounds: Rectangle) -> f32 {
    match axis {
        Axis::Horizontal => bounds.width,
        Axis::Vertical => bounds.height,
    }
}

/// Decides the sizes of the panes of a [`Split`] and applies the requests
/// of its handles.
pub(crate) trait Sizing<Message> {
    /// The size of each child along the axis, in logical order, for an
    /// `extent` along the axis that includes the dividers.
    fn sizes(&mut self, extent: f32) -> Vec<f32>;

    /// Whether the child at `index` is hidden: laid out empty, neither drawn
    /// nor reachable.
    fn hidden(&self, _index: usize) -> bool {
        false
    }

    /// The child that slides out of view and whether it is out: its size
    /// shrinks to nothing with an animation, and grows back the same way.
    fn collapse(&self) -> Option<(usize, bool)> {
        None
    }

    /// Applies `request` to the divider after the child at `divider`, with
    /// moves already in logical direction (toward the last child). `dragged`
    /// keeps a size for as long as the current drag lasts.
    fn apply(
        &mut self,
        divider: usize,
        request: Request,
        dragged: &mut Option<f32>,
    ) -> Outcome<Message>;
}

/// How much of the child of [`Sizing::collapse`] shows, from 0 to 1, moving
/// to its target.
#[derive(Debug, Clone, Copy, Default)]
struct Reveal {
    value: f32,
    from: f32,
    to: f32,
    /// The first frame of the movement; `None` before it.
    since: Option<Instant>,
}

impl Reveal {
    /// A child at rest, out of view when `collapsed`.
    fn settled(collapsed: bool) -> Self {
        let value = if collapsed { 0.0 } else { 1.0 };

        Self {
            value,
            from: value,
            to: value,
            since: None,
        }
    }

    /// Moves to the state `collapsed`, at once without motion.
    fn target(&mut self, collapsed: bool) {
        let to = if collapsed { 0.0 } else { 1.0 };

        if to != self.to {
            *self = if motion_duration(motion::DURATION_SLOW).is_zero() {
                Self::settled(collapsed)
            } else {
                Self {
                    value: self.value,
                    from: self.value,
                    to,
                    since: None,
                }
            };
        }
    }

    /// Moves to the frame of `now`; returns whether more frames follow.
    fn advance(&mut self, now: Instant) -> bool {
        if self.value == self.to {
            return false;
        }

        let since = *self.since.get_or_insert(now);
        let duration = motion_duration(motion::DURATION_SLOW).as_secs_f32();
        let progress = if duration > 0.0 {
            now.saturating_duration_since(since).as_secs_f32() / duration
        } else {
            1.0
        };

        self.value = if progress >= 1.0 {
            self.to
        } else {
            self.from + (self.to - self.from) * standard(progress)
        };

        self.value != self.to
    }
}

/// Panes along an axis with a divider and a resize handle between each two.
pub(crate) struct Split<'a, Message> {
    children: Vec<Element<'a, Message>>,
    axis: Axis,
    mirrored: bool,
    resizable: bool,
    keyboard_step: f32,
    sizing: Box<dyn Sizing<Message> + 'a>,
    dividers: Vec<f32>,
    overflows: bool,
    /// The child that is partly or fully out of view, with the part of the
    /// split it shows in.
    clipped: Option<(usize, Rectangle)>,
}

/// The widget state of a [`Split`]: one [`Handle`] per divider.
#[derive(Debug, Default)]
struct State {
    handles: Vec<Handle>,
    reveal: Reveal,
    /// Whether a widget of the child that left the view may keep the focus.
    release_focus: bool,
}

impl<'a, Message> Split<'a, Message> {
    /// Lays `children` out along `axis` with sizes from `sizing`. With
    /// `mirrored`, a horizontal split runs from right to left. Without
    /// `resizable`, the dividers have no handle.
    pub(crate) fn new(
        children: Vec<Element<'a, Message>>,
        axis: Axis,
        mirrored: bool,
        resizable: bool,
        keyboard_step: f32,
        sizing: impl Sizing<Message> + 'a,
    ) -> Self {
        Self {
            children,
            axis,
            mirrored: mirrored && axis == Axis::Horizontal,
            resizable,
            keyboard_step,
            sizing: Box::new(sizing),
            dividers: Vec::new(),
            overflows: false,
            clipped: None,
        }
    }

    /// The handle bounds of every divider inside `bounds`.
    fn handles(&self, bounds: Rectangle) -> impl Iterator<Item = Rectangle> + '_ {
        self.dividers
            .iter()
            .map(move |start| handle_bounds(self.axis, bounds, *start, !self.overflows))
    }

    /// Whether the child at `index` neither shows nor takes events.
    fn hidden(&self, index: usize) -> bool {
        self.sizing.hidden(index)
            || self.clipped.is_some_and(|(clipped, area)| {
                clipped == index && extent_of(self.axis, area) <= 0.0
            })
    }

    /// The part of `bounds` the child at `index` shows in, when it does not
    /// show whole.
    fn visible_part(&self, index: usize, bounds: Rectangle) -> Option<Rectangle> {
        self.clipped
            .filter(|(clipped, _)| *clipped == index)
            .map(|(_, area)| area + Vector::new(bounds.x, bounds.y))
    }

    /// `cursor` for the child at `index`: gone over the part of the child
    /// that does not show.
    fn child_cursor(
        &self,
        index: usize,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Cursor {
        match self.visible_part(index, bounds) {
            Some(area) if !cursor.is_over(area) => mouse::Cursor::Unavailable,
            _ => cursor,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Split<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            handles: vec![Handle::default(); self.children.len().saturating_sub(1)],
            reveal: Reveal::settled(self.sizing.collapse().is_some_and(|(_, out)| out)),
            release_focus: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
        let state = tree.state.downcast_mut::<State>();
        state
            .handles
            .resize(self.children.len().saturating_sub(1), Handle::default());

        let collapsed = self.sizing.collapse().is_some_and(|(_, out)| out);
        state.release_focus |= collapsed && state.reveal.to != 0.0;
        state.reveal.target(collapsed);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let (extent, cross) = match self.axis {
            Axis::Horizontal => (size.width, size.height),
            Axis::Vertical => (size.height, size.width),
        };
        let mut sizes = self.sizing.sizes(extent);
        let count = self.children.len();
        let state = tree.state.downcast_mut::<State>();
        let shown = state.reveal.value;
        let release_focus = std::mem::take(&mut state.release_focus);

        // The space the collapsing child gives up goes to the other one.
        let collapsing = self
            .sizing
            .collapse()
            .map(|(index, _)| index)
            .filter(|_| shown < 1.0);
        let full = collapsing.and_then(|index| sizes.get(index).copied());
        let line = if shown <= 0.0 && collapsing.is_some() {
            0.0
        } else {
            DIVIDER
        };

        if let (Some(index), Some(full)) = (collapsing, full) {
            let used = full * shown;

            for (other, size) in sizes.iter_mut().enumerate() {
                *size = if other == index {
                    used
                } else {
                    (extent - used - line).max(0.0)
                };
            }
        }

        self.clipped = None;

        self.dividers.clear();
        let mut position = 0.0;
        let mut nodes = Vec::with_capacity(count);

        for (index, (child, child_tree)) in
            self.children.iter_mut().zip(&mut tree.children).enumerate()
        {
            let length = sizes.get(index).copied().unwrap_or(0.0).max(0.0);
            // A collapsing child keeps its size and is cut at the divider.
            let full = full.filter(|_| collapsing == Some(index));
            let laid_out = full.unwrap_or(length);
            let max = if self.sizing.hidden(index) {
                Size::ZERO
            } else {
                match self.axis {
                    Axis::Horizontal => Size::new(laid_out, cross),
                    Axis::Vertical => Size::new(cross, laid_out),
                }
            };
            let node = child.as_widget_mut().layout(
                child_tree,
                renderer,
                &layout::Limits::new(Size::ZERO, max),
            );
            let start = if self.mirrored {
                extent - position - length
            } else {
                position
            };
            let at = |start: f32| match self.axis {
                Axis::Horizontal => Point::new(start, 0.0),
                Axis::Vertical => Point::new(0.0, start),
            };
            let origin = if full.is_some() {
                let area = match self.axis {
                    Axis::Horizontal => Size::new(length, cross),
                    Axis::Vertical => Size::new(cross, length),
                };
                self.clipped = Some((index, Rectangle::new(at(start), area)));

                if (index == 0) == self.mirrored {
                    at(extent - laid_out)
                } else {
                    at(start)
                }
            } else {
                at(start)
            };
            let node = node.move_to(origin);

            if release_focus && self.sizing.collapse().is_some_and(|(out, _)| out == index) {
                child.as_widget_mut().operate(
                    child_tree,
                    Layout::new(&node),
                    renderer,
                    &mut operation::focusable::unfocus::<()>(),
                );
            }

            nodes.push(node);
            position += length;

            if index + 1 < count {
                self.dividers.push(if self.mirrored {
                    extent - position - line
                } else {
                    position
                });
                position += line;
            }
        }

        self.overflows = position > extent + 0.01;

        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        operation.container(None, bounds);

        let handles: Vec<Rectangle> = self.handles(bounds).collect();
        let resizable = self.resizable;
        let hidden: Vec<bool> = (0..self.children.len())
            .map(|index| self.hidden(index))
            .collect();
        let children = &mut self.children;
        let (state, trees) = (&mut tree.state, &mut tree.children);

        operation.traverse(&mut |operation| {
            for (index, ((child, child_tree), child_layout)) in children
                .iter_mut()
                .zip(trees.iter_mut())
                .zip(layout.children())
                .enumerate()
            {
                if !hidden[index] {
                    child
                        .as_widget_mut()
                        .operate(child_tree, child_layout, renderer, operation);
                } else {
                    crate::focus::release(child, child_tree, child_layout, renderer);
                }
            }

            for (handle, bounds) in state
                .downcast_mut::<State>()
                .handles
                .iter_mut()
                .zip(&handles)
            {
                if resizable {
                    operation.focusable(None, *bounds, handle);
                } else {
                    handle.reset();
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
        let bounds = layout.bounds();
        let mut on_handle = false;

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let reveal = &mut tree.state.downcast_mut::<State>().reveal;
            let before = reveal.value;

            if reveal.advance(*now) {
                shell.request_redraw();
            }
            if reveal.value != before {
                shell.invalidate_layout();
            }
        }

        if self.resizable {
            let handles: Vec<Rectangle> = self.handles(bounds).collect();
            let state = tree.state.downcast_mut::<State>();

            for (divider, (handle, handle_bounds)) in
                state.handles.iter_mut().zip(handles).enumerate()
            {
                let request = handle.update(
                    self.axis,
                    handle_bounds,
                    self.keyboard_step,
                    event,
                    cursor,
                    shell,
                );
                on_handle |= handle.is_dragging() || cursor.is_over(handle_bounds);

                let Some(request) = request else {
                    continue;
                };
                let request = match request {
                    Request::Move(delta) if self.mirrored => Request::Move(-delta),
                    Request::Step(delta) if self.mirrored => Request::Step(-delta),
                    request => request,
                };

                match self.sizing.apply(divider, request, &mut handle.dragged) {
                    Outcome::Ignored => {}
                    Outcome::Unchanged => shell.capture_event(),
                    Outcome::Changed(messages) => {
                        for message in messages {
                            shell.publish(message);
                        }
                        shell.capture_event();
                    }
                }
            }
        }

        if shell.is_event_captured() {
            return;
        }

        let cursor = if on_handle {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        let hidden: Vec<bool> = (0..self.children.len())
            .map(|index| self.hidden(index))
            .collect();
        let cursors: Vec<mouse::Cursor> = (0..self.children.len())
            .map(|index| self.child_cursor(index, bounds, cursor))
            .collect();

        for (index, ((child, child_tree), child_layout)) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .enumerate()
        {
            if hidden[index] {
                continue;
            }

            child.as_widget_mut().update(
                child_tree,
                event,
                child_layout,
                cursors[index],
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
        let bounds = layout.bounds();
        let roles = theme.roles();
        let state = tree.state.downcast_ref::<State>();
        let dragging = state.handles.iter().any(Handle::is_dragging);
        let on_handle = self.resizable && self.handles(bounds).any(|h| cursor.is_over(h));
        let child_cursor = if dragging || on_handle {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };

        let draw = |renderer: &mut iced::Renderer, viewport: &Rectangle| {
            for (index, ((child, child_tree), child_layout)) in self
                .children
                .iter()
                .zip(&tree.children)
                .zip(layout.children())
                .enumerate()
            {
                if self.hidden(index) {
                    continue;
                }

                let cursor = self.child_cursor(index, bounds, child_cursor);
                let draw = |renderer: &mut iced::Renderer, viewport: &Rectangle| {
                    child.as_widget().draw(
                        child_tree,
                        renderer,
                        theme,
                        style,
                        child_layout,
                        cursor,
                        viewport,
                    );
                };

                match self.visible_part(index, bounds) {
                    Some(area) => {
                        if let Some(clip) = area.intersection(viewport) {
                            iced::advanced::Renderer::with_layer(renderer, clip, |renderer| {
                                draw(renderer, &clip);
                            });
                        }
                    }
                    None => draw(renderer, viewport),
                }
            }

            for (divider, start) in self.dividers.iter().enumerate() {
                let handle = state.handles.get(divider).copied().unwrap_or_default();
                let handle_bounds = handle_bounds(self.axis, bounds, *start, !self.overflows);
                let highlighted = self.resizable && handle.highlighted(handle_bounds, cursor);
                let focused = self.resizable && handle.shows_focus();

                let collapsed = (0..self.children.len())
                    .any(|index| self.clipped.is_some() && self.hidden(index));

                if !collapsed {
                    fill(
                        renderer,
                        divider_bounds(self.axis, bounds, *start, DIVIDER),
                        roles.outline_variant,
                    );
                }

                if highlighted {
                    let thickness = if focused { FOCUSED_LINE } else { DIVIDER };
                    let line_start = *start + DIVIDER / 2.0 - thickness / 2.0;
                    let line_start = if collapsed {
                        line_start
                            .min(extent_of(self.axis, bounds) - thickness)
                            .max(0.0)
                    } else {
                        line_start
                    };
                    fill(
                        renderer,
                        divider_bounds(self.axis, bounds, line_start, thickness),
                        roles.semantic.primary_text,
                    );
                }
            }
        };

        if self.overflows {
            if let Some(clip) = bounds.intersection(viewport) {
                iced::advanced::Renderer::with_layer(renderer, clip, |renderer| {
                    draw(renderer, &clip);
                });
            }
        } else {
            draw(renderer, viewport);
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
        let bounds = layout.bounds();

        if self.resizable {
            let state = tree.state.downcast_ref::<State>();
            let dragging = state.handles.iter().any(Handle::is_dragging);

            if dragging || self.handles(bounds).any(|handle| cursor.is_over(handle)) {
                return interaction(self.axis);
            }
        }

        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .enumerate()
            .filter(|(index, _)| !self.hidden(*index))
            .map(|(index, ((child, child_tree), child_layout))| {
                child.as_widget().mouse_interaction(
                    child_tree,
                    child_layout,
                    self.child_cursor(index, bounds, cursor),
                    viewport,
                    renderer,
                )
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
        let hidden: Vec<bool> = (0..self.children.len())
            .map(|index| self.hidden(index))
            .collect();
        let overlays: Vec<_> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .zip(hidden)
            .filter(|(_, hidden)| !hidden)
            .filter_map(|(((child, child_tree), child_layout), _)| {
                child.as_widget_mut().overlay(
                    child_tree,
                    child_layout,
                    renderer,
                    viewport,
                    translation,
                )
            })
            .collect();

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

/// Fills `bounds` with `color`.
fn fill(renderer: &mut iced::Renderer, bounds: Rectangle, color: Color) {
    iced::advanced::Renderer::fill_quad(
        renderer,
        Quad {
            bounds,
            ..Quad::default()
        },
        color,
    );
}

impl<'a, Message: 'a> From<Split<'a, Message>> for Element<'a, Message> {
    fn from(split: Split<'a, Message>) -> Self {
        Element::new(split)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_keys_follow_the_axis() {
        assert_eq!(
            key_request(Axis::Horizontal, Named::ArrowRight, 16.0),
            Some(Request::Step(16.0))
        );
        assert_eq!(
            key_request(Axis::Horizontal, Named::ArrowLeft, 16.0),
            Some(Request::Step(-16.0))
        );
        assert_eq!(key_request(Axis::Horizontal, Named::ArrowDown, 16.0), None);
        assert_eq!(
            key_request(Axis::Vertical, Named::ArrowDown, 8.0),
            Some(Request::Step(8.0))
        );
        assert_eq!(
            key_request(Axis::Vertical, Named::ArrowUp, 8.0),
            Some(Request::Step(-8.0))
        );
        assert_eq!(
            key_request(Axis::Vertical, Named::Enter, 8.0),
            Some(Request::Toggle)
        );
        assert_eq!(
            key_request(Axis::Vertical, Named::Home, 8.0),
            Some(Request::Home)
        );
    }

    #[test]
    fn the_handle_is_centered_on_the_divider() {
        let bounds = Rectangle::new(Point::new(10.0, 0.0), Size::new(300.0, 100.0));
        let handle = handle_bounds(Axis::Horizontal, bounds, 100.0, true);

        assert_eq!(handle.width, appearance::spacing().sm);
        assert_eq!(handle.center_x(), 10.0 + 100.0 + DIVIDER / 2.0);
        assert_eq!(handle.height, 100.0);

        let first = handle_bounds(Axis::Horizontal, bounds, 0.0, true);
        let last = handle_bounds(Axis::Horizontal, bounds, 300.0, true);

        assert_eq!(first.x, 10.0);
        assert_eq!(last.x + last.width, 310.0);
    }
}
