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
//! The focus and the place of what opens over a page or is hidden by it.

use std::time::{Duration, Instant};

use iced::keyboard::key::Named;
use iced::widget::{Space, column, container, scrollable, text, text_input};
use iced::{Event, Length, Point, Rectangle, Size, Vector, mouse};
use iced_test::selector;
use oito2_ui_iced::widget::floating_panel::{self, PanelState};
use oito2_ui_iced::widget::{
    carousel, dialog, focusable, menu, paned_view, popover, sheet, splitter, swap, timer,
};
use oito2_ui_iced::{Element, focus};

use crate::live::Live;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Inside(String),
    Outside(String),
    Item(usize),
    Open(bool),
    Panel(PanelState),
    Resized(f32),
    Split(splitter::State),
    Activated,
    Dismissed,
}

fn field(id: &'static str, on_input: fn(String) -> Message) -> Element<'static, Message> {
    text_input("", "").id(id).on_input(on_input).into()
}

fn center<S>(ui: &mut Live<S, Message>, id: &'static str) -> Point {
    ui.find(selector::id(id)).expect("widget exists").center()
}

#[test]
fn a_press_outside_an_open_popover_moves_the_keyboard_there() {
    let mut ui: Live<(), Message> = Live::new(
        (400.0, 300.0),
        (),
        |()| {
            focus::navigation(column![
                popover::popover(text("Anchor"), field("inside", Message::Inside))
                    .open(true)
                    .close_on_click_outside(false)
                    .on_dismiss(Message::Dismissed),
                Space::new().height(150.0),
                field("outside", Message::Outside),
            ])
            .into()
        },
        |(), _| {},
    );
    ui.settle();
    ui.typewrite("a");
    let outside = center(&mut ui, "outside");
    ui.click(outside);
    ui.typewrite("b");

    assert_eq!(
        ui.messages,
        [
            Message::Inside("a".to_owned()),
            Message::Outside("b".to_owned())
        ]
    );
}

#[test]
fn a_long_menu_follows_its_highlight() {
    let mut ui: Live<bool, Message> = Live::new(
        (400.0, 300.0),
        true,
        |open| {
            let items = (0..40)
                .map(|index| menu::item(format!("Item {index}")).on_press(Message::Item(index)));

            focus::navigation(
                column![
                    menu::popup_menu_button("Sort", items)
                        .open(*open)
                        .on_open_change(Message::Open),
                    Space::new().width(Length::Fill).height(Length::Fill),
                ]
                .padding(20),
            )
            .into()
        },
        |_, _| {},
    );
    ui.settle();
    let first = ui.find("Item 0").expect("item").center();

    for _ in 0..30 {
        ui.key(Named::ArrowDown);
    }
    ui.settle();

    // Another item stands where the first one was.
    ui.tap(first);
    assert!(
        ui.messages
            .iter()
            .any(|message| matches!(message, Message::Item(index) if *index > 5)),
        "{:?}",
        ui.messages
    );
}

#[test]
fn a_floating_panel_drags_from_where_it_shows() {
    // The window shrank after the panel was placed at its right.
    let mut ui: Live<PanelState, Message> = Live::new(
        (600.0, 400.0),
        PanelState::new(Rectangle::new(
            Point::new(900.0, 50.0),
            Size::new(300.0, 200.0),
        )),
        |state| {
            floating_panel::floating_panel(*state, "Panel", text("Content"))
                .on_change(Message::Panel)
                .into()
        },
        |state, message| {
            if let Message::Panel(next) = message {
                *state = *next;
            }
        },
    );
    let title = ui.find("Panel").expect("title").center();

    ui.drag(title, Vector::new(-60.0, 0.0));

    let after = ui.find("Panel").expect("title").center();
    assert!(
        (title.x - after.x - 60.0).abs() < 6.0,
        "{title:?} {after:?}"
    );
}

#[test]
fn a_closed_dialog_gives_the_focus_back() {
    let mut ui: Live<bool, Message> = Live::new(
        (400.0, 300.0),
        false,
        |open| {
            focus::navigation(dialog::host(
                column![
                    field("first", Message::Inside),
                    field("second", Message::Outside),
                ],
                open.then(|| dialog::dialog(field("inside", Message::Inside))),
            ))
            .into()
        },
        |_, _| {},
    );
    let second = center(&mut ui, "second");
    ui.click(second);

    ui.state = true;
    ui.rebuild();
    ui.settle();
    ui.key(Named::Tab);
    ui.state = false;
    ui.rebuild();
    ui.settle();
    ui.typewrite("a");

    assert_eq!(ui.messages, [Message::Outside("a".to_owned())]);
}

#[test]
fn a_sheet_the_app_keeps_open_goes_back_to_its_place() {
    let mut ui: Live<(), Message> = Live::new(
        (800.0, 600.0),
        (),
        |()| {
            focus::navigation(sheet::host(
                Space::new().width(Length::Fill).height(Length::Fill),
                Some(
                    sheet::sheet(sheet::content(text("Content")).title("Sheet"))
                        .on_dismiss(Message::Dismissed),
                ),
            ))
            .into()
        },
        |(), _| {},
    );
    ui.settle();
    let title = ui.find("Sheet").expect("title");

    ui.drag(title.center(), Vector::new(300.0, 0.0));
    assert_eq!(ui.messages, [Message::Dismissed]);
    ui.settle();

    assert_eq!(ui.find("Sheet"), Some(title));
}

#[test]
fn a_divider_in_a_scrolled_page_follows_the_pointer() {
    let mut ui: Live<f32, Message> = Live::new(
        (600.0, 300.0),
        200.0,
        |size| {
            scrollable(column![
                container(
                    paned_view::paned_view(
                        Space::new().width(Length::Fill).height(Length::Fill),
                        Space::new().width(Length::Fill).height(Length::Fill),
                        *size,
                    )
                    .side(paned_view::Side::Top)
                    .min_pane_size(50.0)
                    .min_page_size(50.0)
                    .on_resize(Message::Resized),
                )
                .height(600.0),
            ])
            .into()
        },
        |size, message| {
            if let Message::Resized(next) = message {
                *size = *next;
            }
        },
    );
    ui.point_at(Point::new(300.0, 20.0));
    ui.send([Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -100.0 },
    })]);

    ui.drag(Point::new(300.0, 100.5), Vector::new(0.0, 40.0));

    assert!((ui.state - 240.0).abs() < 1.0, "{}", ui.state);
}

