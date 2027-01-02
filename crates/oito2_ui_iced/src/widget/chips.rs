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

//! Choice chip bars: a bar of chips for picking one or more filters.
//!
//! The chips of a row are connected segments: one outline with round ends
//! goes around them, with a divider between neighbors. A selected chip shows
//! the secondary container fill and, unless
//! [`ChoiceChipBar::show_checkmark`] turns it off, a check mark before its
//! label. Each chip takes part in focus traversal and is activated by a
//! click, Enter or Space.
//!
//! In the [`BarStyle::Row`] style the chips scroll horizontally: the mouse
//! wheel scrolls the row, the row follows the keyboard focus, and arrow
//! buttons and a soft edge shadow appear only on the sides with hidden
//! chips. In the [`BarStyle::Wrap`] style the chips wrap onto more rows.
//!
//! The selection lives in the application: the bar shows `selected` and
//! publishes the index of an activated chip through
//! [`ChoiceChipBar::on_select`].
//!
//! ```no_run
//! use oito2_ui_iced::widget::chips;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Filter(usize),
//! }
//!
//! # fn view<'a>(selected: &[bool]) -> oito2_ui_iced::Element<'a, Message> {
//! chips::choice_chip_bar(["All", "Images", "Videos", "Documents"], selected)
//!     .on_select(Message::Filter)
//!     .into()
//! # }
//! ```

use std::borrow::Cow;
use std::cell::Cell;
use std::f32::consts::FRAC_PI_2;
use std::ops::Range;
use std::rc::Rc;

use iced::advanced::graphics::geometry::{self, Frame, LineCap, LineJoin, Path, Stroke};
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::operation::scrollable::{AbsoluteOffset, Scrollable};
use iced::advanced::widget::operation::{Focusable, Operation};
use iced::advanced::widget::{Id, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::border::Radius;
use iced::gradient::Linear;
use iced::widget::button::{Catalog as _, Status, Style};
use iced::widget::scrollable::{Anchor, Direction, Scrollbar};
use iced::widget::text::{IntoFragment, Wrapping};
use iced::widget::{Button, Row, container, scrollable};
use iced::{
    Alignment, Background, Border, Color, Element as IcedElement, Event, Gradient, Length, Padding,
    Point, Rectangle, Size, Vector, keyboard, mouse, touch, window,
};

use super::focusable::{control_bounds, is_focused};
use super::helpers::{ReadingDirection, Side, WHEEL_LINE};
use super::min_size::{Minimum, min_size};
use super::{focusable, styled_text, touch_target};
use crate::appearance;
use crate::l10n::Localizations;
use crate::theme::button::Class;
use crate::theme::{
    DISABLED_CONTAINER_OPACITY, DISABLED_CONTENT_OPACITY, HOVER_OPACITY, PRESSED_OPACITY,
    TRANSPARENT, state_layer,
};
use crate::tokens::{size, spacing, typography};
use crate::{Element, Theme, density};

/// How a [`ChoiceChipBar`] lays out chips that don't fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarStyle {
    /// One scrollable row with arrow buttons at the edges that hide chips.
    #[default]
    Row,
    /// Several rows that wrap.
    Wrap,
}

/// The distance one arrow button press scrolls, by default.
pub const SCROLL_STEP: f32 = 200.0;

/// The width of the soft shadow at an edge that hides chips.
const UNDERSHOOT_EXTENT: f32 = spacing::MD;

/// The side of the check mark of a selected chip.
const CHECKMARK_SIZE: f32 = size::ICON_SIZE;

/// The width of the outline and of the dividers.
const BORDER_WIDTH: f32 = 1.0;

/// A bar of choice chips. See [`choice_chip_bar`].
pub struct ChoiceChipBar<'a, Message> {
    labels: Vec<Cow<'a, str>>,
    selected: Vec<bool>,
    on_select: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    style: BarStyle,
    spacing: f32,
    scroll_step: f32,
    previous_label: Cow<'a, str>,
    next_label: Cow<'a, str>,
    show_checkmark: bool,
    direction: ReadingDirection,
}

