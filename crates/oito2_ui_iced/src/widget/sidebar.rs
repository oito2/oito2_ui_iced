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
//! The sidebar of a window: the places of the application in titled
//! sections, which can shrink to their icons.
//!
//! ```no_run
//! use oito2_ui_iced::icon::lucide;
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::sidebar;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Open(&'static str),
//!     AddFolder,
//! }
//!
//! # fn view<'a>(place: &'static str) -> oito2_ui_iced::Element<'a, Message> {
//! sidebar::sidebar(&Localizations::en(), Some(place), Message::Open)
//!     .section(sidebar::section([
//!         sidebar::item("inbox", lucide::INBOX, "Inbox").count(3),
//!     ]))
//!     .section(
//!         sidebar::section([sidebar::item("work", lucide::FOLDER, "Work")])
//!             .title("Folders")
//!             .on_add(Message::AddFolder),
//!     )
//!     .into()
//! # }
//! ```

use std::borrow::Cow;
use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::time::Instant;
use iced::widget::text::{self, IntoFragment, Wrapping};
use iced::widget::{Column, Row, Stack, container, rule, scrollable};
use iced::{
    Alignment, Background, Border, Color, Event, Length, Padding, Rectangle, Size, Vector, mouse,
    window,
};

use super::arrange::{Arrange, arrange, hidden};
use super::button::{IconButton, icon_button};
use super::list_tile::row_style;
use super::touch_target::is_touch;
use super::{focusable, styled_text, tooltip};
use crate::animation;
use crate::appearance;
use crate::format::Format;
use crate::icon::{Icon, icon, lucide};
use crate::l10n::Localizations;
use crate::theme::{SelectionColors, button};
use crate::tokens::typography::TextStyle;
use crate::tokens::{layout as sizes, motion, size, spacing, typography};
use crate::{Element, Theme};

/// The width below which a sidebar shows only the icons of its items.
const COMPACT_WIDTH: f32 = 120.0;

/// A place in a sidebar. See [`item`].
pub struct SidebarItem<'a, T, Message> {
    id: T,
    icon: Icon,
    selected_icon: Option<Icon>,
    label: Cow<'a, str>,
    count: u64,
    trailing: Option<Element<'a, Message>>,
    tooltip: Option<Cow<'a, str>>,
}

/// The item `id`, with `icon` before `label`.
pub fn item<'a, T, Message>(
    id: T,
    icon: Icon,
    label: impl IntoFragment<'a>,
) -> SidebarItem<'a, T, Message> {
    SidebarItem {
        id,
        icon,
        selected_icon: None,
        label: label.into_fragment(),
        count: 0,
        trailing: None,
        tooltip: None,
    }
}

impl<'a, T, Message> SidebarItem<'a, T, Message> {
    /// Shows `icon` in place of the item icon while the item is selected.
    #[must_use]
    pub fn selected_icon(mut self, icon: Icon) -> Self {
        self.selected_icon = Some(icon);
        self
    }

    /// Shows `count`, such as the unread messages, at the end of the item,
    /// or on its icon while the sidebar is collapsed; zero shows nothing.
    #[must_use]
    pub fn count(mut self, count: u64) -> Self {
        self.count = count;
        self
    }

    /// Places `trailing` at the end of the item, hidden while the sidebar
    /// is collapsed.
    #[must_use]
    pub fn trailing(mut self, trailing: impl Into<Element<'a, Message>>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// Sets the tooltip shown while the sidebar is collapsed, instead of
    /// the label.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl IntoFragment<'a>) -> Self {
        self.tooltip = Some(tooltip.into_fragment());
        self
    }
}

/// A group of items of a sidebar. See [`section`].
pub struct SidebarSection<'a, T, Message> {
    items: Vec<SidebarItem<'a, T, Message>>,
    title: Option<Cow<'a, str>>,
    expanded: bool,
    on_toggle: Option<Message>,
    on_add: Option<Message>,
    add_tooltip: Option<Cow<'a, str>>,
}

