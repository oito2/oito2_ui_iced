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

//! Widgets in right-to-left text: the order of their parts, the arrow keys,
//! scrolling, and golden snapshots. Run with
//! `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens with
//! `OITO2_UPDATE_GOLDENS=1`.

use oito2_ui_iced_test_utils as support;

use iced::keyboard::key::Named;
use iced::widget::{column, container, text};
use iced::{Event, Length, Point, Rectangle, Vector, mouse};
use iced_test::{selector, simulator};
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::widget::chips::{self, BarStyle};
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::toast::{self, Toast, Toasts};
use oito2_ui_iced::widget::{
    master_detail, segment_group, slider, tab_bar, tags_field, toggle_group,
};
use oito2_ui_iced::{Element, Theme, focus};

use crate::live::Live;

const RTL: ReadingDirection = ReadingDirection::RightToLeft;

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Shows `content` inside the focus navigation, with a margin.
fn page<M: Clone + 'static>(content: impl Into<Element<'static, M>>) -> Element<'static, M> {
    focus::navigation(container(content).padding(16)).into()
}

/// An interface showing `view` of an index, which its messages replace.
fn indexed(
    size: (f32, f32),
    index: usize,
    view: fn(&usize) -> Element<'static, usize>,
) -> Live<usize, usize> {
    Live::new(size, index, view, |state, index| *state = *index)
}

fn bounds<S, M>(live: &mut Live<S, M>, label: &'static str) -> Rectangle {
    live.find(label).expect("the label shows")
}

/// Whether `label` shows fully between the sides of a window `width` wide.
fn inside<M>(live: &mut Live<usize, M>, label: &'static str, width: f32) -> bool {
    live.find(label)
        .is_some_and(|bounds| bounds.x >= 0.0 && bounds.x + bounds.width <= width)
}

fn wheel(delta: f32) -> Event {
    Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: delta },
    })
}

#[test]
fn tabs_run_from_the_right() {
    let mut live = indexed((400.0, 80.0), 0, |selected| {
        page(
            tab_bar::tab_bar(["One", "Two", "Three"].map(tab_bar::tab), *selected)
                .on_select(|index| index)
                .direction(RTL),
        )
    });

    let (one, two) = (bounds(&mut live, "One"), bounds(&mut live, "Two"));
    assert!(one.x > two.x);

    live.key(Named::Tab);
    live.key(Named::ArrowLeft);
    assert_eq!(live.state, 1);
    live.key(Named::ArrowRight);
    assert_eq!(live.state, 0);
}

#[test]
fn a_scrolling_tab_bar_starts_at_the_right() {
    let mut live = indexed((260.0, 80.0), 0, |selected| {
        page(
            tab_bar::tab_bar(DAYS.map(tab_bar::tab), *selected)
                .scrollable(true)
                .on_select(|index| index)
                .direction(RTL),
        )
    });
    assert!(inside(&mut live, "Monday", 260.0));
    assert!(!inside(&mut live, "Sunday", 260.0));

    live.point_at(Point::new(130.0, 36.0));
    live.send([wheel(-2000.0)]);
    assert!(inside(&mut live, "Sunday", 260.0));

    // A finger drags the content with it, back to the first tab.
    live.swipe(Point::new(230.0, 36.0), Vector::new(-200.0, 0.0));
    live.swipe(Point::new(230.0, 36.0), Vector::new(-200.0, 0.0));
    live.swipe(Point::new(230.0, 36.0), Vector::new(-200.0, 0.0));
    live.swipe(Point::new(230.0, 36.0), Vector::new(-200.0, 0.0));
    assert!(inside(&mut live, "Monday", 260.0));
}

#[test]
fn vertical_tabs_stand_at_the_right_of_their_content() {
    let mut live = indexed((500.0, 200.0), 0, |selected| {
        page(
            tab_bar::vertical_tabs(["One", "Two"].map(tab_bar::tab), *selected, text("Page"))
                .on_select(|index| index)
                .direction(RTL),
        )
    });

    let (tab, content) = (bounds(&mut live, "One"), bounds(&mut live, "Page"));
    assert!(tab.x > content.x + content.width);
    assert!(tab.x + tab.width > 440.0, "the label lines up at the right");
}