/// A bar with one chip per label; the chip at index `i` is selected when
/// `selected[i]` is true. Without [`ChoiceChipBar::on_select`] the bar is
/// disabled.
pub fn choice_chip_bar<'a, Message, L>(
    labels: impl IntoIterator<Item = L>,
    selected: &[bool],
) -> ChoiceChipBar<'a, Message>
where
    L: IntoFragment<'a>,
{
    let localizations = Localizations::en();

    ChoiceChipBar {
        labels: labels
            .into_iter()
            .map(IntoFragment::into_fragment)
            .collect(),
        selected: selected.to_vec(),
        on_select: None,
        style: BarStyle::Row,
        spacing: appearance::spacing().sm,
        scroll_step: SCROLL_STEP,
        previous_label: Cow::Borrowed(localizations.scroll_back()),
        next_label: Cow::Borrowed(localizations.scroll_forward()),
        show_checkmark: true,
        direction: ReadingDirection::LeftToRight,
    }
}

impl<'a, Message> ChoiceChipBar<'a, Message> {
    /// Sets the function that turns the index of an activated chip into a
    /// message.
    #[must_use]
    pub fn on_select(mut self, on_select: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_select = Some(Box::new(on_select));
        self
    }

    /// Sets the select function, or disables the bar with `None`.
    #[must_use]
    pub fn on_select_maybe(mut self, on_select: Option<impl Fn(usize) -> Message + 'a>) -> Self {
        self.on_select = on_select.map(|f| Box::new(f) as Box<dyn Fn(usize) -> Message + 'a>);
        self
    }

    /// Sets how chips that don't fit are laid out ([`BarStyle::Row`] by
    /// default).
    #[must_use]
    pub fn style(mut self, style: BarStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the space between the rows of the wrap style (the `sm` step of
    /// the spacing by default); the chips of a row touch.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets the distance one arrow button press scrolls
    /// ([`SCROLL_STEP`] by default).
    #[must_use]
    pub fn scroll_step(mut self, step: f32) -> Self {
        self.scroll_step = step;
        self
    }

    /// Takes the tooltips of the arrow buttons from `localizations`
    /// (English by default).
    #[must_use]
    pub fn localizations(mut self, localizations: &Localizations) -> Self {
        self.previous_label = Cow::Borrowed(localizations.scroll_back());
        self.next_label = Cow::Borrowed(localizations.scroll_forward());
        self
    }

    /// Sets the tooltip of the backward arrow button.
    #[must_use]
    pub fn previous_label(mut self, label: impl IntoFragment<'a>) -> Self {
        self.previous_label = label.into_fragment();
        self
    }

    /// Sets the tooltip of the forward arrow button.
    #[must_use]
    pub fn next_label(mut self, label: impl IntoFragment<'a>) -> Self {
        self.next_label = label.into_fragment();
        self
    }

    /// Sets the reading direction (left to right by default): right to left, the
    /// first chip is at the right.
    #[must_use]
    pub fn direction(mut self, direction: ReadingDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets whether a selected chip shows a check mark (true by default);
    /// without it only the fill marks the selection.
    #[must_use]
    pub fn show_checkmark(mut self, show: bool) -> Self {
        self.show_checkmark = show;
        self
    }
}

/// The style of a segment with these outer `corners`: no fill, or the
/// secondary container when selected, with the state layer of the pointer.
fn segment_style(theme: &Theme, status: Status, selected: bool, corners: Radius) -> Style {
    let roles = theme.roles();
    let border = Border::default().rounded(corners);

    if status == Status::Disabled {
        return Style {
            background: selected.then(|| {
                Background::Color(roles.on_surface.scale_alpha(DISABLED_CONTAINER_OPACITY))
            }),
            text_color: roles.on_surface.scale_alpha(DISABLED_CONTENT_OPACITY),
            border,
            ..Style::default()
        };
    }

    let opacity = match status {
        Status::Hovered => HOVER_OPACITY,
        Status::Pressed => PRESSED_OPACITY,
        Status::Active | Status::Disabled => 0.0,
    };
    let (background, text_color) = if selected {
        let content = roles.on_secondary_container;

        (
            state_layer(roles.secondary_container, content, opacity),
            content,
        )
    } else {
        (roles.on_surface.scale_alpha(opacity), roles.on_surface)
    };

    Style {
        background: Some(Background::Color(background)),
        text_color,
        border,
        ..Style::default()
    }
}

/// Builds one segment: the optional check mark and the label, focusable and
/// as tall as a control. The style reads the outer corners from `corners`.
fn segment<'a, Message: Clone + 'a>(
    label: Cow<'a, str>,
    selected: bool,
    show_checkmark: bool,
    corners: Rc<Cell<Radius>>,
    direction: ReadingDirection,
    message: Option<Message>,
) -> Element<'a, Message> {
    let enabled = message.is_some();
    let label = styled_text(label, typography::LABEL_LARGE).wrapping(Wrapping::None);
    let padding = appearance::spacing().md;

    let content: Element<'a, Message> = if selected && show_checkmark {
        Row::with_children(
            direction.arrange([IcedElement::new(CheckMark { enabled }), label.into()]),
        )
        .spacing(appearance::spacing().xs)
        .align_y(Alignment::Center)
        .into()
    } else {
        label.into()
    };
    let width = if touch_target::is_touch() {
        Minimum::Fixed(size::MIN_TOUCH_TARGET - 2.0 * padding)
    } else {
        Minimum::None
    };

    let button = Button::new(min_size(content, width, Minimum::Control(0.0)))
        .padding(Padding::from([0.0, padding]))
        .on_press_maybe(message.clone())
        .class(Class::Custom(Box::new(move |theme, status| {
            segment_style(theme, status, selected, corners.get())
        })));

    let mut wrapper = focusable(button).radius(0.0).enabled(enabled);

    if let Some(message) = message {
        wrapper = wrapper.on_activate(message);
    }

    wrapper.into()
}

/// Rows of connected segments. Each row has one outline around it and a
/// divider between neighbors; the segments wrap onto more rows, `spacing`
/// apart, or stay on one.
struct Segments<'a, Message> {
    children: Vec<Element<'a, Message>>,
    /// The outer corners of each segment, set by the layout for its style.
    corners: Vec<Rc<Cell<Radius>>>,
    wrap: bool,
    spacing: f32,
    enabled: bool,
    direction: ReadingDirection,
}

/// The index range of the segments of each row, from the last layout.
#[derive(Debug, Default)]
struct SegmentRows(Vec<Range<usize>>);

/// Splits segments with these `widths` into rows no wider than `available`;
/// a wider segment has a row of its own.
fn split(widths: &[f32], available: f32) -> Vec<Range<usize>> {
    let mut rows = Vec::new();
    let (mut start, mut x) = (0, 0.0);

    for (index, width) in widths.iter().enumerate() {
        if index > start && x + width > available {
            rows.push(start..index);
            start = index;
            x = 0.0;
        }

        x += width;
    }

    if start < widths.len() {
        rows.push(start..widths.len());
    }

    rows
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Segments<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SegmentRows>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SegmentRows::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let available = if self.wrap {
            limits.max().width
        } else {
            f32::INFINITY
        };
        let child_limits = layout::Limits::new(Size::ZERO, Size::new(available, f32::INFINITY));
        let mut nodes: Vec<layout::Node> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(child, tree)| child.as_widget_mut().layout(tree, renderer, &child_limits))
            .collect();
        let widths: Vec<f32> = nodes.iter().map(|node| node.size().width).collect();
        let rows = split(&widths, available);
        let height = nodes
            .iter()
            .map(|node| node.size().height)
            .fold(0.0, f32::max);
        let radius = outline_radius(density::control_height());
        let mut size = Size::ZERO;

