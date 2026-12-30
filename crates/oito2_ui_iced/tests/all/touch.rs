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

//! Fingers: a tap acts like a click, and a swipe scrolls what overflows
//! without acting on what is under it.

use iced::keyboard::key::Named;
use iced::widget::{Space, column, container, text};
use iced::{Color, Length, Point, Vector};
use iced_test::selector;
use oito2_ui_iced::collections::{
    ListCollection, SelectionController, SelectionMode, SelectionOptions, TreeCollection, TreeNode,
};
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::widget::account_switcher::{account, account_switcher};
use oito2_ui_iced::widget::breadcrumb::{breadcrumb, item};
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::segment_group::{segment, segment_group};
use oito2_ui_iced::widget::{
    alert, button, chips, controls, expandable, pagination, rating, steps, toggles,
};
use oito2_ui_iced::widget::{
    hover_card, list_box, menu, popover, sheet, slider, tab_bar, tree_view,
};
use oito2_ui_iced::{Element, focus};

use crate::live::Live;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Open(bool),
    Item(usize),
    Tab(usize),
    List(list_box::SelectionChange),
    Tree(tree_view::TreeEvent),
    Slide(f32),
    Dismiss,
}

type Ui<S> = Live<S, Message>;

/// A menu of `count` items, which starts open.
fn open_menu(count: usize) -> Ui<(bool, usize)> {
    let mut ui = Live::new(
        (400.0, 300.0),
        (true, count),
        |(open, count)| {
            let items = (0..*count)
                .map(|index| menu::item(format!("Item {index}")).on_press(Message::Item(index)))
                .collect::<Vec<_>>();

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
        |state, message| {
            if let Message::Open(open) = message {
                state.0 = *open;
            }
        },
    );
    ui.settle();
    ui
}

#[test]
fn a_tap_runs_a_menu_item() {
    let mut ui = open_menu(2);
    let item = ui.find("Item 1").expect("item").center();

    ui.tap(item);

    assert!(ui.messages.contains(&Message::Item(1)));
    assert!(!ui.state.0);
}

#[test]
fn a_swipe_scrolls_a_long_menu_without_running_an_item() {
    let mut ui = open_menu(40);
    let item = ui.find("Item 3").expect("item");

    ui.swipe(item.center(), Vector::new(0.0, -60.0));

    assert!(ui.messages.is_empty());

    // The items moved up, so the same place holds a later one.
    ui.tap(item.center());
    assert!(
        ui.messages
            .iter()
            .any(|message| matches!(message, Message::Item(index) if *index > 3))
    );
}

#[test]
fn a_tap_outside_closes_a_menu() {
    let mut ui = open_menu(2);

    ui.tap(Point::new(380.0, 280.0));

    assert_eq!(ui.messages, [Message::Open(false)]);
}

#[test]
fn a_tap_outside_closes_a_popover() {
    let mut ui = Live::new(
        (400.0, 300.0),
        true,
        |open| {
            focus::navigation(
                column![
                    popover::popover(text("Anchor"), text("Panel"))
                        .open(*open)
                        .on_dismiss(Message::Dismiss),
                    Space::new().width(Length::Fill).height(Length::Fill),
                ]
                .padding(20),
            )
            .into()
        },
        |open, message| *open = *message != Message::Dismiss,
    );
    ui.settle();

    ui.tap(Point::new(380.0, 280.0));

    assert_eq!(ui.messages, [Message::Dismiss]);
}

#[test]
fn a_tap_outside_closes_a_hover_card() {
    let mut ui: Ui<()> = Live::new(
        (400.0, 300.0),
        (),
        |()| {
            focus::navigation(
                column![
                    hover_card::hover_card(text("Anchor"), text("Card")),
                    Space::new().width(Length::Fill).height(Length::Fill),
                ]
                .padding(20),
            )
            .into()
        },
        |(), _| {},
    );
    let anchor = ui.find("Anchor").expect("anchor").center();
    ui.point_at(anchor);
    ui.settle();
    assert!(ui.find("Card").is_some());

    ui.tap(Point::new(380.0, 280.0));

    assert!(ui.find("Card").is_none());
}

/// A list box of `count` rows, 120 pixels tall at most.
fn list(count: usize) -> Ui<&'static SelectionController<String>> {
    let rows = (0..count).map(|index| format!("Row {index}"));
    let controller = SelectionController::new(
        ListCollection::new(rows).expect("unique rows"),
        SelectionOptions::default(),
    );

    Live::new(
        (300.0, 300.0),
        Box::leak(Box::new(controller)),
        |controller| {
            focus::navigation(
                list_box::list_box(*controller)
                    .max_height(120.0)
                    .on_change(Message::List),
            )
            .into()
        },
        |_, _| {},
    )
}

#[test]
fn a_tap_selects_a_row_of_a_list_box() {
    let mut ui = list(2);
    let row = ui.find("Row 1").expect("row").center();

    ui.tap(row);

    assert_eq!(ui.messages.len(), 1);
}

