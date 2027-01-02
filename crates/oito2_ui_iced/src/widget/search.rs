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

//! Search fields: a [text field](super::text_field) with a search icon and
//! a clear button, and the search title field of header bars, which
//! switches between a title and a search field.
//!
//! A search field shows the localized "Search" hint and, while it has text,
//! a clear button with the localized "Clear text" tooltip. Escape clears
//! the text and keeps the focus in the field; Escape on an empty field
//! publishes the [`SearchField::on_escape`] message.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::search;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Query(String),
//!     Close,
//! }
//!
//! # fn view<'a>(query: &'a str) -> oito2_ui_iced::Element<'a, Message> {
//! search::search_field(&Localizations::en(), query)
//!     .on_input(Message::Query)
//!     .on_escape(Message::Close)
//!     .into()
//! # }
//! ```

#[cfg(feature = "svg")]
use std::borrow::Cow;
#[cfg(feature = "svg")]
use std::rc::Rc;

#[cfg(feature = "svg")]
use iced::advanced::widget::Id;
#[cfg(feature = "svg")]
use iced::keyboard::{self, key};
#[cfg(feature = "svg")]
use iced::widget::text::IntoFragment;
#[cfg(feature = "svg")]
use iced::widget::{Stack, container, text_input};
#[cfg(feature = "svg")]
use iced::{Event, Length, Padding};

#[cfg(feature = "svg")]
use super::field_box;
#[cfg(feature = "svg")]
use super::helpers::ReadingDirection;
#[cfg(feature = "svg")]
use super::host::{Effects, Host, Msg, Reconcile, Signal, Target};
#[cfg(feature = "svg")]
use super::touch_target::touch_target;
#[cfg(feature = "svg")]
use super::{button, text_field};
#[cfg(feature = "svg")]
use crate::appearance;
#[cfg(feature = "svg")]
use crate::icon::lucide;
#[cfg(feature = "svg")]
use crate::l10n::Localizations;
#[cfg(feature = "svg")]
use crate::{Element, density};

/// The width of a [`search_title_field`] in both of its states, unless set
/// with [`SearchTitleField::width`].
pub const TITLE_FIELD_WIDTH: f32 = 260.0;

/// A search field showing `value`, with the localized "Search" hint and
/// clear button tooltip of `localizations`. Without
/// [`SearchField::on_input`] it is disabled.
#[cfg(feature = "svg")]
pub fn search_field<'a, Message: Clone + 'a>(
    localizations: &Localizations,
    value: &str,
) -> SearchField<'a, Message> {
    SearchField {
        value: value.to_owned(),
        placeholder: Cow::Borrowed(localizations.search()),
        clear_label: localizations.clear_text(),
        label: None,
        error: None,
        on_blur: None,
        on_input: None,
        on_submit: None,
        on_clear: None,
        on_escape: None,
        id: None,
        width: Length::Fill,
    }
}

/// A search field. See [`search_field`].
#[cfg(feature = "svg")]
pub struct SearchField<'a, Message> {
    value: String,
    placeholder: Cow<'a, str>,
    clear_label: &'static str,
    label: Option<Cow<'a, str>>,
    error: Option<Cow<'a, str>>,
    on_blur: Option<Message>,
    on_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    on_submit: Option<Message>,
    on_clear: Option<Message>,
    on_escape: Option<Message>,
    id: Option<Id>,
    width: Length,
}

#[cfg(feature = "svg")]
impl<'a, Message: Clone + 'a> SearchField<'a, Message> {
    /// Sets the message produced from the new text on every edit, on the
    /// clear button and on Escape; without it the field is disabled.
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

    /// Sets the message published after the clear button or Escape empties
    /// the field.
    #[must_use]
    pub fn on_clear(mut self, message: Message) -> Self {
        self.on_clear = Some(message);
        self
    }

    /// Sets the message published when Escape is pressed on an empty field.
    #[must_use]
    pub fn on_escape(mut self, message: Message) -> Self {
        self.on_escape = Some(message);
        self
    }

    /// Replaces the localized "Search" hint.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl IntoFragment<'a>) -> Self {
        self.placeholder = placeholder.into_fragment();
        self
    }

    /// Shows `label` above the field.
    #[must_use]
    pub fn label(mut self, label: impl IntoFragment<'a>) -> Self {
        self.label = Some(label.into_fragment());
        self
    }

    /// Shows `error` below the field and outlines it in the error tone.
    /// `None` clears it.
    #[must_use]
    pub fn error(mut self, error: Option<impl IntoFragment<'a>>) -> Self {
        self.error = error.map(IntoFragment::into_fragment);
        self
    }

    /// Sets the message published when the focus leaves the field.
    #[must_use]
    pub fn on_blur(mut self, message: Message) -> Self {
        self.on_blur = Some(message);
        self
    }

    /// Sets the widget [`Id`] of the input.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the width (the available width by default).
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

