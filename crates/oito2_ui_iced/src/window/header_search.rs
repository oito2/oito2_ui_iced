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
//! The search of a header bar and the focus it moves.

use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::operation::focusable::{find_focused, focus};
use iced::advanced::widget::{Id, Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::widget::text::{Fragment, IntoFragment};
use iced::{Event, Length, Rectangle, Size, Vector, mouse};

use crate::icon::lucide;
use crate::l10n::Localizations;
use crate::widget::button::icon_button;
use crate::widget::search::search_field;
use crate::{Element, Theme};

/// The width of the search field of a header bar.
pub const SEARCH_FIELD_WIDTH: f32 = 280.0;

/// The id of the field in a bar.
const FIELD: Id = Id::new("oito2_ui_iced::header_search::field");

/// The id of the button in a bar.
const BUTTON: Id = Id::new("oito2_ui_iced::header_search::button");

/// The search of a header bar. See [`header_search`].
pub struct HeaderSearch<'a, Message> {
    localizations: Localizations,
    value: String,
    active: bool,
    on_active_change: Rc<dyn Fn(bool) -> Message + 'a>,
    on_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    on_submit: Option<Message>,
    placeholder: Option<Fragment<'a>>,
    width: f32,
}

/// A search showing `value`: a button at the end of the bar and, while
/// `active`, a field in place of the title.
///
/// The button publishes `on_active_change` with the opposite state, and
/// Escape on the empty field publishes it with `false`. Opening the search
/// focuses the field; closing it from the bar gives the focus back to the
/// button.
pub fn header_search<'a, Message>(
    localizations: &Localizations,
    value: &str,
    active: bool,
    on_active_change: impl Fn(bool) -> Message + 'a,
) -> HeaderSearch<'a, Message> {
    HeaderSearch {
        localizations: *localizations,
        value: value.to_owned(),
        active,
        on_active_change: Rc::new(on_active_change),
        on_input: None,
        on_submit: None,
        placeholder: None,
        width: SEARCH_FIELD_WIDTH,
    }
}

impl<'a, Message> HeaderSearch<'a, Message> {
    /// Sets the message produced from the new text on every edit.
    #[must_use]
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Rc::new(on_input));
        self
    }

    /// Sets the message published on Enter.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// Replaces the localized "Search" hint.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl IntoFragment<'a>) -> Self {
        self.placeholder = Some(placeholder.into_fragment());
        self
    }

    /// Sets the width of the field ([`SEARCH_FIELD_WIDTH`] by default). With
    /// the touch density the field fills the bar.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The texts of the search.
    pub(super) fn localizations(&self) -> &Localizations {
        &self.localizations
    }

    /// Whether the search is open.
    pub(super) fn is_active(&self) -> bool {
        self.active
    }

    /// The message that closes the search.
    pub(super) fn close(&self) -> Message {
        (self.on_active_change)(false)
    }
}

impl<'a, Message: Clone + 'a> HeaderSearch<'a, Message> {
    /// The button that opens and closes the search.
    pub(super) fn button(&self) -> Element<'a, Message> {
        icon_button(lucide::SEARCH)
            .in_title_bar()
            .selected(self.active)
            .tooltip(self.localizations.search())
            .id(BUTTON)
            .on_press((self.on_active_change)(!self.active))
            .into()
    }

    /// The field, as wide as the room there is when `fill`.
    pub(super) fn field(self, fill: bool) -> Element<'a, Message> {
        let close = self.close();
        let mut field = search_field(&self.localizations, &self.value)
            .id(FIELD)
            .width(if fill {
                Length::Fill
            } else {
                Length::Fixed(self.width)
            })
            .on_escape(close);

        if let Some(on_input) = self.on_input {
            field = field.on_input(move |text| on_input(text));
        }
        if let Some(message) = self.on_submit {
            field = field.on_submit(message);
        }
        if let Some(placeholder) = self.placeholder {
            field = field.placeholder(placeholder);
        }

        field.into()
    }
}

/// Moves the focus to the field of the search in `content` when it opens,
/// and to its button when it closes while either has the focus.
pub(super) fn follow_focus<'a, Message: 'a>(
    content: Element<'a, Message>,
    active: bool,
) -> Element<'a, Message> {
    Element::new(FollowFocus { content, active })
}

struct FollowFocus<'a, Message> {
    content: Element<'a, Message>,
    active: bool,
}

/// The tree state of a [`FollowFocus`].
#[derive(Default)]
struct State {
    active: bool,
    /// Whether the field or the button had the focus after the last event.
    focused: bool,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for FollowFocus<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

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
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let state = tree.state.downcast_mut::<State>();

        if state.active != self.active {
            state.active = self.active;

            if self.active || state.focused {
                let target = if self.active { FIELD } else { BUTTON };
                crate::focus::run(
                    &mut self.content,
                    &mut tree.children[0],
                    Layout::new(&node),
                    renderer,
                    focus::<()>(target.clone()),
                );
                crate::focus::claim(target);
            }
        }

        node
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

        let focused = crate::focus::run(
            &mut self.content,
            &mut tree.children[0],
            layout,
            renderer,
            find_focused(),
        );
        tree.state.downcast_mut::<State>().focused =
            focused.is_some_and(|id| id == FIELD || id == BUTTON);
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