/// A section with `items`. A section without a title, after the first one,
/// starts with a divider.
pub fn section<'a, T, Message>(
    items: impl IntoIterator<Item = SidebarItem<'a, T, Message>>,
) -> SidebarSection<'a, T, Message> {
    SidebarSection {
        items: items.into_iter().collect(),
        title: None,
        expanded: true,
        on_toggle: None,
        on_add: None,
        add_tooltip: None,
    }
}

impl<'a, T, Message> SidebarSection<'a, T, Message> {
    /// Sets the title over the items, hidden while the sidebar is
    /// collapsed.
    #[must_use]
    pub fn title(mut self, title: impl IntoFragment<'a>) -> Self {
        self.title = Some(title.into_fragment());
        self
    }

    /// Makes the title a button that publishes `message`, which shows or
    /// hides the items: they show while `expanded`.
    #[must_use]
    pub fn collapsible(mut self, expanded: bool, message: Message) -> Self {
        self.expanded = expanded;
        self.on_toggle = Some(message);
        self
    }

    /// Shows a "+" button beside the title that publishes `message`.
    #[must_use]
    pub fn on_add(mut self, message: Message) -> Self {
        self.on_add = Some(message);
        self
    }

    /// Replaces the localized "Add to" tooltip of the "+" button.
    #[must_use]
    pub fn add_tooltip(mut self, tooltip: impl IntoFragment<'a>) -> Self {
        self.add_tooltip = Some(tooltip.into_fragment());
        self
    }
}

/// The sidebar of a window. See [`sidebar`].
pub struct Sidebar<'a, T, Message> {
    localizations: Localizations,
    selected: Option<T>,
    on_select: Rc<dyn Fn(T) -> Message + 'a>,
    header: Option<Element<'a, Message>>,
    collapsed_header: Option<Element<'a, Message>>,
    sections: Vec<SidebarSection<'a, T, Message>>,
    footer: Option<SidebarSection<'a, T, Message>>,
    collapsed: bool,
    width: f32,
    collapsed_width: f32,
    background: Option<Color>,
}

/// An empty sidebar in the frame color, with the item `selected`
/// highlighted; a press on an item publishes `on_select` with its id.
///
/// The sections scroll between the header and the footer.
/// [`Sidebar::collapsed`] shrinks the sidebar to the icons of the items,
/// with their labels as tooltips. In a narrow window, put the sidebar in a
/// [sheet](super::sheet) at the start side.
pub fn sidebar<'a, T, Message>(
    localizations: &Localizations,
    selected: Option<T>,
    on_select: impl Fn(T) -> Message + 'a,
) -> Sidebar<'a, T, Message> {
    Sidebar {
        localizations: *localizations,
        selected,
        on_select: Rc::new(on_select),
        header: None,
        collapsed_header: None,
        sections: Vec::new(),
        footer: None,
        collapsed: false,
        width: sizes::SIDEBAR_WIDTH,
        collapsed_width: sizes::SIDEBAR_WIDTH_COLLAPSED,
        background: None,
    }
}

impl<'a, T, Message> Sidebar<'a, T, Message> {
    /// Places `header`, such as a search field, over the sections, hidden
    /// while the sidebar is collapsed.
    #[must_use]
    pub fn header(mut self, header: impl Into<Element<'a, Message>>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Places `header`, such as an icon button, over the sections while the
    /// sidebar is collapsed.
    #[must_use]
    pub fn collapsed_header(mut self, header: impl Into<Element<'a, Message>>) -> Self {
        self.collapsed_header = Some(header.into());
        self
    }

    /// Adds `section` below the others.
    #[must_use]
    pub fn section(mut self, section: SidebarSection<'a, T, Message>) -> Self {
        self.sections.push(section);
        self
    }

    /// Keeps `section`, such as the settings, at the foot of the sidebar,
    /// below a divider.
    #[must_use]
    pub fn footer(mut self, section: SidebarSection<'a, T, Message>) -> Self {
        self.footer = Some(section);
        self
    }

    /// Sets whether the sidebar shows only the icons of its items; the
    /// width animates between the two forms.
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Sets the width of the full sidebar.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets the width of the collapsed sidebar.
    #[must_use]
    pub fn collapsed_width(mut self, width: f32) -> Self {
        self.collapsed_width = width;
        self
    }

    /// Sets the background, instead of the frame color.
    #[must_use]
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }
}

