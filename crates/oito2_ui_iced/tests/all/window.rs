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

//! Window chrome: the title bar and the resize handles publish the window
//! actions for each pointer gesture.

use oito2_ui_iced_test_utils as support;

use iced::widget::{column, text};
#[cfg(not(target_os = "macos"))]
use iced::window::Direction;
use iced::{Event, Length, Point, mouse};
use iced_test::simulator::{self, Simulator};
use oito2_ui_iced::Element;
use oito2_ui_iced::window::{self, Action, WindowState};

const SIZE: (f32, f32) = (800.0, 600.0);

fn view(state: WindowState) -> Element<'static, Action> {
    window::resize_handles(
        column![
            window::title_bar("Title", text(""), |action| action).state(state),
            text("Content").width(Length::Fill).height(Length::Fill),
        ],
        state,
        |action| action,
    )
}

fn press_at(point: Point, events: impl IntoIterator<Item = Event>) -> Vec<String> {
    press_in(WindowState::default(), point, events)
}

fn press_in(
    state: WindowState,
    point: Point,
    events: impl IntoIterator<Item = Event>,
) -> Vec<String> {
    let mut ui = Simulator::with_size(support::settings(), SIZE, view(state));
    ui.point_at(point);
    ui.simulate(events);

    ui.into_messages()
        .map(|action| format!("{action:?}"))
        .collect()
}

fn right_press() -> [Event; 2] {
    [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
    ]
}

#[test]
fn a_press_on_the_title_bar_drags_the_window() {
    let actions = press_at(Point::new(200.0, 23.0), simulator::click());

    assert_eq!(actions, vec![format!("{:?}", Action::Drag)]);
}

#[test]
fn a_double_click_on_the_title_bar_toggles_maximization() {
    let actions = press_at(
        Point::new(200.0, 23.0),
        simulator::click().chain(simulator::click()),
    );

    assert!(actions.contains(&format!("{:?}", Action::ToggleMaximize)));
}

#[test]
fn a_right_press_on_the_title_bar_opens_the_system_menu() {
    let actions = press_at(Point::new(200.0, 23.0), right_press());

    assert_eq!(actions, vec![format!("{:?}", Action::ShowSystemMenu)]);
}

#[test]
fn the_close_button_closes_without_dragging() {
    let mut ui = Simulator::with_size(support::settings(), SIZE, view(WindowState::default()));
    ui.click("Close").expect("close button");

    let actions: Vec<String> = ui.into_messages().map(|a| format!("{a:?}")).collect();
    assert_eq!(actions, vec![format!("{:?}", Action::Close)]);
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_edges_and_corners_resize() {
    let cases = [
        (Point::new(400.0, 2.0), Direction::North),
        (Point::new(400.0, 598.0), Direction::South),
        (Point::new(2.0, 300.0), Direction::West),
        (Point::new(798.0, 300.0), Direction::East),
        (Point::new(2.0, 2.0), Direction::NorthWest),
        (Point::new(798.0, 2.0), Direction::NorthEast),
        (Point::new(2.0, 598.0), Direction::SouthWest),
        (Point::new(798.0, 598.0), Direction::SouthEast),
    ];

    for (point, direction) in cases {
        let actions = press_at(point, simulator::click());

        assert_eq!(
            actions,
            vec![format!("{:?}", Action::Resize(direction))],
            "press at {point:?}"
        );
    }
}

#[test]
fn the_content_is_not_covered_by_the_handles() {
    let actions = press_at(Point::new(400.0, 300.0), simulator::click());

    assert!(actions.is_empty(), "{actions:?}");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_corners_are_an_l_along_both_edges() {
    let resize = |x, y| press_at(Point::new(x, y), simulator::click());
    let direction = |direction| vec![format!("{:?}", Action::Resize(direction))];

    // The arms are 16 pixels long and 6 pixels thick.
    assert_eq!(resize(795.0, 585.0), direction(Direction::SouthEast));
    assert_eq!(resize(785.0, 595.0), direction(Direction::SouthEast));
    assert_eq!(resize(795.0, 583.0), direction(Direction::East));
    assert_eq!(resize(783.0, 595.0), direction(Direction::South));

    // The inside of the corner belongs to the content.
    assert!(resize(793.0, 593.0).is_empty());
}

#[test]
fn the_edges_do_nothing_when_the_window_cannot_be_resized_by_them() {
    let normal = WindowState::default();
    let states = [
        WindowState {
            maximized: true,
            ..normal
        },
        WindowState {
            fullscreen: true,
            ..normal
        },
        WindowState {
            system_decorated: true,
            ..normal
        },
    ];

    for state in states {
        for point in [Point::new(2.0, 300.0), Point::new(798.0, 598.0)] {
            assert!(
                press_in(state, point, simulator::click()).is_empty(),
                "{state:?} at {point:?}"
            );
        }
    }
}

#[test]
fn the_title_bar_of_a_system_decorated_window_is_a_plain_toolbar() {
    let state = WindowState {
        system_decorated: true,
        ..WindowState::default()
    };
    let presses: [Vec<Event>; 3] = [
        simulator::click().collect(),
        simulator::click().chain(simulator::click()).collect(),
        right_press().into(),
    ];

    for events in presses {
        assert!(press_in(state, Point::new(200.0, 23.0), events).is_empty());
    }

    // Where the window buttons are in a window the application decorates.
    for x in (600..800).step_by(6) {
        let point = Point::new(x as f32, 23.0);
        assert!(press_in(state, point, simulator::click()).is_empty(), "{x}");
    }
}
