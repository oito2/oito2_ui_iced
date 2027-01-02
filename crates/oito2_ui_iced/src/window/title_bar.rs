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

//! The title bar and the header bar of an undecorated window.

use iced::advanced::layout;
use iced::widget::text::{self, LineHeight, Wrapping};
use iced::widget::{Row, Space, column, container, mouse_area};
use iced::{Alignment, Length, Padding, Point, Size};

use super::control::{self, Labels};
#[cfg(feature = "svg")]
use super::header_search::{HeaderSearch, follow_focus};
use super::{Action, WindowState};
#[cfg(feature = "svg")]
use crate::adaptation::AdaptiveComponent;
use crate::appearance;
use crate::density;
use crate::foundation::{WindowButtonLayout, WindowControlStyle};
use crate::theme::container::Class as ContainerClass;
use crate::tokens::{opacity, typography};
use crate::widget::arrange::{arrange, hidden};
#[cfg(feature = "svg")]
use crate::widget::{menu, tab_bar::TabBar, touch_target::is_touch};
use crate::{Element, Theme};

/// Opacity of the title bar content while the window is not focused.
pub const INACTIVE_OPACITY: f32 = opacity::INACTIVE_WINDOW;

/// Thickness of the line along the bottom edge of the title bar.
const BORDER_WIDTH: f32 = 1.0;

/// The width of each tab of [`TitleBar::tabs`].
#[cfg(feature = "svg")]
pub const TAB_WIDTH: f32 = 120.0;

/// The width of a window below which [`TitleBar::with_bottom_bar`] moves
/// items to the bottom bar.
#[cfg(feature = "svg")]
pub const BOTTOM_BAR_BREAKPOINT: f32 = crate::tokens::layout::COMPACT_BREAKPOINT;

/// The middle of a title bar.
enum Title<'a, Message> {
    Text(text::Fragment<'a>),
    Element(Element<'a, Message>),
}

/// The title bar of an undecorated window: a title, items after the
/// leading window buttons and before the trailing ones, and the window
/// control buttons on the sides given by a [`WindowButtonLayout`].
///
/// A press on the empty area of the bar drags the window, a double click
/// toggles maximization and a right press opens the window menu. The title
/// is centered, except with the Windows control style; while the window is
/// not focused the title and the buttons are drawn at
/// [`INACTIVE_OPACITY`]. A line in the `outline_variant` role runs along
/// the bottom edge.
///
/// While the system draws the decoration of the window
/// ([`WindowState::system_decorated`]), the bar is a plain toolbar: it has
/// no window buttons and its empty area does nothing.
///
/// Built by [`title_bar`] and [`header_bar`]; turns into an [`Element`].
pub struct TitleBar<'a, Message> {
    title: Option<Title<'a, Message>>,
    search: Option<Element<'a, Message>>,
    #[cfg(feature = "svg")]
    header_search: Option<HeaderSearch<'a, Message>>,
    #[cfg(feature = "svg")]
    menu: Option<Element<'a, Message>>,
    #[cfg(feature = "svg")]
    search_below: bool,
    frame: bool,
    start: Vec<Element<'a, Message>>,
    end: Vec<Element<'a, Message>>,
    style: WindowControlStyle,
    layout: Option<WindowButtonLayout>,
    state: WindowState,
    labels: Labels,
    center_title: Option<bool>,
    leading_inset: f32,
    height: f32,
    radius: iced::border::Radius,
    on_action: Box<dyn Fn(Action) -> Message + 'a>,
}

/// A title bar showing `title`, with `start` after the leading window
/// buttons, publishing the window actions through `on_action`.
///
/// The bar defaults to the GNOME control style, the default button layout
/// of the style and a focused, restored window; see [`TitleBar`].
pub fn title_bar<'a, Message>(
    title: impl text::IntoFragment<'a>,
    start: impl Into<Element<'a, Message>>,
    on_action: impl Fn(Action) -> Message + 'a,
) -> TitleBar<'a, Message> {
    TitleBar::new(on_action).title(title).start(start)
}

/// A header bar: a [`TitleBar`] that holds the application controls, as
/// in GNOME applications.
///
/// [`TitleBar::start`] items sit after the leading window buttons, such as
/// a back button or a sidebar toggle, and [`TitleBar::end`] items before
/// the trailing ones, such as a search or a menu button. The middle shows
/// [`TitleBar::title`] or [`TitleBar::title_element`], or the
/// [`TitleBar::search`] element in place of either while the application
/// shows its search.
pub fn header_bar<'a, Message>(
    on_action: impl Fn(Action) -> Message + 'a,
) -> TitleBar<'a, Message> {
    TitleBar::new(on_action)
}

