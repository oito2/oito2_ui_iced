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

//! Forms: when the errors show, the submission, the reset, the error
//! summary and the way to a field, with each kind of field.

use iced::Point;
use iced::keyboard::key::Named;
use iced::widget::{Column, container, scrollable, space};
use iced_test::selector::id;
use iced_test::simulator;
use oito2_ui_iced::collections::ListCollection;
use oito2_ui_iced::date::{Date, Time};
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::theme::Theme;
use oito2_ui_iced::widget::entries::{self, Part};
use oito2_ui_iced::widget::form::{self, Form, FormState, go_to_operation};
use oito2_ui_iced::widget::text_field::text_field;
use oito2_ui_iced::widget::{
    autocomplete, button, calendar, field_label, menu, number_entry, password, pin_entry, search,
    tags_field,
};
use oito2_ui_iced::{Element, focus};
use oito2_ui_iced_test_utils as support;

use crate::live::Live;

const SIZE: (f32, f32) = (420.0, 320.0);

fn strings() -> Localizations {
    Localizations::en()
}

fn today() -> Date {
    Date::new(2026, 6, 10).expect("date")
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Trip {
    name: String,
    leaves: Option<Date>,
    city: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Field {
    Name,
    Leaves,
    City,
}

impl Form for Trip {
    type Field = Field;

    fn fields(&self) -> Vec<Field> {
        vec![Field::Name, Field::Leaves, Field::City]
    }

    fn label(&self, field: Field, _: &Localizations) -> Option<String> {
        match field {
            Field::Name => Some("Name".to_owned()),
            Field::Leaves => Some("Leaves on".to_owned()),
            Field::City => None,
        }
    }

    fn validate(&self, field: Field, strings: &Localizations) -> Option<String> {
        match field {
            Field::Name => form::required(!self.name.is_empty(), strings),
            Field::Leaves => form::required(self.leaves.is_some(), strings),
            Field::City => (self.city.len() < 3).then(|| "Use 3 letters or more".to_owned()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Name(String),
    Leaves(Option<Date>),
    LeavesError(Option<String>),
    City(String),
    Left(Field),
    GoTo(Field),
    Submit,
    Reset,
}

#[derive(Debug)]
struct App {
    form: FormState<Trip>,
    saved: usize,
}

fn update(app: &mut App, message: &Message) {
    let form = &mut app.form;

    match message.clone() {
        Message::Name(name) => form.edit(|trip| trip.name = name),
        Message::Leaves(date) => form.edit(|trip| trip.leaves = date),
        Message::LeavesError(error) => form.set_input_error(Field::Leaves, error),
        Message::City(city) => form.edit(|trip| trip.city = city),
        Message::Left(field) => form.blur(field),
        Message::GoTo(_) => {}
        Message::Submit => {
            if form.submit::<Message>(&strings()).is_ok() {
                app.saved += 1;
                form.mark_clean();
            }
        }
        Message::Reset => form.reset(),
    }
}

fn view(app: &App) -> Element<'static, Message> {
    let form = &app.form;
    let strings = strings();

    let content = Column::new()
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
            entries::date_entry(today(), form.values().leaves)
                .id(form.id(Field::Leaves))
                .label("Leaves on")
                .error(form.error(Field::Leaves, &strings))
                .revision(form.revision())
                .on_change(Message::Leaves)
                .on_error_change(Message::LeavesError)
                .on_blur(Message::Left(Field::Leaves)),
        )
        .push(
            text_field("", &form.values().city)
                .id(form.id(Field::City))
                .label("City")
                .error(form.error(Field::City, &strings))
                .on_input(Message::City)
                .on_blur(Message::Left(Field::City)),
        )
        .push(button::filled("Save").id("save").on_press(Message::Submit))
        .push(button::text("Reset").id("reset").on_press(Message::Reset))
        .spacing(16)
        .padding(16);

    focus::navigation(scrollable(content).id("scroll")).into()
}

fn app(size: (f32, f32)) -> Live<App, Message> {
    Live::new(
        size,
        App {
            form: FormState::new(Trip::default()),
            saved: 0,
        },
        view,
        update,
    )
}

const TALL: (f32, f32) = (420.0, 800.0);
const REQUIRED: &str = "This field is required";

fn click(ui: &mut Live<App, Message>, target: &'static str) {
    let bounds = ui.find(id(target)).expect("the button");
    ui.click(bounds.center());
}

fn enter(ui: &mut Live<App, Message>, field: Field) {
    let bounds = ui.find(id(ui.state.form.id(field))).expect("the field");
    ui.click(bounds.center());
}

/// The texts of the error summary.
fn summary(ui: &Live<App, Message>) -> Vec<String> {
    ui.state
        .form
        .errors(&strings())
        .iter()
        .map(|error| error.text(&strings()))
        .collect()
}

/// Whether the field has the focus: a typed text reaches it.
fn focused(ui: &mut Live<App, Message>, field: Field) -> bool {
    let before = ui.messages.len();
    ui.typewrite("z");

    ui.messages[before..].iter().any(|message| {
        matches!(
            (message, field),
            (Message::Name(_), Field::Name)
                | (Message::City(_), Field::City)
                | (Message::LeavesError(_), Field::Leaves)
        )
    })
}

#[test]
fn an_error_waits_for_the_focus_to_leave_and_then_follows_the_value() {
    let mut ui = app(TALL);
    assert!(ui.find(REQUIRED).is_none());

    enter(&mut ui, Field::City);
    ui.typewrite("Li");
    assert!(ui.find("Use 3 letters or more").is_none(), "while typing");

    enter(&mut ui, Field::Name);
    assert!(ui.find("Use 3 letters or more").is_some());

    enter(&mut ui, Field::City);
    ui.typewrite("Lima");
    assert!(ui.find("Use 3 letters or more").is_none());
    assert!(
        ui.find(REQUIRED).is_some(),
        "a field left without typing shows its error"
    );
}

#[test]
fn a_submission_with_errors_shows_all_of_them_and_does_not_save() {
    let mut ui = app(TALL);
    click(&mut ui, "save");

    assert_eq!(ui.state.saved, 0);
    assert!(ui.find("Fix 3 errors to continue").is_some());
    assert_eq!(
        summary(&ui),
        [
            "Name: This field is required",
            "Leaves on: This field is required",
            "Use 3 letters or more",
        ]
    );

    enter(&mut ui, Field::Name);
    ui.typewrite("Trip");
    assert!(ui.find("Fix 2 errors to continue").is_some());

    enter(&mut ui, Field::City);
    ui.typewrite("Lima");
    assert!(ui.find("Fix 1 error to continue").is_some());

    enter(&mut ui, Field::Leaves);
    ui.typewrite("06/20/2026");
    assert!(ui.find("Fix 1 error to continue").is_none());

    ui.state.form.edit(|trip| trip.name.clear());
    ui.rebuild();
    assert!(
        ui.find("Fix 1 error to continue").is_some(),
        "every error shows at once until the reset"
    );

    ui.state.form.edit(|trip| trip.name = "Trip".to_owned());
    ui.rebuild();
    assert!(ui.state.form.is_dirty());
    click(&mut ui, "save");
    assert_eq!(ui.state.saved, 1);
    assert!(!ui.state.form.is_dirty());
}

#[test]
fn a_reset_puts_back_the_clean_values_and_drops_half_a_date() {
    let mut ui = app(TALL);

    enter(&mut ui, Field::Name);
    ui.typewrite("Trip");
    assert!(ui.state.form.is_dirty());
    ui.key(Named::Backspace);
    ui.key(Named::Backspace);
    ui.key(Named::Backspace);
    ui.key(Named::Backspace);
    assert!(!ui.state.form.is_dirty(), "back to the clean value");

    enter(&mut ui, Field::Leaves);
    ui.typewrite("13/45");
    assert!(ui.state.form.is_dirty(), "a text that makes no date");
    click(&mut ui, "save");
    assert!(summary(&ui).contains(&"Leaves on: Enter a valid date".to_owned()));

    click(&mut ui, "reset");
    assert!(!ui.state.form.is_dirty());
    assert!(!ui.state.form.shows_errors());
    assert!(ui.find("13/45").is_none());
    assert!(ui.find("Enter a valid date").is_none());
    assert!(ui.find(REQUIRED).is_none());
}

#[test]
fn a_link_of_the_summary_asks_for_its_field() {
    let mut ui = app(TALL);
    click(&mut ui, "save");
    let title = ui.find("Fix 3 errors to continue").expect("the title");
    let second = 1.5 * 40.0;
    ui.click(Point::new(
        title.x + 20.0,
        title.y + title.height + 4.0 + second,
    ));

    assert_eq!(ui.messages.last(), Some(&Message::GoTo(Field::Leaves)));
}

#[test]
fn going_to_a_field_focuses_it_and_scrolls_it_into_view() {
    let mut ui = app((420.0, 200.0));
    let target = ui.state.form.id(Field::City);
    let position = ui.find(id(target.clone())).expect("the field");
    assert!(position.y > 200.0, "below the window");

    ui.operate(go_to_operation(target));

    // The bounds of a widget do not count the scrolled distance, so the
    // click at the middle of the window tells where the field is.
    assert!(focused(&mut ui, Field::City));
    enter(&mut ui, Field::Name);
    ui.click(Point::new(200.0, 100.0));
    assert!(focused(&mut ui, Field::City));
}

#[test]
fn going_to_a_field_scrolls_every_scrollable_around_it() {
    let mut ui: Live<(), ()> = Live::new(
        (300.0, 200.0),
        (),
        |()| {
            let inner = scrollable(
                Column::new()
                    .push(space().height(400))
                    .push(text_field("", "").id("target").on_input(|_| ())),
            )
            .height(150);

            scrollable(
                Column::new()
                    .push(scrollable(space().height(300)).height(100))
                    .push(space().height(500))
                    .push(inner),
            )
            .into()
        },
        |(), ()| {},
    );

    ui.operate(go_to_operation("target".into()));
    ui.key(Named::Escape);
    let hits = (0..200)
        .step_by(4)
        .filter(|y| {
            ui.click(Point::new(150.0, *y as f32));
            let before = ui.messages.len();
            ui.typewrite("z");
            ui.messages.len() > before
        })
        .count();

    assert!(hits >= 8, "the whole field is in view: {hits} hits");
}

#[test]
fn a_hidden_field_is_not_validated() {
    #[derive(Debug, Clone, PartialEq)]
    struct Contact {
        by_mail: bool,
    }

    impl Form for Contact {
        type Field = u8;

        fn fields(&self) -> Vec<u8> {
            self.by_mail.then_some(0).into_iter().collect()
        }

        fn validate(&self, _: u8, strings: &Localizations) -> Option<String> {
            form::required(false, strings)
        }
    }

    let mut form = FormState::new(Contact { by_mail: false });
    assert!(form.submit::<()>(&strings()).is_ok());
    form.edit(|contact| contact.by_mail = true);
    assert!(form.submit::<()>(&strings()).is_err());
    assert_ne!(
        form.id(0),
        FormState::new(Contact { by_mail: false }).id(0),
        "two forms do not share ids"
    );
}

#[test]
fn a_press_on_a_field_takes_the_focus_from_a_later_one() {
    let mut ui = app(TALL);
    enter(&mut ui, Field::City);
    enter(&mut ui, Field::Name);
    ui.key(Named::Tab);

    assert!(focused(&mut ui, Field::Leaves), "one field after the name");
}

type Build = fn(Option<&'static str>) -> Element<'static, Event>;

#[derive(Debug, Clone, PartialEq)]
enum Event {
    Changed,
    Left,
}

fn changed<T>(_: T) -> Event {
    Event::Changed
}

fn cities() -> &'static ListCollection<&'static str> {
    static CITIES: std::sync::OnceLock<ListCollection<&'static str>> = std::sync::OnceLock::new();

    CITIES.get_or_init(|| ListCollection::new(["Lima", "Quito"]).expect("cities"))
}

/// Every field, enabled, with an error.
const FIELDS: [(&str, Build); 13] = [
    ("text", |error| {
        text_field("", "")
            .id("field")
            .on_input(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("password", |error| {
        password::password_field(&strings(), "")
            .id("field")
            .on_input(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("search", |error| {
        search::search_field(&strings(), "")
            .id("field")
            .on_input(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("number", |error| {
        number_entry::number_entry(&strings(), 1.0)
            .id("field")
            .on_change(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("pin", |error| {
        pin_entry::pin_entry("")
            .id("field")
            .on_change(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("tags", |error| {
        tags_field::tags_field::<_, String>(&[])
            .id("field")
            .on_change(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("autocomplete", |error| {
        autocomplete::autocomplete("", "", cities())
            .id("field")
            .on_input(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("select", |error| {
        menu::select(cities(), None)
            .id("field")
            .on_change(changed)
            .on_open_change(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("date picker", |error| {
        calendar::date_picker(today())
            .id("field")
            .on_change(changed)
            .on_open_change(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("date", |error| {
        entries::date_entry(today(), None)
            .id("field")
            .on_change(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("time", |error| {
        entries::time_entry(None)
            .id("field")
            .on_change(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("segments", |error| {
        entries::segmented_entry([entries::segment(3).id("field"), entries::segment(3)], &[])
            .on_change(changed)
            .error(error)
            .on_blur(Event::Left)
            .into()
    }),
    ("label", |error| {
        field_label::field_label(
            "Name",
            iced::widget::text_input("", "")
                .id("field")
                .on_input(changed),
        )
        .error(error)
        .on_blur(Event::Left)
        .into()
    }),
];

#[test]
fn every_field_shows_its_error_and_tells_when_the_focus_leaves() {
    for (name, _) in FIELDS {
        let mut ui: Live<&str, Event> = Live::new(
            SIZE,
            name,
            |name| {
                let (_, build) = FIELDS
                    .into_iter()
                    .find(|(other, _)| other == name)
                    .expect("the field");

                focus::navigation(
                    Column::new()
                        .push(build(Some("Not this one")))
                        .push(button::filled("Next").id("next").on_press(Event::Changed))
                        .spacing(20)
                        .padding(20),
                )
                .into()
            },
            |_, _| {},
        );

        assert!(ui.find("Not this one").is_some(), "{name} shows its error");

        ui.operate(iced::advanced::widget::operation::focusable::focus(
            "field".into(),
        ));
        ui.settle();
        assert!(!ui.messages.contains(&Event::Left), "{name} has the focus");

        ui.operate(iced::advanced::widget::operation::focusable::focus(
            "next".into(),
        ));
        ui.settle();
        assert_eq!(
            ui.messages
                .iter()
                .filter(|event| **event == Event::Left)
                .count(),
            1,
            "{name} tells once that the focus left"
        );
    }
}

#[test]
fn a_field_keeps_the_focus_while_its_panel_is_open() {
    let mut ui: Live<bool, Event> = Live::new(
        (420.0, 500.0),
        false,
        |open| {
            focus::navigation(
                container(
                    calendar::date_picker(today())
                        .id("field")
                        .open(*open)
                        .on_change(changed)
                        .on_open_change(changed)
                        .on_blur(Event::Left),
                )
                .padding(20),
            )
            .into()
        },
        |_, _| {},
    );

    ui.operate(iced::advanced::widget::operation::focusable::focus(
        "field".into(),
    ));
    ui.settle();
    ui.state = true;
    ui.rebuild();
    ui.settle();
    ui.key(Named::ArrowDown);
    assert!(!ui.messages.contains(&Event::Left));
}

#[test]
fn a_date_time_entry_tells_its_parts_apart() {
    #[derive(Debug, Clone, PartialEq)]
    enum Both {
        Value(Option<(Date, Option<Time>)>),
        Error(Part, bool),
        Left(Part),
    }

    let mut ui: Live<(), Both> = Live::new(
        SIZE,
        (),
        |()| {
            focus::navigation(
                container(
                    entries::date_time_entry(today(), None)
                        .date_id("date")
                        .time_id("time")
                        .date_error(Some("No date"))
                        .time_error(Some("No time"))
                        .on_change(Both::Value)
                        .on_error_change(|part, error| Both::Error(part, error.is_some()))
                        .on_blur(Both::Left),
                )
                .padding(20),
            )
            .into()
        },
        |(), _| {},
    );

    assert!(ui.find("No date").is_some() && ui.find("No time").is_some());

    let time = ui.find(id("time")).expect("the time");
    ui.click(time.center());
    ui.typewrite("99");
    assert!(ui.messages.contains(&Both::Error(Part::Time, true)));
    assert!(!ui.messages.contains(&Both::Error(Part::Date, true)));

    let date = ui.find(id("date")).expect("the date");
    ui.click(date.center());
    assert!(ui.messages.contains(&Both::Left(Part::Time)));
    assert!(!ui.messages.contains(&Both::Left(Part::Date)));
}

/// A form after a submission with errors, and a few fields with and without
/// errors.
fn sheet() -> Element<'static, Message> {
    let mut state = App {
        form: FormState::new(Trip::default()),
        saved: 0,
    };
    let _ = state.form.submit::<Message>(&strings());

    let fields = Column::new()
        .push(
            tags_field::tags_field(&["rust".to_owned()])
                .label("Tags")
                .error(Some("Add another tag"))
                .on_change(|_| Message::Reset),
        )
        .push(
            menu::select(cities(), None)
                .label("City")
                .placeholder("Choose")
                .error(Some("Choose a city"))
                .on_change(|_| Message::Reset)
                .on_open_change(|_| Message::Reset),
        )
        .push(
            entries::segmented_entry([entries::segment(3), entries::segment(3)], &[])
                .label("Code")
                .error(Some("Fill every part"))
                .on_change(|_| Message::Reset),
        )
        .push(
            text_field("", "Fixed")
                .label("Disabled")
                .helper("A dimmed label"),
        )
        .spacing(16)
        .padding(16);

    iced::widget::row![
        container(view(&state)).width(380),
        container(fields).width(300)
    ]
    .into()
}

fn snapshot(theme: &Theme, name: &str) {
    let mut ui = simulator::Simulator::with_size(support::settings(), (680.0, 620.0), sheet());
    let snapshot = ui.snapshot(theme).expect("snapshot");

    support::golden!(&snapshot, name);
}

#[test]
fn form_light() {
    snapshot(&Theme::light(), "form_light");
}

#[test]
fn form_dark() {
    snapshot(&Theme::dark(), "form_dark");
}
