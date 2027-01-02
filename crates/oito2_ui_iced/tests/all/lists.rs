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
//! Rows, tabs and chips: what they keep while they scroll, and the wheel
//! and the presses they leave to the page.

use iced::advanced::widget::Tree;
use iced::keyboard::key::Named;
use iced::widget::{Space, column, row, scrollable, text, text_input};
use iced::{Event, Length, Point, Rectangle, Vector, mouse};
use iced_test::selector;
use oito2_ui_iced::collections::{SelectionMode, TreeCollection, TreeNode};
use oito2_ui_iced::widget::tree_view::{self, TreeState};
use oito2_ui_iced::widget::{button, chips, draggable, list_tile, popover, tab_bar, toggles};
use oito2_ui_iced::{Element, focus};

use crate::live::Live;

/// Turns the wheel down by `pixels`.
fn wheel(pixels: f32) -> Event {
    Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -pixels },
    })
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Tree(tree_view::TreeEvent),
    Rename(String, String),
    Other(String),
    Scrolled,
    Index(usize),
    Moved(Point),
}

type State = &'static (TreeCollection<()>, TreeState);

/// Thirty nodes, n0 to n29.
fn nodes() -> State {
    Box::leak(Box::new((
        TreeCollection::new(
            (0..30)
                .map(|index| TreeNode::leaf(format!("n{index}")))
                .collect(),
        )
        .expect("unique values"),
        TreeState::new(SelectionMode::Single),
    )))
}

/// A tree 200 pixels tall, whose nodes can be renamed, above a field.
fn renaming() -> Live<State, Message> {
    let mut ui = Live::new(
        (300.0, 300.0),
        nodes(),
        |(nodes, state): &State| {
            focus::navigation(column![
                tree_view::tree_view(nodes, state)
                    .height(200.0)
                    .id("tree")
                    .on_event(Message::Tree)
                    .on_rename(Message::Rename),
                text_input("", "").id("other").on_input(Message::Other),
            ])
            .into()
        },
        |_, _| {},
    );

    ui.key(Named::Tab);
    ui.key(Named::F2);
    ui.key(Named::End);
    ui.typewrite("x");
    ui.point_at(Point::new(100.0, 100.0));
    ui
}

fn renames(ui: &Live<State, Message>) -> Vec<(&str, &str)> {
    ui.messages
        .iter()
        .filter_map(|message| match message {
            Message::Rename(value, label) => Some((value.as_str(), label.as_str())),
            _ => None,
        })
        .collect()
}

#[test]
fn a_rename_goes_on_when_its_row_scrolls_back() {
    let mut ui = renaming();

    ui.send([wheel(400.0)]);
    assert!(ui.find("n0").is_none(), "the row left the screen");
    ui.send([wheel(-400.0)]);
    assert!(renames(&ui).is_empty());

    ui.typewrite("y");
    ui.key(Named::Enter);
    assert_eq!(renames(&ui), [("n0", "n0xy")]);
}

#[test]
fn a_swipe_over_the_rows_keeps_a_rename_and_a_tap_confirms_it() {
    let mut ui = renaming();

    ui.swipe(Point::new(100.0, 150.0), Vector::new(0.0, -120.0));
    assert!(renames(&ui).is_empty());

    ui.tap(Point::new(100.0, 100.0));
    assert_eq!(renames(&ui), [("n0", "n0x")]);
}

#[test]
fn a_press_elsewhere_confirms_a_rename_out_of_view() {
    let mut ui = renaming();
    ui.send([wheel(400.0)]);

    let other = ui.find(selector::id("other")).expect("field").center();
    ui.click(other);

    assert_eq!(renames(&ui), [("n0", "n0x")]);

    ui.send([wheel(-400.0)]);
    ui.typewrite("z");
    assert_eq!(
        ui.messages.last(),
        Some(&Message::Other("z".to_owned())),
        "the field keeps the focus"
    );
}

#[test]
fn f2_brings_a_row_out_of_view_back() {
    let mut ui = renaming();
    ui.key(Named::Escape);
    ui.send([wheel(400.0)]);

    ui.key(Named::F2);
    ui.key(Named::End);
    ui.typewrite("z");
    ui.key(Named::Enter);

    assert_eq!(renames(&ui), [("n0", "n0z")]);
}

#[test]
fn the_focus_inside_a_row_follows_it_while_the_tree_scrolls() {
    let mut ui: Live<State, Message> = Live::new(
        (300.0, 200.0),
        nodes(),
        |(nodes, state)| {
            focus::navigation(
                tree_view::tree_view(nodes, state)
                    .height(200.0)
                    .on_event(Message::Tree)
                    .item(|node| {
                        text_input("", "")
                            .id(node.value.clone())
                            .on_input(Message::Other)
                            .into()
                    }),
            )
            .into()
        },
        |_, _| {},
    );
    let field = ui.find(selector::id("n4")).expect("field").center();
    ui.click(field);
    ui.point_at(Point::new(100.0, 100.0));

    ui.send([wheel(60.0)]);

    assert!(ui.find(selector::id("n0")).is_none());
    assert_eq!(ui.find(selector::is_focused()), ui.find(selector::id("n4")));
}

#[test]
fn a_popover_inside_the_popover_of_a_row_shows() {
    let mut ui: Live<State, Message> = Live::new(
        (400.0, 300.0),
        nodes(),
        |(nodes, state)| {
            focus::navigation(
                tree_view::tree_view(nodes, state)
                    .height(200.0)
                    .on_event(Message::Tree)
                    .item(|node| {
                        let open = node.value == "n0";

                        popover::popover(
                            text("Row"),
                            popover::popover(text("Outer"), text("Inner")).open(open),
                        )
                        .open(open)
                        .into()
                    }),
            )
            .into()
        },
        |_, _| {},
    );
    ui.settle();

    assert!(ui.find("Outer").is_some());
    assert!(ui.find("Inner").is_some());
}