impl<'a, Message> TitleBar<'a, Message> {
    /// An empty bar publishing the window actions through `on_action`.
    fn new(on_action: impl Fn(Action) -> Message + 'a) -> Self {
        Self {
            title: None,
            search: None,
            #[cfg(feature = "svg")]
            header_search: None,
            #[cfg(feature = "svg")]
            menu: None,
            #[cfg(feature = "svg")]
            search_below: false,
            frame: false,
            start: Vec::new(),
            end: Vec::new(),
            style: WindowControlStyle::Gnome,
            layout: None,
            state: WindowState::default(),
            labels: Labels::default(),
            center_title: None,
            leading_inset: 0.0,
            height: density::title_bar_height(),
            radius: iced::border::Radius::default(),
            on_action: Box::new(on_action),
        }
    }

    /// Shows `title` in the middle, in the title medium style.
    #[must_use]
    pub fn title(mut self, title: impl text::IntoFragment<'a>) -> Self {
        self.title = Some(Title::Text(title.into_fragment()));
        self
    }

    /// Shows `element` in the middle in place of a text title, such as tabs.
    #[must_use]
    pub fn title_element(mut self, element: impl Into<Element<'a, Message>>) -> Self {
        self.title = Some(Title::Element(element.into()));
        self
    }

    /// Shows `element`, usually a search field, in the middle in place of
    /// the title.
    #[must_use]
    pub fn search(mut self, element: impl Into<Element<'a, Message>>) -> Self {
        self.search = Some(element.into());
        self
    }

    /// Shows `bar` in the middle in place of a title, with each tab up to
    /// [`TAB_WIDTH`] wide.
    #[cfg(feature = "svg")]
    #[must_use]
    pub fn tabs(mut self, bar: TabBar<'a, Message>) -> Self
    where
        Message: Clone + 'a,
    {
        let width = bar.len() as f32 * TAB_WIDTH;
        self.title = Some(Title::Element(container(bar).max_width(width).into()));
        self
    }

    /// Adds the button of `search` after the end items; while the search is
    /// open, its field takes the place of the title. With the touch density
    /// the open search takes the whole bar, after a back button that closes
    /// it.
    #[cfg(feature = "svg")]
    #[must_use]
    pub fn header_search(mut self, search: HeaderSearch<'a, Message>) -> Self {
        self.header_search = Some(search);
        self
    }

    /// Adds, after every other end item, the button of the main menu of the
    /// application, with the localized "Main menu" tooltip. The menu shows
    /// `items` while `open`; `on_open` gets the state the button or the menu
    /// asks for.
    #[cfg(feature = "svg")]
    #[must_use]
    pub fn menu(
        mut self,
        localizations: &crate::l10n::Localizations,
        items: impl IntoIterator<Item = menu::Item<'a, Message>>,
        open: bool,
        on_open: impl Fn(bool) -> Message + 'a,
    ) -> Self
    where
        Message: Clone + 'a,
    {
        let button = crate::widget::button::icon_button(crate::icon::lucide::MENU)
            .in_title_bar()
            .selected(open)
            .tooltip(localizations.main_menu())
            .on_press(on_open(!open));

        self.menu = Some(
            menu::anchor(button, items)
                .open(open)
                .on_close(on_open(false))
                .into(),
        );
        self
    }

    /// Draws the bar in the frame color and without the line under it, for
    /// a window whose content sits on [islands](crate::widget::island).
    #[must_use]
    pub fn frame(mut self) -> Self {
        self.frame = true;
        self
    }

    /// Adds `element` after the leading window buttons and the previous
    /// start items.
    #[must_use]
    pub fn start(mut self, element: impl Into<Element<'a, Message>>) -> Self {
        self.start.push(element.into());
        self
    }

    /// Adds `element` after the previous end items, before the trailing
    /// window buttons.
    #[must_use]
    pub fn end(mut self, element: impl Into<Element<'a, Message>>) -> Self {
        self.end.push(element.into());
        self
    }

    /// The visual family of the window buttons; [`WindowControlStyle::None`]
    /// shows no buttons. Defaults to [`WindowControlStyle::Gnome`].
    #[must_use]
    pub fn control_style(mut self, style: WindowControlStyle) -> Self {
        self.style = style;
        self
    }

    /// Which window buttons appear and on which side; defaults to
    /// [`WindowButtonLayout::default_for`] the control style.
    #[must_use]
    pub fn button_layout(mut self, layout: WindowButtonLayout) -> Self {
        self.layout = Some(layout);
        self
    }

    /// The state of the window: maximized shows the restore button, an
    /// unfocused window dims the bar and a window decorated by the system
    /// makes it a plain toolbar.
    #[must_use]
    pub fn state(mut self, state: WindowState) -> Self {
        self.state = state;
        self
    }

    /// The labels of the window buttons; defaults to English.
    #[must_use]
    pub fn labels(mut self, labels: Labels) -> Self {
        self.labels = labels;
        self
    }

    /// Whether the title is centered in the bar; defaults to centered for
    /// every control style except [`WindowControlStyle::Windows`].
    #[must_use]
    pub fn center_title(mut self, center: bool) -> Self {
        self.center_title = Some(center);
        self
    }

    /// Empty space kept at the leading edge, for window buttons drawn by
    /// the operating system.
    #[must_use]
    pub fn leading_inset(mut self, inset: f32) -> Self {
        self.leading_inset = inset;
        self
    }

    /// The bar height, bottom line included; defaults to
    /// [`density::title_bar_height`].
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Rounds the corners of the bar background by `radius`, for a bar
    /// at the top of a rounded surface; defaults to square corners.
    #[must_use]
    pub fn radius(mut self, radius: impl Into<iced::border::Radius>) -> Self {
        self.radius = radius.into();
        self
    }
}

#[cfg(feature = "svg")]
impl<'a, Message: Clone + 'a> TitleBar<'a, Message> {
    /// The bar and, with the touch density in a window narrower than
    /// [`BOTTOM_BAR_BREAKPOINT`], a second bar for the bottom of the window
    /// that takes the end items, the search button and the menu button.
    pub fn with_bottom_bar(
        mut self,
        window_width: f32,
    ) -> (Element<'a, Message>, Option<Element<'a, Message>>) {
        if !AdaptiveComponent::HeaderBar.has_little_room(window_width, is_touch()) {
            return (self.into(), None);
        }

        let mut items = std::mem::take(&mut self.end);
        items.extend(self.header_search.as_ref().map(HeaderSearch::button));
        items.extend(self.menu.take());
        self.search_below = true;

        let bottom = (!items.is_empty()).then(|| {
            let row = Row::with_children(
                items
                    .into_iter()
                    .map(|item| container(item).center_x(Length::Fill).into()),
            )
            .align_y(Alignment::Center);

            container(row)
                .padding([0.0, appearance::spacing().sm])
                .center_y(density::title_bar_height())
                .class(ContainerClass::TitleBar)
                .into()
        });

        (self.into(), bottom)
    }
}

