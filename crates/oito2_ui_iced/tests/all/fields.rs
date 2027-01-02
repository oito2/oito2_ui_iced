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
//! What the fields share: the answers of the app to what they publish, the
//! keys and the pointer they leave to others, and right-to-left text.

use iced::keyboard::key::Named;
use iced::widget::{Space, column, text_input};
use iced::{Color, Event, Length, Point, Rectangle, mouse};
use iced_test::selector;
use oito2_ui_iced::collections::ListCollection;
use oito2_ui_iced::date::{Date, Time};
use oito2_ui_iced::focus;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::{
    autocomplete::autocomplete, color_picker, dialog, entries, number_entry, password, pin_entry,
    search, tags_field, text_field,
};

use crate::live::Live;

const SIZE: (f32, f32) = (400.0, 300.0);

fn bounds<S, M>(ui: &mut Live<S, M>, id: &'static str) -> Rectangle {
    ui.find(selector::id(id)).expect("widget exists")
}

/// Turns the wheel by `y` pixels.
fn wheel(y: f32) -> Event {
    Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y },
    })
}

#[test]
fn a_tag_the_app_refuses_is_not_kept() {
    let mut ui: Live<Vec<String>, Vec<String>> = Live::new(
        SIZE,
        vec!["one".to_owned()],
        |tags| {
            focus::navigation(
                tags_field::tags_field(tags)
                    .id("tags")
                    .on_change(|tags| tags),
            )
            .into()
        },
        |tags, next| {
            if !next.iter().any(|tag| tag == "bad") {
                tags.clone_from(next);
            }
        },
    );
    let input = bounds(&mut ui, "tags").center();
    ui.click(input);

    ui.typewrite("bad");
    ui.key(Named::Enter);
    ui.typewrite("two");
    ui.key(Named::Enter);

    assert_eq!(ui.state, ["one", "two"]);
}

#[test]
fn a_tap_on_the_x_removes_a_tag() {
    let mut ui: Live<Vec<String>, Vec<String>> = Live::new(
        SIZE,
        vec!["one".to_owned(), "two".to_owned()],
        |tags| {
            focus::navigation(
                tags_field::tags_field(tags)
                    .id("tags")
                    .on_change(|tags| tags),
            )
            .into()
        },
        |tags, next| tags.clone_from(next),
    );
    let label = ui.find("one").expect("tag");

    ui.tap(Point::new(label.x + label.width + 11.0, label.center_y()));

    assert_eq!(ui.state, ["two"]);
}

#[test]
fn the_same_code_completes_again_after_the_app_clears_it() {
    #[derive(Debug, Clone, PartialEq)]
    enum Message {
        Code(String),
        Done(String),
    }

    let mut ui = Live::new(
        SIZE,
        String::new(),
        |code: &String| {
            focus::navigation(
                pin_entry::pin_entry(code)
                    .length(4)
                    .id("pin")
                    .on_change(Message::Code)
                    .on_complete(Message::Done),
            )
            .into()
        },
        |code, message| match message {
            Message::Code(next) if next.len() < 4 => code.clone_from(next),
            Message::Code(_) | Message::Done(_) => code.clear(),
        },
    );
    ui.clipboard.0 = Some("1234".to_owned());

    for _ in 0..2 {
        let entry = bounds(&mut ui, "pin").center();
        ui.click(entry);
        ui.modifiers(iced::keyboard::Modifiers::COMMAND);
        ui.send([Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Character("v".into()),
            modified_key: iced::keyboard::Key::Character("v".into()),
            physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::KeyV),
            location: iced::keyboard::Location::Standard,
            modifiers: iced::keyboard::Modifiers::COMMAND,
            text: None,
            repeat: false,
        })]);
        ui.modifiers(iced::keyboard::Modifiers::empty());
    }

    let done = Message::Done("1234".to_owned());
    assert_eq!(
        ui.messages
            .iter()
            .filter(|message| **message == done)
            .count(),
        2
    );
}

