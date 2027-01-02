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

//! The Form page: a form that validates its fields and lists the errors.

use iced::widget::{Column, container, row};
use iced::{Element, Length, Task};

use oito2_ui_iced::Theme;
use oito2_ui_iced::date::Date;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::tokens::spacing;
use oito2_ui_iced::widget::button;
use oito2_ui_iced::widget::entries::date_entry;
use oito2_ui_iced::widget::form::{self, Form, FormState};
use oito2_ui_iced::widget::tags_field::tags_field;
use oito2_ui_iced::widget::text_field::text_field;

use crate::catalog::Shell;
use crate::doc::{self, Context};

/// The text of this file, for the source of the examples.
const SOURCE: &str = include_str!("form.rs");

// #region values
/// The values of the form.
#[derive(Debug, Clone, Default, PartialEq)]
struct Trip {
    name: String,
    leaves: Option<Date>,
    people: Vec<String>,
}

/// The fields of the form.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Field {
    /// The name of the trip.
    Name,
    /// The day it leaves.
    Leaves,
    /// Who goes.
    People,
}

impl Form for Trip {
    type Field = Field;

    fn fields(&self) -> Vec<Field> {
        vec![Field::Name, Field::Leaves, Field::People]
    }

    fn label(&self, field: Field, _: &Localizations) -> Option<String> {
        let label = match field {
            Field::Name => "Name",
            Field::Leaves => "Leaves on",
            Field::People => "People",
        };

        Some(label.to_owned())
    }

    fn validate(&self, field: Field, strings: &Localizations) -> Option<String> {
        match field {
            Field::Name => form::required(!self.name.trim().is_empty(), strings),
            Field::Leaves => form::required(self.leaves.is_some(), strings),
            Field::People => (self.people.len() < 2).then(|| "Add two people or more".to_owned()),
        }
    }
}
// #endregion

/// The state of the page.
#[derive(Debug)]
pub struct State {
    form: FormState<Trip>,
    saved: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            form: FormState::new(Trip::default()),
            saved: 0,
        }
    }
}

/// A message of the page.
#[derive(Debug, Clone)]
pub enum Message {
    /// The name changed.
    Name(String),
    /// The date changed.
    Leaves(Option<Date>),
    /// The text of the date stopped or started to make a date.
    LeavesError(Option<String>),
    /// The people changed.
    People(Vec<String>),
    /// The focus left a field.
    Left(Field),
    /// A link of the error summary was chosen.
    GoTo(Field),
    /// The form was submitted.
    Save(Localizations),
    /// The form goes back to the saved values.
    Reset,
}

/// Applies a message.
pub fn update(state: &mut State, message: Message, _shell: &mut Shell) -> Task<Message> {
    let form = &mut state.form;

    match message {
        // #region update
        Message::Name(name) => form.edit(|trip| trip.name = name),
        Message::Leaves(date) => form.edit(|trip| trip.leaves = date),
        Message::LeavesError(error) => form.set_input_error(Field::Leaves, error),
        Message::People(people) => form.edit(|trip| trip.people = people),
        Message::Left(field) => form.blur(field),
        Message::GoTo(field) => return form.go_to(field),
        Message::Save(strings) => match form.submit(&strings) {
            Ok(_trip) => {
                state.saved += 1;
                form.mark_clean();
            }
            Err(go_to_first) => return go_to_first,
        },
        Message::Reset => form.reset(),
        // #endregion
    }

    Task::none()
}

/// The page.
pub fn view<'a>(state: &'a State, ctx: &Context) -> Element<'a, Message, Theme> {
    let strings = ctx.l10n;
    let form = &state.form;

    // #region view
    let fields = Column::new()
        .push(form::error_summary(form, &strings, Message::GoTo))
        .push(
            text_field("", &form.values().name)
                .id(form.id(Field::Name))
                .label("Name")
                .error(form.error(Field::Name, &strings))
                .on_input(Message::Name)
                .on_blur(Message::Left(Field::Name)),
        )
        .push(
            date_entry(super::today(), form.values().leaves)
                .id(form.id(Field::Leaves))
                .label("Leaves on")
                .localizations(&strings)
                .error(form.error(Field::Leaves, &strings))
                .revision(form.revision())
                .on_change(Message::Leaves)
                .on_error_change(Message::LeavesError)
                .on_blur(Message::Left(Field::Leaves)),
        )
        .push(
            tags_field(&form.values().people)
                .id(form.id(Field::People))
                .label("People")
                .error(form.error(Field::People, &strings))
                .on_change(Message::People)
                .on_blur(Message::Left(Field::People)),
        )
        .push(
            row![
                button::filled("Save").on_press(Message::Save(strings)),
                button::text("Reset").on_press_maybe(
                    (form.is_dirty() || form.shows_errors()).then_some(Message::Reset)
                ),
            ]
            .spacing(spacing::SM),
        )
        .spacing(spacing::LG);
    // #endregion

    let status = match (form.is_dirty(), state.saved) {
        (true, _) => "There are unsaved changes.".to_owned(),
        (false, 0) => "Nothing was saved yet.".to_owned(),
        (false, count) => format!("Saved {count} times."),
    };

    let preview = doc::example(
        ctx,
        SOURCE,
        &["values", "update", "view"],
        container(fields.push(doc::caption(status))).width(Length::Fixed(400.0)),
    );

    doc::page(
        "Form",
        "Groups fields, validates them and reports the errors.",
        [
            preview,
            doc::heading("Usage"),
            doc::prose(
                "Implement `Form` for the values: the fields in reading order, their labels and \
                 the error of each one. Keep a `FormState` in the state of the application and \
                 give each field its `id`, its `error` and an `on_blur`.",
            ),
            doc::code(
                ctx,
                "use oito2_ui_iced::widget::form::{self, Form, FormState};",
            ),
            doc::heading("When an error shows"),
            doc::prose(
                "A field shows its error after the focus leaves it, and then the error follows \
                 the value. `submit` returns the values, or shows every error and returns the \
                 task that focuses the first invalid field and scrolls it into view. `reset` \
                 puts back the values of the last `mark_clean` and hides the errors.",
            ),
            doc::heading("Error summary"),
            doc::prose(
                "`error_summary` lists the errors left after a submission with errors, each with \
                 a link that publishes its field for `go_to`. It is `None` without errors. Leave \
                 it out of a form whose fields all fit in the window.",
            ),
            doc::heading("Text that makes no value"),
            doc::prose(
                "The date and time entries publish no value for half a date. Pass their \
                 `on_error_change` to `set_input_error`, so the form does not submit, and \
                 `revision`, so a reset drops the text.",
            ),
            doc::api(
                ctx,
                &[
                    "oito2_ui_iced::widget::form::Form",
                    "oito2_ui_iced::widget::form::FormState",
                    "oito2_ui_iced::widget::form::FormError",
                    "oito2_ui_iced::widget::form::error_summary",
                    "oito2_ui_iced::widget::form::required",
                    "oito2_ui_iced::widget::form::go_to_operation",
                ],
            ),
        ],
    )
}
