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

//! Keyboard focus: Tab and Shift+Tab traversal, activation with Enter and
//! The keyboard modality, the focus ring of the controls and the focus layer
//! of the collection items, with golden snapshots of the rows of a list, a
//! tree, a menu and a rail. Run with `ICED_TEST_BACKEND=tiny-skia`; refresh
//! the goldens with `OITO2_UPDATE_GOLDENS=1`.

use oito2_ui_iced_test_utils as support;

use iced::keyboard::{self, Modifiers, key::Named};
use iced::widget::{Space, container};
use iced::{Color, Event, Length, Point, Rectangle, Size, mouse, touch};
use iced_test::{selector, simulator};
use oito2_ui_iced::collections::{
    ListCollection, SelectionController, SelectionOptions, TreeCollection,
};
use oito2_ui_iced::date::Date;
use oito2_ui_iced::focus::{self, keyboard_modality, set_keyboard_modality};
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::theme::{Brightness, Contrast, SelectionColors};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::navigation_rail::{self, NavigationRailStyle};
use oito2_ui_iced::widget::{
    angle_slider, button, calendar, chips,
    controls::color_disk,
    floating_panel, list_box, menu, page_indicator, paned_view, rating, segment_group, sheet,
    slider, tab_bar, text_field, toggle_group, toggles,
    tree_view::{self, TreeState},
};
use oito2_ui_iced::{Element, Theme};

type Simulator<'a> = simulator::Simulator<'a, (), Theme>;

fn high_contrast() -> Theme {
    Theme::base(Brightness::Light, Accent::Blue.color(), Contrast::High)
}

/// `content` over the surface color, under the focus navigation.
fn root<'a>(content: impl Into<Element<'a, ()>>) -> Element<'a, ()> {
    focus::navigation(
        container(content)
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|theme: &Theme| container::background(theme.roles().surface)),
    )
    .into()
}

fn press(key: Named, modifiers: Modifiers) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.into(),
        modified_key: key.into(),
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    })
}

fn image(ui: &mut Simulator<'_>, theme: &Theme, name: &str) -> support::Image {
    support::pixels(&ui.snapshot(theme).expect("snapshot"), name)
}

#[test]
fn the_modality_follows_the_navigation_keys_and_the_pointer() {
    set_keyboard_modality(false);
    let mut ui = Simulator::with_settings(support::settings(), root(Space::new()));

    ui.simulate([Event::Mouse(mouse::Event::CursorMoved {
        position: Point::ORIGIN,
    })]);
    assert!(!keyboard_modality(), "starts off");

    for key in [
        Named::Tab,
        Named::ArrowUp,
        Named::ArrowDown,
        Named::ArrowLeft,
        Named::ArrowRight,
        Named::Home,
        Named::End,
        Named::PageUp,
        Named::PageDown,
    ] {
        for modifiers in [Modifiers::empty(), Modifiers::SHIFT, Modifiers::CTRL] {
            set_keyboard_modality(false);
            ui.simulate([press(key, modifiers)]);
            assert!(keyboard_modality(), "{key:?} with {modifiers:?}");
        }
    }

    for event in [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        Event::Touch(touch::Event::FingerPressed {
            id: touch::Finger(0),
            position: Point::ORIGIN,
        }),
    ] {
        set_keyboard_modality(true);
        ui.simulate([event.clone()]);
        assert!(!keyboard_modality(), "{event:?}");
    }
}

#[test]
fn other_input_keeps_the_modality() {
    let mut ui = Simulator::with_settings(support::settings(), root(Space::new()));

    for on in [false, true] {
        set_keyboard_modality(on);

        for event in [
            Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(5.0, 5.0),
            }),
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
            }),
            press(Named::Enter, Modifiers::empty()),
            press(Named::Space, Modifiers::empty()),
            press(Named::Escape, Modifiers::empty()),
            press(Named::Shift, Modifiers::SHIFT),
        ] {
            ui.simulate([event.clone()]);
            assert_eq!(keyboard_modality(), on, "{event:?}");
        }

        ui.typewrite("a");
        assert_eq!(keyboard_modality(), on, "a letter");
    }
}