        for (index, row) in rows.iter().enumerate() {
            let y = index as f32 * (height + self.spacing);
            let mut x = 0.0;

            for k in row.clone() {
                let start = if k == row.start { radius } else { 0.0 };
                let end = if k + 1 == row.end { radius } else { 0.0 };
                let [left, right] = self.direction.arrange([start, end]);

                self.corners[k].set(
                    Radius::default()
                        .top_left(left)
                        .bottom_left(left)
                        .top_right(right)
                        .bottom_right(right),
                );
                nodes[k].move_to_mut(Point::new(x, y));
                x += widths[k];
            }

            size = Size::new(size.width.max(x), y + height);
        }

        tree.state.downcast_mut::<SegmentRows>().0 = rows;

        self.direction.mirror(layout::Node::with_children(
            limits.resolve(Length::Shrink, Length::Shrink, size),
            nodes,
        ))
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.traverse(&mut |operation| {
            for ((child, tree), layout) in self
                .children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                child
                    .as_widget_mut()
                    .operate(tree, layout, renderer, operation);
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
        use iced::advanced::Renderer as _;

        let roles = theme.roles();
        let line = if self.enabled {
            roles.outline
        } else {
            roles.on_surface.scale_alpha(DISABLED_CONTAINER_OPACITY)
        };
        let segments: Vec<Layout<'_>> = layout.children().collect();

        for ((child, tree), layout) in self.children.iter().zip(&tree.children).zip(&segments) {
            child
                .as_widget()
                .draw(tree, renderer, theme, style, *layout, cursor, viewport);
        }

        for row in &tree.state.downcast_ref::<SegmentRows>().0 {
            let (Some(first), Some(last)) = (segments.get(row.start), segments.get(row.end - 1))
            else {
                continue;
            };
            let [first, last] = self
                .direction
                .arrange([control_bounds(*first), control_bounds(*last)]);
            let outline = Rectangle {
                width: last.x + last.width - first.x,
                ..first
            };

            renderer.fill_quad(
                renderer::Quad {
                    bounds: outline,
                    border: Border::default()
                        .color(line)
                        .width(BORDER_WIDTH)
                        .rounded(outline_radius(outline.height)),
                    ..renderer::Quad::default()
                },
                TRANSPARENT,
            );

            // The outline covers the two ends of each divider, which is at
            // the left of every segment but the leftmost one.
            let inner = if self.direction.is_rtl() {
                row.start..row.end - 1
            } else {
                row.start + 1..row.end
            };

            for segment in &segments[inner] {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: control_bounds(*segment).x - BORDER_WIDTH / 2.0,
                            y: outline.y + BORDER_WIDTH,
                            width: BORDER_WIDTH,
                            height: outline.height - 2.0 * BORDER_WIDTH,
                        },
                        ..renderer::Quad::default()
                    },
                    line,
                );
            }
        }

        // The ring goes over the neighbors and the outline.
        if self.enabled
            && let Some((_, segment)) = tree
                .children
                .iter()
                .zip(&segments)
                .find(|(tree, _)| is_focused(tree))
        {
            crate::focus::draw_ring(renderer, theme, control_bounds(*segment), 0.0);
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
            .map(|((child, tree), layout)| {
                child
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }
}

/// The corner radius of the outline of a row `height` tall.
fn outline_radius(height: f32) -> f32 {
    appearance::shape().full.min(height / 2.0)
}

impl<'a, Message> From<ChoiceChipBar<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(bar: ChoiceChipBar<'a, Message>) -> Self {
        let enabled = bar.on_select.is_some();
        let corners: Vec<Rc<Cell<Radius>>> = bar.labels.iter().map(|_| Rc::default()).collect();
        let children = bar
            .labels
            .into_iter()
            .zip(&corners)
            .enumerate()
            .map(|(index, (label, corners))| {
                let selected = bar.selected.get(index).copied().unwrap_or(false);
                let message = bar.on_select.as_ref().map(|on_select| on_select(index));

                segment(
                    label,
                    selected,
                    bar.show_checkmark,
                    corners.clone(),
                    bar.direction,
                    message,
                )
            })
            .collect();
        let segments = IcedElement::new(Segments {
            children,
            corners,
            wrap: bar.style == BarStyle::Wrap,
            spacing: bar.spacing,
            enabled,
            direction: bar.direction,
        });

