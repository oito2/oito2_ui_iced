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

//! Alerts: message boxes with actions and a dismiss button, and stacks that
//! show the most urgent ones first.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::alert::{alert, alert_stack};
//! use oito2_ui_iced::widget::info::InfoType;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Retry,
//!     Dismiss(u32),
//!     ShowAll(bool),
//! }
//!
//! # fn view<'a>(l10n: &Localizations, expanded: bool) -> oito2_ui_iced::Element<'a, Message> {
//! alert_stack(
//!     l10n,
//!     [(
//!         1,
//!         alert(InfoType::Danger)
//!             .title("Sync failed")
//!             .message("The server did not answer.")
//!             .action("Retry", Message::Retry)
//!             .on_dismiss(l10n, Message::Dismiss(1)),
//!     )],
//! )
//! .expanded(expanded)
//! .on_expand(Message::ShowAll)
//! .into()
//! # }
//! ```

use std::borrow::Cow;
use std::cmp::Reverse;
use std::time::Instant;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, overlay, renderer};
use iced::widget::button::{Catalog as _, Status};
use iced::widget::text::IntoFragment;
use iced::widget::{Column, Row, container};
use iced::{
    Alignment, Element as IcedElement, Event, Length, Padding, Point, Rectangle, Size, Vector,
    mouse, window,
};

use super::arrange::arrange as place;
use super::info::{self, BOX_TINT_OPACITY, InfoType};
use super::min_size::{Minimum, min_size};
use super::{button, styled_text};
use crate::animation::{Clock, motion_duration, standard};
#[cfg(feature = "svg")]
use crate::icon::lucide;
use crate::l10n::Localizations;
use crate::theme::{HOVER_OPACITY, PRESSED_OPACITY, TRANSPARENT, state_layer};
use crate::tokens::{motion, typography};
use crate::{Element, Theme, appearance};

/// The least height of a compact alert.
const COMPACT_HEIGHT: f32 = 40.0;

/// A message box with actions. See [`alert`].
pub struct Alert<'a, Message> {
    kind: InfoType,
    title: Option<Cow<'a, str>>,
    message: Option<Cow<'a, str>>,
    content: Option<Element<'a, Message>>,
    icon: Option<Element<'a, Message>>,
    actions: Vec<Element<'a, Message>>,
    dismiss: Option<(&'static str, Message)>,
    compact: bool,
}

/// A box tinted by `kind`, filling the available width, with the icon of
/// the kind, a title, a message, actions and a dismiss button.
pub fn alert<'a, Message>(kind: InfoType) -> Alert<'a, Message> {
    Alert {
        kind,
        title: None,
        message: None,
        content: None,
        icon: None,
        actions: Vec::new(),
        dismiss: None,
        compact: false,
    }
}

impl<'a, Message: Clone + 'a> Alert<'a, Message> {
    /// Sets the headline, drawn in the kind color.
    #[must_use]
    pub fn title(mut self, title: impl IntoFragment<'a>) -> Self {
        self.title = Some(title.into_fragment());
        self
    }

    /// Sets the message text.
    #[must_use]
    pub fn message(mut self, message: impl IntoFragment<'a>) -> Self {
        self.message = Some(message.into_fragment());
        self
    }

    /// Shows `content` in place of the message.
    pub(crate) fn content(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Replaces the kind icon; text and icons in it are drawn in the kind
    /// color.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Adds a text button with `label` in the kind color, which publishes
    /// `on_press`: below the message, or at the end when
    /// [compact](Alert::compact).
    #[must_use]
    pub fn action(self, label: impl IntoFragment<'a>, on_press: Message) -> Self {
        let kind = self.kind;
        let action = button::text(label)
            .class(action_class(kind))
            .no_min_width()
            .on_press(on_press);

        self.action_element(action)
    }

    /// Adds `action`, such as another button, after the other actions.
    #[must_use]
    pub fn action_element(mut self, action: impl Into<Element<'a, Message>>) -> Self {
        self.actions.push(action.into());
        self
    }

    /// Shows a button with the localized "Dismiss" label that publishes
    /// `on_dismiss`.
    #[must_use]
    pub fn on_dismiss(mut self, localizations: &Localizations, on_dismiss: Message) -> Self {
        self.dismiss = Some((localizations.dismiss(), on_dismiss));
        self
    }

    /// Sets whether the alert shows on one row with less padding.
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

/// The class of a text button in the readable color of `kind`.
pub(crate) fn action_class<'a>(kind: InfoType) -> button::Class<'a> {
    button::Class::Custom(Box::new(move |theme, status| {
        action_style(kind, theme, status)
    }))
}

/// Lines up the labels of the text buttons of `content` with the message of
/// an alert; the padding of the buttons reaches out toward the icon.
pub(crate) fn align_text_buttons<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let shift = appearance::spacing().md;

    place(vec![content.into()], Length::Fill, move |slots, max| {
        let node = slots.layout(0, Size::new(max.width + shift, max.height));
        let size = Size::new(max.width, node.size().height);

        layout::Node::with_children(size, vec![node.move_to(Point::new(-shift, 0.0))])
    })
    .into()
}