#[test]
fn a_double_click_opens_a_middle_pane_collapsed_to_nothing() {
    let mut ui: Live<splitter::State, Message> = Live::new(
        (602.0, 300.0),
        splitter::State::new(),
        |state| {
            let pane = || Space::new().width(Length::Fill).height(Length::Fill);

            splitter::splitter(
                state,
                vec![
                    splitter::pane(pane()),
                    splitter::pane(pane()).min_size(100.0).collapsible(true),
                    splitter::pane(pane()),
                ],
            )
            .on_change(Message::Split)
            .into()
        },
        |state, message| {
            if let Message::Split(next) = message {
                state.clone_from(next);
            }
        },
    );
    let divider = ui.state.sizes().first().copied().unwrap_or(200.0) + 0.5;

    for expected in [true, false] {
        let x = if expected { divider } else { collapsed_at(&ui) };
        ui.click(Point::new(x, 150.0));
        ui.click(Point::new(x, 150.0));
        std::thread::sleep(Duration::from_millis(350));

        assert_eq!(ui.state.sizes()[1] == 0.0, expected);
    }
}

/// Where the dividers around the collapsed middle pane are.
fn collapsed_at(ui: &Live<splitter::State, Message>) -> f32 {
    ui.state.sizes()[0] + 0.5
}

#[test]
fn a_hidden_element_does_not_keep_the_focus() {
    let mut ui: Live<bool, Message> = Live::new(
        (400.0, 100.0),
        false,
        |swapped| {
            swap::swap(
                *swapped,
                field("off", Message::Inside),
                field("on", Message::Outside),
            )
            .into()
        },
        |_, _| {},
    );
    let off = center(&mut ui, "off");
    ui.click(off);
    assert!(ui.find(selector::is_focused()).is_some());

    ui.state = true;
    ui.rebuild();
    ui.settle();
    assert!(ui.find(selector::is_focused()).is_none());
    ui.state = false;
    ui.rebuild();
    ui.settle();

    assert!(ui.find(selector::is_focused()).is_none());
}

#[test]
fn an_element_disabled_with_the_focus_does_not_activate() {
    let mut ui: Live<bool, Message> = Live::new(
        (400.0, 100.0),
        true,
        |enabled| {
            focus::navigation(
                focusable(text("Item"))
                    .enabled(*enabled)
                    .on_activate(Message::Activated),
            )
            .into()
        },
        |_, _| {},
    );
    ui.key(Named::Tab);
    ui.key(Named::Enter);
    assert_eq!(ui.messages, [Message::Activated]);

    ui.state = false;
    ui.rebuild();
    ui.key(Named::Enter);

    assert_eq!(ui.messages.len(), 1);
}

#[test]
fn control_tab_is_left_to_the_app() {
    let mut ui: Live<(), Message> = Live::new(
        (400.0, 100.0),
        (),
        |()| focus::navigation(field("inside", Message::Inside)).into(),
        |(), _| {},
    );

    ui.send([Event::Keyboard(iced::keyboard::Event::KeyPressed {
        key: iced::keyboard::Key::Named(Named::Tab),
        modified_key: iced::keyboard::Key::Named(Named::Tab),
        physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Tab),
        location: iced::keyboard::Location::Standard,
        modifiers: iced::keyboard::Modifiers::CTRL,
        text: None,
        repeat: false,
    })]);

    assert!(ui.find(selector::is_focused()).is_none());
}

#[test]
fn times_without_an_end_are_no_error() {
    let mut ui: Live<(), Message> = Live::new(
        (400.0, 200.0),
        (),
        |()| {
            let mut endless = timer::Timer::countdown(Duration::MAX);
            endless.start(Instant::now());

            let pages = carousel::Controller::new()
                .with_auto_scroll(true)
                .with_auto_scroll_interval(Duration::MAX);

            column![
                timer::timer_text(&endless).on_complete(|_| Message::Activated),
                carousel::carousel(&pages, [text("One").into(), text("Two").into()])
                    .on_page_change(Message::Item)
                    .height(100.0),
            ]
            .into()
        },
        |(), _| {},
    );

    ui.settle();

    assert!(ui.messages.is_empty());
}
