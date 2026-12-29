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

//! Widgets that clip their content stay inside the scrollable around them.

use std::time::{Duration, Instant};

use iced::widget::{Space, column, container, scrollable};
use iced::{Color, Event, Length, Point, mouse};
use oito2_ui_iced::widget::diagonal_clip::{DiagonalCorner, diagonal_clip};
use oito2_ui_iced::widget::swap::SwapEffect;
use oito2_ui_iced::widget::{avatar, carousel, draggable, expandable, splitter, swap};
use oito2_ui_iced::{Element, Theme};

use crate::live::Live;

/// A red block of 120 pixels.
fn block() -> Element<'static, ()> {
    container(Space::new())
        .width(Length::Fill)
        .height(120.0)
        .style(|_: &Theme| iced::widget::container::background(Color::from_rgb(1.0, 0.0, 0.0)))
        .into()
}

/// The view of a widget, given whether it changed.
type Item = fn(bool) -> Element<'static, ()>;

/// Asserts that `item`, partly scrolled out of a scrollable that starts at
/// 60 pixels, paints nothing above it, `after` its change.
fn assert_clipped(item: Item, after: Duration) {
    let mut ui = Live::new(
        (300.0, 260.0),
        (item, false),
        |(item, changed)| {
            column![
                Space::new().height(60.0),
                scrollable(column![item(*changed), Space::new().height(600.0)]).height(200.0),
            ]
            .into()
        },
        |_, ()| {},
    );
    let start = Instant::now();

    ui.point_at(Point::new(100.0, 100.0));
    ui.send([Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -90.0 },
    })]);
    ui.frame(start);
    ui.state.1 = true;
    ui.rebuild();
    ui.frame(start);
    std::thread::sleep(after);
    ui.frame(Instant::now());

    let color = ui.screenshot(&Theme::light());

    assert_eq!(color(Point::new(100.0, 70.0)), [255, 0, 0], "inside");
    assert_ne!(color(Point::new(100.0, 40.0)), [255, 0, 0], "above");
}

#[test]
fn a_carousel_stays_inside() {
    let item: Item = |_| {
        carousel::carousel(&carousel::Controller::new(), [block()])
            .height(120.0)
            .navigation_controls(false)
            .page_indicator(false)
            .into()
    };

    assert_clipped(item, Duration::ZERO);
}

#[test]
fn a_diagonal_clip_stays_inside() {
    let item: Item = |_| {
        container(diagonal_clip(DiagonalCorner::BottomLeft, block()))
            .height(120.0)
            .into()
    };

    assert_clipped(item, Duration::ZERO);
}

#[test]
fn a_draggable_stays_inside() {
    let item: Item = |_| {
        container(draggable::draggable(Point::ORIGIN, block()))
            .height(120.0)
            .into()
    };

    assert_clipped(item, Duration::ZERO);
}

#[test]
fn a_splitter_that_overflows_stays_inside() {
    let item: Item = |_| {
        let state: &'static splitter::State = Box::leak(Box::new(splitter::State::new()));

        container(splitter::splitter(
            state,
            vec![
                splitter::pane(block()).min_size(250.0),
                splitter::pane(block()).min_size(250.0),
            ],
        ))
        .height(120.0)
        .into()
    };

    assert_clipped(item, Duration::ZERO);
}

#[test]
fn an_expanding_section_stays_inside() {
    let item: Item = |expanded| expandable::expandable("Title", block(), expanded).into();

    assert_clipped(item, Duration::from_millis(100));
}

#[test]
fn a_flipping_swap_stays_inside() {
    let item: Item = |swapped| {
        swap::swap(swapped, block(), block())
            .effect(SwapEffect::Flip)
            .duration(Duration::from_secs(1))
            .into()
    };

    assert_clipped(item, Duration::from_millis(100));
}

#[test]
fn the_status_of_a_cut_avatar_stays_inside() {
    let mut ui: Live<(), ()> = Live::new(
        (200.0, 200.0),
        (),
        |()| {
            column![
                scrollable(column![
                    avatar::avatar()
                        .name("Ada")
                        .size(100.0)
                        .status(avatar::Status::Online),
                    Space::new().height(300.0),
                ])
                .height(50.0),
            ]
            .into()
        },
        |(), ()| {},
    );
    let theme = Theme::light();
    let color = ui.screenshot(&theme);
    let [r, g, b, _] = theme.roles().surface.into_rgba8();

    for y in 52..104 {
        for x in 0..110 {
            assert_eq!(color(Point::new(x as f32, y as f32)), [r, g, b], "{x} {y}");
        }
    }
}