#[test]
fn groups_run_from_the_right() {
    let mut toggles = indexed((400.0, 80.0), 0, |selected| {
        page(
            toggle_group::toggle_group(
                [
                    toggle_group::item(0, "One"),
                    toggle_group::item(1, "Two"),
                    toggle_group::item(2, "Three"),
                ],
                &[*selected],
            )
            .on_change(|values| values.first().copied().unwrap_or(9))
            .direction(RTL),
        )
    });
    assert!(bounds(&mut toggles, "One").x > bounds(&mut toggles, "Two").x);
    toggles.key(Named::Tab);
    toggles.key(Named::ArrowLeft);
    toggles.key(Named::Space);
    assert_eq!(toggles.state, 1);

    let mut segments = indexed((400.0, 80.0), 0, |selected| {
        page(
            segment_group::segment_group(
                [
                    segment_group::segment(0, "One"),
                    segment_group::segment(1, "Two"),
                    segment_group::segment(2, "Three"),
                ],
                Some(*selected),
            )
            .on_change(|value| value)
            .direction(RTL),
        )
    });
    assert!(bounds(&mut segments, "One").x > bounds(&mut segments, "Two").x);
    segments.key(Named::Tab);
    segments.key(Named::ArrowLeft);
    assert_eq!(segments.state, 1);
}

#[test]
fn a_chip_bar_starts_at_the_right() {
    let mut live = indexed((320.0, 90.0), 0, |_| {
        page(
            chips::choice_chip_bar(DAYS, &[true])
                .on_select(|index| index)
                .direction(RTL),
        )
    });
    live.settle();
    let (left, right) = (Point::new(70.0, 34.0), Point::new(290.0, 34.0));

    live.state = 9;
    live.click(right);
    assert_eq!(live.state, 0, "the first chip is at the right");
    let hidden = live.messages.len();
    live.click(left);
    assert_ne!(live.state, 6, "the last chip is hidden");
    assert!(live.messages.len() > hidden);

    // The forward arrow is at the left.
    live.state = 9;
    live.click(Point::new(32.0, 34.0));
    assert_eq!(live.state, 9);
    live.settle();
    live.click(Point::new(250.0, 34.0));
    assert_ne!(live.state, 0, "the row scrolled forward");

    live.point_at(Point::new(160.0, 34.0));
    live.send([wheel(-2000.0)]);
    live.settle();
    live.click(Point::new(30.0, 34.0));
    assert_eq!(live.state, 6);
}

#[test]
fn chips_wrap_from_the_right() {
    let mut live = indexed((320.0, 200.0), 0, |_| {
        page(
            chips::choice_chip_bar(DAYS, &[true])
                .style(BarStyle::Wrap)
                .on_select(|index| index)
                .direction(RTL),
        )
    });
    let (monday, tuesday) = (bounds(&mut live, "Monday"), bounds(&mut live, "Tuesday"));
    assert!(monday.x > tuesday.x);

    live.click(tuesday.center());
    assert_eq!(live.state, 1);
}

#[test]
fn a_slider_grows_toward_the_left() {
    let mut live: Live<f32, f32> = Live::new(
        (332.0, 80.0),
        0.0,
        |value| {
            page(
                slider::slider(*value)
                    .range(0.0, 10.0)
                    .divisions(10)
                    .on_change(|value| value)
                    .direction(RTL)
                    .id("track"),
            )
        },
        |state, value| *state = *value,
    );
    let track = live.find(selector::id("track")).expect("the track");

    live.click(Point::new(track.x + 12.0, track.center_y()));
    assert!((live.state - 10.0).abs() < 0.01, "{}", live.state);
    live.click(Point::new(track.x + track.width - 12.0, track.center_y()));
    assert!(live.state.abs() < 0.01, "{}", live.state);

    live.key(Named::ArrowLeft);
    assert!((live.state - 1.0).abs() < 0.01, "{}", live.state);
    live.key(Named::ArrowRight);
    live.key(Named::ArrowUp);
    assert!((live.state - 1.0).abs() < 0.01, "{}", live.state);
}

#[test]
fn a_range_slider_starts_at_the_right() {
    let mut live: Live<(f32, f32), (f32, f32)> = Live::new(
        (332.0, 80.0),
        (0.0, 10.0),
        |(start, end)| {
            page(
                slider::range_slider(*start, *end)
                    .range(0.0, 10.0)
                    .divisions(10)
                    .on_change(|start, end| (start, end))
                    .direction(RTL),
            )
        },
        |state, value| *state = *value,
    );

    live.key(Named::Tab);
    live.key(Named::ArrowLeft);
    assert!((live.state.0 - 1.0).abs() < 0.01, "{:?}", live.state);
    live.key(Named::Tab);
    live.key(Named::ArrowRight);
    assert!((live.state.1 - 9.0).abs() < 0.01, "{:?}", live.state);
}