impl<'a, Message> From<TitleBar<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(bar: TitleBar<'a, Message>) -> Self {
        #[cfg(feature = "svg")]
        let (bar, searching) = with_search(bar);
        let TitleBar {
            title,
            search,
            frame,
            start,
            end,
            style,
            layout,
            state,
            labels,
            center_title,
            leading_inset,
            height,
            radius,
            on_action,
            ..
        } = bar;

        let layout = layout.unwrap_or_else(|| WindowButtonLayout::default_for(style));
        let opacity = if state.focused { 1.0 } else { INACTIVE_OPACITY };
        let content_height = (height - BORDER_WIDTH).max(0.0);
        let owns_window = !state.system_decorated;
        let shows_controls = owns_window && style != WindowControlStyle::None;
        let leading_inset = if owns_window { leading_inset } else { 0.0 };
        let edge = if owns_window && style == WindowControlStyle::Windows {
            0.0
        } else {
            appearance::spacing().sm
        };
        let controls = |buttons| {
            control::row(
                style,
                buttons,
                state,
                &labels,
                &*on_action,
                content_height,
                opacity,
            )
        };

        let mut leading: Vec<Element<'a, Message>> =
            vec![Space::new().width(leading_inset + edge).into()];
        if shows_controls && !layout.leading.is_empty() {
            leading.push(controls(&layout.leading));
        }
        for item in start {
            leading.push(Space::new().width(appearance::spacing().xs).into());
            leading.push(item);
        }

        let has_end = !end.is_empty();
        let mut trailing: Vec<Element<'a, Message>> = Vec::new();
        for item in end {
            trailing.push(item);
            trailing.push(Space::new().width(appearance::spacing().xs).into());
        }
        if shows_controls && !layout.trailing.is_empty() {
            if has_end {
                trailing.push(Space::new().width(appearance::spacing().xs).into());
            }
            trailing.push(controls(&layout.trailing));
        }
        trailing.push(Space::new().width(edge).into());

        let leading = Row::with_children(leading).align_y(Alignment::Center);
        let trailing = Row::with_children(trailing).align_y(Alignment::Center);

