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

//! Usage bars, sparklines and property lists, with golden snapshots. Run
//! with `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens with
//! `OITO2_UPDATE_GOLDENS=1`.

use std::time::Instant;

use oito2_ui_iced_test_utils as support;

use iced::keyboard::key::Named;
use iced::widget::{column, container, row};
use iced::{Element as IcedElement, Point, Rectangle};
use iced_test::{selector, simulator};
use oito2_ui_iced::density::{self, InputDensity};
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::property_list::{
    group, grouped_property_list, property, property_element, property_list,
};
use oito2_ui_iced::widget::sparkline::{SparklineType, sparkline};
use oito2_ui_iced::widget::status_pill::status_pill;
use oito2_ui_iced::widget::usage_bar::{usage_bar, usage_bar_bytes};
use oito2_ui_iced::{Element, Theme, focus};

use crate::live::Live;

type Simulator<'a> = simulator::Simulator<'a, (), Theme>;

fn show(width: f32, view: impl Into<Element<'static, ()>>) -> Simulator<'static> {
    simulator::Simulator::with_size(support::settings(), (width, 400.0), view)
}

fn find(ui: &mut Simulator<'_>, text: &str) -> Rectangle {
    let found = ui.find(text);
    assert!(found.is_ok(), "{text} is not there");

    found.expect("text").bounds()
}

#[test]
fn a_usage_bar_shows_its_title_and_amounts() {
    let en = Localizations::en();
    let mut ui = show(
        300.0,
        column![
            usage_bar(&en, 0.5).title("Seats"),
            usage_bar_bytes(&en, 11_200_000_000, 15_000_000_000).title("Storage"),
            usage_bar(&en, 0.95).label("Nearly full"),
        ],
    );

    let title = find(&mut ui, "Seats");
    let label = find(&mut ui, "50%");
    assert_eq!(title.x, 0.0);
    assert_eq!(label.x + label.width, 300.0);
    find(&mut ui, "11.2 GB of 15 GB");
    // Without a title the label is at the start.
    assert_eq!(find(&mut ui, "Nearly full").x, 0.0);
}

#[test]
fn a_long_title_leaves_room_for_the_amounts() {
    let title = "The shared storage of the whole organization in the cloud";
    let mut ui = show(
        200.0,
        usage_bar(&Localizations::en(), 0.5)
            .title(title)
            .compact(true),
    );

    let label = find(&mut ui, "50%");
    assert_eq!(label.x + label.width, 200.0);
}

fn details() -> Element<'static, ()> {
    property_list(
        &Localizations::en(),
        [
            property("Size", "2.4 MB"),
            property("Location", "/home/ana/report.pdf").copyable(true),
        ],
    )
    .into()
}

#[test]
fn the_values_line_up_after_the_widest_label() {
    let mut ui = show(400.0, details());
    let (size, location) = (find(&mut ui, "Size"), find(&mut ui, "Location"));
    let (first, second) = (
        find(&mut ui, "2.4 MB"),
        find(&mut ui, "/home/ana/report.pdf"),
    );

    assert_eq!(size.x, location.x);
    assert_eq!(first.x, second.x);
    assert!(first.x > location.x + location.width);
    assert_eq!(first.y, size.y);
}

#[test]
fn a_narrow_list_stacks_the_labels_above_the_values() {
    let mut ui = show(300.0, details());
    let (label, value) = (find(&mut ui, "Size"), find(&mut ui, "2.4 MB"));

    assert_eq!(value.x, 0.0);
    assert!(value.y >= label.y + label.height);
}

#[test]
fn long_labels_take_at_most_their_share() {
    let label = "A label that is much longer than the values beside it";
    let mut ui = show(
        400.0,
        property_list(&Localizations::en(), [property(label, "Value")]),
    );

    let value = find(&mut ui, "Value");
    assert_eq!(value.x, 400.0 * 0.4 + 12.0);
}

#[test]
fn the_labels_can_end_beside_the_values_and_read_right_to_left() {
    let list = || {
        property_list(
            &Localizations::en(),
            [property("Size", "2.4 MB"), property("Location", "Home")],
        )
    };

    let mut ui = show(400.0, list().labels_at_end(true));
    let (size, location) = (find(&mut ui, "Size"), find(&mut ui, "Location"));
    assert!((size.x + size.width - location.x - location.width).abs() < 0.01);
    assert!(size.x > location.x);

    let mut ui = show(400.0, list().direction(ReadingDirection::RightToLeft));
    let (label, value) = (find(&mut ui, "Location"), find(&mut ui, "Home"));
    assert!((label.x + label.width - 400.0).abs() < 0.01);
    assert!(value.x + value.width < label.x);
}

/// A property list in a window, which counts the copies.
fn copying() -> Live<(), ()> {
    Live::new(
        (400.0, 200.0),
        (),
        |()| {
            let list: IcedElement<'static, (), Theme> = property_list(
                &Localizations::en(),
                [
                    property("Name", "report.pdf").copyable(true),
                    property_element("State", status_pill("Synced")).copy_text("synced"),
                ],
            )
            .on_copied(())
            .into();

            focus::navigation(container(list).id("list")).into()
        },
        |(), ()| {},
    )
}

