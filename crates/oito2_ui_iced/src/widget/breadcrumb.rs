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

//! Breadcrumbs: the path from the root to the current location, as a row of
//! segments with chevrons between them.
//!
//! Every segment but the last is a button. When they don't fit the width,
//! the ones after the first collapse into the menu of a "…" button, as few
//! as needed; when not even the first and the last fit, only the last one
//! shows, cut where the room ends. Left and Right move the focus between
//! the buttons.
//!
//! With [`Breadcrumb::on_submit`], the edit button at the end and a click on
//! the empty area turn the bar into a text field with the whole path
//! selected. Enter submits the text; Escape or leaving the field cancels.
//! The menu and the text being typed live in the breadcrumb.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::breadcrumb::{breadcrumb, item};
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Open(usize),
//!     Go(String),
//! }
//!
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, Message> {
//! breadcrumb(
//!     &Localizations::en(),
//!     [item("Home"), item("Documents"), item("Reports")],
//! )
//! .on_select(Message::Open)
//! .on_submit(Message::Go)
//! .into()
//! # }
//! ```

use std::ops::Range;

#[cfg(feature = "svg")]
pub use self::bar::{Breadcrumb, BreadcrumbItem, breadcrumb, item};

/// The width of the chevron between two items.
pub const SEPARATOR_WIDTH: f32 = 20.0;

/// The width of the "…" button and of the edit button for a pointer.
pub const BUTTON_WIDTH: f32 = 28.0;

/// The gap between the segments and the edit button.
pub const EDIT_GAP: f32 = 4.0;

/// The space around the segments of a breadcrumb. See [`collapse`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreadcrumbMetrics {
    /// The width of the "…" button.
    pub button_width: f32,
    /// The least width of every segment but the last.
    pub min_segment_width: f32,
    /// The width kept free at the end for the edit button and its gap.
    pub edit_width: f32,
}

impl Default for BreadcrumbMetrics {
    fn default() -> Self {
        Self {
            button_width: BUTTON_WIDTH,
            min_segment_width: 0.0,
            edit_width: 0.0,
        }
    }
}

/// How a breadcrumb fits its space. See [`collapse`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BreadcrumbCollapse {
    /// The segments in the menu of the "…" button, which stands in the
    /// place of the first of them; empty without the button.
    pub collapsed: Range<usize>,
    /// Whether the last segment is cut with an ellipsis.
    pub last_truncated: bool,
}

/// Fits segments of the given `widths`, from the root to the current
/// location, in `max_width`.
///
/// The segments after the first collapse, as few as needed for the last
/// ones to fit. When not even the first and the last fit, every segment but
/// the last collapses.
#[must_use]
pub fn collapse(widths: &[f32], max_width: f32, metrics: BreadcrumbMetrics) -> BreadcrumbCollapse {
    let count = widths.len();
    let available = max_width - metrics.edit_width;
    let row_width = |collapsed: &Range<usize>| {
        let mut width = 0.0;
        let mut items = 0u16;

        for (index, segment) in widths.iter().enumerate() {
            if !collapsed.contains(&index) {
                let last = index + 1 == count;
                width += if last {
                    *segment
                } else {
                    segment.max(metrics.min_segment_width)
                };
                items = items.saturating_add(1);
            }
        }
        if !collapsed.is_empty() {
            width += metrics.button_width;
            items = items.saturating_add(1);
        }

        width + f32::from(items.saturating_sub(1)) * SEPARATOR_WIDTH
    };
    let fits = |collapsed: &Range<usize>| row_width(collapsed) <= available;

    let collapsed = if count < 2 || fits(&(0..0)) {
        0..0
    } else {
        (2..count)
            .map(|end| 1..end)
            .find(fits)
            .unwrap_or(0..count - 1)
    };

    BreadcrumbCollapse {
        last_truncated: count > 0 && !fits(&collapsed),
        collapsed,
    }
}

#[cfg(feature = "svg")]
mod bar {
    use std::rc::Rc;

