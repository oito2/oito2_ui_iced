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

//! Forms: the state of a group of fields, which decides when each error
//! shows, and the summary of the errors left.
//!
//! The values of a form are a type of the application that implements
//! [`Form`]: it lists the fields in reading order and validates each one.
//! [`FormState`] keeps the values, the clean values they are compared with
//! and which fields were left:
//!
//! - a field shows no error before the focus leaves it or the form is
//!   submitted; from then on the error follows the value;
//! - [`FormState::submit`] returns the values when every field is valid.
//!   Otherwise every invalid field shows its error and the first one takes
//!   the focus and scrolls into view;
//! - after that every field shows its error at once, until
//!   [`FormState::reset`];
//! - the form is [dirty](FormState::is_dirty) while some value differs from
//!   the clean one.
//!
//! [`error_summary`] lists the errors after a failed submission, each with
//! a link to its field. Iced has no way to announce the number of errors to
//! assistive technologies.
//!
//! ```no_run
//! use iced::Task;
//! use iced::widget::Column;
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::form::{self, Form, FormState};
//! use oito2_ui_iced::widget::{button, text_field::text_field};
//!
//! #[derive(Debug, Clone, Default, PartialEq)]
//! struct Account {
//!     name: String,
//! }
//!
//! #[derive(Debug, Clone, Copy, PartialEq)]
//! enum Field {
//!     Name,
//! }
//!
//! impl Form for Account {
//!     type Field = Field;
//!
//!     fn fields(&self) -> Vec<Field> {
//!         vec![Field::Name]
//!     }
//!
//!     fn label(&self, _: Field, _: &Localizations) -> Option<String> {
//!         Some("Name".to_owned())
//!     }
//!
//!     fn validate(&self, _: Field, strings: &Localizations) -> Option<String> {
//!         form::required(!self.name.trim().is_empty(), strings)
//!     }
//! }
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Name(String),
//!     Left(Field),
//!     GoTo(Field),
//!     Save,
//! }
//!
//! fn update(form: &mut FormState<Account>, message: Message) -> Task<Message> {
//!     match message {
//!         Message::Name(name) => form.edit(|account| account.name = name),
//!         Message::Left(field) => form.blur(field),
//!         Message::GoTo(field) => return form.go_to(field),
//!         Message::Save => match form.submit(&Localizations::en()) {
//!             Ok(_account) => form.mark_clean(),
//!             Err(go_to_first) => return go_to_first,
//!         },
//!     }
//!
//!     Task::none()
//! }
//!
//! fn view(form: &FormState<Account>) -> oito2_ui_iced::Element<'_, Message> {
//!     let strings = Localizations::en();
//!
//!     Column::new()
//!         .push(form::error_summary(form, &strings, Message::GoTo))
//!         .push(
//!             text_field("", &form.values().name)
//!                 .id(form.id(Field::Name))
//!                 .label("Name")
//!                 .error(form.error(Field::Name, &strings))
//!                 .on_input(Message::Name)
//!                 .on_blur(Message::Left(Field::Name)),
//!         )
//!         .push(button::filled("Save").on_press(Message::Save))
//!         .into()
//! }
//! ```

use std::fmt::Debug;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::advanced::widget::operation::scrollable::AbsoluteOffset;
use iced::advanced::widget::operation::{Focusable, Operation, Outcome, Scrollable};
use iced::advanced::widget::{Id, operate};
use iced::widget::text::{LineHeight, Span};
use iced::widget::{Column, rich_text};
use iced::{Point, Rectangle, Task, Vector};

use super::alert::{self, alert};
use super::button;
use super::info::InfoType;
use crate::l10n::Localizations;
use crate::tokens::typography;
use crate::{Element, appearance};

/// The values of a form.
pub trait Form {
    /// The name of a field.
    type Field: Copy + PartialEq + Debug;

    /// The fields, in reading order. A field left out, such as one that is
    /// hidden, is not validated.
    fn fields(&self) -> Vec<Self::Field>;

    /// The label of `field` in the error summary; without one the summary
    /// shows the error alone.
    fn label(&self, field: Self::Field, localizations: &Localizations) -> Option<String> {
        let _ = (field, localizations);
        None
    }

    /// The error of `field`, or `None` while it is valid.
    fn validate(&self, field: Self::Field, localizations: &Localizations) -> Option<String>;
}

/// The localized "This field is required" error of a field that is not
/// `filled`.
#[must_use]
pub fn required(filled: bool, localizations: &Localizations) -> Option<String> {
    (!filled).then(|| localizations.field_required().to_owned())
}

/// The error of a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormError<K> {
    /// The field.
    pub field: K,
    /// The label of the field.
    pub label: Option<String>,
    /// The error message.
    pub message: String,
}

impl<K> FormError<K> {
    /// The label and the message in one localized text, or the message
    /// alone without a label.
    #[must_use]
    pub fn text(&self, localizations: &Localizations) -> String {
        match &self.label {
            Some(label) => localizations.labelled_error(label, &self.message),
            None => self.message.clone(),
        }
    }
}