fn open_menu() -> Element<'static, ()> {
    root(
        menu::anchor(
            button::filled("Menu").on_press(()),
            [
                menu::item("First").on_press(()),
                menu::item("Second").on_press(()),
                menu::item("Third").on_press(()),
            ],
        )
        .open(true),
    )
}

#[test]
fn the_events_an_overlay_captures_change_the_modality() {
    set_keyboard_modality(false);
    let mut ui = Simulator::with_settings(support::settings(), open_menu());

    ui.tap_key(Named::ArrowDown);
    assert!(keyboard_modality());

    ui.click("Second").expect("the item");
    assert!(!keyboard_modality());
}

#[test]
fn a_text_field_shows_its_focus_border_without_the_modality() {
    set_keyboard_modality(false);
    let mut ui = Simulator::with_settings(
        support::settings(),
        root(text_field::text_field("Name", "").on_input(|_| ())),
    );
    let theme = Theme::light();
    let before = image(&mut ui, &theme, "field_before");

    ui.click("Name").expect("the field");
    assert!(!keyboard_modality());
    let after = image(&mut ui, &theme, "field_after");

    assert!(support::difference(&before, &after) > 0.0);
}

/// The controls and navigation items, which show the focus ring.
fn controls() -> Vec<(&'static str, Element<'static, ()>)> {
    let date = Date::new(2026, 11, 17).expect("date");

    vec![
        ("button", button::filled("Save").on_press(()).into()),
        (
            "checkbox",
            toggles::checkbox(false).on_change(|_| ()).into(),
        ),
        ("radio", toggles::radio(1, Some(2)).on_change(|_| ()).into()),
        ("switch", toggles::switch(false).on_toggle(|_| ()).into()),
        ("slider", slider::slider(0.3).on_change(|_| ()).into()),
        (
            "range slider",
            slider::range_slider(0.2, 0.6).on_change(|_, _| ()).into(),
        ),
        (
            "angle slider",
            angle_slider::angle_slider(30.0).on_change(|_| ()).into(),
        ),
        ("rating", rating::rating(3.0).on_change(|_| ()).into()),
        (
            "toggle group",
            toggle_group::toggle_group(
                [toggle_group::item(1, "One"), toggle_group::item(2, "Two")],
                &[1],
            )
            .on_change(|_| ())
            .into(),
        ),
        (
            "segment group",
            segment_group::segment_group(
                [
                    segment_group::segment(1, "One"),
                    segment_group::segment(2, "Two"),
                ],
                Some(1),
            )
            .on_change(|_| ())
            .into(),
        ),
        (
            "tabs",
            tab_bar::tab_bar([tab_bar::tab("One"), tab_bar::tab("Two")], 0)
                .on_select(|_| ())
                .into(),
        ),
        (
            "rail",
            navigation_rail::navigation_rail(rail_items(), Some(0))
                .on_select(|_| ())
                .into(),
        ),
        (
            "chips",
            chips::choice_chip_bar(["One", "Two"], &[true, false])
                .on_select(|_| ())
                .into(),
        ),
        (
            "calendar",
            calendar::calendar(date).on_select(|_| ()).into(),
        ),
        (
            "color disk",
            color_disk(Color::from_rgb8(200, 30, 30), "Red")
                .on_press(())
                .into(),
        ),
        (
            "page indicator",
            page_indicator::page_indicator(4, 1)
                .on_select(|_| ())
                .into(),
        ),
        (
            "pane handle",
            paned_view::paned_view("Pane", "Page", 120.0)
                .min_pane_size(100.0)
                .min_page_size(100.0)
                .on_resize(|_| ())
                .into(),
        ),
        (
            "sheet handle",
            sheet::host(
                Space::new().width(Length::Fill).height(Length::Fill),
                Some(sheet::sheet("Sheet").side(sheet::Side::Bottom).snap_points(
                    [0.3, 0.8],
                    0,
                    |_| (),
                )),
            ),
        ),
        (
            "floating panel",
            floating_panel::floating_panel(
                floating_panel::PanelState::new(Rectangle::new(
                    Point::new(20.0, 20.0),
                    Size::new(240.0, 160.0),
                )),
                "Panel",
                "Content",
            )
            .on_change(|_| ())
            .into(),
        ),
    ]
}