/// The own events of the search fields.
#[cfg(feature = "svg")]
#[derive(Debug, Clone)]
enum Search {
    /// The clear button was pressed.
    Clear,
    /// The toggle of the title field was pressed.
    Toggle,
}

/// Publishes the empty text and the clear message.
#[cfg(feature = "svg")]
fn clear<'a, Message: Clone>(
    on_input: Option<&Rc<dyn Fn(String) -> Message + 'a>>,
    on_clear: Option<&Message>,
    effects: &mut Effects<Message>,
) {
    if let Some(on_input) = on_input {
        effects.publish(on_input(String::new()));
    }

    if let Some(message) = on_clear {
        effects.publish(message.clone());
    }
}

/// Returns whether `event` is a press of Escape.
#[cfg(feature = "svg")]
fn is_escape(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key::Named::Escape),
            ..
        })
    )
}

/// The clear button of a search field, publishing the own clear event.
#[cfg(feature = "svg")]
fn clear_button<'a, Message: Clone + 'a>(label: &'static str) -> Element<'a, Msg<Message, Search>> {
    button::icon_button(lucide::X)
        .tooltip(label)
        .on_press(Msg::Own(Search::Clear))
        .into()
}

#[cfg(feature = "svg")]
impl<'a, Message: Clone + 'a> From<SearchField<'a, Message>> for Element<'a, Message> {
    fn from(field: SearchField<'a, Message>) -> Self {
        let has_text = !field.value.is_empty();

        let mut input = text_field::text_field(&field.placeholder, &field.value)
            .leading(lucide::SEARCH)
            .error(field.error)
            .width(field.width);

        if let Some(label) = field.label {
            input = input.label(label);
        }

        if let Some(message) = field.on_blur {
            input = input.on_blur(Msg::App(message));
        }

        if let Some(on_input) = &field.on_input {
            let on_input = Rc::clone(on_input);
            input = input.on_input(move |text| Msg::App(on_input(text)));

            if has_text {
                input = input.trailing(clear_button(field.clear_label));
            }
        }

        if let Some(message) = field.on_submit {
            input = input.on_submit(Msg::App(message));
        }

        if let Some(id) = field.id {
            input = input.id(id);
        }

        let on_input = field.on_input;
        let on_clear = field.on_clear;
        let on_escape = field.on_escape;

        Host::fixed(
            input.into(),
            move |_: &mut (), signal: Signal<'_, Search>, effects: &mut Effects<Message>| {
                match signal {
                    Signal::Own(Search::Clear) => {
                        clear(on_input.as_ref(), on_clear.as_ref(), effects);
                    }
                    Signal::Before(event, context)
                        if context.input_focused
                            && is_escape(event)
                            && !has_text
                            && on_escape.is_none() =>
                    {
                        effects.skip_content();
                    }
                    Signal::After(event, context)
                        if context.input_focused
                            && is_escape(event)
                            && (has_text || on_escape.is_some()) =>
                    {
                        effects.capture();

                        if has_text {
                            clear(on_input.as_ref(), on_clear.as_ref(), effects);
                            effects.focus(Target::Input);
                        } else if let Some(message) = &on_escape {
                            effects.publish(message.clone());
                        }
                    }
                    _ => {}
                }
            },
        )
        .into()
    }
}

/// A title bar element that switches between `title` and a search field
/// showing `value`, with a toggle button at its start, as in GNOME apps.
///
/// The element is as wide as [`TITLE_FIELD_WIDTH`] and as tall as a field
/// in both states. While the search is closed, the title follows the
/// button; while it is open, the search field fills the box and the button
/// serves as its search icon. The toggle publishes
/// `on_active_change(!active)`; Escape on an empty field publishes
/// `on_active_change(false)`. Opening focuses the field; closing from the
/// toggle or with Escape returns the focus to the toggle.
#[cfg(feature = "svg")]
pub fn search_title_field<'a, Message: Clone + 'a>(
    localizations: &Localizations,
    title: impl Into<Element<'a, Message>>,
    value: &str,
    active: bool,
    on_active_change: impl Fn(bool) -> Message + 'a,
) -> SearchTitleField<'a, Message> {
    SearchTitleField {
        title: title.into(),
        value: value.to_owned(),
        active,
        on_active_change: Rc::new(on_active_change),
        placeholder: Cow::Borrowed(localizations.search()),
        toggle_label: Cow::Borrowed(localizations.search()),
        clear_label: localizations.clear_text(),
        on_input: None,
        on_submit: None,
        id: None,
        width: TITLE_FIELD_WIDTH,
    }
}

