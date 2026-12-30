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

//! A field that records a keyboard shortcut, as in keyboard settings.
//!
//! A click on the field, or Enter or Space while it has the focus, starts
//! recording: the next key, with the modifiers held, becomes the shortcut.
//! Escape cancels, and Backspace or Delete without modifiers clears the
//! shortcut. Leaving the field also cancels. The keys pressed while
//! recording reach nothing else.
//!
//! A chord with Command on Apple systems, or with Control elsewhere, is
//! recorded with the primary modifier, so it reads naturally on every
//! system.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::shortcuts::Shortcut;
//! use oito2_ui_iced::widget::shortcut_recorder::shortcut_recorder;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Search(Option<Shortcut>),
//! }
//!
//! # fn view<'a>(search: Option<&Shortcut>) -> oito2_ui_iced::Element<'a, Message> {
//! shortcut_recorder(&Localizations::en(), search)
//!     .on_change(Message::Search)
//!     .into()
//! # }
//! ```

/// The smallest width of the recorder, without its clear button, in logical
/// pixels.
pub const MIN_WIDTH: f32 = 140.0;

#[cfg(feature = "svg")]
pub use self::recorder::{ShortcutRecorder, shortcut_recorder};

#[cfg(feature = "svg")]
mod recorder {
    use std::rc::Rc;

    use iced::advanced::layout;
    use iced::advanced::widget::Id;
    use iced::keyboard::{self, Key, key};
    use iced::widget::Row;
    use iced::{Alignment, Background, Border, Event, Length, Padding, Point, Size};

    use super::MIN_WIDTH;
    use crate::icon::lucide;
    use crate::l10n::Localizations;
    use crate::shortcuts::{KeyChord, OperatingSystem, Shortcut, uses_command_key};
    use crate::theme::button::Class;
    use crate::theme::text::Class as TextClass;
    use crate::theme::{DISABLED_CONTENT_OPACITY, Theme};
    use crate::tokens::{size, typography};
    use crate::widget::arrange::arrange;
    use crate::widget::button::icon_button;
    use crate::widget::host::{Effects, Host, Msg, Signal, Target};
    use crate::widget::shortcut_label::shortcut_label;
    use crate::widget::{focusable, styled_text};
    use crate::{Element, appearance, density};

    type OnChange<'a, Message> = Rc<dyn Fn(Option<Shortcut>) -> Message + 'a>;