#[test]
fn a_control_shows_the_ring_only_with_the_modality() {
    let theme = Theme::light();

    for (name, control) in controls() {
        set_keyboard_modality(false);
        let mut ui = Simulator::with_size(support::settings(), (420.0, 420.0), root(control));
        let plain = image(&mut ui, &theme, "plain");

        ui.tap_key(Named::Tab);
        assert!(ui.find(selector::is_focused()).is_ok(), "{name}: the focus");
        let ringed = image(&mut ui, &theme, "ringed");
        assert!(support::difference(&plain, &ringed) > 0.0, "{name}: on");

        set_keyboard_modality(false);
        let hidden = image(&mut ui, &theme, "hidden");
        assert!(support::difference(&plain, &hidden) <= 0.0, "{name}: off");
    }
}

fn rail_items() -> [navigation_rail::NavigationItem<'static>; 3] {
    [
        navigation_rail::item(lucide::HOUSE, "Home"),
        navigation_rail::item(lucide::STAR, "Starred"),
        navigation_rail::item(lucide::TRASH, "Trash"),
    ]
}

fn fruits() -> SelectionController<&'static str> {
    SelectionController::with_values(
        ListCollection::new(["Apple", "Banana", "Cherry"]).expect("unique fruits"),
        SelectionOptions::default(),
        ["Apple"],
    )
}

fn files() -> (TreeCollection<()>, TreeState) {
    let tree = TreeCollection::from_paths(["alpha.txt", "beta.txt", "gamma.txt"], "/");
    let state = TreeState::default().with_selected(["alpha.txt"]);

    (tree, state)
}

/// Checks that the color of `image` at `point` is `expected`, within the
/// rounding of a translucent layer.
fn assert_color(image: &support::Image, point: Point, expected: Color, name: &str) {
    let actual = support::pixel_at(image, point, SIZE.0).into_rgba8();
    let expected = expected.into_rgba8();

    assert!(
        actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 2),
        "{name} at {point:?}: {actual:?}, expected {expected:?}"
    );
}

const SIZE: (f32, f32) = (240.0, 200.0);

/// Checks the row of `label`, whose right edge is at `right`: the layer it
/// is filled with and the ring at its edge.
fn check_row(
    ui: &mut Simulator<'_>,
    theme: &Theme,
    label: &'static str,
    right: f32,
    fill: Color,
    ring: bool,
    name: &str,
) {
    let y = ui.find(label).expect("the row").bounds().center_y();
    let image = image(ui, theme, "rows");
    let edge = if ring { theme.focus_ring() } else { fill };

    assert_color(&image, Point::new(right - 8.0, y), fill, name);
    assert_color(&image, Point::new(right - 1.0, y), edge, name);
}

#[test]
fn rows_show_the_focus_layer_and_the_ring_only_at_high_contrast() {
    let fruits = fruits();
    let (tree, tree_state) = files();

    for theme in [Theme::light(), Theme::dark(), high_contrast()] {
        let roles = theme.roles();
        let ring = roles.high_contrast;
        let colors = SelectionColors::over(roles.surface, roles);
        let list = || root(list_box::list_box(&fruits).on_change(|_| ()));
        let files = || root(tree_view::tree_view(&tree, &tree_state).on_event(|_| ()));
        let views = [
            ("list", list(), ["Apple", "Banana"], SIZE.0 - 16.0),
            ("tree", files(), ["alpha.txt", "beta.txt"], 0.0),
        ];

        for (name, view, [first, second], right) in views {
            set_keyboard_modality(false);
            let mut ui = Simulator::with_size(support::settings(), SIZE, view);
            let right = if right > 0.0 {
                right
            } else {
                row_end(&mut ui, &theme, first)
            };

            check_row(&mut ui, &theme, first, right, colors.selection, false, name);
            check_row(&mut ui, &theme, second, right, roles.surface, false, name);

            ui.tap_key(Named::Tab);
            let both = colors.focused_selection;
            check_row(&mut ui, &theme, first, right, both, ring, name);

            ui.tap_key(Named::ArrowDown);
            let focused = colors.selection;
            check_row(&mut ui, &theme, first, right, focused, false, name);
            check_row(&mut ui, &theme, second, right, focused, ring, name);

            set_keyboard_modality(false);
            check_row(&mut ui, &theme, second, right, roles.surface, false, name);
        }
    }
}