#[test]
fn tags_run_from_the_right() {
    let mut live: Live<Vec<String>, Vec<String>> = Live::new(
        (400.0, 100.0),
        vec!["alpha".to_owned(), "beta".to_owned()],
        |tags| {
            page(
                tags_field::tags_field(tags)
                    .on_change(|tags| tags)
                    .direction(RTL)
                    .id("input"),
            )
        },
        Vec::clone_from,
    );
    let (alpha, beta) = (bounds(&mut live, "alpha"), bounds(&mut live, "beta"));
    let input = live.find(selector::id("input")).expect("the input");
    assert!(alpha.x > beta.x);
    assert!(beta.x > input.x);

    // Right goes back over the tags, Left returns.
    live.click(input.center());
    live.key(Named::ArrowRight);
    live.key(Named::ArrowRight);
    live.key(Named::ArrowLeft);
    live.key(Named::Delete);
    assert_eq!(live.state, ["alpha"]);
}

fn toasts(placement: toast::Placement) -> Toasts<toast::Event> {
    let mut toasts = Toasts::new().with_placement(placement).with_direction(RTL);
    let _ = toasts.push(Toast::new("Saved").with_duration(None));
    toasts
}

fn toaster(toasts: &Toasts<toast::Event>) -> Element<'static, toast::Event> {
    focus::navigation(toast::toaster(
        container(text("Page"))
            .width(Length::Fill)
            .height(Length::Fill),
        toasts,
        &Localizations::en(),
        |event| event,
    ))
    .into()
}

#[test]
fn toasts_mirror_their_corner_and_their_parts() {
    for (placement, right) in [
        (toast::Placement::TopStart, true),
        (toast::Placement::BottomEnd, false),
    ] {
        let mut live = Live::new((600.0, 300.0), toasts(placement), toaster, |_, _| {});
        live.settle();
        let title = bounds(&mut live, "Saved");
        assert_eq!(title.x > 300.0, right, "{placement:?}");

        live.key(Named::Tab);
        let dismiss = live.find(selector::is_focused()).expect("the button");
        assert!(dismiss.x < title.x, "{placement:?}");
    }
}

#[test]
fn right_to_left_light() {
    let content: Element<'static, ()> = column![
        tab_bar::tab_bar(["One", "Two", "Three"].map(tab_bar::tab), 0)
            .on_select(|_| ())
            .direction(RTL),
        toggle_group::toggle_group(
            [
                toggle_group::item(0, "Bold"),
                toggle_group::item(1, "Italic")
            ],
            &[0],
        )
        .on_change(|_| ())
        .direction(RTL),
        segment_group::segment_group(
            [
                segment_group::segment(0, "Day"),
                segment_group::segment(1, "Week")
            ],
            Some(0),
        )
        .on_change(|_| ())
        .direction(RTL),
        chips::choice_chip_bar(DAYS, &[true])
            .on_select(|_| ())
            .direction(RTL),
        chips::choice_chip_bar(DAYS, &[false, true])
            .style(BarStyle::Wrap)
            .on_select(|_| ())
            .direction(RTL),
        slider::slider(30.0)
            .range(0.0, 100.0)
            .label("Volume")
            .value_text(|value| format!("{value:.0}%"))
            .marks([
                slider::mark(0.0).label("Low"),
                slider::mark(100.0).label("High")
            ])
            .on_change(|_| ())
            .direction(RTL),
        tags_field::tags_field(&["alpha", "beta"])
            .label("Tags")
            .clearable(true)
            .on_change(|_| ())
            .direction(RTL),
    ]
    .spacing(16)
    .into();
    let mut toasts = Toasts::new()
        .with_placement(toast::Placement::BottomStart)
        .with_direction(RTL);
    let _ = toasts.push(
        Toast::new("Saved")
            .with_description("The file is on the disk")
            .with_action("Undo", ())
            .with_duration(None),
    );
    let mut ui = simulator::Simulator::with_size(
        support::settings(),
        (400.0, 660.0),
        toast::toaster(
            container(content).padding(16).height(Length::Fill),
            &toasts,
            &Localizations::en(),
            |_| (),
        ),
    );
    let snapshot = ui.snapshot(&Theme::light()).expect("snapshot");

    support::golden!(&snapshot, "right_to_left_light");
}

#[test]
fn the_bar_of_a_detail_page_runs_from_the_right() {
    let mut live = indexed((400.0, 200.0), 0, |_| {
        master_detail::detail_page(text("Body"))
            .title("Title")
            .action(text("Share"))
            .action(text("Delete"))
            .direction(RTL)
            .into()
    });
    let (share, delete) = (bounds(&mut live, "Share"), bounds(&mut live, "Delete"));
    let title = bounds(&mut live, "Title");

    assert!(delete.x < share.x);
    assert!(share.x < title.x);
}