/// The style of a text button in the readable color of `kind`.
fn action_style(kind: InfoType, theme: &Theme, status: Status) -> iced::widget::button::Style {
    let foreground = kind.colors(theme.roles(), BOX_TINT_OPACITY).1;
    let layer = match status {
        Status::Hovered => Some(HOVER_OPACITY),
        Status::Pressed => Some(PRESSED_OPACITY),
        Status::Active | Status::Disabled => None,
    };

    iced::widget::button::Style {
        background: layer.map(|opacity| state_layer(TRANSPARENT, foreground, opacity).into()),
        text_color: foreground,
        ..theme.style(&button::Class::Text, status)
    }
}

/// The button that dismisses an alert.
fn dismiss_button<'a, Message: Clone + 'a>(
    label: &'static str,
    on_press: Message,
) -> Element<'a, Message> {
    #[cfg(feature = "svg")]
    let button = button::icon_button(lucide::X).in_title_bar().tooltip(label);
    #[cfg(not(feature = "svg"))]
    let button = button::text(label);

    button.on_press(on_press).into()
}

impl<'a, Message: Clone + 'a> From<Alert<'a, Message>> for Element<'a, Message> {
    fn from(alert: Alert<'a, Message>) -> Self {
        let spacing = appearance::spacing();
        let kind = alert.kind;
        let title = alert.title.map(|title| info::kind_title(kind, title));
        let message = alert
            .message
            .map(|message| styled_text(message, typography::BODY_MEDIUM).into())
            .or(alert.content);
        let leading = info::kind_icon(kind, alert.icon);
        let has_actions = !alert.actions.is_empty();
        let actions = Row::with_children(alert.actions)
            .spacing(spacing.xs)
            .align_y(Alignment::Center);
        let dismiss = alert
            .dismiss
            .map(|(label, on_press)| dismiss_button(label, on_press));

        if alert.compact {
            let texts = Row::with_children(title.into_iter().chain(message))
                .spacing(spacing.sm)
                .align_y(Alignment::Center)
                .wrap();
            let row = Row::new()
                .push(leading)
                .push(container(texts).width(Length::Fill))
                .push(has_actions.then_some(actions))
                .push(dismiss)
                .spacing(spacing.sm)
                .align_y(Alignment::Center);

            return info::frame(
                kind,
                min_size(
                    row,
                    Minimum::None,
                    Minimum::Fixed(COMPACT_HEIGHT - 2.0 * spacing.xs),
                ),
                Padding {
                    left: spacing.md,
                    ..Padding::new(spacing.xs)
                },
            );
        }

        let mut texts = Column::with_children(title.into_iter().chain(message))
            .spacing(spacing.xs)
            .width(Length::Fill);

        if has_actions {
            let actions = align_text_buttons(actions.wrap().vertical_spacing(spacing.xs));

            texts = texts.push(container(actions).padding(Padding {
                top: spacing.xs,
                ..Padding::ZERO
            }));
        }

        let end = if dismiss.is_some() {
            spacing.sm
        } else {
            spacing.md
        };
        let row = Row::new()
            .push(leading.map(|leading| {
                container(leading).padding(Padding {
                    top: 1.0,
                    ..Padding::ZERO
                })
            }))
            .push(texts)
            .push(dismiss)
            .spacing(spacing.md);

        info::frame(
            kind,
            row,
            Padding {
                right: end,
                ..Padding::new(spacing.md)
            },
        )
    }
}

