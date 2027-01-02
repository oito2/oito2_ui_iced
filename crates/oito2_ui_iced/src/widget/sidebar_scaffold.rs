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

//! The layout of a window with a sidebar.
//!
//! With room, the [`sidebar`](super::sidebar) is beside the content, whole
//! or collapsed to its icons. In a narrow window, or with touch, it goes to
//! a drawer over the content, which a button such as
//! [`sidebar_toggle`](super::sidebar::sidebar_toggle) opens.
//!
//! Whether the drawer is open lives in the application, which closes it when
//! an item is chosen. Escape and a click outside publish
//! [`SidebarScaffold::on_close`], and so does a window that gets wide enough
//! for the sidebar. The focus then returns to the widget that had it before
//! the drawer opened.
//!
//! ```no_run
//! use oito2_ui_iced::icon::lucide;
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::sidebar::{item, section, sidebar, sidebar_toggle};
//! use oito2_ui_iced::widget::sidebar_scaffold::{SidebarForm, sidebar_scaffold};
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     /// Shows the place and closes the drawer.
//!     Open(&'static str),
//!     Collapse,
//!     Drawer(bool),
//! }
//!
//! # fn view<'a>(place: &'static str, collapsed: bool, drawer: bool) -> oito2_ui_iced::Element<'a, Message> {
//! sidebar_scaffold(
//!     drawer,
//!     move |_| {
//!         sidebar(&Localizations::en(), Some(place), Message::Open)
//!             .section(section([item("inbox", lucide::INBOX, "Inbox")]))
//!             .collapsed(collapsed)
//!     },
//!     move |_| iced::widget::text(place).into(),
//! )
//! .bar(move |form| match form {
//!     SidebarForm::Inline => sidebar_toggle(&Localizations::en(), collapsed)
//!         .on_press(Message::Collapse)
//!         .into(),
//!     SidebarForm::Drawer => sidebar_toggle(&Localizations::en(), true)
//!         .on_press(Message::Drawer(true))
//!         .into(),
//! })
//! .on_close(Message::Drawer(false))
//! .into()
//! # }
//! ```

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, renderer};
use iced::widget::{Column, Row, Space, responsive};
use iced::{Event, Length, Rectangle, Size, mouse, window};

use super::helpers::ReadingDirection;
use super::sheet::{self, Side, sheet};
use super::sidebar::Sidebar;
use super::touch_target::is_touch;
use crate::tokens::layout::{DRAWER_BREAKPOINT, DRAWER_WIDTH};
use crate::{Element, Theme};

/// Where the sidebar of a [`SidebarScaffold`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SidebarForm {
    /// Beside the content, whole or collapsed.
    Inline,
    /// In a drawer over the content, whole.
    Drawer,
}

/// Builds a part of the window for a form.
type Part<'a, T> = Box<dyn Fn(SidebarForm) -> T + 'a>;

/// The layout of a window with a sidebar. See [`sidebar_scaffold`].
pub struct SidebarScaffold<'a, T, Message> {
    open: bool,
    sidebar: Part<'a, Sidebar<'a, T, Message>>,
    content: Part<'a, Element<'a, Message>>,
    bar: Option<Part<'a, Element<'a, Message>>>,
    on_close: Option<Message>,
    breakpoint: f32,
    direction: ReadingDirection,
}

/// A window with `sidebar` at the start side of `content`, or in a drawer
/// that shows while `open`.
///
/// Both functions take the form of the window. The sidebar goes whole to the
/// drawer, [`DRAWER_WIDTH`] wide; beside the content it keeps the width and
/// the collapsed state that it was given.
pub fn sidebar_scaffold<'a, T, Message>(
    open: bool,
    sidebar: impl Fn(SidebarForm) -> Sidebar<'a, T, Message> + 'a,
    content: impl Fn(SidebarForm) -> Element<'a, Message> + 'a,
) -> SidebarScaffold<'a, T, Message> {
    SidebarScaffold {
        open,
        sidebar: Box::new(sidebar),
        content: Box::new(content),
        bar: None,
        on_close: None,
        breakpoint: DRAWER_BREAKPOINT,
        direction: ReadingDirection::default(),
    }
}

