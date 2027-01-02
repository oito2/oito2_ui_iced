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
//! The menu bar of a window: a row of buttons, each with a menu.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::menu::item;
//! use oito2_ui_iced::widget::menu_bar::{menu, menu_bar};
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Menu(Option<usize>),
//!     New,
//!     Undo,
//! }
//!
//! # fn view<'a>(open: Option<usize>) -> oito2_ui_iced::Element<'a, Message> {
//! menu_bar(&Localizations::en(), open, Message::Menu)
//!     .menu(menu("File", [item("New").shortcut("Ctrl+N").on_press(Message::New)]))
//!     .menu(menu("Edit", [item("Undo").on_press(Message::Undo)]))
//!     .into()
//! # }
//! ```

use std::borrow::Cow;
use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::operation::focusable::focus;
use iced::advanced::widget::{Id, Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::keyboard::{self, key};
use iced::widget::text::IntoFragment;
use iced::widget::{Row, container};
use iced::{Event, Length, Padding, Rectangle, Size, Vector, mouse};

use super::arrange::adaptive;
use super::button::icon_button;
use super::helpers::ReadingDirection;
use super::list_tile::row_style;
use super::menu::{Item, anchor, submenu};
use super::touch_target::is_touch;
use super::{focusable, styled_text};
use crate::icon::lucide;
use crate::l10n::Localizations;
use crate::theme::{HOVER_OPACITY, button};
use crate::tokens::typography;
use crate::{Element, Theme, appearance, density};

/// The width below which a menu bar becomes one button.
pub const COLLAPSE_WIDTH: f32 = crate::tokens::layout::COMPACT_BREAKPOINT;

/// A menu of a [`MenuBar`]. See [`menu`].
pub struct Menu<'a, Message> {
    label: Cow<'a, str>,
    items: Vec<Item<'a, Message>>,
}

/// The menu `label` with `items`.
pub fn menu<'a, Message>(
    label: impl IntoFragment<'a>,
    items: impl IntoIterator<Item = Item<'a, Message>>,
) -> Menu<'a, Message> {
    Menu {
        label: label.into_fragment(),
        items: items.into_iter().collect(),
    }
}

/// The menu bar of a window. See [`menu_bar`].
pub struct MenuBar<'a, Message> {
    main_menu: &'static str,
    open: Option<usize>,
    on_open: Rc<dyn Fn(Option<usize>) -> Message + 'a>,
    menus: Vec<Menu<'a, Message>>,
    collapsed: Option<bool>,
    direction: ReadingDirection,
}

/// An empty menu bar with the menu at `open` open. `on_open` gets the index
/// of the menu to open, or `None` to close them.
///
/// While a menu is open, the pointer over another button and the arrow keys
/// open the menu of that button. With less than [`COLLAPSE_WIDTH`] of room,
/// and with the touch density, the bar is one button with the localized
/// "Main menu" tooltip that opens a menu with each menu as a submenu.
pub fn menu_bar<'a, Message>(
    localizations: &Localizations,
    open: Option<usize>,
    on_open: impl Fn(Option<usize>) -> Message + 'a,
) -> MenuBar<'a, Message> {
    MenuBar {
        main_menu: localizations.main_menu(),
        open,
        on_open: Rc::new(on_open),
        menus: Vec::new(),
        collapsed: None,
        direction: ReadingDirection::LeftToRight,
    }
}

impl<'a, Message> MenuBar<'a, Message> {
    /// Adds `menu` after the others.
    #[must_use]
    pub fn menu(mut self, menu: Menu<'a, Message>) -> Self {
        self.menus.push(menu);
        self
    }

    /// Sets whether the bar is one button, whatever the room there is.
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = Some(collapsed);
        self
    }

    /// Sets the reading direction, which places the menus and says which
    /// arrow key goes to the next one.
    #[must_use]
    pub fn direction(mut self, direction: ReadingDirection) -> Self {
        self.direction = direction;
        self
    }
}

impl<'a, Message: Clone + 'a> From<MenuBar<'a, Message>> for Element<'a, Message> {
    fn from(bar: MenuBar<'a, Message>) -> Self {
        let MenuBar {
            main_menu,
            open,
            on_open,
            menus,
            collapsed,
            direction,
        } = bar;
        let close = on_open(None);

        let button = {
            let items = menus
                .iter()
                .map(|menu| submenu(menu.label.clone(), menu.items.clone()));
            let toggle = if open.is_some() {
                close.clone()
            } else {
                on_open(Some(0))
            };

            anchor(
                icon_button(lucide::MENU)
                    .in_title_bar()
                    .selected(open.is_some())
                    .tooltip(main_menu)
                    .on_press(toggle),
                items,
            )
            .open(open.is_some())
            .on_close(close.clone())
            .direction(direction)
        };

        if collapsed == Some(true) || (collapsed.is_none() && is_touch()) {
            return button.into();
        }

        let ids: Vec<Id> = menus.iter().map(|_| Id::unique()).collect();
        let row = Row::with_children(menus.into_iter().enumerate().map(|(index, menu)| {
            let shown = open == Some(index);
            let toggle = on_open((!shown).then_some(index));
            let radius = appearance::shape().s;
            let native = iced::widget::Button::new(
                container(styled_text(menu.label, typography::LABEL_LARGE)).center_y(Length::Fill),
            )
            .padding(Padding::from([0.0, appearance::spacing().sm]))
            .height(density::title_bar_item_height())
            .on_press(toggle.clone())
            .class(button::Class::Custom(Box::new(move |theme, status| {
                let color = theme.roles().on_surface;
                let base = shown.then(|| color.scale_alpha(HOVER_OPACITY));
                row_style(theme, status, base, color, !shown, radius)
            })));

            anchor(
                focusable(native)
                    .radius(radius)
                    .on_activate(toggle)
                    .id(ids[index].clone()),
                menu.items,
            )
            .open(shown)
            .on_close(close.clone())
            .direction(direction)
            .into()
        }));
        let bar = Buttons {
            content: row.into(),
            ids,
            open,
            on_open,
            direction,
        };

        if collapsed == Some(false) {
            Element::new(bar)
        } else {
            adaptive(Element::new(bar), button, COLLAPSE_WIDTH).into()
        }
    }
}

/// The row of buttons of a menu bar, which moves the open menu with the
/// pointer and the arrow keys.
struct Buttons<'a, Message> {
    content: Element<'a, Message>,
    ids: Vec<Id>,
    open: Option<usize>,
    on_open: Rc<dyn Fn(Option<usize>) -> Message + 'a>,
    direction: ReadingDirection,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Buttons<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        let Some(open) = self.open else {
            return;
        };

        if shell.is_event_captured() {
            return;
        }

        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let under = layout
                    .children()
                    .position(|button| cursor.is_over(button.bounds()));

                if let Some(under) = under
                    && under != open
                {
                    shell.publish((self.on_open)(Some(under)));
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(named),
                modifiers,
                ..
            }) if modifiers.is_empty() => {
                let count = self.ids.len();
                let (previous, next) = self.direction.arrows();
                let target = match named {
                    key::Named::ArrowLeft | key::Named::ArrowRight if count < 2 => return,
                    named if *named == next => (open + 1) % count,
                    named if *named == previous => (open + count - 1) % count,
                    _ => return,
                };

                if let Some(id) = self.ids.get(target) {
                    crate::focus::run(
                        &mut self.content,
                        &mut tree.children[0],
                        layout,
                        renderer,
                        focus::<()>(id.clone()),
                    );
                }

                shell.publish((self.on_open)(Some(target)));
                shell.capture_event();
            }
            _ => {}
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