/// How many alerts of a stack show while it is collapsed, by default.
pub const DEFAULT_MAX_VISIBLE: usize = 3;

/// The alerts of a stack that show. See [`arrange`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AlertArrangement {
    /// The positions of the alerts that show, from top to bottom.
    pub visible: Vec<usize>,
    /// How many alerts the button below the stack reveals, or hides again
    /// while the stack is expanded; without any, there is no button.
    pub hidden: usize,
}

/// Arranges the alerts of a stack, given their `types` in the order they
/// were added.
///
/// The most severe alerts come first, and those of equal severity in the
/// order they were added. At most `max_visible` show, or every one when
/// `expanded`. The alerts at the positions `leaving` are shrinking out: they
/// still show among the others, without taking a place.
#[must_use]
pub fn arrange(
    types: &[InfoType],
    max_visible: usize,
    expanded: bool,
    leaving: &[usize],
) -> AlertArrangement {
    let mut order: Vec<usize> = (0..types.len()).collect();
    order.sort_by_key(|index| Reverse(types[*index].severity()));

    let mut visible = Vec::new();
    let mut count = 0;

    for index in order {
        if expanded || count < max_visible {
            visible.push(index);
        }
        if !leaving.contains(&index) {
            count += 1;
        }
    }

    AlertArrangement {
        visible,
        hidden: count.saturating_sub(max_visible),
    }
}

/// Alerts in a column, the most urgent first. See [`alert_stack`].
pub struct AlertStack<'a, K, Message> {
    items: Vec<Item<'a, K, Message>>,
    max_visible: usize,
    expanded: bool,
    on_expand: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    spacing: f32,
    localizations: Localizations,
}

/// A column of `alerts`, each with a key of its own, in the order they were
/// added: a second alert with the same key does not show.
///
/// The most urgent alerts come first, and [`DEFAULT_MAX_VISIBLE`] show; a
/// button below them, which asks for the others with
/// [`on_expand`](AlertStack::on_expand), counts the rest. An alert that is
/// added grows in and one that is removed shrinks out, at once with reduced
/// motion.
pub fn alert_stack<'a, K, Message>(
    localizations: &Localizations,
    alerts: impl IntoIterator<Item = (K, Alert<'a, Message>)>,
) -> AlertStack<'a, K, Message>
where
    K: Clone + PartialEq + 'static,
    Message: Clone + 'a,
{
    let mut items: Vec<Item<'a, K, Message>> = Vec::new();

    for (key, alert) in alerts {
        if items.iter().any(|item| item.key == key) {
            continue;
        }

        items.push(Item {
            key,
            copy: Copied {
                kind: alert.kind,
                title: alert.title.as_deref().map(str::to_owned),
                message: alert.message.as_deref().map(str::to_owned),
                compact: alert.compact,
            },
            element: alert.into(),
        });
    }

    AlertStack {
        items,
        max_visible: DEFAULT_MAX_VISIBLE,
        expanded: false,
        on_expand: None,
        spacing: appearance::spacing().sm,
        localizations: *localizations,
    }
}

impl<'a, K, Message> AlertStack<'a, K, Message> {
    /// Sets how many alerts show while the stack is collapsed, one at
    /// least.
    #[must_use]
    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible.max(1);
        self
    }

    /// Sets whether every alert shows.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Sets the message published when the button below the stack asks to
    /// show every alert (`true`) or the most urgent ones (`false`). Without
    /// it the button is disabled.
    #[must_use]
    pub fn on_expand(mut self, on_expand: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_expand = Some(Box::new(on_expand));
        self
    }

    /// Sets the space between two alerts, the small spacing by default.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }
}

