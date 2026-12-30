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

//! A wrapper that keeps the state of a composed field in the widget tree,
//! rebuilds the composition from it and observes the events the native
//! text input does not report, such as Escape, the arrows or the wheel.

use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::operation::{Focusable, Operation, TextInput};
use iced::advanced::widget::{Id, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::{Event, Length, Rectangle, Size, Vector, mouse};

use super::helpers::absorb;
use crate::{Element, Theme};

/// A message of the composition: a message of the app, published as it
/// is, or an own event handed to the host.
#[derive(Debug, Clone)]
pub(crate) enum Msg<Message, Own> {
    /// A message of the app.
    App(Message),
    /// An event handled by the host.
    Own(Own),
}

/// An element of the composition to focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    /// The text input.
    Input,
    /// The first focusable element that is not the text input.
    Button,
    /// The last focusable element.
    #[cfg(feature = "svg")]
    Last,
}

/// The situation of the composition when an event arrives, before the
/// composition handles it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Context {
    /// Whether the text input has the focus.
    pub(crate) input_focused: bool,
    /// Whether another element of the composition has the focus.
    pub(crate) other_focused: bool,
    /// The mouse cursor.
    pub(crate) cursor: mouse::Cursor,
    /// The bounds of the whole composition.
    pub(crate) bounds: Rectangle,
    /// The bounds of the text input, when there is one.
    pub(crate) input_bounds: Option<Rectangle>,
    /// Whether the composition captured the event (always false before
    /// it handles it).
    pub(crate) captured: bool,
}

/// What the host tells the handler of a composition.
pub(crate) enum Signal<'e, Own> {
    /// An own event of the composition.
    Own(Own),
    /// The text input gained (true) or lost (false) the focus.
    Focus(bool),
    /// An event, before the composition handles it.
    Before(&'e Event, &'e Context),
    /// An event, after the composition handled it.
    After(&'e Event, &'e Context),
}

/// The effects the handler asks the host to apply.
pub(crate) struct Effects<Message> {
    messages: Vec<Message>,
    capture: bool,
    rebuild: bool,
    focus: Option<Target>,
    #[cfg(feature = "svg")]
    step: Option<bool>,
    select_all: bool,
    hide_cursor: bool,
    skip_content: bool,
}

impl<Message> Effects<Message> {
    fn new() -> Self {
        Self {
            messages: Vec::new(),
            capture: false,
            rebuild: false,
            focus: None,
            #[cfg(feature = "svg")]
            step: None,
            select_all: false,
            hide_cursor: false,
            skip_content: false,
        }
    }

    /// Publishes `message` to the app.
    pub(crate) fn publish(&mut self, message: Message) {
        self.messages.push(message);
    }

    /// Captures the event.
    pub(crate) fn capture(&mut self) {
        self.capture = true;
    }

    /// Rebuilds the composition from the state.
    pub(crate) fn rebuild(&mut self) {
        self.rebuild = true;
    }

    /// Moves the focus to `target` and away from the rest of the
    /// composition.
    pub(crate) fn focus(&mut self, target: Target) {
        self.focus = Some(target);
    }

    /// Moves the focus to the next focusable element of the composition when
    /// `forward`, to the previous one otherwise, and stays at the ends.
    #[cfg(feature = "svg")]
    pub(crate) fn step_focus(&mut self, forward: bool) {
        self.step = Some(forward);
    }

    /// Selects the whole text of the input after focusing it.
    pub(crate) fn select_all(&mut self) {
        self.select_all = true;
    }

    /// Hands the composition the event without the cursor, during
    /// [`Signal::Before`], so a press ends without a click.
    pub(crate) fn hide_cursor(&mut self) {
        self.hide_cursor = true;
    }

    /// Keeps the event from the composition, during [`Signal::Before`],
    /// and leaves it to the rest of the window.
    pub(crate) fn skip_content(&mut self) {
        self.skip_content = true;
    }
}

/// The result of reconciling the state with the current properties.
pub(crate) struct Reconcile {
    /// Whether the composition must be rebuilt.
    pub(crate) rebuild: bool,
    /// The element to focus after the layout.
    pub(crate) focus: Option<Target>,
}