        match bar.style {
            BarStyle::Wrap => segments,
            BarStyle::Row => {
                let content = scrollable(
                    container(segments)
                        .padding([size::FOCUS_BORDER_WIDTH, size::FOCUS_BORDER_WIDTH]),
                )
                .direction(Direction::Horizontal(Scrollbar::hidden().anchor(
                    if bar.direction.is_rtl() {
                        Anchor::End
                    } else {
                        Anchor::Start
                    },
                )))
                .width(Length::Fill);

                IcedElement::new(Scroller {
                    children: vec![
                        content.into(),
                        arrow(bar.direction.chevron(false), bar.previous_label),
                        arrow(bar.direction.chevron(true), bar.next_label),
                    ],
                    step: bar.scroll_step,
                    selected: bar.selected,
                    arrows: cfg!(feature = "svg"),
                    direction: bar.direction,
                })
            }
        }
    }
}

/// The content of an arrow button: a chevron toward `side`, with its
/// tooltip.
#[cfg(feature = "svg")]
fn arrow<'a, Message: 'a>(side: Side, label: Cow<'a, str>) -> Element<'a, Message> {
    use crate::icon::{icon, lucide};

    let chevron = match side {
        Side::Left => lucide::CHEVRON_LEFT,
        Side::Right => lucide::CHEVRON_RIGHT,
    };

    super::tooltip(
        min_size(icon(chevron), Minimum::Control(0.0), Minimum::Control(0.0)),
        label,
    )
    .into()
}

/// Without icons, the arrow buttons are left out.
#[cfg(not(feature = "svg"))]
fn arrow<'a, Message: 'a>(_side: Side, _label: Cow<'a, str>) -> Element<'a, Message> {
    iced::widget::Space::new().into()
}

/// The check mark before the label of a selected chip.
struct CheckMark {
    enabled: bool,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for CheckMark
where
    Renderer: geometry::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(CHECKMARK_SIZE), Length::Fixed(CHECKMARK_SIZE))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, CHECKMARK_SIZE, CHECKMARK_SIZE)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let roles = theme.roles();
        let color = if self.enabled {
            roles.on_secondary_container
        } else {
            roles.on_surface.scale_alpha(DISABLED_CONTENT_OPACITY)
        };

        let bounds = layout.bounds();
        let size = bounds.width;
        let mut frame = Frame::new(renderer, bounds.size());
        let point = |x: f32, y: f32| Point::new(size * x / 24.0, size * y / 24.0);
        let path = Path::new(|builder| {
            builder.move_to(point(20.0, 6.0));
            builder.line_to(point(9.0, 17.0));
            builder.line_to(point(4.0, 12.0));
        });

        frame.stroke(
            &path,
            Stroke::default()
                .with_color(color)
                .with_width(2.0 * size / 24.0)
                .with_line_cap(LineCap::Round)
                .with_line_join(LineJoin::Round),
        );

        let geometry = frame.into_geometry();
        renderer.with_translation(bounds.position() - Point::ORIGIN, |renderer| {
            renderer.draw_geometry(geometry);
        });
    }
}