/// The variant text color.
fn variant(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.roles().on_surface_variant),
    }
}

/// What the entries of a sidebar share.
struct Entries<'a, T, Message> {
    format: Format,
    selected: Option<T>,
    on_select: Rc<dyn Fn(T) -> Message + 'a>,
    background: Option<Color>,
}

impl<'a, T: Clone + PartialEq, Message: Clone + 'a> Entries<'a, T, Message> {
    /// The row of `item`; only its icon when `compact`.
    fn entry(
        &self,
        item: &SidebarItem<'a, T, Message>,
        trailing: Option<Element<'a, Message>>,
        compact: bool,
    ) -> Element<'a, Message> {
        let spacings = appearance::spacing();
        let selected = self.selected.as_ref() == Some(&item.id);
        let background = self.background;
        let radius = appearance::shape().s;
        let height = if is_touch() {
            size::MIN_TOUCH_TARGET
        } else {
            sizes::SIDEBAR_ITEM_HEIGHT
        };
        let count = (item.count > 0).then(|| self.format.number(item.count as f64, 0));
        // The color of a part of the row: the selected one, or `otherwise`.
        let color = move |theme: &Theme, otherwise: Color| {
            let roles = theme.roles();
            let background = background.unwrap_or(roles.chrome.frame);
            SelectionColors::over(background, roles).foreground(selected, false, otherwise)
        };
        let glyph = if selected {
            item.selected_icon.unwrap_or(item.icon)
        } else {
            item.icon
        };
        let glyph =
            container(icon(glyph).size(size::ICON_SIZE_LARGE)).style(move |theme: &Theme| {
                container::Style {
                    text_color: Some(color(theme, theme.roles().on_surface_variant)),
                    ..container::Style::default()
                }
            });

        let content: Element<'a, Message> = if compact {
            let badge = count.map(|count| {
                container(count_badge(count))
                    .width(Length::Fill)
                    .align_x(Alignment::End)
            });

            Stack::new()
                .push(container(glyph).center(Length::Fill))
                .push(badge)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            let label = styled_text(
                item.label.clone(),
                TextStyle {
                    weight: if selected {
                        typography::FONT_WEIGHT_EMPHASIS
                    } else {
                        typography::BODY_MEDIUM.weight
                    },
                    ..typography::BODY_MEDIUM
                },
            )
            .wrapping(Wrapping::None)
            .style(move |theme: &Theme| text::Style {
                color: Some(color(theme, theme.roles().on_surface)),
            });
            let count = count.map(|count| {
                styled_text(count, typography::LABEL_SMALL).style(move |theme: &Theme| {
                    text::Style {
                        color: Some(color(theme, theme.roles().on_surface_variant)),
                    }
                })
            });

            container(
                Row::new()
                    .push(glyph)
                    .push(container(label).width(Length::Fill).clip(true))
                    .push(count)
                    .push(trailing)
                    .spacing(spacings.md)
                    .align_y(Alignment::Center),
            )
            .padding(Padding::from([0.0, spacings.md]))
            .width(Length::Fill)
            .center_y(Length::Fill)
            .into()
        };

        let message = (self.on_select)(item.id.clone());
        let native = iced::widget::Button::new(content)
            .padding(0)
            .width(Length::Fill)
            .height(height)
            .on_press(message.clone())
            .class(button::Class::Custom(Box::new(move |theme, status| {
                let roles = theme.roles();
                let over = background.unwrap_or(roles.chrome.frame);
                let base = SelectionColors::over(over, roles).fill(selected, false);
                row_style(theme, status, base, roles.on_surface, true, radius)
            })));
        let row = focusable(native).radius(radius).on_activate(message);
        let row: Element<'a, Message> = if compact {
            let label = item.tooltip.as_ref().unwrap_or(&item.label).clone();
            tooltip(row, label).into()
        } else {
            row.into()
        };

        container(row)
            .padding(Padding::from([spacing::XXS, spacings.sm]))
            .into()
    }
}