/// What a reconciler knows besides the state.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Situation {
    /// Whether the text input has the focus.
    pub(crate) focused: bool,
    /// Whether this is the first layout of a new view of the app.
    pub(crate) fresh: bool,
}

type View<'a, S, Message, Own> = Box<dyn Fn(&S) -> Element<'a, Msg<Message, Own>> + 'a>;
type Handler<'a, S, Message, Own> =
    Box<dyn Fn(&mut S, Signal<'_, Own>, &mut Effects<Message>) + 'a>;
type Reconciler<'a, S> = Box<dyn Fn(&mut S, Situation) -> Reconcile + 'a>;

/// Hosts a composition and its state `S`. See the module.
pub(crate) struct Host<'a, S, Message, Own> {
    content: Element<'a, Msg<Message, Own>>,
    view: Option<View<'a, S, Message, Own>>,
    handler: Handler<'a, S, Message, Own>,
    reconciler: Option<Reconciler<'a, S>>,
    fresh: bool,
    /// The composition the last diff compared, for the state it saw.
    prepared: RefCell<Option<Element<'a, Msg<Message, Own>>>>,
}

impl<'a, S: Default + 'static, Message: 'a, Own: 'static> Host<'a, S, Message, Own> {
    /// Hosts the composition `view` builds from the state, rebuilt
    /// whenever the handler asks for it.
    pub(crate) fn new(
        view: impl Fn(&S) -> Element<'a, Msg<Message, Own>> + 'a,
        handler: impl Fn(&mut S, Signal<'_, Own>, &mut Effects<Message>) + 'a,
    ) -> Self {
        Self {
            content: view(&S::default()),
            view: Some(Box::new(view)),
            handler: Box::new(handler),
            reconciler: None,
            fresh: true,
            prepared: RefCell::new(None),
        }
    }

    /// Hosts a composition that never changes.
    pub(crate) fn fixed(
        content: Element<'a, Msg<Message, Own>>,
        handler: impl Fn(&mut S, Signal<'_, Own>, &mut Effects<Message>) + 'a,
    ) -> Self {
        Self {
            content,
            view: None,
            handler: Box::new(handler),
            reconciler: None,
            fresh: true,
            prepared: RefCell::new(None),
        }
    }

    /// Reconciles the state with the properties before every layout;
    /// the closure also gets the [`Situation`] of the layout.
    pub(crate) fn reconcile(
        mut self,
        reconciler: impl Fn(&mut S, Situation) -> Reconcile + 'a,
    ) -> Self {
        self.reconciler = Some(Box::new(reconciler));
        self
    }
}

/// The state of the host in the widget tree.
struct State<S, Own> {
    user: S,
    input_focused: bool,
    pending: Option<(Target, bool)>,
    /// The own events of the overlays of the composition, handled at the
    /// next event of the host.
    queue: Queue<Own>,
}

/// Own events shared by the host and the overlays of its composition.
type Queue<Own> = Rc<RefCell<Vec<Own>>>;

/// Finds the text input and the focused elements of a composition.
#[derive(Default)]
struct Probe {
    after_input: bool,
    input_focused: bool,
    other_focused: bool,
    input_bounds: Option<Rectangle>,
}

impl Operation for Probe {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(&mut self, _id: Option<&Id>, bounds: Rectangle, _state: &mut dyn TextInput) {
        self.after_input = true;
        self.input_bounds.get_or_insert(bounds);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let is_input = std::mem::take(&mut self.after_input);

        if state.is_focused() {
            if is_input {
                self.input_focused = true;
            } else {
                self.other_focused = true;
            }
        }
    }
}

/// Focuses the target of a composition and unfocuses the rest.
struct Focus {
    target: Target,
    after_input: bool,
    done: bool,
}

impl Operation for Focus {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn TextInput) {
        self.after_input = true;
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let is_input = std::mem::take(&mut self.after_input);
        let is_target = match self.target {
            Target::Input => is_input,
            Target::Button => !is_input,
            #[cfg(feature = "svg")]
            Target::Last => false,
        };

        if is_target && !self.done {
            self.done = true;
            state.focus();
        } else {
            state.unfocus();
        }
    }
}

/// Selects the whole text of the first text input.
#[derive(Default)]
struct SelectAll {
    done: bool,
}

impl Operation for SelectAll {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn TextInput) {
        if !self.done {
            self.done = true;
            state.select_all();
        }
    }
}

