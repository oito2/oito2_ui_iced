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

//! Labels and values in two aligned columns, such as the details of a file
//! or of an account.
//!
//! The column of the labels is as wide as the widest of them, up to 40% of
//! the width. In a list narrower than [`STACKED_BELOW`], each label sits
//! above its value. A property with a text to copy has a copy button, which
//! shows while the pointer is over its row or it has the focus, and always
//! with the touch density.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::property_list::{property, property_list};
//!
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, ()> {
//! property_list(
//!     &Localizations::en(),
//!     [
//!         property("Name", "report.pdf"),
//!         property("Path", "/home/ana/report.pdf").copyable(true),
//!     ],
//! )
//! .into()
//! # }
//! ```

use std::borrow::Cow;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::widget::text::IntoFragment;
use iced::{Alignment, Event, Length, Point, Rectangle, Size, Vector, mouse, window};

use super::arrange::arrange;
use super::copy::copy_button;
use super::helpers::ReadingDirection;
use super::{styled_text, touch_target};
use crate::l10n::Localizations;
use crate::theme::text::Class as TextClass;
use crate::tokens::{size, spacing, typography};
use crate::{Element, Theme, appearance};

/// The width below which each label sits above its value, by default.
pub const STACKED_BELOW: f32 = crate::tokens::layout::PROPERTY_LIST_STACKED_WIDTH;

/// The least height of a row, which is the side of its copy button.
const ROW_HEIGHT: f32 = 28.0;

/// The largest share of the width the labels take.
const LABELS_SHARE: f32 = 0.4;

/// The value of a property.
enum Value<'a, Message> {
    Text(Cow<'a, str>),
    Element(Element<'a, Message>),
}

/// A label and its value. See [`property`] and [`property_element`].
pub struct Property<'a, Message> {
    label: Cow<'a, str>,
    value: Value<'a, Message>,
    copied: Option<Cow<'a, str>>,
}

/// A property that shows the text `value`, such as "Size" and "2.4 MB".
pub fn property<'a, Message>(
    label: impl IntoFragment<'a>,
    value: impl IntoFragment<'a>,
) -> Property<'a, Message> {
    Property {
        label: label.into_fragment(),
        value: Value::Text(value.into_fragment()),
        copied: None,
    }
}

/// A property that shows `value`, such as a link or a status pill.
pub fn property_element<'a, Message>(
    label: impl IntoFragment<'a>,
    value: impl Into<Element<'a, Message>>,
) -> Property<'a, Message> {
    Property {
        label: label.into_fragment(),
        value: Value::Element(value.into()),
        copied: None,
    }
}

impl<'a, Message> Property<'a, Message> {
    /// Sets whether a button copies the text of the value (false by
    /// default). A [`property_element`] has no text: use
    /// [`Property::copy_text`].
    #[must_use]
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copied = match &self.value {
            Value::Text(text) if copyable => Some(text.clone()),
            _ => None,
        };
        self
    }

    /// Shows a button that copies `text`.
    #[must_use]
    pub fn copy_text(mut self, text: impl IntoFragment<'a>) -> Self {
        self.copied = Some(text.into_fragment());
        self
    }
}

/// Properties under an optional heading. See [`group`].
pub struct PropertyGroup<'a, Message> {
    heading: Option<Cow<'a, str>>,
    properties: Vec<Property<'a, Message>>,
}

/// A group of `properties` without a heading.
pub fn group<'a, Message>(
    properties: impl IntoIterator<Item = Property<'a, Message>>,
) -> PropertyGroup<'a, Message> {
    PropertyGroup {
        heading: None,
        properties: properties.into_iter().collect(),
    }
}

impl<'a, Message> PropertyGroup<'a, Message> {
    /// Shows `heading`, such as "General", above the properties.
    #[must_use]
    pub fn heading(mut self, heading: impl IntoFragment<'a>) -> Self {
        self.heading = Some(heading.into_fragment());
        self
    }
}

/// A list of `properties`, with the texts of the copy buttons in the
/// language of `localizations`.
pub fn property_list<'a, Message>(
    localizations: &Localizations,
    properties: impl IntoIterator<Item = Property<'a, Message>>,
) -> PropertyList<'a, Message> {
    grouped_property_list(localizations, [group(properties)])
}