    /// A recorder showing `value`, or the localized "no shortcut" text of
    /// `localizations`. Without [`ShortcutRecorder::on_change`] it is
    /// disabled.
    pub fn shortcut_recorder<'a, Message>(
        localizations: &Localizations,
        value: Option<&Shortcut>,
    ) -> ShortcutRecorder<'a, Message> {
        ShortcutRecorder {
            localizations: *localizations,
            value: value.cloned(),
            on_change: None,
            id: None,
            os: OperatingSystem::current(),
        }
    }

    /// A field that records a shortcut. See [`shortcut_recorder`].
    pub struct ShortcutRecorder<'a, Message> {
        localizations: Localizations,
        value: Option<Shortcut>,
        on_change: Option<OnChange<'a, Message>>,
        id: Option<Id>,
        os: OperatingSystem,
    }

    impl<'a, Message> ShortcutRecorder<'a, Message> {
        /// Sets the message produced from the recorded shortcut, or from
        /// `None` when it is cleared; without it the recorder is disabled.
        #[must_use]
        pub fn on_change(self, on_change: impl Fn(Option<Shortcut>) -> Message + 'a) -> Self {
            self.on_change_maybe(Some(on_change))
        }

        /// Sets the change message, or disables the recorder with `None`.
        #[must_use]
        pub fn on_change_maybe(
            mut self,
            on_change: Option<impl Fn(Option<Shortcut>) -> Message + 'a>,
        ) -> Self {
            self.on_change = on_change.map(|on_change| Rc::new(on_change) as OnChange<'a, Message>);
            self
        }

        /// Sets the widget [`Id`] of the field, used to focus it and to
        /// find it in tests.
        #[must_use]
        pub fn id(mut self, id: impl Into<Id>) -> Self {
            self.id = Some(id.into());
            self
        }

        /// Sets the system whose keys are recorded and whose notation the
        /// shortcut uses (the current one by default).
        #[must_use]
        pub fn os(mut self, os: OperatingSystem) -> Self {
            self.os = os;
            self
        }
    }

    /// The own events of the recorder.
    #[derive(Debug, Clone, Copy)]
    enum Own {
        /// Starts recording.
        Start,
        /// Clears the shortcut.
        Clear,
    }

    /// The state of the recorder.
    #[derive(Debug, Default)]
    struct State {
        recording: bool,
        /// The key that ended the recording, while it may still be held.
        ended_by: Option<Key>,
    }

    /// What a key press does while recording.
    #[derive(Debug, PartialEq, Eq)]
    enum Press {
        /// Leaves the shortcut as it was.
        Cancel,
        /// Removes the shortcut.
        Clear,
        /// Records the shortcut.
        Record(Shortcut),
    }

    /// What the press of `chord` does while recording on `os`.
    fn press(chord: KeyChord, os: OperatingSystem) -> Press {
        let plain = !chord.has_command_modifier() && !chord.shift;

        match &chord.key {
            Key::Named(key::Named::Escape) if plain => Press::Cancel,
            Key::Named(key::Named::Backspace | key::Named::Delete) if plain => Press::Clear,
            _ => Press::Record(Shortcut::single(with_primary(chord, os))),
        }
    }

    /// Returns `chord` with the primary modifier in place of the key that
    /// stands for it on `os`.
    fn with_primary(mut chord: KeyChord, os: OperatingSystem) -> KeyChord {
        let held = if uses_command_key(os) {
            &mut chord.meta
        } else {
            &mut chord.control
        };

        if std::mem::take(held) {
            chord.primary = true;
        }

        chord
    }

    /// The look of the field: outlined, with the focus border in the
    /// text-safe primary tone while `recording`.
    fn field_style(theme: &Theme, recording: bool, enabled: bool) -> iced::widget::button::Style {
        let roles = theme.roles();
        let (color, width) = if recording {
            (roles.semantic.primary_text, size::FOCUS_BORDER_WIDTH)
        } else if enabled {
            (roles.outline, 1.0)
        } else {
            (roles.outline.scale_alpha(DISABLED_CONTENT_OPACITY), 1.0)
        };

        iced::widget::button::Style {
            background: Some(Background::Color(roles.surface_container_high)),
            text_color: roles.on_surface,
            border: Border::default()
                .color(color)
                .width(width)
                .rounded(appearance::shape().s),
            ..iced::widget::button::Style::default()
        }
    }

    /// Places `content` at the start of a box at least as wide as the
    /// recorder without its padding, centered in the height of the box.
    fn at_start<'a, Message: 'a>(content: Element<'a, Message>) -> Element<'a, Message> {
        let min_width = MIN_WIDTH - 2.0 * appearance::spacing().md;

        arrange(vec![content], Length::Shrink, move |slots, max| {
            let content = slots.layout(0, max);
            let content_size = content.size();
            let top = ((max.height - content_size.height) / 2.0).max(0.0);

            layout::Node::with_children(
                Size::new(content_size.width.max(min_width.min(max.width)), max.height),
                vec![content.move_to(Point::new(0.0, top))],
            )
        })
        .into()
    }

    impl<'a, Message: Clone + 'a> From<ShortcutRecorder<'a, Message>> for Element<'a, Message> {
        fn from(recorder: ShortcutRecorder<'a, Message>) -> Self {
            let ShortcutRecorder {
                localizations,
                value,
                on_change,
                id,
                os,
            } = recorder;
            let enabled = on_change.is_some();

            let view = move |state: &State| -> Element<'a, Msg<Message, Own>> {
                let recording = state.recording && enabled;
                let hint = |text: &'static str| {
                    styled_text(text, typography::BODY_MEDIUM).class(TextClass::Custom(Box::new(
                        move |theme: &Theme| {
                            let color = theme.roles().on_surface_variant;
                            let opacity = if enabled {
                                1.0
                            } else {
                                DISABLED_CONTENT_OPACITY
                            };

                            iced::widget::text::Style {
                                color: Some(color.scale_alpha(opacity)),
                            }
                        },
                    )))
                };
                let content: Element<'a, Msg<Message, Own>> = match &value {
                    _ if recording => hint(localizations.press_shortcut()).into(),
                    Some(value) => shortcut_label(value).os(os).enabled(enabled).into(),
                    None => hint(localizations.no_shortcut()).into(),
                };

                let native = iced::widget::Button::new(at_start(content))
                    .padding(Padding::from([0.0, appearance::spacing().md]))
                    .height(density::control_height())
                    .class(Class::Custom(Box::new(move |theme, _| {
                        field_style(theme, recording, enabled)
                    })))
                    .on_press_maybe(enabled.then_some(Msg::Own(Own::Start)));
                let mut field = focusable(native).enabled(enabled);

                if enabled {
                    field = field.on_activate(Msg::Own(Own::Start));
                }
                if let Some(id) = &id {
                    field = field.id(id.clone());
                }

                let mut row = Row::new()
                    .push(field)
                    .spacing(appearance::spacing().xs)
                    .align_y(Alignment::Center);

                if value.is_some() && enabled {
                    row = row.push(
                        icon_button(lucide::X)
                            .tooltip(localizations.clear_shortcut())
                            .on_press(Msg::Own(Own::Clear)),
                    );
                }

                row.into()
            };

            let handler = move |state: &mut State,
                                signal: Signal<'_, Own>,
                                effects: &mut Effects<Message>| {
                match signal {
                    Signal::Own(Own::Start) => {
                        state.recording = true;
                        effects.focus(Target::Button);
                        effects.rebuild();
                    }
                    Signal::Own(Own::Clear) => {
                        state.recording = false;
                        effects.focus(Target::Button);
                        effects.rebuild();

                        if let Some(on_change) = &on_change {
                            effects.publish(on_change(None));
                        }
                    }
                    Signal::Before(event, context) => {
                        if state.recording && !(context.other_focused && enabled) {
                            state.recording = false;
                            effects.rebuild();
                        }

                        let Event::Keyboard(
                            event @ keyboard::Event::KeyPressed { key, repeat, .. },
                        ) = event
                        else {
                            return;
                        };

                        if !*repeat {
                            state.ended_by = None;
                        }
                        if !state.recording && state.ended_by.as_ref() != Some(key) {
                            return;
                        }

                        effects.capture();
                        effects.skip_content();

                        if *repeat {
                            return;
                        }

                        let Some(chord) = KeyChord::from_keyboard_event(event) else {
                            return;
                        };

                        state.recording = false;
                        state.ended_by = Some(key.clone());
                        effects.rebuild();

                        let change = match press(chord, os) {
                            Press::Cancel => return,
                            Press::Clear => None,
                            Press::Record(shortcut) => Some(shortcut),
                        };

                        if let Some(on_change) = &on_change {
                            effects.publish(on_change(change));
                        }
                    }
                    _ => {}
                }
            };

            Element::new(Host::new(view, handler))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn named(named: key::Named) -> KeyChord {
            KeyChord::new(Key::Named(named))
        }

        #[test]
        fn plain_editing_keys_cancel_or_clear_and_others_are_recorded() {
            let os = OperatingSystem::Linux;

            assert_eq!(press(named(key::Named::Escape), os), Press::Cancel);
            assert_eq!(press(named(key::Named::Backspace), os), Press::Clear);
            assert_eq!(press(named(key::Named::Delete), os), Press::Clear);

            let shifted = named(key::Named::Delete).with_shift();
            assert_eq!(
                press(shifted.clone(), os),
                Press::Record(Shortcut::single(shifted))
            );
        }

        #[test]
        fn the_main_modifier_of_the_system_is_recorded_as_primary() {
            let chord = KeyChord::character("k").with_control().with_meta();

            assert_eq!(
                with_primary(chord.clone(), OperatingSystem::Linux),
                KeyChord::character("k").with_primary().with_meta()
            );
            assert_eq!(
                with_primary(chord, OperatingSystem::Macos),
                KeyChord::character("k").with_primary().with_control()
            );
        }
    }
}