#[test]
fn a_swipe_scrolls_a_list_box_without_selecting() {
    let mut ui = list(20);
    let row = ui.find("Row 2").expect("row");

    let next = ui.find("Row 3").expect("row");

    ui.swipe(row.center(), Vector::new(0.0, row.y - next.y));
    assert!(ui.messages.is_empty());

    // The rows moved up by one, so the same place holds the next row.
    ui.tap(row.center());
    assert_eq!(
        ui.messages,
        [Message::List(list_box::SelectionChange::Click {
            value: "Row 3".to_owned(),
            toggle: false,
            extend: false,
        })]
    );
}

/// A tree of 40 rows, 200 pixels tall.
fn tree() -> Ui<(&'static TreeCollection<()>, &'static tree_view::TreeState)> {
    let rows = (0..40)
        .map(|index| TreeNode::leaf(format!("row{index}")))
        .collect();

    Live::new(
        (300.0, 300.0),
        (
            Box::leak(Box::new(TreeCollection::new(rows).expect("unique rows"))),
            Box::leak(Box::new(tree_view::TreeState::new(SelectionMode::Single))),
        ),
        |(tree, state)| {
            focus::navigation(
                tree_view::tree_view(tree, state)
                    .height(200.0)
                    .on_event(Message::Tree),
            )
            .into()
        },
        |_, _| {},
    )
}

#[test]
fn a_swipe_scrolls_a_tree_without_selecting() {
    let mut ui = tree();
    let row = ui.find("row1").expect("row").y;

    ui.swipe(Point::new(100.0, 150.0), Vector::new(0.0, -20.0));
    assert_eq!(ui.find("row1").expect("row").y, row - 20.0);

    ui.swipe(Point::new(100.0, 150.0), Vector::new(0.0, 100.0));
    assert_eq!(ui.find("row1").expect("row").y, row);
    assert!(ui.messages.is_empty());
}

#[test]
fn a_tap_selects_a_row_of_a_tree_that_scrolls() {
    let mut ui = tree();
    let row = ui.find("row1").expect("row").center();

    ui.tap(row);

    assert!(!ui.messages.is_empty());
}

#[test]
fn a_swipe_scrolls_tabs_that_overflow_without_selecting() {
    let mut ui = Live::new(
        (300.0, 100.0),
        (),
        |()| {
            let tabs = (0..12).map(|index| tab_bar::tab(format!("Tab {index}")));

            focus::navigation(
                tab_bar::tab_bar(tabs, 0)
                    .scrollable(true)
                    .on_select(Message::Tab),
            )
            .into()
        },
        |(), _| {},
    );
    let tab = ui.find("Tab 1").expect("tab");

    ui.swipe(tab.center(), Vector::new(-50.0, 0.0));
    assert_eq!(ui.find("Tab 1").expect("tab").x, tab.x - 50.0);
    assert!(ui.messages.is_empty());

    let tab = ui.find("Tab 2").expect("tab").center();
    ui.tap(tab);
    assert_eq!(ui.messages, [Message::Tab(2)]);
}

/// A side sheet with a slider, open.
fn sheet_with_slider() -> Ui<()> {
    let mut ui = Live::new(
        (800.0, 600.0),
        (),
        |()| {
            focus::navigation(sheet::host(
                Space::new().width(Length::Fill).height(Length::Fill),
                Some(
                    sheet::sheet(sheet::content(
                        slider::slider(20.0)
                            .range(0.0, 100.0)
                            .on_change(Message::Slide)
                            .id("slider"),
                    ))
                    .on_dismiss(Message::Dismiss),
                ),
            ))
            .into()
        },
        |(), _| {},
    );
    ui.settle();
    ui
}

#[test]
fn dragging_a_slider_does_not_drag_its_sheet() {
    for finger in [false, true] {
        let mut ui = sheet_with_slider();
        let slider = ui.find(selector::id("slider")).expect("slider");
        let from = Point::new(slider.x + slider.width * 0.2, slider.center_y());
        let by = Vector::new(170.0, 0.0);

        if finger {
            ui.swipe(from, by);
        } else {
            ui.drag(from, by);
        }

        assert!(
            ui.messages
                .iter()
                .any(|message| matches!(message, Message::Slide(_)))
        );
        assert!(!ui.messages.contains(&Message::Dismiss), "finger: {finger}");
    }
}

/// A control that publishes a message when `enabled`.
type Control = fn(bool) -> Element<'static, ()>;