/// Whether a page takes the wheel turned over `content`, at its top.
fn page_scrolls(content: fn() -> Element<'static, Message>) -> bool {
    let mut ui = Live::new(
        (400.0, 200.0),
        content,
        |content| {
            scrollable(column![content(), Space::new().height(600.0)])
                .width(Length::Fill)
                .on_scroll(|_| Message::Scrolled)
                .into()
        },
        |_, _| {},
    );
    ui.point_at(Point::new(60.0, 20.0));
    ui.messages.clear();
    ui.send([wheel(50.0)]);

    ui.messages.contains(&Message::Scrolled)
}

#[test]
fn tabs_and_chips_that_fit_leave_the_wheel_to_the_page() {
    assert!(page_scrolls(|| {
        tab_bar::tab_bar(["One", "Two"].map(tab_bar::tab), 0)
            .on_select(Message::Index)
            .into()
    }));
    assert!(page_scrolls(|| {
        chips::choice_chip_bar(["One", "Two"], &[true, false])
            .on_select(Message::Index)
            .into()
    }));
}

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Seven chips in a row too narrow for them, as wide as the window.
fn days() -> Live<usize, Message> {
    Live::new(
        (320.0, 60.0),
        0,
        |_| {
            focus::navigation(chips::choice_chip_bar(DAYS, &[true]).on_select(Message::Index))
                .into()
        },
        |state, message| {
            if let Message::Index(index) = message {
                *state = *index;
            }
        },
    )
}

#[test]
fn the_forward_arrow_stays_away_at_the_end_of_the_chips() {
    let mut ui = days();
    ui.point_at(Point::new(160.0, 20.0));
    ui.send([wheel(2000.0)]);
    ui.settle();

    // The first event after a new layout finds the chip, not the arrow.
    ui.point_at(Point::new(306.0, 20.0));
    ui.rebuild();
    ui.send(iced_test::simulator::click());

    assert_eq!(ui.state, 6);
}

#[test]
fn a_tap_on_an_arrow_scrolls_the_chips() {
    let mut ui = days();

    ui.tap(Point::new(306.0, 20.0));
    ui.settle();

    assert!(ui.messages.is_empty(), "no chip under the arrow is picked");
    ui.tap(Point::new(60.0, 20.0));
    assert_ne!(ui.state, 0, "the row moved");
}

#[test]
fn the_arrows_start_at_the_tab_the_app_selects() {
    let mut ui: Live<usize, Message> = Live::new(
        (400.0, 100.0),
        0,
        |selected| {
            focus::navigation(
                tab_bar::tab_bar(["One", "Two", "Three", "Four"].map(tab_bar::tab), *selected)
                    .on_select(Message::Index),
            )
            .into()
        },
        |state, message| {
            if let Message::Index(index) = message {
                *state = *index;
            }
        },
    );
    let first = ui.find("One").expect("tab").center();
    ui.click(first);
    ui.state = 3;
    ui.rebuild();

    ui.key(Named::ArrowLeft);
    ui.key(Named::Enter);

    assert_eq!(ui.state, 2);
}

/// The kinds of the widgets of `tree`, from the root down.
fn tags(tree: &Tree) -> Vec<iced::advanced::widget::tree::Tag> {
    let mut found = vec![tree.tag];
    found.extend(tree.children.iter().flat_map(tags));
    found
}

#[test]
fn a_radio_tile_keeps_its_state_when_it_is_selected() {
    let tile = |selected| -> Element<'static, Message> {
        list_tile::radio_list_tile(
            toggles::radio(1, Some(selected)).on_change(|_| Message::Scrolled),
        )
        .title("One")
        .into()
    };

    assert!(tags(&Tree::new(tile(0))) == tags(&Tree::new(tile(1))));
}

#[test]
fn a_press_on_the_hidden_part_of_a_draggable_goes_to_its_neighbour() {
    let mut ui: Live<(), Message> = Live::new(
        (300.0, 100.0),
        (),
        |()| {
            let area = draggable::draggable(
                Point::new(60.0, 0.0),
                Space::new().width(80.0).height(100.0),
            )
            .bounded(false)
            .on_move(Message::Moved);

            row![
                iced::widget::container(area).width(100.0).height(100.0),
                button::filled("Next")
                    .on_press(Message::Scrolled)
                    .id("next"),
            ]
            .into()
        },
        |(), _| {},
    );
    let next: Rectangle = ui.find(selector::id("next")).expect("button");

    ui.click(Point::new(110.0, next.center_y()));

    assert_eq!(ui.messages, [Message::Scrolled]);
}

#[test]
fn the_row_scrolls_to_the_chip_the_app_selects() {
    let mut ui: Live<usize, Message> = Live::new(
        (320.0, 60.0),
        0,
        |chosen| {
            let selected: Vec<bool> = (0..DAYS.len()).map(|day| day == *chosen).collect();

            focus::navigation(chips::choice_chip_bar(DAYS, &selected).on_select(Message::Index))
                .into()
        },
        |_, _| {},
    );
    ui.settle();
    ui.state = 6;
    ui.rebuild();
    ui.settle();

    // The last chip took the place of the forward arrow.
    ui.click(Point::new(300.0, 20.0));
    assert_eq!(ui.messages, [Message::Index(6)]);

    // The row stays where the wheel leaves it.
    ui.send([wheel(-2000.0)]);
    ui.settle();
    ui.messages.clear();
    ui.click(Point::new(30.0, 20.0));
    assert_eq!(ui.messages, [Message::Index(0)]);
}