/// A count in the error color, over the corner of an icon.
fn count_badge<'a, Message: 'a>(count: String) -> Element<'a, Message> {
    container(styled_text(count, typography::LABEL_SMALL))
        .padding(Padding::from([0.0, spacing::XS]))
        .style(|theme: &Theme| {
            let roles = theme.roles();

            container::Style {
                text_color: Some(roles.on_error),
                background: Some(Background::Color(roles.error)),
                border: Border::default().rounded(theme.shape().full),
                ..container::Style::default()
            }
        })
        .into()
}

/// The title of a section, with the chevron that collapses it and its "+"
/// button.
fn section_title<'a, Message: Clone + 'a>(
    title: Cow<'a, str>,
    expanded: bool,
    on_toggle: Option<Message>,
    add: Option<(Message, Cow<'a, str>)>,
) -> Element<'a, Message> {
    let spacings = appearance::spacing();
    let label = styled_text(title, typography::LABEL_SMALL)
        .wrapping(Wrapping::None)
        .style(variant);

    let label: Element<'a, Message> = match on_toggle {
        Some(message) => {
            let radius = appearance::shape().xs;
            let chevron = if expanded {
                lucide::CHEVRON_DOWN
            } else {
                lucide::CHEVRON_RIGHT
            };
            let native = iced::widget::Button::new(
                Row::new()
                    .push(label)
                    .push(icon(chevron).size(typography::FONT_SIZE_CAPTION))
                    .spacing(spacing::XXS)
                    .align_y(Alignment::Center),
            )
            .padding(spacing::XXS)
            .on_press(message.clone())
            .class(button::Class::Custom(Box::new(move |theme, status| {
                let color = theme.roles().on_surface_variant;
                row_style(theme, status, None, color, true, radius)
            })));

            focusable(native).radius(radius).on_activate(message).into()
        }
        None => label.into(),
    };
    let add =
        add.map(|(message, tooltip)| icon_button(lucide::PLUS).tooltip(tooltip).on_press(message));

    container(
        Row::new()
            .push(container(label).width(Length::Fill).clip(true))
            .push(add)
            .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: spacings.md,
        right: spacings.sm,
        bottom: spacings.xs,
        left: spacings.md - spacing::XXS,
    })
    .into()
}

impl<'a, T, Message> From<Sidebar<'a, T, Message>> for Element<'a, Message>
where
    T: Clone + PartialEq + 'a,
    Message: Clone + 'a,
{
    fn from(sidebar: Sidebar<'a, T, Message>) -> Self {
        let spacings = appearance::spacing();
        let localizations = sidebar.localizations;
        let background = sidebar.background;
        let entries = Entries {
            format: Format::new(localizations.locale().tag()),
            selected: sidebar.selected,
            on_select: sidebar.on_select,
            background,
        };

        // The rows of a section in the full and in the compact form.
        let rows = |mut section: SidebarSection<'a, T, Message>, first: bool| {
            let divider = || {
                container(rule::horizontal(1))
                    .padding(Padding::from([spacings.xs, spacings.md]))
                    .into()
            };
            let mut full: Vec<Element<'a, Message>> = Vec::new();
            let mut compact: Vec<Element<'a, Message>> = Vec::new();

            if !first {
                compact.push(divider());
            }

            match section.title {
                Some(title) => {
                    let add = section.on_add.map(|message| {
                        let tooltip = section
                            .add_tooltip
                            .unwrap_or_else(|| localizations.add_to(&title).into());
                        (message, tooltip)
                    });
                    full.push(section_title(
                        title,
                        section.expanded,
                        section.on_toggle,
                        add,
                    ));
                }
                None if !first => full.push(divider()),
                None => {}
            }

            if section.expanded {
                for item in &mut section.items {
                    let trailing = item.trailing.take();
                    full.push(entries.entry(item, trailing, false));
                    compact.push(entries.entry(item, None, true));
                }
            }

            (full, compact)
        };

        let mut full = Vec::new();
        let mut compact = Vec::new();

        for (index, section) in sidebar.sections.into_iter().enumerate() {
            let (full_rows, compact_rows) = rows(section, index == 0);
            full.extend(full_rows);
            compact.extend(compact_rows);
        }

        let (full_footer, compact_footer) =
            sidebar.footer.map(|section| rows(section, true)).unzip();

        let form = |header: Option<Element<'a, Message>>,
                    rows: Vec<Element<'a, Message>>,
                    footer: Option<Vec<Element<'a, Message>>>|
         -> Element<'a, Message> {
            let list = |rows| {
                Column::with_children(rows)
                    .padding(Padding::from([spacings.xs, 0.0]))
                    .width(Length::Fill)
            };

            Column::new()
                .push(header.map(|header| container(header).padding(spacings.sm)))
                .push(
                    scrollable(list(rows))
                        .width(Length::Fill)
                        .height(Length::Fill),
                )
                .push(footer.is_some().then(|| rule::horizontal(1)))
                .push(footer.map(list))
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        };

        let forms = arrange(
            vec![
                form(sidebar.header, full, full_footer),
                form(sidebar.collapsed_header, compact, compact_footer),
            ],
            Length::Fill,
            |slots, max| {
                let node = slots.layout(usize::from(max.width < COMPACT_WIDTH), max);
                let nodes = if max.width < COMPACT_WIDTH {
                    vec![hidden(), node]
                } else {
                    vec![node, hidden()]
                };

                layout::Node::with_children(max, nodes)
            },
        );

        container(AnimatedWidth {
            content: forms,
            width: if sidebar.collapsed {
                sidebar.collapsed_width
            } else {
                sidebar.width
            },
        })
        .height(Length::Fill)
        .style(move |theme: &Theme| {
            let roles = theme.roles();

            container::Style {
                text_color: Some(roles.on_surface),
                background: Some(Background::Color(background.unwrap_or(roles.chrome.frame))),
                ..container::Style::default()
            }
        })
        .into()
    }
}