/// The controls, each with the text to tap, or `None` for its middle.
const CONTROLS: [(&str, Option<&str>, Control); 17] = [
    ("account switcher", Some("Ana"), |enabled| {
        let switcher = account_switcher(&Localizations::en(), [account("Ana")], 0).compact(false);

        if enabled {
            switcher.on_open_change(|_| ()).into()
        } else {
            switcher.into()
        }
    }),
    ("breadcrumb", Some("Home"), |enabled| {
        let bar = breadcrumb(&Localizations::en(), ["Home", "Documents"].map(item));

        if enabled {
            bar.on_select(|_| ()).into()
        } else {
            bar.into()
        }
    }),
    ("button", None, |enabled| {
        button::filled("Save")
            .on_press_maybe(enabled.then_some(()))
            .into()
    }),
    ("alert action", Some("Retry"), |enabled| {
        let action = button::text("Retry").on_press_maybe(enabled.then_some(()));

        alert::alert(InfoType::Danger)
            .title("Failed")
            .action_element(action)
            .into()
    }),
    ("check box", None, |enabled| {
        toggles::checkbox(false)
            .on_change(|_| ())
            .enabled(enabled)
            .into()
    }),
    ("radio", None, |enabled| {
        toggles::radio(1, None)
            .on_change(|_| ())
            .enabled(enabled)
            .into()
    }),
    ("switch", None, |enabled| {
        toggles::switch(false)
            .on_toggle(|_| ())
            .enabled(enabled)
            .into()
    }),
    ("check button", Some("Wi-Fi"), |enabled| {
        controls::check_button(
            toggles::checkbox(false).on_change(|_| ()).enabled(enabled),
            "Wi-Fi",
        )
        .into()
    }),
    ("color disk", None, |enabled| {
        controls::color_disk(Color::BLACK, "Black")
            .on_press_maybe(enabled.then_some(()))
            .into()
    }),
    ("segment group", Some("Week"), |enabled| {
        segment_group([segment(0, "Day"), segment(1, "Week")], Some(0))
            .on_change_maybe(enabled.then_some(|_| ()))
            .into()
    }),
    ("segment", Some("Week"), |enabled| {
        segment_group(
            [segment(0, "Day"), segment(1, "Week").enabled(enabled)],
            Some(0),
        )
        .on_change(|_| ())
        .into()
    }),
    ("chip bar", Some("Red"), |enabled| {
        chips::choice_chip_bar(["Red", "Blue"], &[false, false])
            .on_select_maybe(enabled.then_some(|_| ()))
            .into()
    }),
    ("pagination", Some("2"), |enabled| {
        let pagination = pagination::pagination(1, 3);

        if enabled {
            pagination.on_change(|_| ()).into()
        } else {
            pagination.into()
        }
    }),
    ("rating", None, |enabled| {
        rating::rating(0.0)
            .on_change_maybe(enabled.then_some(|_| ()))
            .into()
    }),
    ("steps", Some("One"), |enabled| {
        steps::steps([steps::step("One"), steps::step("Two")], 1)
            .on_select_maybe(enabled.then_some(|_| ()))
            .into()
    }),
    ("expandable", Some("Details"), |enabled| {
        expandable::expandable("Details", text("Content"), false)
            .on_toggle_maybe(enabled.then_some(|_| ()))
            .into()
    }),
    ("tab bar", Some("Files"), |enabled| {
        tab_bar::tab_bar([tab_bar::tab("Home"), tab_bar::tab("Files")], 0)
            .on_select_maybe(enabled.then_some(|_| ()))
            .into()
    }),
];

/// `control` in a window, with the place to tap.
fn show(
    name: &str,
    label: Option<&'static str>,
    control: Control,
    enabled: bool,
) -> (Live<(Control, bool), ()>, Point) {
    let mut ui: Live<(Control, bool), ()> = Live::new(
        (900.0, 300.0),
        (control, enabled),
        |(control, enabled)| {
            let control = container(control(*enabled)).id("control");

            focus::navigation(container(control).padding(20)).into()
        },
        |_, ()| {},
    );
    let place = match label {
        Some(label) => ui.find(label),
        None => ui.find(selector::id("control")),
    };

    assert!(place.is_some(), "{name} is not there");

    (ui, place.unwrap_or_default().center())
}

#[test]
fn a_tap_acts_once_on_every_control() {
    for (name, label, control) in CONTROLS {
        let (mut ui, place) = show(name, label, control, true);

        ui.tap(place);
        assert_eq!(ui.messages.len(), 1, "{name}");
    }
}

#[test]
fn a_disabled_control_ignores_taps_and_keys() {
    for (name, label, control) in CONTROLS {
        let (mut ui, place) = show(name, label, control, false);

        ui.tap(place);
        for key in [Named::Tab, Named::Enter, Named::Space] {
            ui.key(key);
        }
        assert!(ui.messages.is_empty(), "{name}");
    }
}

#[test]
fn a_finger_that_leaves_a_control_does_not_act() {
    for (name, label, control) in CONTROLS {
        let (mut ui, place) = show(name, label, control, true);

        ui.swipe(place, Vector::new(0.0, 120.0));
        assert!(ui.messages.is_empty(), "{name}");
    }
}

#[test]
fn a_disabled_row_ignores_taps() {
    let rows = ListCollection::new(["One", "Two", "Three"].map(str::to_owned))
        .expect("unique rows")
        .with_disabled(|row: &String| row == "Two");
    let list = Box::leak(Box::new(SelectionController::new(
        rows,
        SelectionOptions::default(),
    )));
    let mut ui: Ui<&'static SelectionController<String>> = Live::new(
        (300.0, 300.0),
        list,
        |list| focus::navigation(list_box::list_box(*list).on_change(Message::List)).into(),
        |_, _| {},
    );

    let row = ui.find("Two").expect("row").center();
    ui.tap(row);
    assert!(ui.messages.is_empty());
}