impl<'a, T, Message> SidebarScaffold<'a, T, Message> {
    /// Places a bar, such as the header bar of the window, across the top,
    /// over the sidebar and the content.
    #[must_use]
    pub fn bar(mut self, bar: impl Fn(SidebarForm) -> Element<'a, Message> + 'a) -> Self {
        self.bar = Some(Box::new(bar));
        self
    }

    /// Publishes `message` when the open drawer should close: on Escape, on
    /// a click outside it, and when the window gets wide enough for the
    /// sidebar.
    #[must_use]
    pub fn on_close(mut self, message: Message) -> Self {
        self.on_close = Some(message);
        self
    }

    /// Sets the width of the window below which the sidebar goes to the
    /// drawer ([`DRAWER_BREAKPOINT`] by default). With touch it always does.
    #[must_use]
    pub fn breakpoint(mut self, width: f32) -> Self {
        self.breakpoint = width;
        self
    }

    /// Sets the reading direction: in right-to-left text the sidebar is at
    /// the right.
    #[must_use]
    pub fn direction(mut self, direction: ReadingDirection) -> Self {
        self.direction = direction;
        self
    }
}

impl<'a, T, Message> SidebarScaffold<'a, T, Message>
where
    T: Clone + PartialEq + 'a,
    Message: Clone + 'a,
{
    /// The window, `width` pixels wide.
    fn view(&self, width: f32) -> Element<'a, Message> {
        let form = if is_touch() || width < self.breakpoint {
            SidebarForm::Drawer
        } else {
            SidebarForm::Inline
        };
        let inline = form == SidebarForm::Inline;
        let sidebar: Element<'a, Message> = if inline {
            (self.sidebar)(form).into()
        } else {
            Space::new().into()
        };
        // Each part keeps its place in both forms, and so its state.
        let mut parts = vec![sidebar, (self.content)(form)];

        if self.direction.is_rtl() {
            parts.reverse();
        }

        let bar = self
            .bar
            .as_ref()
            .map_or_else(|| Space::new().into(), |bar| bar(form));
        let close = Element::new(CloseInline {
            message: self.on_close.clone().filter(|_| inline && self.open),
        });
        let page = Column::with_children([
            bar,
            Row::with_children(parts).height(Length::Fill).into(),
            close,
        ]);
        let drawer = (!inline && self.open).then(|| {
            let drawer = sheet((self.sidebar)(form).collapsed(false).width(DRAWER_WIDTH))
                .side(Side::Start)
                .size(DRAWER_WIDTH)
                .direction(self.direction);

            match &self.on_close {
                Some(message) => drawer.on_dismiss(message.clone()),
                None => drawer,
            }
        });

        sheet::host(page, drawer)
    }
}

impl<'a, T, Message> From<SidebarScaffold<'a, T, Message>> for Element<'a, Message>
where
    T: Clone + PartialEq + 'a,
    Message: Clone + 'a,
{
    fn from(scaffold: SidebarScaffold<'a, T, Message>) -> Self {
        responsive(move |size| scaffold.view(size.width)).into()
    }
}

/// An empty widget that publishes its message once, in the first frame that
/// has one: it closes the drawer of a window that got wide.
struct CloseInline<Message> {
    message: Option<Message>,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for CloseInline<Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Published>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Published(false))
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::ZERO)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        if !matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            return;
        }

        let published = tree.state.downcast_mut::<Published>();

        if let Some(message) = &self.message
            && !published.0
        {
            shell.publish(message.clone());
        }
        published.0 = self.message.is_some();
    }

    fn draw(
        &self,
        _tree: &Tree,
        _renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
    }
}

/// Whether a [`CloseInline`] has published its message.
struct Published(bool);