    use iced::advanced::layout;
    use iced::advanced::widget::Id;
    use iced::font::Weight;
    use iced::keyboard::{self, Key, key};
    use iced::widget::text::{IntoFragment, Wrapping};
    use iced::widget::{Row, button, container, mouse_area, responsive};
    use iced::{Alignment, Event, Length, Padding, Point, Size, mouse, window};

    use super::{BUTTON_WIDTH, BreadcrumbMetrics, SEPARATOR_WIDTH, collapse};
    use crate::icon::{Icon, icon, lucide};
    use crate::l10n::Localizations;
    use crate::theme::text::Class as TextClass;
    use crate::tokens::size::MIN_TOUCH_TARGET;
    use crate::tokens::typography::{self, TextStyle};
    use crate::widget::arrange::arrange;
    use crate::widget::helpers::{ReadingDirection, Side, flat_button, text_width};
    use crate::widget::host::{Effects, Host, Msg, Signal, Target};
    use crate::widget::text_field::text_field;
    use crate::widget::{focusable, menu, styled_text, tooltip, touch_target};
    use crate::{Element, Theme, appearance, density};

    /// The height of the buttons.
    const BUTTON_HEIGHT: f32 = 28.0;

    /// The side of the icons of the segments and of the buttons.
    const ICON_SIZE: f32 = 16.0;

    /// The side of the chevrons between the segments.
    const CHEVRON_SIZE: f32 = 14.0;

    /// The text style of the current location.
    const CURRENT: TextStyle = TextStyle {
        weight: Weight::Semibold,
        ..typography::BODY_MEDIUM
    };

    /// A segment of a breadcrumb. See [`item`].
    #[derive(Debug, Clone)]
    pub struct BreadcrumbItem {
        label: String,
        icon: Option<Icon>,
    }

    /// A segment named `label`, such as a folder of a path.
    #[must_use]
    pub fn item(label: impl Into<String>) -> BreadcrumbItem {
        BreadcrumbItem {
            label: label.into(),
            icon: None,
        }
    }

    impl BreadcrumbItem {
        /// Shows `icon`, such as a drive or a house, before the label.
        #[must_use]
        pub fn icon(mut self, icon: Icon) -> Self {
            self.icon = Some(icon);
            self
        }

        /// The width of the segment in the text style `style`.
        fn width(&self, style: TextStyle) -> f32 {
            let spacing = appearance::spacing();
            let icon = self.icon.map_or(0.0, |_| ICON_SIZE + spacing.xs);

            2.0 * spacing.sm + icon + text_width::<iced::Renderer>(&self.label, style)
        }
    }