/// A search title field. See [`search_title_field`].
#[cfg(feature = "svg")]
pub struct SearchTitleField<'a, Message> {
    title: Element<'a, Message>,
    value: String,
    active: bool,
    on_active_change: Rc<dyn Fn(bool) -> Message + 'a>,
    placeholder: Cow<'a, str>,
    toggle_label: Cow<'a, str>,
    clear_label: &'static str,
    on_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    on_submit: Option<Message>,
    id: Option<Id>,
    width: f32,
}

#[cfg(feature = "svg")]
impl<'a, Message: Clone + 'a> SearchTitleField<'a, Message> {
    /// Sets the message produced from the new search text on every edit,
    /// on the clear button and on Escape.
    #[must_use]
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Rc::new(on_input));
        self
    }

    /// Sets the message published on Enter in the search field.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// Replaces the localized "Search" hint of the field.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl IntoFragment<'a>) -> Self {
        self.placeholder = placeholder.into_fragment();
        self
    }

    /// Replaces the localized "Search" tooltip of the toggle.
    #[must_use]
    pub fn toggle_label(mut self, label: impl IntoFragment<'a>) -> Self {
        self.toggle_label = label.into_fragment();
        self
    }

    /// Sets the widget [`Id`] of the search input.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the width of the element, in both states.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

/// The state of a search title field: the last state it showed and whether
/// it asked to close.
#[cfg(feature = "svg")]
#[derive(Debug, Default)]
struct TitleState {
    shown: Option<bool>,
    closing: bool,
}

#[cfg(feature = "svg")]
impl<'a, Message: Clone + 'a> From<SearchTitleField<'a, Message>> for Element<'a, Message> {
    fn from(field: SearchTitleField<'a, Message>) -> Self {
        let height = density::control_height();
        let slot = density::slot_length();
        let active = field.active;
        let has_text = !field.value.is_empty();

        let base: Element<'a, Msg<Message, Search>> = if active {
            let mut input = text_input(&field.placeholder, &field.value);

            if let Some(on_input) = &field.on_input {
                let on_input = Rc::clone(on_input);
                input = input.on_input(move |text| Msg::App(on_input(text)));
            }

            if field.on_input.is_some()
                && let Some(message) = field.on_submit
            {
                input = input.on_submit(Msg::App(message));
            }

            if let Some(id) = field.id {
                input = input.id(id);
            }

            let trailing = if has_text && field.on_input.is_some() {
                vec![clear_button(field.clear_label)]
            } else {
                Vec::new()
            };

            field_box::control(input, slot, trailing, false, ReadingDirection::LeftToRight)
        } else {
            container(field.title.map(Msg::App))
                .padding(Padding {
                    left: slot + appearance::spacing().sm,
                    ..Padding::ZERO
                })
                .center_y(Length::Fill)
                .width(Length::Fill)
                .into()
        };

        let toggle = button::icon_button(lucide::SEARCH)
            .selected(active)
            .tooltip(field.toggle_label)
            .on_press(Msg::Own(Search::Toggle));

        let content = touch_target(
            container(Stack::new().push(base).push(toggle).width(Length::Fill))
                .width(Length::Fixed(field.width))
                .height(Length::Fixed(height)),
        )
        .into();

        let on_input = field.on_input;
        let on_active_change = Rc::clone(&field.on_active_change);

        Host::fixed(
            content,
            move |state: &mut TitleState,
                  signal: Signal<'_, Search>,
                  effects: &mut Effects<Message>| {
                match signal {
                    Signal::Own(Search::Toggle) => {
                        if active {
                            state.closing = true;
                        }

                        effects.publish(on_active_change(!active));
                    }
                    Signal::Own(Search::Clear) => {
                        clear(on_input.as_ref(), None, effects);
                    }
                    Signal::After(event, context)
                        if active && context.input_focused && is_escape(event) =>
                    {
                        effects.capture();

                        if has_text {
                            clear(on_input.as_ref(), None, effects);
                            effects.focus(Target::Input);
                        } else {
                            state.closing = true;
                            effects.publish(on_active_change(false));
                        }
                    }
                    _ => {}
                }
            },
        )
        .reconcile(move |state: &mut TitleState, _| {
            let previous = state.shown.replace(active);

            let focus = match previous {
                Some(shown) if shown == active => None,
                _ if active => Some(Target::Input),
                Some(_) if std::mem::take(&mut state.closing) => Some(Target::Button),
                _ => None,
            };

            Reconcile {
                rebuild: false,
                focus,
            }
        })
        .into()
    }
}