        let middle: Option<Element<'a, Message>> = match (search, title) {
            (Some(search), _) => Some(search),
            (None, Some(Title::Element(element))) => Some(element),
            (None, Some(Title::Text(fragment))) => Some(title_text(fragment, opacity)),
            (None, None) => None,
        };

        let centered = center_title.unwrap_or(style != WindowControlStyle::Windows);
        let gap = appearance::spacing().lg;
        let has_middle = middle.is_some();
        let content = arrange(
            vec![
                leading.into(),
                middle.unwrap_or_else(|| Space::new().into()),
                trailing.into(),
            ],
            Length::Fill,
            move |slots, max| {
                let trailing = slots.layout(2, max);
                let end = max.width - trailing.size().width;
                let mut leading = slots.layout(0, max);

                if leading.size().width > end {
                    leading = slots.layout(0, Size::new(end, max.height));
                }

                // The middle sits in the center of the bar, or as near to it
                // as the items at the ends allow.
                let start = leading.size().width;
                let room = end - start - 2.0 * gap;
                let middle = if has_middle && room > 0.0 {
                    slots.layout(1, Size::new(room, max.height))
                } else {
                    hidden()
                };
                let width = middle.size().width;
                let first = start + gap;
                let x = if centered {
                    ((max.width - width) / 2.0)
                        .min(end - gap - width)
                        .max(first)
                } else {
                    first
                };
                let place = |node: layout::Node, x: f32| {
                    let y = (max.height - node.size().height) / 2.0;
                    node.move_to(Point::new(x, y))
                };

                layout::Node::with_children(
                    max,
                    vec![place(leading, 0.0), place(middle, x), place(trailing, end)],
                )
            },
        );

        let bar = column![
            container(content)
                .width(Length::Fill)
                .height(content_height)
                .align_y(Alignment::Center)
                .clip(true),
            // The line stops short of rounded bottom corners, so it stays
            // inside the rounded background.
            container(
                container(Space::new().width(Length::Fill).height(BORDER_WIDTH)).style(
                    move |theme: &Theme| container::Style {
                        background: (!frame).then(|| theme.roles().outline_variant.into()),
                        ..container::Style::default()
                    }
                )
            )
            .padding(Padding {
                left: radius.bottom_left,
                right: radius.bottom_right,
                ..Padding::ZERO
            }),
        ];

        let area = mouse_area(
            container(bar)
                .style(move |theme: &Theme| {
                    let mut style = container::Catalog::style(
                        theme,
                        if frame {
                            &ContainerClass::Frame
                        } else {
                            &ContainerClass::TitleBar
                        },
                    );
                    style.border.radius = radius;
                    style
                })
                .width(Length::Fill)
                .height(height),
        );

        let bar: Self = if owns_window {
            area.on_press(on_action(Action::Drag))
                .on_double_click(on_action(Action::ToggleMaximize))
                .on_right_press(on_action(Action::ShowSystemMenu))
                .into()
        } else {
            area.into()
        };

        #[cfg(feature = "svg")]
        let bar = match searching {
            Some(active) => follow_focus(bar, active),
            None => bar,
        };

        bar
    }
}

/// Places the search and the menu of `bar` among its items, and returns
/// whether the search is open, if there is one.
#[cfg(feature = "svg")]
fn with_search<'a, Message: Clone + 'a>(
    mut bar: TitleBar<'a, Message>,
) -> (TitleBar<'a, Message>, Option<bool>) {
    let menu = bar.menu.take();
    let Some(search) = bar.header_search.take() else {
        bar.end.extend(menu);
        return (bar, None);
    };
    let active = search.is_active();

    if active && is_touch() {
        // A bar with only the search: the field after the back button.
        let back = crate::widget::button::back_button(
            search.localizations(),
            crate::widget::helpers::ReadingDirection::LeftToRight,
        )
        .on_press(search.close());
        bar.start = vec![back.into()];
        bar.end.clear();
        bar.search = Some(search.field(true));
        return (bar, Some(active));
    }

    if !bar.search_below {
        bar.end.push(search.button());
    }
    bar.end.extend(menu);

    if active {
        bar.search = Some(search.field(false));
    }

    (bar, Some(active))
}

/// A one-line title in the title medium style, in the `on_surface` role
/// drawn at `opacity`.
fn title_text<'a, Message>(fragment: text::Fragment<'a>, opacity: f32) -> Element<'a, Message>
where
    Message: 'a,
{
    let style = typography::TITLE_MEDIUM;

    iced::widget::text(fragment)
        .size(style.scaled_size())
        .line_height(LineHeight::Absolute(style.scaled_line_height().into()))
        .font(crate::font::inter(style.weight))
        .wrapping(Wrapping::None)
        .style(move |theme: &Theme| text::Style {
            color: Some(theme.roles().on_surface.scale_alpha(opacity)),
        })
        .into()
}