/// A list of `groups` of properties, whose labels share one column.
pub fn grouped_property_list<'a, Message>(
    localizations: &Localizations,
    groups: impl IntoIterator<Item = PropertyGroup<'a, Message>>,
) -> PropertyList<'a, Message> {
    PropertyList {
        localizations: *localizations,
        groups: groups.into_iter().collect(),
        labels_at_end: false,
        stacked_below: STACKED_BELOW,
        on_copied: None,
        direction: ReadingDirection::LeftToRight,
    }
}

/// A list of labels and values. See [`property_list`].
pub struct PropertyList<'a, Message> {
    localizations: Localizations,
    groups: Vec<PropertyGroup<'a, Message>>,
    labels_at_end: bool,
    stacked_below: f32,
    on_copied: Option<Message>,
    direction: ReadingDirection,
}

impl<Message> PropertyList<'_, Message> {
    /// Sets whether the labels are aligned to the end of their column, next
    /// to the values (false by default).
    #[must_use]
    pub fn labels_at_end(mut self, at_end: bool) -> Self {
        self.labels_at_end = at_end;
        self
    }

    /// Sets the width below which each label sits above its value.
    #[must_use]
    pub fn stacked_below(mut self, width: f32) -> Self {
        self.stacked_below = width;
        self
    }

    /// Sets the message published after each copy.
    #[must_use]
    pub fn on_copied(mut self, message: Message) -> Self {
        self.on_copied = Some(message);
        self
    }

    /// Sets the reading direction of the columns.
    #[must_use]
    pub fn direction(mut self, direction: ReadingDirection) -> Self {
        self.direction = direction;
        self
    }
}

/// The part of a list that the next elements are.
#[derive(Debug, Clone, Copy)]
enum Part {
    /// Space between two groups.
    Gap,
    /// The heading of a group: one element.
    Heading,
    /// A label and a value, then a copy button when `copy`.
    Property { copy: bool },
}

/// Places the elements of the `parts` of a list, one below the other, in a
/// width of `max`.
fn place<Message>(
    slots: &mut super::arrange::Slots<'_, '_, Message>,
    max: Size,
    parts: &[Part],
    stacked_below: f32,
    labels_at_end: bool,
) -> layout::Node {
    let theme_spacing = appearance::spacing();
    let gap = theme_spacing.md;
    let copy_side = if touch_target::is_touch() {
        size::MIN_TOUCH_TARGET
    } else {
        ROW_HEIGHT
    };
    let free = |width| Size::new(width, f32::INFINITY);
    let stacked = max.width < stacked_below;

    let mut column = 0.0_f32;
    let mut values = 0.0_f32;
    let mut index = 0;
    for part in parts {
        match part {
            Part::Gap => {}
            Part::Heading => index += 1,
            Part::Property { copy } => {
                if !stacked {
                    column = column.max(slots.layout(index, free(f32::INFINITY)).size().width);
                }
                if !max.width.is_finite() {
                    let value = slots.layout(index + 1, free(f32::INFINITY)).size().width;
                    values = values.max(value + if *copy { copy_side } else { 0.0 });
                }
                index += 2 + usize::from(*copy);
            }
        }
    }

    let width = if max.width.is_finite() {
        column = column.min(max.width * LABELS_SHARE);
        max.width
    } else {
        column + gap + values
    };

    let mut nodes = Vec::with_capacity(index);
    let mut top = 0.0;
    for part in parts {
        match part {
            Part::Gap => top += theme_spacing.md,
            Part::Heading => {
                let node = slots.layout(nodes.len(), free(width));
                let height = node.size().height;

                nodes.push(node.move_to(Point::new(0.0, top)));
                top += height + theme_spacing.xs;
            }
            Part::Property { copy } => {
                let room = width - if *copy { copy_side } else { 0.0 };
                let (label_room, value_left) = if stacked {
                    (room, 0.0)
                } else {
                    (column, column + gap)
                };
                let label = slots.layout(nodes.len(), free(label_room));
                let value = slots.layout(nodes.len() + 1, free(room - value_left));
                let (label_size, value_height) = (label.size(), value.size().height);
                let value_top = if stacked {
                    label_size.height + spacing::XXS
                } else {
                    0.0
                };
                let content = label_size.height.max(value_top + value_height);
                let inner = content.max(if *copy { copy_side } else { 0.0 });
                let height = (inner + 2.0 * spacing::XXS).max(ROW_HEIGHT);
                let start = top + (height - content) / 2.0;
                let label_left = if labels_at_end && !stacked {
                    column - label_size.width
                } else {
                    0.0
                };

                nodes.push(label.move_to(Point::new(label_left, start)));
                nodes.push(value.move_to(Point::new(value_left, start + value_top)));

                if *copy {
                    let copy = slots.layout(nodes.len(), Size::new(width, height));

                    nodes.push(copy.move_to(Point::new(0.0, top)));
                }

                top += height;
            }
        }
    }

    layout::Node::with_children(Size::new(width, top), nodes)
}

