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

//! Widgets that do nothing cost nothing: no frames out of view and no work
//! for what does not show.

use std::cell::Cell;
use std::time::Instant;

use iced::advanced::widget::Tree;
use iced::keyboard::key::Named;
use iced::widget::{Space, column, scrollable, text};
use iced::window::RedrawRequest;
use iced::{Event, Point, mouse};
use oito2_ui_iced::collections::ListCollection;
use oito2_ui_iced::icon::animated::{self, Mode};
use oito2_ui_iced::widget::autocomplete::autocomplete;
use oito2_ui_iced::widget::{marquee, progress, skeleton, tags_field};
use oito2_ui_iced::{Element, focus};

use crate::live::Live;

/// Asserts that `item` asks for frames while in view, and only then.
fn assert_rests_out_of_view(item: fn() -> Element<'static, ()>) {
    let mut ui: Live<fn() -> Element<'static, ()>, ()> = Live::new(
        (200.0, 100.0),
        item,
        |item| scrollable(column![item(), Space::new().height(600.0)]).into(),
        |_, ()| {},
    );
    ui.point_at(Point::new(10.0, 50.0));
    ui.frame(Instant::now());
    ui.frame(Instant::now());
    assert_eq!(ui.redraw, RedrawRequest::NextFrame, "in view");

    let wheel = |y| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y },
        })
    };
    ui.send([wheel(-300.0)]);
    ui.frame(Instant::now());
    ui.frame(Instant::now());
    assert_ne!(ui.redraw, RedrawRequest::NextFrame, "out of view");

    ui.send([wheel(300.0)]);
    ui.frame(Instant::now());
    assert_eq!(ui.redraw, RedrawRequest::NextFrame, "in view again");
}

#[test]
fn moving_widgets_rest_out_of_view() {
    assert_rests_out_of_view(|| progress::linear_indeterminate().into());
    assert_rests_out_of_view(|| progress::circular_indeterminate().into());
    assert_rests_out_of_view(|| skeleton::text(2).into());
    assert_rests_out_of_view(|| animated::icon(animated::COMPASS).mode(Mode::Repeat).into());
    assert_rests_out_of_view(|| marquee::marquee(text("A long text ".repeat(20))).into());
}

/// The widgets of `tree`.
fn count(tree: &Tree) -> usize {
    1 + tree.children.iter().map(count).sum::<usize>()
}

#[test]
fn a_closed_autocomplete_builds_no_options() {
    let cities: &'static ListCollection<String> = Box::leak(Box::new(
        ListCollection::new((0..500).map(|index| format!("City {index}"))).expect("unique"),
    ));
    let field: Element<'static, String> = autocomplete("City", "city", cities)
        .on_input(|text| text)
        .into();

    assert!(count(&Tree::new(field)) < 100);
}

thread_local! {
    /// How many times the suggestions were searched.
    static SEARCHES: Cell<usize> = const { Cell::new(0) };
}

#[test]
fn moving_the_pointer_over_tags_neither_searches_nor_draws() {
    let mut ui: Live<(), ()> = Live::new(
        (400.0, 200.0),
        (),
        |()| {
            focus::navigation(
                tags_field::tags_field(&["one", "two"])
                    .on_change(|_| ())
                    .suggestions(cities()),
            )
            .into()
        },
        |(), ()| {},
    );
    ui.click(Point::new(300.0, 20.0));
    ui.typewrite("sa");
    ui.key(Named::Shift);
    ui.settle();
    let before = SEARCHES.get();
    assert!(before > 0);

    for x in 0..20 {
        ui.point_at(Point::new(200.0 + x as f32, 190.0));
        assert_eq!(ui.redraw, RedrawRequest::Wait);
    }

    assert_eq!(SEARCHES.get(), before);
}

/// Cities that count how often their labels are read.
fn cities() -> &'static ListCollection<&'static str> {
    Box::leak(Box::new(
        ListCollection::with_value_of(["Salvador", "Santos"], |city| {
            SEARCHES.set(SEARCHES.get() + 1);
            (*city).to_owned()
        })
        .expect("unique"),
    ))
}