/// Runs `operation` on the composition.
fn run<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
    operation: &mut dyn Operation,
) {
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, operation);
}

/// Returns what [`Probe`] finds in the composition.
fn probe<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
) -> Probe {
    let mut probe = Probe::default();
    run(content, tree, layout, renderer, &mut probe);
    probe
}

/// Focuses `target` in the composition and selects the text of the
/// input when `select_all` is true.
fn focus<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
    target: Target,
    select_all: bool,
) {
    #[cfg(feature = "svg")]
    if target == Target::Last {
        let last = crate::focus::operations::focus_last::<()>();
        let _ = crate::focus::run(content, tree, layout, renderer, last);
        return;
    }

    let mut operation = Focus {
        target,
        after_input: false,
        done: false,
    };
    run(content, tree, layout, renderer, &mut operation);

    if select_all {
        run(content, tree, layout, renderer, &mut SelectAll::default());
    }
}

impl<'a, S, Message, Own> Host<'a, S, Message, Own>
where
    S: Default + 'static,
    Message: 'a,
    Own: 'static,
{
    /// Tells the handler that the input focus changed when it did.
    fn track_focus(
        &self,
        state: &mut State<S, Own>,
        focused: bool,
        effects: &mut Effects<Message>,
    ) {
        if focused != state.input_focused {
            state.input_focused = focused;
            (self.handler)(&mut state.user, Signal::Focus(focused), effects);
        }
    }
}

impl<'a, S, Message, Own> Widget<Message, Theme, iced::Renderer> for Host<'a, S, Message, Own>
where
    S: Default + 'static,
    Message: 'a,
    Own: 'static,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<S, Own>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            user: S::default(),
            input_focused: false,
            pending: None,
            queue: Queue::<Own>::default(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.content.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        match &self.view {
            Some(view) => {
                let current = view(&tree.state.downcast_ref::<State<S, Own>>().user);
                tree.diff_children(std::slice::from_ref(&current));
                self.prepared.replace(Some(current));
            }
            None => tree.diff_children(std::slice::from_ref(&self.content)),
        }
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
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State<S, Own>>();
        let Some(child) = children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };

        let fresh = std::mem::take(&mut self.fresh);
        let prepared = self.prepared.take();
        let mut rebuild = false;

        if let Some(reconciler) = &self.reconciler {
            let situation = Situation {
                focused: state.input_focused,
                fresh,
            };
            let outcome = reconciler(&mut state.user, situation);
            rebuild = outcome.rebuild;

            if let Some(target) = outcome.focus {
                state.pending = Some((target, false));
            }
        }

        if !rebuild && let Some(prepared) = prepared {
            self.content = prepared;
        } else if (rebuild || fresh)
            && let Some(view) = &self.view
        {
            self.content = view(&state.user);
            child.diff(self.content.as_widget());
        }

        let node = self.content.as_widget_mut().layout(child, renderer, limits);

        if let Some((target, select_all)) = state.pending.take() {
            focus(
                &mut self.content,
                child,
                Layout::new(&node),
                renderer,
                target,
                select_all,
            );
        }

        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let Some(content_layout) = layout.children().next() else {
            return;
        };

        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                content_layout,
                renderer,
                operation,
            );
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
        let Some(content_layout) = layout.children().next() else {
            return;
        };
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<State<S, Own>>();
        let Some(child) = children.first_mut() else {
            return;
        };

        let mut effects = Effects::new();

        for own in state.queue.take() {
            (self.handler)(&mut state.user, Signal::Own(own), &mut effects);
        }

        let before = probe(&mut self.content, child, content_layout, renderer);
        self.track_focus(state, before.input_focused, &mut effects);

        let mut context = Context {
            input_focused: before.input_focused,
            other_focused: before.other_focused,
            cursor,
            bounds: layout.bounds(),
            input_bounds: before.input_bounds,
            captured: false,
        };

        (self.handler)(
            &mut state.user,
            Signal::Before(event, &context),
            &mut effects,
        );

        let content_cursor = if std::mem::take(&mut effects.hide_cursor) {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };

        let mut messages = Vec::new();
        if !std::mem::take(&mut effects.skip_content) {
            let mut local = Shell::new(&mut messages);

            self.content.as_widget_mut().update(
                child,
                event,
                content_layout,
                content_cursor,
                renderer,
                clipboard,
                &mut local,
                viewport,
            );

            context.captured = local.is_event_captured();
            absorb(shell, &local);
        }

        for message in messages {
            match message {
                Msg::App(message) => shell.publish(message),
                Msg::Own(own) => (self.handler)(&mut state.user, Signal::Own(own), &mut effects),
            }
        }

        (self.handler)(
            &mut state.user,
            Signal::After(event, &context),
            &mut effects,
        );

        let after = probe(&mut self.content, child, content_layout, renderer);
        self.track_focus(state, after.input_focused, &mut effects);

        for message in effects.messages.drain(..) {
            shell.publish(message);
        }

        if effects.capture {
            shell.capture_event();
        }

        let rebuilt = effects.rebuild && self.view.is_some();

        if rebuilt && let Some(view) = &self.view {
            self.content = view(&state.user);
            child.diff(self.content.as_widget());
            shell.invalidate_layout();
            shell.request_redraw();
        }

        #[cfg(feature = "svg")]
        if let Some(forward) = effects.step {
            use crate::focus::operations::{focus_next_clamped, focus_previous_clamped};
            use crate::focus::run;

            let content = &mut self.content;
            let _ = if forward {
                run(
                    content,
                    child,
                    content_layout,
                    renderer,
                    focus_next_clamped::<()>(),
                )
            } else {
                run(
                    content,
                    child,
                    content_layout,
                    renderer,
                    focus_previous_clamped::<()>(),
                )
            };
            shell.request_redraw();
        }

        if let Some(target) = effects.focus {
            if rebuilt {
                state.pending = Some((target, effects.select_all));
            } else {
                focus(
                    &mut self.content,
                    child,
                    content_layout,
                    renderer,
                    target,
                    effects.select_all,
                );
                shell.request_redraw();
            }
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
        if let Some(content_layout) = layout.children().next() {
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
        let content_layout = layout.children().next()?;
        let queue = Rc::clone(&tree.state.downcast_ref::<State<S, Own>>().queue);

        self.content
            .as_widget_mut()
            .overlay(
                &mut tree.children[0],
                content_layout,
                renderer,
                viewport,
                translation,
            )
            .map(|content| Forward::wrap(content, queue))
    }
}