impl<'a, K, Message> From<AlertStack<'a, K, Message>> for Element<'a, Message>
where
    K: Clone + PartialEq + 'static,
    Message: Clone + 'a,
{
    fn from(stack: AlertStack<'a, K, Message>) -> Self {
        let kinds: Vec<InfoType> = stack.items.iter().map(|item| item.copy.kind).collect();
        let hidden = arrange(&kinds, stack.max_visible, stack.expanded, &[]).hidden;
        let expanded = stack.expanded;

        let more = (hidden > 0).then(|| {
            let label = if expanded {
                Cow::Borrowed(stack.localizations.show_fewer())
            } else {
                Cow::Owned(
                    stack
                        .localizations
                        .show_more(i64::try_from(hidden).unwrap_or(i64::MAX)),
                )
            };
            let button =
                button::text(label).on_press_maybe(stack.on_expand.map(|ask| ask(!expanded)));
            #[cfg(feature = "svg")]
            let button = button.icon(if expanded {
                lucide::CHEVRON_UP
            } else {
                lucide::CHEVRON_DOWN
            });

            container(button).padding(Padding {
                top: stack.spacing / 2.0,
                ..Padding::ZERO
            })
        });

        Column::new()
            .push(IcedElement::new(Shown {
                items: stack.items,
                ghosts: Vec::new(),
                rows: Vec::new(),
                max_visible: stack.max_visible,
                expanded,
                spacing: stack.spacing,
            }))
            .push(more)
            .width(Length::Fill)
            .into()
    }
}

/// What is kept of an alert, to draw it while it shrinks out.
#[derive(Debug, Clone)]
struct Copied {
    kind: InfoType,
    title: Option<String>,
    message: Option<String>,
    compact: bool,
}

impl Copied {
    /// The alert without its actions.
    fn element<'a, Message: Clone + 'a>(&self) -> Element<'a, Message> {
        Alert {
            title: self.title.clone().map(Cow::Owned),
            message: self.message.clone().map(Cow::Owned),
            compact: self.compact,
            ..alert(self.kind)
        }
        .into()
    }
}

/// An alert of a stack.
struct Item<'a, K, Message> {
    key: K,
    copy: Copied,
    element: Element<'a, Message>,
}

/// The alerts of a stack that show, one below the other.
struct Shown<'a, K, Message> {
    items: Vec<Item<'a, K, Message>>,
    /// The alerts that shrink out, built by the layout.
    ghosts: Vec<Element<'a, Message>>,
    /// The rows of the last layout, from top to bottom.
    rows: Vec<StackRow>,
    max_visible: usize,
    expanded: bool,
    spacing: f32,
}

/// Where the content of a row is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// An index of the items.
    Item(usize),
    /// An index of the ghosts.
    Ghost(usize),
}

/// A row of the stack.
#[derive(Debug, Clone, Copy)]
struct StackRow {
    /// The index of its entry in the state.
    entry: usize,
    source: Source,
}

/// An alert the stack knows, kept from one view to the next.
struct Entry<K> {
    key: K,
    copy: Copied,
    /// Whether the application removed it.
    leaving: bool,
    /// Whether it has a row.
    shown: bool,
    /// The share of its height when the animation started.
    from: f32,
    /// The animation, or `None` at rest.
    clock: Option<Clock>,
    /// Its height when last laid out in full.
    height: f32,
    tree: Tree,
}

impl<K> Entry<K> {
    /// The share of its height that shows, from 0 to 1.
    fn share(&self) -> f32 {
        let to = if self.leaving { 0.0 } else { 1.0 };

        match self.clock {
            Some(clock) => self.from + (to - self.from) * standard(clock.progress()),
            None => to,
        }
    }