impl<'a, Message, Renderer> From<CheckMark> for IcedElement<'a, Message, Theme, Renderer>
where
    Renderer: geometry::Renderer + 'a,
{
    fn from(mark: CheckMark) -> Self {
        IcedElement::new(mark)
    }
}

/// A horizontal scroll view with arrow buttons on the sides that hide
/// content and a soft shadow at those edges. Its children are the
/// scrollable, the backward arrow and the forward arrow.
struct Scroller<'a, Message> {
    children: Vec<Element<'a, Message>>,
    step: f32,
    /// Whether each chip is selected.
    selected: Vec<bool>,
    arrows: bool,
    /// The way the row runs; its scroll offset counts from its start.
    direction: ReadingDirection,
}

/// The scroll state of a [`Scroller`], read back from its scrollable.
#[derive(Debug, Clone, Default)]
struct ScrollerState {
    /// How far the row is scrolled.
    offset: f32,
    can_go_back: bool,
    can_go_forward: bool,
    /// The arrow being pressed: `true` for the forward one.
    pressed: Option<bool>,
    /// The bounds of the focused chip the row last scrolled to.
    revealed: Option<Rectangle>,
    /// The chips that were selected in the last frame.
    selected: Vec<bool>,
}

/// What a [`Probe`] finds in the scrollable: its bounds, the bounds of its
/// content, its translation and the bounds of the focused chip.
#[derive(Debug, Clone, Copy, Default)]
struct Found {
    viewport: Rectangle,
    content: Rectangle,
    translation: Vector,
    focused: Option<Rectangle>,
}

/// An operation that scrolls the first scrollable it meets by `delta`
/// pixels and reports what it found.
struct Probe {
    delta: f32,
    found: Option<Found>,
}

impl Operation for Probe {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if self.found.is_some() {
            return;
        }

        if self.delta != 0.0 {
            state.scroll_by(
                AbsoluteOffset {
                    x: self.delta,
                    y: 0.0,
                },
                bounds,
                content_bounds,
            );
        }