/// Whether the copy button of the row at `y` is drawn.
fn shows_button(ui: &mut Live<(), ()>, y: f32) -> bool {
    let theme = Theme::light();
    ui.frame(Instant::now());
    let pixel = ui.screenshot(&theme);
    let empty = pixel(Point::new(399.0, 199.0));

    (372..400)
        .any(|x| (-8..8).any(|offset| pixel(Point::new(x as f32, y + offset as f32)) != empty))
}

#[test]
fn the_copy_button_shows_while_the_pointer_is_over_its_row() {
    let mut ui = copying();
    let name = ui.find("Name").expect("label").center();
    let state = ui.find("State").expect("label").center();

    ui.point_at(Point::new(200.0, 190.0));
    assert!(!shows_button(&mut ui, name.y));

    ui.point_at(name);
    assert!(shows_button(&mut ui, name.y));
    assert!(!shows_button(&mut ui, state.y));

    ui.point_at(state);
    assert!(!shows_button(&mut ui, name.y));

    ui.click(Point::new(386.0, name.y));
    assert_eq!(ui.clipboard.0.as_deref(), Some("report.pdf"));
    assert_eq!(ui.messages.len(), 1);
}

#[test]
fn the_copy_button_shows_with_the_focus_and_copies_with_enter() {
    let mut ui = copying();
    let state = ui.find("State").expect("label").center();
    assert!(!shows_button(&mut ui, state.y));

    ui.key(Named::Tab);
    ui.key(Named::Tab);
    assert!(shows_button(&mut ui, state.y));

    ui.key(Named::Enter);
    assert_eq!(ui.clipboard.0.as_deref(), Some("synced"));
}

#[test]
fn the_copy_button_always_shows_with_touch() {
    density::set(InputDensity::Touch);
    let mut ui = copying();
    let name = ui.find("Name").expect("label").center();

    assert!(shows_button(&mut ui, name.y));
    ui.tap(Point::new(376.0, name.y));
    assert_eq!(ui.clipboard.0.as_deref(), Some("report.pdf"));
    density::set(InputDensity::Pointer);
}

#[test]
fn only_a_property_with_a_text_to_copy_has_a_button() {
    let mut ui = show(
        400.0,
        property_list(
            &Localizations::en(),
            [
                property("Size", "2.4 MB"),
                property_element("State", status_pill("Synced")).copyable(true),
            ],
        ),
    );
    ui.tap_key(Named::Tab);

    assert!(ui.find(selector::is_focused()).is_err());
}

fn catalog() -> Element<'static, ()> {
    let en = Localizations::en();
    let values = [3.0, 5.0, f64::NAN, 4.0, 8.0, 6.0, 7.0, 2.0, 5.5];
    let changes = [3.0, -2.0, 4.0, 1.0, -4.0, 2.0, 5.0, -1.0];
    let bars = column![
        usage_bar(&en, 0.42).title("Memory"),
        usage_bar_bytes(&en, 11_200_000_000, 15_000_000_000).title("Storage"),
        usage_bar(&en, 12.0).total(10.0).title("Seats"),
        usage_bar(&en, 0.95).title("Disk").compact(true),
    ]
    .spacing(12)
    .width(240);
    let charts = column![
        sparkline(values).show_last(true),
        sparkline(values)
            .kind(SparklineType::Area)
            .tone(InfoType::Success)
            .show_min(true)
            .show_max(true),
        sparkline(changes)
            .kind(SparklineType::Bars)
            .tone(InfoType::Warning),
        row![
            sparkline([5.0]).width(40),
            sparkline([5.0, 5.0]).width(60),
            sparkline([5.0, 5.0]).kind(SparklineType::Bars).width(60),
            sparkline([]).width(40),
        ]
        .spacing(8),
    ]
    .spacing(12)
    .width(240);
    let details = grouped_property_list(
        &en,
        [
            group([
                property("Name", "report.pdf"),
                property("Location", "/home/ana/documents/report.pdf").copyable(true),
            ])
            .heading("General"),
            group([
                property_element("State", status_pill("Synced").kind(InfoType::Success)),
                property("Owner", "Ana"),
            ])
            .heading("Sharing"),
        ],
    );

    column![
        row![bars, charts].spacing(32),
        container(details).id("list")
    ]
    .spacing(24)
    .padding(16)
    .into()
}

fn snapshot(theme: &Theme, name: &str) {
    let mut ui: Simulator<'_> =
        simulator::Simulator::with_size(support::settings(), (544.0, 400.0), catalog());
    let location = find(&mut ui, "Location").center();
    ui.point_at(location);
    let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
        position: location,
    })]);
    let snapshot = ui.snapshot(theme).expect("snapshot");

    support::golden!(&snapshot, name);
}

#[test]
fn data_widgets_light() {
    snapshot(&Theme::light(), "data_widgets_light");
}

#[test]
fn data_widgets_dark() {
    snapshot(&Theme::dark(), "data_widgets_dark");
}

#[test]
fn data_widgets_light_high_contrast() {
    let theme = Theme::base(Brightness::Light, Accent::default().color(), Contrast::High);

    snapshot(&theme, "data_widgets_light_high_contrast");
}