    /// Starts to grow in or to shrink out from the share `from`.
    fn start(&mut self, from: f32) {
        self.from = from;
        self.clock = (!appearance::reduce_motion()).then(Clock::default);
    }
}

/// The tree state of a [`Shown`]: the alerts in the order they were added.
struct State<K> {
    entries: Vec<Entry<K>>,
}

impl<K, Message> Shown<'_, K, Message>
where
    K: Clone + PartialEq + 'static,
{
    /// The indexes of the entries that show, from top to bottom.
    fn order(&self, entries: &[Entry<K>]) -> Vec<usize> {
        let kinds: Vec<InfoType> = entries.iter().map(|entry| entry.copy.kind).collect();
        let leaving: Vec<usize> = (0..entries.len())
            .filter(|index| entries[*index].leaving)
            .collect();

        arrange(&kinds, self.max_visible, self.expanded, &leaving).visible
    }

    /// Records which entries show; one that starts to show grows in when
    /// `animate`, and one that leaves without a row is gone.
    fn show(&self, state: &mut State<K>, animate: bool) {
        let visible = self.order(&state.entries);

        for (index, entry) in state.entries.iter_mut().enumerate() {
            let shown = visible.contains(&index);

            if shown && !entry.shown && animate {
                entry.start(0.0);
            } else if !shown {
                entry.clock = None;
                entry.tree = Tree::empty();
            }
            entry.shown = shown;
        }

        state.entries.retain(|entry| entry.shown || !entry.leaving);
    }
}