impl<'a, S, Message, Own> From<Host<'a, S, Message, Own>> for Element<'a, Message>
where
    S: Default + 'static,
    Message: 'a,
    Own: 'static,
{
    fn from(host: Host<'a, S, Message, Own>) -> Self {
        Element::new(host)
    }
}

/// An overlay of the composition, such as a tooltip or a menu, that
/// publishes the app messages of its content and queues its own events
/// for the host.
struct Forward<'b, Message, Own> {
    content: overlay::Element<'b, Msg<Message, Own>, Theme, iced::Renderer>,
    queue: Queue<Own>,
}

impl<'b, Message: 'b, Own: 'b> Forward<'b, Message, Own> {
    /// Wraps `content` in an overlay element of app messages.
    fn wrap(
        content: overlay::Element<'b, Msg<Message, Own>, Theme, iced::Renderer>,
        queue: Queue<Own>,
    ) -> overlay::Element<'b, Message, Theme, iced::Renderer> {
        overlay::Element::new(Box::new(Self { content, queue }))
    }
}

impl<'b, Message: 'b, Own: 'b> overlay::Overlay<Message, Theme, iced::Renderer>
    for Forward<'b, Message, Own>
{
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        self.content.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let mut messages = Vec::new();
        {
            let mut local = Shell::new(&mut messages);

            self.content
                .as_overlay_mut()
                .update(event, layout, cursor, renderer, clipboard, &mut local);

            absorb(shell, &local);
        }

        for message in messages {
            match message {
                Msg::App(message) => shell.publish(message),
                Msg::Own(own) => {
                    self.queue.borrow_mut().push(own);
                    shell.request_redraw();
                }
            }
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, iced::Renderer>> {
        let queue = Rc::clone(&self.queue);

        self.content
            .as_overlay_mut()
            .overlay(layout, renderer)
            .map(|content| Forward::wrap(content, queue))
    }

    fn index(&self) -> f32 {
        self.content.as_overlay().index()
    }
}