impl<'a, Message: Clone + 'a> From<PropertyList<'a, Message>> for Element<'a, Message> {
    fn from(list: PropertyList<'a, Message>) -> Self {
        let PropertyList {
            localizations,
            groups,
            labels_at_end,
            stacked_below,
            on_copied,
            direction,
        } = list;
        let mut children: Vec<Element<'a, Message>> = Vec::new();
        let mut parts = Vec::new();

        for (index, group) in groups.into_iter().enumerate() {
            if index > 0 {
                parts.push(Part::Gap);
            }

            if let Some(heading) = group.heading {
                parts.push(Part::Heading);
                children.push(styled_text(heading, typography::TITLE_SMALL).into());
            }

            for property in group.properties {
                let align = if labels_at_end != direction.is_rtl() {
                    iced::widget::text::Alignment::Right
                } else {
                    iced::widget::text::Alignment::Left
                };

                children.push(
                    styled_text(property.label, typography::BODY_MEDIUM)
                        .class(TextClass::Variant)
                        .align_x(align)
                        .into(),
                );
                children.push(match property.value {
                    Value::Text(text) => styled_text(text, typography::BODY_MEDIUM).into(),
                    Value::Element(element) => element,
                });
                parts.push(Part::Property {
                    copy: property.copied.is_some(),
                });

                if let Some(text) = property.copied {
                    let button = copy_button(&localizations, text)
                        .on_copied_maybe(on_copied.clone())
                        .side(ROW_HEIGHT);

                    children.push(Element::new(RowButton {
                        button: button.into(),
                        direction,
                    }));
                }
            }
        }

        arrange(children, Length::Fill, move |slots, max| {
            direction.mirror(place(slots, max, &parts, stacked_below, labels_at_end))
        })
        .into()
    }
}

/// A button at the end of a row, over the whole row: it shows only while
/// the pointer is over the row or the button has the focus, and always with
/// the touch density.
struct RowButton<'a, Message> {
    button: Element<'a, Message>,
    direction: ReadingDirection,
}

/// Why the button of a row shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct RowState {
    hovered: bool,
    focused: bool,
}

impl RowState {
    fn shows(self) -> bool {
        self.hovered || self.focused || touch_target::is_touch()
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for RowButton<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.button)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.button));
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
        let row = limits.max();
        let button = self.button.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, row),
        );
        let button = button.align(
            self.direction.arrange([Alignment::Start, Alignment::End])[1],
            Alignment::Center,
            row,
        );

        layout::Node::with_children(row, vec![button])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(layout) = layout.children().next() {
            self.button
                .as_widget_mut()
                .operate(&mut tree.children[0], layout, renderer, operation);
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
        let Tree {
            state, children, ..
        } = tree;
        let (Some(child), Some(button)) = (children.first_mut(), layout.children().next()) else {
            return;
        };

        self.button.as_widget_mut().update(
            child, event, button, cursor, renderer, clipboard, shell, viewport,
        );

        let state = state.downcast_mut::<RowState>();
        let shown = state.shows();

        state.hovered = cursor.is_over(layout.bounds());

        if matches!(
            event,
            Event::Keyboard(_)
                | Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Window(window::Event::RedrawRequested(_))
        ) {
            state.focused = crate::focus::run(
                &mut self.button,
                child,
                button,
                renderer,
                crate::focus::operations::has_focus(),
            )
            .unwrap_or(false);
        }

        if state.shows() != shown {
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
        if tree.state.downcast_ref::<RowState>().shows()
            && let Some(layout) = layout.children().next()
        {
            self.button.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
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
            .map(|layout| {
                self.button.as_widget().mouse_interaction(
                    &tree.children[0],
                    layout,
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
        self.button.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}