#[test]
fn a_password_field_shows_what_the_app_keeps() {
    let mut ui: Live<String, String> = Live::new(
        SIZE,
        String::new(),
        |value| {
            focus::navigation(
                password::password_field(&Localizations::en(), value)
                    .id("password")
                    .on_input(|text| text),
            )
            .into()
        },
        |value, text| text.trim().clone_into(value),
    );
    let input = bounds(&mut ui, "password").center();
    ui.click(input);

    // The app drops the space, so the next letter follows the first one.
    ui.typewrite("a ");
    ui.typewrite("b");

    assert_eq!(ui.state, "ab");
}

#[test]
fn a_disabled_field_does_not_submit() {
    let mut ui: Live<bool, bool> = Live::new(
        SIZE,
        true,
        |enabled| {
            focus::navigation(
                text_field::text_field("Name", "Ada")
                    .id("name")
                    .on_input_maybe(enabled.then_some(|_| false))
                    .on_submit(true),
            )
            .into()
        },
        |_, _| {},
    );
    let input = bounds(&mut ui, "name").center();
    ui.click(input);
    ui.state = false;
    ui.rebuild();
    ui.key(Named::Enter);
    ui.click(input);
    ui.key(Named::Enter);

    assert!(ui.messages.is_empty());
}

#[test]
fn a_date_is_written_again_in_a_new_language() {
    let mut ui: Live<(Option<Date>, bool), Option<Date>> = Live::new(
        SIZE,
        (Date::new(2026, 3, 5), false),
        |(date, portuguese)| {
            let localizations = if *portuguese {
                Localizations::pt_br()
            } else {
                Localizations::en()
            };

            focus::navigation(
                entries::date_entry(Date::new(2026, 1, 1).expect("date"), *date)
                    .localizations(&localizations)
                    .id("date")
                    .on_change(|date| date),
            )
            .into()
        },
        |state, date| state.0 = *date,
    );
    ui.state.1 = true;
    ui.rebuild();

    let input = bounds(&mut ui, "date").center();
    ui.click(input);
    ui.key(Named::End);
    ui.key(Named::Backspace);
    ui.typewrite("7");

    assert_eq!(ui.state.0, Date::new(2027, 3, 5));
}

#[test]
fn leaving_a_channel_of_the_color_picker_applies_it() {
    let mut ui: Live<Color, Color> = Live::new(
        (320.0, 500.0),
        Color::from_rgb8(10, 20, 30),
        |color| {
            focus::navigation(
                color_picker::color_picker(*color)
                    .initial_format(color_picker::ColorFormat::Rgb)
                    .on_change(|color| color),
            )
            .into()
        },
        |state, color| *state = *color,
    );
    let red = ui.find("10").expect("the red field").center();
    let green = ui.find("20").expect("the green field").center();

    ui.click(red);
    ui.key(Named::End);
    ui.typewrite("0");
    assert!(ui.messages.is_empty());
    ui.click(green);

    assert_eq!(ui.state, Color::from_rgb8(100, 20, 30));
}

#[test]
fn escape_on_an_empty_search_closes_the_dialog_around_it() {
    #[derive(Debug, Clone, PartialEq)]
    enum Message {
        Query(String),
        Close,
    }

    let mut ui: Live<(), Message> = Live::new(
        SIZE,
        (),
        |()| {
            dialog::host(
                Space::new().width(Length::Fill).height(Length::Fill),
                Some(
                    dialog::dialog(
                        search::search_field(&Localizations::en(), "")
                            .id("search")
                            .on_input(Message::Query),
                    )
                    .on_dismiss(Message::Close),
                ),
            )
        },
        |(), _| {},
    );
    ui.settle();
    let input = bounds(&mut ui, "search").center();
    ui.click(input);

    ui.key(Named::Escape);

    assert_eq!(ui.messages, [Message::Close]);
}

/// A number from 0 to `limit`.
fn number(state: &(f64, f64, ReadingDirection)) -> oito2_ui_iced::Element<'static, f64> {
    let (value, limit, direction) = *state;

    focus::navigation(
        number_entry::number_entry(&Localizations::en(), value)
            .range(0.0, limit)
            .direction(direction)
            .id("number")
            .on_change(|value| value),
    )
    .into()
}

fn number_entry(value: f64) -> Live<(f64, f64, ReadingDirection), f64> {
    Live::new(
        SIZE,
        (value, 100.0, ReadingDirection::LeftToRight),
        number,
        |state, value| state.0 = *value,
    )
}