/// The button that shows and hides a sidebar, for the start of a title bar.
/// Its icon and its localized tooltip say what a press does to a sidebar
/// that is `collapsed` or hidden, or fully shown.
pub fn sidebar_toggle<'a, Message>(
    localizations: &Localizations,
    collapsed: bool,
) -> IconButton<'a, Message> {
    let (glyph, label) = if collapsed {
        (lucide::PANEL_LEFT_OPEN, localizations.show_sidebar())
    } else {
        (lucide::PANEL_LEFT_CLOSE, localizations.hide_sidebar())
    };

    icon_button(glyph).tooltip(label).in_title_bar()
}

/// A box that fills the height and animates its width when it changes.
struct AnimatedWidth<'a, Message> {
    content: Arrange<'a, Message>,
    width: f32,
}

/// The tree state of an [`AnimatedWidth`].
struct WidthState {
    target: f32,
    /// The width the animation starts from.
    from: f32,
    /// The width laid out last.
    current: f32,
    /// When the running animation started.
    started: Option<Instant>,
}

impl WidthState {
    /// The width to lay out at `now`, on the way to `target`.
    fn advance(&mut self, target: f32, now: Instant) -> f32 {
        let duration = animation::motion_duration(motion::DURATION_SLOW);

        if self.target != target {
            self.target = target;
            self.from = self.current;
            self.started = (!duration.is_zero()).then_some(now);
        }

        self.current = match self.started {
            Some(start) if now.saturating_duration_since(start) < duration => {
                let elapsed = now.saturating_duration_since(start).as_secs_f32();
                let progress = animation::standard(elapsed / duration.as_secs_f32());
                self.from + (target - self.from) * progress
            }
            _ => {
                self.started = None;
                target
            }
        };

        self.current
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for AnimatedWidth<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<WidthState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(WidthState {
            target: self.width,
            from: self.width,
            current: self.width,
            started: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.content.children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.diff(tree);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = tree
            .state
            .downcast_mut::<WidthState>()
            .advance(self.width, Instant::now());

        self.content
            .layout(tree, renderer, &limits.max_width(width))
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.operate(tree, layout, renderer, operation);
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
        self.content.update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );

        if matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && tree.state.downcast_ref::<WidthState>().started.is_some()
        {
            shell.invalidate_layout();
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
        self.content
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

impl<'a, Message: 'a> From<AnimatedWidth<'a, Message>> for Element<'a, Message> {
    fn from(width: AnimatedWidth<'a, Message>) -> Self {
        Element::new(width)
    }
}