/// The right edge of the filled row of `label`.
fn row_end(ui: &mut Simulator<'_>, theme: &Theme, label: &'static str) -> f32 {
    let y = ui.find(label).expect("the row").bounds().center_y();
    let image = image(ui, theme, "end");
    let surface = support::pixel_at(&image, Point::new(SIZE.0 - 1.0, y), SIZE.0);

    (0..SIZE.0 as u16)
        .rev()
        .map(f32::from)
        .find(|x| support::pixel_at(&image, Point::new(*x, y), SIZE.0) != surface)
        .map_or(SIZE.0, |x| x + 1.0)
}

#[test]
fn a_menu_item_shows_the_focus_layer_and_the_ring_only_at_high_contrast() {
    for theme in [Theme::light(), Theme::dark(), high_contrast()] {
        let roles = theme.roles();
        let colors = SelectionColors::over(roles.surface_container, roles);

        set_keyboard_modality(false);
        let mut ui = Simulator::with_size(support::settings(), SIZE, open_menu());
        let item = ui.find("First").expect("the item").bounds();
        let start = item.x - oito2_ui_iced::appearance::spacing().md;
        let inside = Point::new(start + 6.0, item.center_y());
        let edge = Point::new(start + 1.0, item.center_y());

        ui.tap_key(Named::ArrowDown);
        let shown = image(&mut ui, &theme, "shown");
        assert_color(&shown, inside, colors.selection, "focused");
        assert_color(
            &shown,
            edge,
            if roles.high_contrast {
                theme.focus_ring()
            } else {
                colors.selection
            },
            "edge",
        );

        set_keyboard_modality(false);
        let hidden = image(&mut ui, &theme, "hidden");
        assert_color(&hidden, inside, roles.surface_container, "off");
    }
}

/// Snapshots `view` after Tab and after an arrow that moves the focus off
/// the selected item.
fn goldens(name: &str, theme: &Theme, view: Element<'_, ()>) {
    set_keyboard_modality(false);
    let mut ui = Simulator::with_size(support::settings(), SIZE, view);

    ui.tap_key(Named::Tab);
    support::golden!(
        &ui.snapshot(theme).expect("snapshot"),
        &format!("focus_{name}_selected")
    );

    ui.tap_key(Named::ArrowDown);
    support::golden!(
        &ui.snapshot(theme).expect("snapshot"),
        &format!("focus_{name}_moved")
    );
}

#[test]
fn row_goldens() {
    let fruits = fruits();
    let (tree, tree_state) = files();

    for (suffix, theme) in [("", Theme::light()), ("_high_contrast", high_contrast())] {
        goldens(
            &format!("list{suffix}"),
            &theme,
            root(list_box::list_box(&fruits).on_change(|_| ())),
        );
        goldens(
            &format!("tree{suffix}"),
            &theme,
            root(tree_view::tree_view(&tree, &tree_state).on_event(|_| ())),
        );
        goldens(
            &format!("rail{suffix}"),
            &theme,
            root(
                navigation_rail::navigation_rail(rail_items(), Some(0))
                    .style(NavigationRailStyle::LabelledExtended)
                    .on_select(|_| ()),
            ),
        );
    }
}

#[test]
fn menu_goldens() {
    for (suffix, theme) in [("", Theme::light()), ("_high_contrast", high_contrast())] {
        set_keyboard_modality(false);
        let mut ui = Simulator::with_size(support::settings(), SIZE, open_menu());

        ui.tap_key(Named::ArrowDown);
        support::golden!(
            &ui.snapshot(&theme).expect("snapshot"),
            &format!("focus_menu{suffix}")
        );
    }
}