/// The state of a form, kept in the application. See the
/// [module documentation](self).
#[derive(Debug, Clone)]
pub struct FormState<F: Form> {
    values: F,
    clean: F,
    /// The fields the focus left.
    left: Vec<F::Field>,
    /// The errors of texts that do not parse.
    input_errors: Vec<(F::Field, String)>,
    shows_errors: bool,
    revision: u64,
    /// The number that tells the ids of this form from those of others.
    serial: u64,
}

impl<F: Form + Clone + PartialEq> FormState<F> {
    /// A form with `values`, which are also the clean values.
    #[must_use]
    pub fn new(values: F) -> Self {
        static SERIAL: AtomicU64 = AtomicU64::new(0);

        Self {
            clean: values.clone(),
            values,
            left: Vec::new(),
            input_errors: Vec::new(),
            shows_errors: false,
            revision: 0,
            serial: SERIAL.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// The current values.
    #[must_use]
    pub fn values(&self) -> &F {
        &self.values
    }

    /// Changes the values.
    pub fn edit(&mut self, edit: impl FnOnce(&mut F)) {
        edit(&mut self.values);
    }

    /// The widget [`Id`] of `field`, which its widget must have so that the
    /// form can focus it.
    #[must_use]
    pub fn id(&self, field: F::Field) -> Id {
        Id::from(format!("oito2-form-{}-{field:?}", self.serial))
    }

    /// Records that the focus left `field`, which shows its error from now
    /// on.
    pub fn blur(&mut self, field: F::Field) {
        if !self.left.contains(&field) {
            self.left.push(field);
        }
    }

    /// Sets the error of the text of `field`, for a text that makes no
    /// value, such as half a date, or clears it with `None`. It comes before
    /// the error of [`Form::validate`], and makes the form dirty.
    pub fn set_input_error(&mut self, field: F::Field, error: Option<String>) {
        self.input_errors.retain(|(other, _)| *other != field);

        if let Some(error) = error {
            self.input_errors.push((field, error));
        }
    }

    /// The error `field` has now, whether it shows or not.
    fn current_error(&self, field: F::Field, localizations: &Localizations) -> Option<String> {
        self.input_errors
            .iter()
            .find(|(other, _)| *other == field)
            .map(|(_, error)| error.clone())
            .or_else(|| self.values.validate(field, localizations))
    }

    /// The error to show under `field`: none before the focus leaves it or
    /// the form is submitted.
    #[must_use]
    pub fn error(&self, field: F::Field, localizations: &Localizations) -> Option<String> {
        (self.shows_errors || self.left.contains(&field))
            .then(|| self.current_error(field, localizations))
            .flatten()
    }

    /// The errors of every field, in reading order, whether they show or
    /// not.
    #[must_use]
    pub fn errors(&self, localizations: &Localizations) -> Vec<FormError<F::Field>> {
        self.values
            .fields()
            .into_iter()
            .filter_map(|field| {
                Some(FormError {
                    field,
                    message: self.current_error(field, localizations)?,
                    label: self.values.label(field, localizations),
                })
            })
            .collect()
    }

    /// Whether every field shows its error, since a submission with errors.
    #[must_use]
    pub fn shows_errors(&self) -> bool {
        self.shows_errors
    }

    /// Validates every field and returns the values when all are valid.
    ///
    /// # Errors
    ///
    /// With an invalid field, returns the task that focuses the first one
    /// and scrolls it into view; every field shows its error until
    /// [`FormState::reset`].
    pub fn submit<T: Send + 'static>(
        &mut self,
        localizations: &Localizations,
    ) -> Result<F, Task<T>> {
        match self.errors(localizations).first() {
            None => {
                for field in self.values.fields() {
                    self.blur(field);
                }

                Ok(self.values.clone())
            }
            Some(first) => {
                self.shows_errors = true;
                Err(self.go_to(first.field))
            }
        }
    }

    /// The task that focuses `field` and scrolls it into view.
    pub fn go_to<T: Send + 'static>(&self, field: F::Field) -> Task<T> {
        operate(go_to_operation(self.id(field)))
    }

    /// Takes the current values as the clean ones, such as after they are
    /// saved.
    pub fn mark_clean(&mut self) {
        self.clean = self.values.clone();
    }

    /// Puts back the clean values and hides the errors.
    pub fn reset(&mut self) {
        self.values = self.clean.clone();
        self.left.clear();
        self.input_errors.clear();
        self.shows_errors = false;
        self.revision += 1;
    }

    /// Whether some value differs from the clean one, or a text makes no
    /// value.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        !self.input_errors.is_empty() || self.values != self.clean
    }

    /// A number that changes on each [`FormState::reset`]. The date and
    /// time entries take it, to drop a text that makes no value.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }
}