impl<'a, K, Message> Widget<Message, Theme, iced::Renderer> for Shown<'a, K, Message>
where
    K: Clone + PartialEq + 'static,
    Message: Clone + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<K>>()
    }

    fn state(&self) -> tree::State {
        let mut state = State {
            entries: self
                .items
                .iter()
                .map(|item| Entry {
                    key: item.key.clone(),
                    copy: item.copy.clone(),
                    leaving: false,
                    shown: false,
                    from: 1.0,
                    clock: None,
                    height: 0.0,
                    tree: Tree::empty(),
                })
                .collect(),
        };

        self.show(&mut state, false);
        tree::State::new(state)
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<K>>();

        for item in &self.items {
            match state.entries.iter_mut().find(|entry| entry.key == item.key) {
                Some(entry) => {
                    if entry.leaving {
                        let share = entry.share();

                        entry.leaving = false;
                        entry.start(share);
                    }
                    entry.copy = item.copy.clone();
                }
                None => state.entries.push(Entry {
                    key: item.key.clone(),
                    copy: item.copy.clone(),
                    leaving: false,
                    shown: false,
                    from: 0.0,
                    clock: None,
                    height: 0.0,
                    tree: Tree::empty(),
                }),
            }
        }

        for entry in &mut state.entries {
            if !entry.leaving && !self.items.iter().any(|item| item.key == entry.key) {
                let share = entry.share();

                entry.leaving = true;
                entry.start(share);
            }
        }

        self.show(state, true);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state = tree.state.downcast_mut::<State<K>>();

        state
            .entries
            .retain(|entry| !entry.leaving || entry.clock.is_some());

        let order = self.order(&state.entries);

        self.ghosts.clear();
        self.rows.clear();

        let width = limits.max().width;
        let limits = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let mut nodes = Vec::with_capacity(order.len());
        let mut top = 0.0;

        for index in order {
            let entry = &mut state.entries[index];
            let source = match self.items.iter().position(|item| item.key == entry.key) {
                Some(item) => Source::Item(item),
                None => {
                    self.ghosts.push(entry.copy.element());
                    Source::Ghost(self.ghosts.len() - 1)
                }
            };
            let element = match source {
                Source::Item(item) => &mut self.items[item].element,
                Source::Ghost(ghost) => &mut self.ghosts[ghost],
            };

            entry.tree.diff(&*element);

            let gap = if nodes.is_empty() { 0.0 } else { self.spacing };
            let node = element
                .as_widget_mut()
                .layout(&mut entry.tree, renderer, &limits)
                .move_to(Point::new(0.0, gap));

            // One that shrinks out has lost its actions, but not their room.
            if !entry.leaving {
                entry.height = node.size().height;
            }

            let size = Size::new(width, (entry.height + gap) * entry.share());

            nodes.push(layout::Node::with_children(size, vec![node]).move_to(Point::new(0.0, top)));
            top += size.height;
            self.rows.push(StackRow {
                entry: index,
                source,
            });
        }

        layout::Node::with_children(Size::new(width, top), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State<K>>();

        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for (row, row_layout) in self.rows.iter().zip(layout.children()) {
                let (Source::Item(item), Some(content_layout)) =
                    (row.source, row_layout.children().next())
                else {
                    continue;
                };

                self.items[item].element.as_widget_mut().operate(
                    &mut state.entries[row.entry].tree,
                    content_layout,
                    renderer,
                    operation,
                );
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
        let state = tree.state.downcast_mut::<State<K>>();

        for (row, row_layout) in self.rows.iter().zip(layout.children()) {
            let (Source::Item(item), Some(content_layout)) =
                (row.source, row_layout.children().next())
            else {
                continue;
            };

            self.items[item].element.as_widget_mut().update(
                &mut state.entries[row.entry].tree,
                event,
                content_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }

        if state.entries.iter().all(|entry| entry.clock.is_none()) {
            return;
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            advance(&mut state.entries, *now);
            shell.invalidate_layout();
        }

        shell.request_redraw();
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
        let state = tree.state.downcast_ref::<State<K>>();

        for (row, row_layout) in self.rows.iter().zip(layout.children()) {
            let entry = &state.entries[row.entry];
            let (element, cursor) = match row.source {
                Source::Item(item) => (&self.items[item].element, cursor),
                Source::Ghost(ghost) => (&self.ghosts[ghost], mouse::Cursor::Unavailable),
            };
            let (Some(content_layout), Some(visible)) = (
                row_layout.children().next(),
                row_layout.bounds().intersection(viewport),
            ) else {
                continue;
            };
            let draw = |renderer: &mut iced::Renderer, viewport: &Rectangle| {
                element.as_widget().draw(
                    &entry.tree,
                    renderer,
                    theme,
                    style,
                    content_layout,
                    cursor,
                    viewport,
                );
            };

            if entry.clock.is_some() {
                renderer.with_layer(visible, |renderer| draw(renderer, &visible));
            } else {
                draw(renderer, viewport);
            }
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
        let state = tree.state.downcast_ref::<State<K>>();

        self.rows
            .iter()
            .zip(layout.children())
            .filter_map(|(row, row_layout)| {
                let Source::Item(item) = row.source else {
                    return None;
                };

                Some(self.items[item].element.as_widget().mouse_interaction(
                    &state.entries[row.entry].tree,
                    row_layout.children().next()?,
                    cursor,
                    viewport,
                    renderer,
                ))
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
        let state = tree.state.downcast_mut::<State<K>>();
        let rows = &self.rows;
        let mut trees: Vec<Option<&'b mut Tree>> = state
            .entries
            .iter_mut()
            .map(|entry| Some(&mut entry.tree))
            .collect();
        let overlays: Vec<_> = self
            .items
            .iter_mut()
            .enumerate()
            .filter_map(|(index, item)| {
                let (row, row_layout) = rows
                    .iter()
                    .zip(layout.children())
                    .find(|(row, _)| row.source == Source::Item(index))?;

                item.element.as_widget_mut().overlay(
                    trees[row.entry].take()?,
                    row_layout.children().next()?,
                    renderer,
                    viewport,
                    translation,
                )
            })
            .collect();

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

/// Moves the animations of `entries` to the frame at `now`.
fn advance<K>(entries: &mut [Entry<K>], now: Instant) {
    let duration = motion_duration(motion::DURATION_NORMAL);

    for entry in entries {
        if let Some(clock) = &mut entry.clock
            && !clock.advance(now, duration)
        {
            entry.clock = None;
        }
    }
}