        self.found = Some(Found {
            viewport: bounds,
            content: content_bounds,
            translation,
            focused: None,
        });
    }

    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused()
            && let Some(found) = &mut self.found
        {
            found.focused = Some(bounds);
        }
    }
}

/// The first chip that is selected in `after` and was not in `before`.
fn newly_selected(before: &[bool], after: &[bool]) -> Option<usize> {
    after
        .iter()
        .enumerate()
        .position(|(index, selected)| *selected && !before.get(index).copied().unwrap_or(false))
}

/// The layout of the chip at `index` in the scrollable laid out at `content`.
fn segment_layout(content: Layout<'_>, index: usize) -> Option<Layout<'_>> {
    let frame = content.children().next()?;
    let segments = frame.children().next()?;

    segments.children().nth(index)
}

/// The horizontal scroll that brings `target` fully into `viewport` when
/// the content is shifted by `translation`; zero when it already shows.
fn reveal_delta(viewport: Rectangle, translation: f32, target: Rectangle) -> f32 {
    let margin = size::FOCUS_BORDER_WIDTH;
    let left = target.x - translation - margin;
    let right = target.x + target.width - translation + margin;

    if left < viewport.x {
        left - viewport.x
    } else if right > viewport.x + viewport.width {
        right - (viewport.x + viewport.width)
    } else {
        0.0
    }
}

impl<Message> Scroller<'_, Message> {
    /// Scrolls the row by `delta` and returns what the scrollable reports
    /// afterwards.
    fn scroll(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        delta: f32,
    ) -> Option<Found> {
        let content_layout = layout.children().next()?;
        let content = self.children.first_mut()?;

        if delta != 0.0 {
            let mut probe = Probe { delta, found: None };
            content.as_widget_mut().operate(
                &mut tree.children[0],
                content_layout,
                renderer,
                &mut probe,
            );

            // A row that was scrolled does not go back to the selected chip.
            tree.state
                .downcast_mut::<ScrollerState>()
                .selected
                .clone_from(&self.selected);
        }

        let mut probe = Probe {
            delta: 0.0,
            found: None,
        };
        content.as_widget_mut().operate(
            &mut tree.children[0],
            content_layout,
            renderer,
            &mut probe,
        );

        probe.found
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Scroller<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ScrollerState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ScrollerState::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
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
        let [content, back, forward] = self.children.as_mut_slice() else {
            return layout::Node::new(Size::ZERO);
        };
        let [content_tree, back_tree, forward_tree] = tree.children.as_mut_slice() else {
            return layout::Node::new(Size::ZERO);
        };
        let state = tree.state.downcast_mut::<ScrollerState>();

        let limits = limits.width(Length::Fill);
        let full = content
            .as_widget_mut()
            .layout(content_tree, renderer, &limits);
        let width = full.size().width;
        let content_width = full
            .children()
            .first()
            .map_or(0.0, |inner| inner.size().width);
        let arrow = density::slot_length();

        let (can_go_back, can_go_forward) = if !self.arrows || content_width <= width + 0.5 {
            (false, false)
        } else {
            let can_go_back = state.offset > 0.5;
            let viewport = width - if can_go_back { arrow } else { 0.0 };

            (can_go_back, content_width - state.offset > viewport + 0.5)
        };

        state.can_go_back = can_go_back;
        state.can_go_forward = can_go_forward;

        let start = if can_go_back { arrow } else { 0.0 };
        let end = if can_go_forward { arrow } else { 0.0 };

        let content_node = if can_go_back || can_go_forward {
            content.as_widget_mut().layout(
                content_tree,
                renderer,
                &limits.max_width((width - start - end).max(0.0)),
            )
        } else {
            full
        };

        let arrow_limits = layout::Limits::new(Size::ZERO, Size::new(arrow, arrow));
        let back_node = back
            .as_widget_mut()
            .layout(back_tree, renderer, &arrow_limits);
        let forward_node = forward
            .as_widget_mut()
            .layout(forward_tree, renderer, &arrow_limits);

        let height = if can_go_back || can_go_forward {
            content_node.size().height.max(arrow)
        } else {
            content_node.size().height
        };

        let middle = |node: layout::Node, x: f32| {
            let y = (height - node.size().height) / 2.0;
            node.move_to(Point::new(x, y))
        };

        let back_node = middle(back_node, 0.0);
        let forward_node = middle(forward_node, width - arrow);
        let content_node = middle(content_node, start);

        self.direction.mirror(layout::Node::with_children(
            Size::new(width, height),
            vec![content_node, back_node, forward_node],
        ))
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let (Some(content), Some(content_layout)) =
            (self.children.first_mut(), layout.children().next())
        {
            content.as_widget_mut().operate(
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
        let (can_go_back, can_go_forward) = {
            let state = tree.state.downcast_ref::<ScrollerState>();
            (state.can_go_back, state.can_go_forward)
        };
        // The scrollable takes the first turn of a vertical wheel without
        // moving, so it never sees them: they scroll the row below.
        let vertical_wheel = matches!(
            event,
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x: 0.0, .. }
                    | mouse::ScrollDelta::Pixels { x: 0.0, .. },
            })
        );
        let visible = [!vertical_wheel, can_go_back, can_go_forward];

        for (((child, child_tree), child_layout), visible) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .zip(visible)
        {
            if visible {
                child.as_widget_mut().update(
                    child_tree,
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

        let mut children = layout.children();
        let (Some(content_layout), Some(back_layout), Some(forward_layout)) =
            (children.next(), children.next(), children.next())
        else {
            return;
        };
        let over_back = can_go_back && cursor.is_over(back_layout.bounds());
        let over_forward = can_go_forward && cursor.is_over(forward_layout.bounds());

        let mut delta = 0.0;
        let mut wheel_turned = false;

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if over_back || over_forward =>
            {
                tree.state.downcast_mut::<ScrollerState>().pressed = Some(over_forward);
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Touch(touch::Event::FingerLost { .. }) => {
                tree.state.downcast_mut::<ScrollerState>().pressed = None;
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                let state = tree.state.downcast_mut::<ScrollerState>();

                if let Some(forward) = state.pressed.take() {
                    if (forward && over_forward) || (!forward && over_back) {
                        delta = if forward { self.step } else { -self.step };
                    }
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta: wheel })
                if !shell.is_event_captured() && cursor.is_over(content_layout.bounds()) =>
            {
                let vertical = match *wheel {
                    mouse::ScrollDelta::Lines { y, .. } => y * WHEEL_LINE,
                    mouse::ScrollDelta::Pixels { y, .. } => y,
                };

                delta = -vertical;
                wheel_turned = true;
            }
            _ => {}
        }

        let reveal = matches!(
            event,
            Event::Window(window::Event::RedrawRequested(_))
                | Event::Keyboard(
                    keyboard::Event::KeyPressed { .. } | keyboard::Event::KeyReleased { .. }
                )
        );

        let Some(mut found) = self.scroll(tree, layout, renderer, delta) else {
            return;
        };

        if reveal {
            let state = tree.state.downcast_mut::<ScrollerState>();
            let moved = found.focused != state.revealed;
            let chosen = newly_selected(&state.selected, &self.selected)
                .and_then(|index| segment_layout(content_layout, index))
                .map(|segment| segment.bounds());

            state.revealed = found.focused;
            state.selected.clone_from(&self.selected);

            if let Some(target) = found.focused.filter(|_| moved).or(chosen) {
                let delta = reveal_delta(found.viewport, found.translation.x, target);
                let delta = if self.direction.is_rtl() {
                    -delta
                } else {
                    delta
                };

                if delta != 0.0
                    && let Some(after) = self.scroll(tree, layout, renderer, delta)
                {
                    found = after;
                }
            }
        }

        let state = tree.state.downcast_mut::<ScrollerState>();
        let hidden = (found.content.width - found.viewport.width).max(0.0);
        let offset = if self.direction.is_rtl() {
            hidden - found.translation.x
        } else {
            found.translation.x
        };
        let scrolled = (offset - state.offset).abs() > 0.01;
        state.offset = offset;

        // A wheel that moves nothing is left to the page.
        if wheel_turned && scrolled {
            shell.capture_event();
        }

        let overflows = found.content.width > found.viewport.width + 0.5;
        let back = self.arrows && overflows && offset > 0.5;
        let forward =
            self.arrows && overflows && found.content.width - offset > found.viewport.width + 0.5;

        if back != state.can_go_back || forward != state.can_go_forward {
            shell.invalidate_layout();
            shell.request_redraw();
        } else if scrolled {
            shell.request_redraw();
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
        use iced::advanced::Renderer as _;

        let state = tree.state.downcast_ref::<ScrollerState>();
        let mut children = layout.children();
        let (Some(content_layout), Some(back_layout), Some(forward_layout)) =
            (children.next(), children.next(), children.next())
        else {
            return;
        };

        if let Some(content) = self.children.first() {
            content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content_layout,
                cursor,
                viewport,
            );
        }

        let bounds = content_layout.bounds();
        let shadow = theme.roles().shadow;

        let [at_left, at_right] = self
            .direction
            .arrange([state.can_go_back, state.can_go_forward]);

        for (visible, at_start) in [(at_left, true), (at_right, false)] {
            if !visible {
                continue;
            }

            let (x, stops) = if at_start {
                (bounds.x, [shadow.scale_alpha(0.12), Color::TRANSPARENT])
            } else {
                (
                    bounds.x + bounds.width - UNDERSHOOT_EXTENT,
                    [Color::TRANSPARENT, shadow.scale_alpha(0.12)],
                )
            };

            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle {
                        x,
                        y: bounds.y,
                        width: UNDERSHOOT_EXTENT,
                        height: bounds.height,
                    },
                    ..renderer::Quad::default()
                },
                Background::Gradient(Gradient::Linear(
                    Linear::new(FRAC_PI_2)
                        .add_stop(0.0, stops[0])
                        .add_stop(1.0, stops[1]),
                )),
            );
        }

        for (index, (visible, arrow_layout, forward)) in [
            (state.can_go_back, back_layout, false),
            (state.can_go_forward, forward_layout, true),
        ]
        .into_iter()
        .enumerate()
        {
            if !visible {
                continue;
            }

            let arrow_bounds = arrow_layout.bounds();
            let status = if state.pressed == Some(forward) {
                Status::Pressed
            } else if cursor.is_over(arrow_bounds) {
                Status::Hovered
            } else {
                Status::Active
            };
            let arrow_style = theme.style(&Class::Icon, status);

            if let Some(background) = arrow_style.background {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: arrow_bounds,
                        border: arrow_style.border,
                        ..renderer::Quad::default()
                    },
                    background,
                );
            }

            if let Some(arrow) = self.children.get(index + 1) {
                arrow.as_widget().draw(
                    &tree.children[index + 1],
                    renderer,
                    theme,
                    &renderer::Style {
                        text_color: arrow_style.text_color,
                    },
                    arrow_layout,
                    cursor,
                    viewport,
                );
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
        let state = tree.state.downcast_ref::<ScrollerState>();
        let mut children = layout.children();
        let (Some(content_layout), Some(back_layout), Some(forward_layout)) =
            (children.next(), children.next(), children.next())
        else {
            return mouse::Interaction::default();
        };

        if (state.can_go_back && cursor.is_over(back_layout.bounds()))
            || (state.can_go_forward && cursor.is_over(forward_layout.bounds()))
        {
            return mouse::Interaction::Pointer;
        }

        self.children
            .first()
            .map_or_else(Default::default, |content| {
                content.as_widget().mouse_interaction(
                    &tree.children[0],
                    content_layout,
                    cursor,
                    viewport,
                    renderer,
                )
            })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_split_into_rows_that_fit() {
        assert_eq!(split(&[40.0, 40.0, 40.0], 90.0), [0..2, 2..3]);
        assert_eq!(split(&[40.0, 40.0], f32::INFINITY), vec![0..2]);
        assert_eq!(split(&[200.0, 40.0], 90.0), [0..1, 1..2]);
        assert!(split(&[], 90.0).is_empty());
    }

    #[test]
    fn a_hidden_target_scrolls_into_the_viewport() {
        let viewport = Rectangle::new(Point::new(10.0, 0.0), Size::new(100.0, 30.0));
        let chip = |x: f32| Rectangle::new(Point::new(x, 0.0), Size::new(40.0, 30.0));

        assert_eq!(reveal_delta(viewport, 0.0, chip(20.0)), 0.0);
        assert_eq!(reveal_delta(viewport, 0.0, chip(100.0)), 32.0);
        assert_eq!(reveal_delta(viewport, 50.0, chip(40.0)), -22.0);
    }
}