#[test]
fn a_touchpad_steps_a_number_once_per_line() {
    let mut ui = number_entry(50.0);
    let input = bounds(&mut ui, "number").center();
    ui.click(input);

    for _ in 0..30 {
        ui.send([wheel(4.0)]);
    }

    assert_eq!(ui.state.0, 52.0);
}

#[test]
fn opposite_steps_in_one_batch_end_where_they_started() {
    // The app answers only after both keys.
    let mut ui: Live<(f64, f64, ReadingDirection), f64> = Live::new(
        SIZE,
        (5.0, 100.0, ReadingDirection::LeftToRight),
        number,
        |state, value| state.0 = *value,
    );
    let input = bounds(&mut ui, "number").center();
    ui.click(input);

    ui.batch(
        iced_test::simulator::tap_key(Named::ArrowUp, None)
            .chain(iced_test::simulator::tap_key(Named::ArrowDown, None)),
    );

    assert_eq!(ui.messages, [6.0, 5.0]);
}

#[test]
fn new_limits_move_a_number_outside_them() {
    let mut ui = number_entry(50.0);

    ui.state.1 = 20.0;
    ui.rebuild();
    ui.frame(std::time::Instant::now());

    assert_eq!(ui.messages, [20.0]);
}

#[test]
fn a_number_is_mirrored_in_right_to_left_text() {
    let mut ui = number_entry(50.0);
    ui.state.2 = ReadingDirection::RightToLeft;
    ui.rebuild();
    let field = bounds(&mut ui, "number");
    let increase = Point::new(field.x + 0.5 * field.height, field.center_y());

    ui.click(increase);
    assert_eq!(ui.state.0, 51.0);

    ui.drag(increase, iced::Vector::new(-20.0, 0.0));
    assert_eq!(ui.state.0, 56.0, "a drag toward the end adds");
}

#[test]
fn a_date_and_time_are_mirrored_in_right_to_left_text() {
    let mut ui: Live<bool, bool> = Live::new(
        SIZE,
        false,
        |open| {
            focus::navigation(
                entries::date_time_entry(
                    Date::new(2026, 1, 1).expect("date"),
                    Date::new(2026, 3, 5).map(|date| (date, Time::new(10, 30))),
                )
                .direction(ReadingDirection::RightToLeft)
                .date_id("date")
                .time_id("time")
                .open(open.then_some(entries::Part::Date))
                .on_open_change(|part| part.is_some())
                .on_change(|_| false),
            )
            .into()
        },
        |state, open| *state = *open,
    );
    let date = bounds(&mut ui, "date");
    let time = bounds(&mut ui, "time");
    assert!(date.x > time.x);

    ui.click(Point::new(date.x + date.height / 2.0, date.center_y()));
    assert!(ui.state, "the calendar button is at the left of the field");
}

#[test]
fn a_picked_option_closes_the_suggestions_whatever_the_app_shows() {
    let mut ui: Live<String, String> = Live::new(
        SIZE,
        String::new(),
        |city| {
            let cities = Box::leak(Box::new(
                ListCollection::new(["Salvador", "Santos"]).expect("cities"),
            ));

            focus::navigation(column![
                autocomplete("City", city, cities)
                    .id("city")
                    .show_all_when_empty(true)
                    .on_input(|text| text),
                text_input("", ""),
            ])
            .into()
        },
        |city, text| {
            // The app takes a whole city and empties the field.
            if text == "Salvador" {
                city.clear();
            } else {
                city.clone_from(text);
            }
        },
    );
    let input = bounds(&mut ui, "city").center();
    ui.click(input);
    ui.typewrite("sa");
    ui.settle();

    ui.key(Named::Enter);
    ui.settle();
    assert_eq!(ui.messages.last().map(String::as_str), Some("Salvador"));
    let picked = ui.messages.len();

    ui.key(Named::Enter);
    assert_eq!(ui.messages.len(), picked, "the panel closed");

    ui.typewrite("s");
    ui.settle();
    ui.key(Named::Enter);
    assert_eq!(
        ui.messages.last().map(String::as_str),
        Some("Salvador"),
        "a new text opens it again"
    );
}