    /// The path of `items`, from the root to the current location, with the
    /// tooltips in the language of `localizations`. It fills the width.
    pub fn breadcrumb<'a, Message>(
        localizations: &Localizations,
        items: impl IntoIterator<Item = BreadcrumbItem>,
    ) -> Breadcrumb<'a, Message> {
        Breadcrumb {
            localizations: *localizations,
            items: items.into_iter().collect(),
            on_select: None,
            on_submit: None,
            path: None,
            separator: "/".to_owned(),
            id: None,
            direction: ReadingDirection::LeftToRight,
        }
    }

    /// A path bar. See [`breadcrumb`].
    pub struct Breadcrumb<'a, Message> {
        localizations: Localizations,
        items: Vec<BreadcrumbItem>,
        on_select: Option<Rc<dyn Fn(usize) -> Message + 'a>>,
        on_submit: Option<Rc<dyn Fn(String) -> Message + 'a>>,
        path: Option<String>,
        separator: String,
        id: Option<Id>,
        direction: ReadingDirection,
    }

    impl<'a, Message> Breadcrumb<'a, Message> {
        /// Sets the message produced from the index of an activated segment;
        /// without it the segments are plain text.
        #[must_use]
        pub fn on_select(mut self, on_select: impl Fn(usize) -> Message + 'a) -> Self {
            self.on_select = Some(Rc::new(on_select));
            self
        }

        /// Lets the user type a path, and sets the message produced from the
        /// text submitted with Enter.
        #[must_use]
        pub fn on_submit(mut self, on_submit: impl Fn(String) -> Message + 'a) -> Self {
            self.on_submit = Some(Rc::new(on_submit));
            self
        }

        /// Sets the text the field starts with (the labels joined by the
        /// separator by default).
        #[must_use]
        pub fn path(mut self, path: impl Into<String>) -> Self {
            self.path = Some(path.into());
            self
        }

        /// Sets what joins the labels in the text of the field ("/" by
        /// default).
        #[must_use]
        pub fn path_separator(mut self, separator: impl Into<String>) -> Self {
            self.separator = separator.into();
            self
        }

        /// Sets the widget [`Id`] of the field while the path is edited.
        #[must_use]
        pub fn id(mut self, id: impl Into<Id>) -> Self {
            self.id = Some(id.into());
            self
        }

        /// Sets the reading direction, which mirrors the bar.
        #[must_use]
        pub fn direction(mut self, direction: ReadingDirection) -> Self {
            self.direction = direction;
            self
        }

        /// The text the field starts with.
        fn text(&self) -> String {
            self.path.clone().unwrap_or_else(|| {
                let labels: Vec<&str> = self.items.iter().map(|item| item.label.as_str()).collect();

                labels.join(&self.separator)
            })
        }
    }

    /// The own events of a breadcrumb.
    #[derive(Debug, Clone)]
    enum Own {
        /// The menu of the "…" button opens or closes.
        Menu(bool),
        /// The path is to be edited.
        Edit,
        /// The text was edited.
        Input(String),
        /// Enter was pressed in the field.
        Submit,
    }

    /// The state of a breadcrumb.
    #[derive(Debug, Default)]
    struct State {
        menu: bool,
        editing: bool,
        draft: String,
    }

    type Part<'a, Message> = Element<'a, Msg<Message, Own>>;

    /// The least width of a button in the layout.
    fn least_width() -> f32 {
        if touch_target::is_touch() {
            MIN_TOUCH_TARGET
        } else {
            0.0
        }
    }

    /// The height of the bar.
    fn height() -> f32 {
        density::control_height().max(least_width())
    }

    /// The icon and the label of `item`, padded as a button.
    fn content<'a, Message: 'a>(
        item: &BreadcrumbItem,
        style: TextStyle,
        class: TextClass<'a>,
        direction: ReadingDirection,
    ) -> Part<'a, Message> {
        let spacing = appearance::spacing();
        let label = styled_text(item.label.clone(), style)
            .wrapping(Wrapping::None)
            .class(class);
        let mut parts: Vec<Part<'a, Message>> = Vec::new();

        if let Some(glyph) = item.icon {
            parts.push(icon(glyph).size(ICON_SIZE).into());
        }
        parts.push(container(label).clip(true).into());

        container(
            Row::with_children(direction.arrange(parts))
                .spacing(spacing.xs)
                .align_y(Alignment::Center),
        )
        .padding(Padding::from([0.0, spacing.sm]))
        .center_y(BUTTON_HEIGHT)
        .into()
    }

    /// A flat button that shows `content`.
    fn flat<'a, Message: Clone + 'a>(
        content: impl Into<Part<'a, Message>>,
        message: Msg<Message, Own>,
    ) -> Part<'a, Message> {
        let radius = appearance::shape().s;

        focusable(
            button(content)
                .padding(0)
                .height(BUTTON_HEIGHT)
                .on_press(message.clone())
                .style(move |theme: &Theme, status| flat_button(theme, status, radius)),
        )
        .radius(radius)
        .on_activate(message)
        .into()
    }

    /// A flat button that shows `glyph`, with a tooltip.
    fn flat_icon<'a, Message: Clone + 'a>(
        glyph: Icon,
        label: impl IntoFragment<'a>,
        message: Msg<Message, Own>,
    ) -> Part<'a, Message> {
        let glyph = container(icon(glyph).size(ICON_SIZE))
            .center_x(BUTTON_WIDTH)
            .center_y(BUTTON_HEIGHT);

        tooltip(flat(glyph, message), label).into()
    }

    impl<'a, Message: Clone + 'a> Breadcrumb<'a, Message> {
        /// The segments, the "…" button with its menu, and the edit button,
        /// in a width of `max`.
        fn bar(&self, max: f32, menu_open: bool) -> Part<'a, Message> {
            let direction = self.direction;
            let editable = self.on_submit.is_some();
            let gap = appearance::spacing().xs;
            let button_width = BUTTON_WIDTH.max(least_width());
            let last = self.items.len().saturating_sub(1);
            let widths: Vec<f32> = self
                .items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    item.width(if index == last {
                        CURRENT
                    } else {
                        typography::BODY_MEDIUM
                    })
                })
                .collect();
            let collapsed = collapse(
                &widths,
                max,
                BreadcrumbMetrics {
                    button_width,
                    min_segment_width: least_width(),
                    edit_width: if editable { button_width + gap } else { 0.0 },
                },
            )
            .collapsed;

            let mut parts: Vec<Part<'a, Message>> = Vec::new();

            for (index, item) in self.items.iter().enumerate() {
                if collapsed.contains(&index) && index != collapsed.start {
                    continue;
                }

                if !parts.is_empty() {
                    let chevron = match direction.chevron(true) {
                        Side::Left => lucide::CHEVRON_LEFT,
                        Side::Right => lucide::CHEVRON_RIGHT,
                    };

                    parts.push(
                        container(icon(chevron).size(CHEVRON_SIZE))
                            .center_x(SEPARATOR_WIDTH)
                            .style(|theme: &Theme| container::Style {
                                text_color: Some(theme.roles().on_surface_variant),
                                ..container::Style::default()
                            })
                            .into(),
                    );
                }

                parts.push(if collapsed.contains(&index) {
                    let hidden = self.items[collapsed.clone()].iter().zip(collapsed.clone());
                    let entries = hidden.map(|(item, index)| {
                        menu::item(item.label.clone())
                            .icon(item.icon.unwrap_or(lucide::FOLDER))
                            .on_press_maybe(self.select(index))
                    });
                    let more = flat_icon(
                        lucide::ELLIPSIS,
                        self.localizations.show_path_segments(),
                        Msg::Own(Own::Menu(!menu_open)),
                    );

                    menu::anchor(more, entries.collect::<Vec<_>>())
                        .open(menu_open)
                        .on_close(Msg::Own(Own::Menu(false)))
                        .direction(direction)
                        .into()
                } else if index == last {
                    content(item, CURRENT, TextClass::Default, direction)
                } else {
                    let segment =
                        content(item, typography::BODY_MEDIUM, TextClass::Variant, direction);

                    match self.select(index) {
                        Some(message) => flat(segment, message),
                        None => segment,
                    }
                });
            }

            let segments = parts.len();

            if editable {
                parts.push(flat_icon(
                    lucide::PENCIL,
                    self.localizations.edit_path(),
                    Msg::Own(Own::Edit),
                ));
            }

            arrange(parts, Length::Fill, move |slots, max| {
                let height = height();
                let place = |node: layout::Node, x: f32| {
                    let top = (height - node.size().height) / 2.0;
                    node.move_to(Point::new(x, top))
                };
                let edit = editable.then(|| slots.layout(segments, Size::new(max.width, height)));
                let end = match &edit {
                    Some(edit) => max.width - edit.size().width - gap,
                    None => max.width,
                };

                let mut nodes = Vec::with_capacity(segments + 1);
                let mut x = 0.0;
                for index in 0..segments {
                    let node = slots.layout(index, Size::new(end - x, height));
                    let width = node.size().width;

                    nodes.push(place(node, x));
                    x += width;
                }

                if let Some(edit) = edit {
                    let left = max.width - edit.size().width;
                    nodes.push(place(edit, left));
                }

                direction.mirror(layout::Node::with_children(
                    Size::new(max.width, height),
                    nodes,
                ))
            })
            .into()
        }

        /// The message of the segment at `index`.
        fn select(&self, index: usize) -> Option<Msg<Message, Own>> {
            self.on_select
                .as_ref()
                .map(|on_select| Msg::App(on_select(index)))
        }
    }

    /// The unmodified named key that `event` presses.
    fn pressed(event: &Event) -> Option<key::Named> {
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(named),
                modifiers,
                ..
            }) if modifiers.is_empty() => Some(*named),
            _ => None,
        }
    }

    impl<'a, Message: Clone + 'a> From<Breadcrumb<'a, Message>> for Element<'a, Message> {
        fn from(breadcrumb: Breadcrumb<'a, Message>) -> Self {
            let bar = Rc::new(breadcrumb);
            let shown = Rc::clone(&bar);

            let view = move |state: &State| -> Part<'a, Message> {
                if state.editing && shown.on_submit.is_some() {
                    let mut field = text_field(shown.localizations.path_bar(), &state.draft)
                        .on_input(|text| Msg::Own(Own::Input(text)))
                        .on_submit(Msg::Own(Own::Submit));

                    if let Some(id) = &shown.id {
                        field = field.id(id.clone());
                    }

                    return container(field).center_y(height()).into();
                }

                let segments = Rc::clone(&shown);
                let menu_open = state.menu;
                let row = responsive(move |size| segments.bar(size.width, menu_open))
                    .height(Length::Shrink);

                if shown.on_submit.is_some() {
                    mouse_area(row)
                        .on_press(Msg::Own(Own::Edit))
                        .interaction(mouse::Interaction::Pointer)
                        .into()
                } else {
                    row.into()
                }
            };

            let stop = |state: &mut State, refocus: bool, effects: &mut Effects<Message>| {
                state.editing = false;
                effects.rebuild();

                if refocus {
                    effects.focus(Target::Last);
                }
            };

            Host::new(
                view,
                move |state: &mut State,
                      signal: Signal<'_, Own>,
                      effects: &mut Effects<Message>| match signal {
                    Signal::Own(Own::Menu(open)) => {
                        state.menu = open;
                        effects.rebuild();
                    }
                    Signal::Own(Own::Edit) => {
                        state.menu = false;
                        state.editing = true;
                        state.draft = bar.text();
                        effects.rebuild();
                        effects.focus(Target::Input);
                        effects.select_all();
                    }
                    Signal::Own(Own::Input(draft)) => {
                        state.draft = draft;
                        effects.rebuild();
                    }
                    Signal::Own(Own::Submit) => {
                        stop(state, true, effects);

                        if let Some(on_submit) = &bar.on_submit {
                            effects.publish(on_submit(std::mem::take(&mut state.draft)));
                        }
                    }
                    Signal::Focus(false) if state.editing => stop(state, false, effects),
                    // The segments of the menu change with the width.
                    Signal::Before(Event::Window(window::Event::Resized(_)), _) if state.menu => {
                        state.menu = false;
                        effects.rebuild();
                    }
                    // The native text input captures Escape.
                    Signal::After(event, context) if state.editing => {
                        if context.input_focused && pressed(event) == Some(key::Named::Escape) {
                            stop(state, true, effects);
                            effects.capture();
                        }
                    }
                    Signal::After(event, context)
                        if context.other_focused && !context.captured && !state.menu =>
                    {
                        let (back, forward) = bar.direction.arrows();

                        if let Some(named) =
                            pressed(event).filter(|named| *named == back || *named == forward)
                        {
                            effects.step_focus(named == forward);
                            effects.capture();
                        }
                    }
                    Signal::Focus(_) | Signal::Before(..) | Signal::After(..) => {}
                },
            )
            .into()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_field_starts_with_the_path_or_the_joined_labels() {
            let bar = || breadcrumb::<()>(&Localizations::en(), [item("home"), item("ana")]);

            assert_eq!(bar().text(), "home/ana");
            assert_eq!(bar().path_separator(" > ").text(), "home > ana");
            assert_eq!(bar().path("/home/ana").text(), "/home/ana");
        }
    }
}