/// The errors left in `form` after a submission with errors, in a danger
/// alert titled "Fix N errors to continue" with a link per error, or `None`
/// without any. A link publishes the message of `on_go_to` with its field,
/// for [`FormState::go_to`].
pub fn error_summary<'a, F, Message>(
    form: &FormState<F>,
    localizations: &Localizations,
    on_go_to: impl Fn(F::Field) -> Message,
) -> Option<Element<'a, Message>>
where
    F: Form + Clone + PartialEq,
    Message: Clone + 'a,
{
    let errors = form
        .shows_errors
        .then(|| form.errors(localizations))
        .filter(|errors| !errors.is_empty())?;
    let count = i64::try_from(errors.len()).unwrap_or(i64::MAX);
    let links = errors.iter().map(|error| {
        link(error.text(localizations))
            .on_press(on_go_to(error.field))
            .into()
    });

    Some(
        alert(InfoType::Danger)
            .title(localizations.form_error_summary(count))
            .content(alert::align_text_buttons(Column::with_children(links)))
            .into(),
    )
}

/// A text button with the underlined `text` in the danger color.
fn link<'a, Message: Clone + 'a>(text: String) -> button::Button<'a, Message> {
    let style = typography::BODY_MEDIUM;
    let label =
        rich_text::<(), Message, crate::Theme, iced::Renderer>([Span::new(text).underline(true)])
            .size(style.scaled_size())
            .line_height(LineHeight::Absolute(style.scaled_line_height().into()))
            .font(crate::font::inter(style.weight));

    button::button(label)
        .class(alert::action_class(InfoType::Danger))
        .padding([0.0, appearance::spacing().md])
}

/// The operation behind [`FormState::go_to`]: it focuses the widget with the
/// id `target`, takes the focus from the others, and scrolls every
/// scrollable around it so it is in the middle, as far as the contents
/// allow. Without such a widget it does nothing.
pub fn go_to_operation<T: 'static>(target: Id) -> impl Operation<T> {
    Find {
        target,
        count: 0,
        entered: None,
        around: Vec::new(),
        found: None,
    }
}

/// A scrollable met by [`Find`].
#[derive(Debug, Clone, Copy)]
struct Scroll {
    /// Its position among the scrollables, in the order they are met.
    index: usize,
    bounds: Rectangle,
    content: Rectangle,
}

/// Finds the target and the scrollables around it.
struct Find {
    target: Id,
    /// How many scrollables were met.
    count: usize,
    /// The scrollable whose content is visited next.
    entered: Option<Scroll>,
    /// The scrollables around the current widget, from the outermost.
    around: Vec<Scroll>,
    found: Option<(Rectangle, Vec<Scroll>)>,
}

impl<T: 'static> Operation<T> for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        if self.found.is_some() {
            return;
        }

        let entered = self.entered.take();
        self.around.extend(entered);
        operate(self);

        if entered.is_some() {
            self.around.pop();
        }
    }

    fn container(&mut self, _id: Option<&Id>, _bounds: Rectangle) {
        self.entered = None;
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.entered = Some(Scroll {
            index: self.count,
            bounds,
            content,
        });
        self.count += 1;
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, _state: &mut dyn Focusable) {
        self.entered = None;

        if self.found.is_none() && id == Some(&self.target) {
            self.found = Some((bounds, self.around.clone()));
        }
    }

    fn finish(&self) -> Outcome<T> {
        let Some((bounds, around)) = &self.found else {
            return Outcome::None;
        };
        let mut center = bounds.center();
        let mut offsets = Vec::with_capacity(around.len());

        for scroll in around.iter().rev() {
            let offset = Vector::new(
                middle(
                    center.x - scroll.content.x,
                    scroll.bounds.width,
                    scroll.content.width,
                ),
                middle(
                    center.y - scroll.content.y,
                    scroll.bounds.height,
                    scroll.content.height,
                ),
            );

            center = Point::new(center.x - offset.x, center.y - offset.y);
            offsets.push((scroll.index, offset));
        }

        Outcome::Chain(Box::new(Go {
            target: self.target.clone(),
            count: 0,
            offsets,
        }))
    }
}

/// The offset that puts `position` in the middle of a `viewport`, as far as
/// the `content` allows.
fn middle(position: f32, viewport: f32, content: f32) -> f32 {
    (position - viewport / 2.0).clamp(0.0, (content - viewport).max(0.0))
}

/// Focuses the target and scrolls the scrollables to their offsets.
struct Go {
    target: Id,
    /// How many scrollables were met.
    count: usize,
    offsets: Vec<(usize, Vector)>,
}

impl<T> Operation<T> for Go {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if let Some((_, offset)) = self.offsets.iter().find(|(index, _)| *index == self.count) {
            state.scroll_to(AbsoluteOffset {
                x: Some(offset.x),
                y: Some(offset.y),
            });
        }

        self.count += 1;
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if id == Some(&self.target) {
            state.focus();
        } else {
            state.unfocus();
        }
    }
}
