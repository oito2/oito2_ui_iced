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

//! Splitters and paned views: initial layout, dragging with the pointer,
//! keyboard resizing, collapsing, the resize cursor and golden snapshots.
//! Run with `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens with
//! `OITO2_UPDATE_GOLDENS=1`.

use oito2_ui_iced_test_utils as support;

use crate::live::Live;

use iced::keyboard::key::Named;
use iced::mouse::{self, Interaction};
use iced::widget::{column, container, text};
use iced::{Event, Length, Point, Rectangle};
use iced_test::{selector, simulator};
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::paned_view::{self, Side};
use oito2_ui_iced::widget::splitter::{self, Axis};
use oito2_ui_iced::{Element, Theme, focus};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Split(splitter::State),
    Resized(f32),
    Collapsed(bool),
}

type Simulator<'a> = simulator::Simulator<'a, Message, Theme>;

/// A filled box with `label` and the widget id `id`.
fn block(id: &'static str, label: &'static str) -> Element<'static, Message> {
    container(text(label))
        .id(id)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn bounds(ui: &mut Simulator<'_>, id: &'static str) -> Rectangle {
    ui.find(selector::id(id)).expect("widget exists").bounds()
}

fn focused(ui: &mut Simulator<'_>) -> Option<Rectangle> {
    ui.find(selector::is_focused())
        .ok()
        .map(|target| target.bounds())
}

/// Moves the pointer to `position`.
fn move_to(ui: &mut Simulator<'_>, position: Point) {
    ui.point_at(position);
    let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
}

/// Presses at `from`, moves by `delta` and releases.
fn drag(ui: &mut Simulator<'_>, from: Point, delta: iced::Vector) {
    ui.point_at(from);
    let to = from + delta;
    let _ = ui.simulate([Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    ))]);
    move_to(ui, from + delta * 0.5);
    move_to(ui, to);
    let _ = ui.simulate([Event::Mouse(mouse::Event::ButtonReleased(
        mouse::Button::Left,
    ))]);
}

fn messages(ui: Simulator<'_>) -> Vec<Message> {
    ui.into_messages().collect()
}

/// The last splitter state among `messages`.
fn last_state(messages: &[Message]) -> splitter::State {
    messages
        .iter()
        .rev()
        .find_map(|message| match message {
            Message::Split(state) => Some(state.clone()),
            Message::Resized(_) | Message::Collapsed(_) => None,
        })
        .expect("a splitter state was published")
}

/// The last pane size among `messages`.
fn last_size(messages: &[Message]) -> f32 {
    messages
        .iter()
        .rev()
        .find_map(|message| match message {
            Message::Resized(size) => Some(*size),
            Message::Split(_) | Message::Collapsed(_) => None,
        })
        .expect("a pane size was published")
}

/// Three panes: a quarter of at least 100 pixels that collapses, a nested
/// vertical splitter, and a pane of at least 100 pixels.
fn three(state: &splitter::State) -> Element<'static, Message> {
    focus::navigation(
        splitter::splitter(
            state,
            vec![
                splitter::pane(block("a", "A"))
                    .fraction(0.25)
                    .min_size(100.0)
                    .collapsible(true),
                splitter::pane(block("b", "B")),
                splitter::pane(block("c", "C")).min_size(100.0),
            ],
        )
        .on_change(Message::Split),
    )
    .into()
}

fn three_ui(state: &splitter::State) -> Simulator<'_> {
    Simulator::with_size(support::settings(), (602.0, 300.0), three(state))
}

#[test]
fn panes_start_from_their_fractions() {
    let state = splitter::State::new();
    let mut ui = three_ui(&state);

    assert_eq!(bounds(&mut ui, "a").width, 150.0);
    assert!((bounds(&mut ui, "c").width - 225.0).abs() < 0.01);
    assert_eq!(bounds(&mut ui, "b").x, 151.0);
}

#[test]
fn dragging_a_divider_resizes_both_panes_within_their_limits() {
    let state = splitter::State::new();
    let mut ui = three_ui(&state);
    drag(
        &mut ui,
        Point::new(150.5, 150.0),
        iced::Vector::new(30.0, 0.0),
    );
    let state = last_state(&messages(ui));

    assert_eq!(state.sizes()[0], 180.0);
    assert_eq!(state.sizes()[1], 195.0);

    let mut ui = three_ui(&state);
    assert_eq!(bounds(&mut ui, "a").width, 180.0);

    drag(
        &mut ui,
        Point::new(180.5, 150.0),
        iced::Vector::new(-200.0, 0.0),
    );
    let state = last_state(&messages(ui));
    assert_eq!(state.sizes()[0], 100.0);
}

#[test]
fn a_divider_waits_at_its_limit_for_the_pointer() {
    let mut live = Live::new(
        (600.0, 300.0),
        splitter::State::new(),
        three,
        |state, message: &Message| *state = last_state(std::slice::from_ref(message)),
    );
    let pointer = |x: f32| {
        Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(x, 150.0),
        })
    };

    live.point_at(Point::new(150.5, 150.0));
    live.send([Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    ))]);

    // The first pane, 149.5 pixels wide, stops at 100, before the pointer.
    for (x, size) in [(50.5, 100.0), (90.5, 100.0), (121.0, 120.0)] {
        live.point_at(Point::new(x, 150.0));
        live.send([pointer(x)]);
        assert_eq!(live.state.sizes()[0], size, "the pointer at {x}");
    }
}

#[test]
fn the_drag_continues_outside_the_splitter_until_release() {
    let state = splitter::State::new();
    let mut ui = three_ui(&state);
    ui.point_at(Point::new(150.5, 150.0));
    let _ = ui.simulate([Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    ))]);
    move_to(&mut ui, Point::new(200.0, 900.0));
    let _ = ui.simulate([Event::Mouse(mouse::Event::ButtonReleased(
        mouse::Button::Left,
    ))]);
    move_to(&mut ui, Point::new(260.0, 150.0));
    let messages = messages(ui);

    assert_eq!(messages.len(), 1);
    assert!((last_state(&messages).sizes()[0] - 199.5).abs() < 0.01);
}

#[test]
fn keys_resize_and_enter_collapses_and_restores() {
    let state = splitter::State::new();
    let mut ui = three_ui(&state);

    ui.tap_key(Named::Tab);
    let handle = focused(&mut ui).expect("the first handle has the focus");
    assert_eq!(handle.center_x(), 150.5);

    ui.tap_key(Named::ArrowRight);
    ui.tap_key(Named::Enter);
    ui.tap_key(Named::Enter);
    ui.tap_key(Named::Home);
    ui.tap_key(Named::End);
    let states: Vec<splitter::State> = messages(ui)
        .into_iter()
        .filter_map(|message| match message {
            Message::Split(state) => Some(state),
            Message::Resized(_) | Message::Collapsed(_) => None,
        })
        .collect();

    assert_eq!(states.len(), 5);
    assert_eq!(states[0].sizes(), &[166.0, 209.0, 225.0]);
    assert!(states[1].is_collapsed(0));
    assert_eq!(states[1].sizes()[0], 0.0);
    assert!(!states[2].is_collapsed(0));
    assert_eq!(states[2].sizes(), &[166.0, 209.0, 225.0]);
    assert_eq!(states[3].sizes()[0], 100.0);
    assert_eq!(states[4].sizes(), &[327.0, 48.0, 225.0]);

    let mut ui = three_ui(&states[1]);
    assert!(ui.find("A").is_err(), "a collapsed pane hides its content");
}

#[test]
fn a_double_click_collapses_the_pane() {
    let state = splitter::State::new();
    let mut ui = three_ui(&state);
    ui.point_at(Point::new(150.5, 150.0));
    let _ = ui.simulate(simulator::click());
    let _ = ui.simulate(simulator::click());

    assert!(last_state(&messages(ui)).is_collapsed(0));
}

#[test]
fn handles_show_the_resize_cursor() {
    let state = splitter::State::new();
    let vertical = || -> Element<'static, Message> {
        splitter::splitter(
            &splitter::State::new(),
            vec![splitter::pane(text("1")), splitter::pane(text("2"))],
        )
        .axis(Axis::Vertical)
        .on_change(Message::Split)
        .into()
    };
    let fixed = || -> Element<'static, Message> {
        splitter::splitter(
            &splitter::State::new(),
            vec![splitter::pane(text("1")), splitter::pane(text("2"))],
        )
        .into()
    };
    let _ = three_ui(&state);

    assert_eq!(
        support::mouse_interaction(three(&state), (602.0, 300.0), Point::new(152.0, 10.0)),
        Interaction::ResizingHorizontally
    );
    assert_ne!(
        support::mouse_interaction(three(&state), (602.0, 300.0), Point::new(100.0, 10.0)),
        Interaction::ResizingHorizontally
    );
    assert_eq!(
        support::mouse_interaction(vertical(), (300.0, 301.0), Point::new(20.0, 150.0)),
        Interaction::ResizingVertically
    );
    assert_ne!(
        support::mouse_interaction(fixed(), (301.0, 300.0), Point::new(150.0, 20.0)),
        Interaction::ResizingHorizontally
    );
}

#[test]
fn a_splitter_without_on_change_has_no_handle() {
    let state = splitter::State::new();
    let view = focus::navigation(splitter::splitter(
        &state,
        vec![splitter::pane(text("1")), splitter::pane(text("2"))],
    ));
    let mut ui = Simulator::with_size(support::settings(), (301.0, 100.0), view);

    ui.tap_key(Named::Tab);
    assert_eq!(focused(&mut ui), None);
}

#[test]
fn right_to_left_splitters_start_on_the_right() {
    let state = splitter::State::new();
    let view: Element<'_, Message> = splitter::splitter(
        &state,
        vec![
            splitter::pane(block("first", "1")).fraction(0.25),
            splitter::pane(block("second", "2")),
        ],
    )
    .direction(ReadingDirection::RightToLeft)
    .on_change(Message::Split)
    .into();
    let mut ui = Simulator::with_size(support::settings(), (401.0, 100.0), view);

    assert_eq!(bounds(&mut ui, "first").x, 301.0);
    assert_eq!(bounds(&mut ui, "second").x, 0.0);

    drag(
        &mut ui,
        Point::new(300.5, 50.0),
        iced::Vector::new(-20.0, 0.0),
    );
    assert_eq!(last_state(&messages(ui)).sizes()[0], 120.0);
}

#[test]
fn panes_larger_than_the_space_are_clipped() {
    let state = splitter::State::new();
    let view: Element<'_, Message> = splitter::splitter(
        &state,
        vec![
            splitter::pane(block("first", "1")).min_size(250.0),
            splitter::pane(block("second", "2")).min_size(250.0),
        ],
    )
    .on_change(Message::Split)
    .into();
    let mut ui = Simulator::with_size(support::settings(), (300.0, 100.0), view);

    assert_eq!(bounds(&mut ui, "first").width, 250.0);
    assert_eq!(bounds(&mut ui, "second").x, 251.0);
}

/// A paned view of a 1000 by 600 window with the pane of `size` on `side`.
fn paned(size: f32, side: Side, direction: ReadingDirection) -> Element<'static, Message> {
    focus::navigation(
        paned_view::paned_view(block("pane", "Pane"), block("page", "Page"), size)
            .side(side)
            .min_pane_size(200.0)
            .min_page_size(400.0)
            .direction(direction)
            .on_resize(Message::Resized),
    )
    .into()
}

fn paned_ui(size: f32, side: Side, direction: ReadingDirection) -> Simulator<'static> {
    Simulator::with_size(
        support::settings(),
        (1000.0, 600.0),
        paned(size, side, direction),
    )
}

#[test]
fn a_paned_view_starts_at_its_size_on_the_start_side() {
    let mut ui = paned_ui(300.0, Side::Start, ReadingDirection::LeftToRight);
    let pane = bounds(&mut ui, "pane");

    assert_eq!((pane.x, pane.width), (0.0, 300.0));
    assert_eq!(bounds(&mut ui, "page").x, 301.0);
}

#[test]
fn dragging_the_paned_view_handle_stays_within_the_limits() {
    let ltr = ReadingDirection::LeftToRight;
    let mut ui = paned_ui(300.0, Side::Start, ltr);
    drag(
        &mut ui,
        Point::new(300.5, 300.0),
        iced::Vector::new(100.0, 0.0),
    );
    let size = last_size(&messages(ui));
    assert_eq!(size, 400.0);

    let mut ui = paned_ui(size, Side::Start, ltr);
    drag(
        &mut ui,
        Point::new(400.5, 300.0),
        iced::Vector::new(-1000.0, 0.0),
    );
    let size = last_size(&messages(ui));
    assert_eq!(size, 200.0);

    let mut ui = paned_ui(size, Side::Start, ltr);
    drag(
        &mut ui,
        Point::new(200.5, 300.0),
        iced::Vector::new(2000.0, 0.0),
    );
    assert_eq!(last_size(&messages(ui)), 600.0);
}

#[test]
fn arrow_keys_resize_the_focused_paned_view_handle() {
    let mut ui = paned_ui(300.0, Side::Start, ReadingDirection::LeftToRight);
    ui.tap_key(Named::Tab);
    ui.tap_key(Named::ArrowRight);
    ui.tap_key(Named::ArrowLeft);
    ui.tap_key(Named::ArrowLeft);

    assert_eq!(
        messages(ui),
        vec![
            Message::Resized(316.0),
            Message::Resized(300.0),
            Message::Resized(284.0)
        ]
    );
}

#[test]
fn a_pane_larger_than_the_limit_moves_on_the_first_key() {
    let mut ui = paned_ui(900.0, Side::Start, ReadingDirection::LeftToRight);
    assert_eq!(bounds(&mut ui, "pane").width, 600.0);

    ui.tap_key(Named::Tab);
    ui.tap_key(Named::ArrowLeft);
    assert_eq!(messages(ui), vec![Message::Resized(584.0)]);
}

#[test]
fn the_end_side_places_the_pane_after_the_page() {
    let mut ui = paned_ui(300.0, Side::End, ReadingDirection::LeftToRight);
    assert_eq!(bounds(&mut ui, "pane").x, 700.0);

    drag(
        &mut ui,
        Point::new(699.5, 300.0),
        iced::Vector::new(-50.0, 0.0),
    );
    assert_eq!(last_size(&messages(ui)), 350.0);
}

#[test]
fn the_start_side_follows_right_to_left_text() {
    let mut ui = paned_ui(300.0, Side::Start, ReadingDirection::RightToLeft);
    let pane = bounds(&mut ui, "pane");
    assert_eq!(pane.x + pane.width, 1000.0);

    drag(
        &mut ui,
        Point::new(699.5, 300.0),
        iced::Vector::new(-50.0, 0.0),
    );
    assert_eq!(last_size(&messages(ui)), 350.0);
}

#[test]
fn top_and_bottom_stack_vertically() {
    let ltr = ReadingDirection::LeftToRight;
    let square = |size, side| {
        Simulator::with_size(
            support::settings(),
            (1000.0, 1000.0),
            paned(size, side, ltr),
        )
    };
    let mut ui = square(300.0, Side::Top);
    assert_eq!(bounds(&mut ui, "pane").height, 300.0);

    drag(
        &mut ui,
        Point::new(500.0, 300.5),
        iced::Vector::new(0.0, 40.0),
    );
    assert_eq!(last_size(&messages(ui)), 340.0);

    let mut ui = square(250.0, Side::Bottom);
    assert_eq!(bounds(&mut ui, "pane").y, 750.0);
}

#[test]
fn a_fixed_pane_has_no_handle() {
    let view = focus::navigation(
        paned_view::paned_view(block("pane", "Pane"), block("page", "Page"), 300.0)
            .resizable(false)
            .on_resize(Message::Resized),
    );
    let mut ui = Simulator::with_size(support::settings(), (1000.0, 600.0), view);
    ui.tap_key(Named::Tab);
    assert_eq!(focused(&mut ui), None);

    drag(
        &mut ui,
        Point::new(300.5, 300.0),
        iced::Vector::new(100.0, 0.0),
    );
    assert!(messages(ui).is_empty());
}

#[test]
fn a_pane_wider_than_the_space_is_clipped() {
    let mut ui = Simulator::with_size(
        support::settings(),
        (150.0, 100.0),
        paned(300.0, Side::Start, ReadingDirection::LeftToRight),
    );

    assert_eq!(bounds(&mut ui, "pane").width, 200.0);
}

/// A tinted box with `label`.
fn tinted(label: &'static str) -> Element<'static, Message> {
    container(text(label))
        .padding(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|theme: &Theme| container::Style {
            background: Some(theme.roles().surface_container_low.into()),
            text_color: Some(theme.roles().on_surface),
            ..container::Style::default()
        })
        .into()
}

fn catalog<'a>(outer: &'a splitter::State, inner: &'a splitter::State) -> Element<'a, Message> {
    focus::navigation(
        column![
            splitter::splitter(
                outer,
                vec![
                    splitter::pane(tinted("Files")).fraction(0.3),
                    splitter::pane(
                        splitter::splitter(
                            inner,
                            vec![
                                splitter::pane(tinted("Editor")),
                                splitter::pane(tinted("Terminal")),
                            ],
                        )
                        .axis(Axis::Vertical)
                        .on_change(Message::Split),
                    ),
                    splitter::pane(tinted("Outline")),
                ],
            )
            .on_change(Message::Split),
            container(
                paned_view::paned_view(tinted("Pane"), tinted("Page"), 200.0)
                    .side(Side::End)
                    .min_page_size(200.0)
                    .on_resize(Message::Resized),
            )
            .height(120),
        ]
        .spacing(12)
        .padding(12),
    )
    .into()
}

fn snapshot(theme: &Theme, name: &str) {
    let (outer, inner) = (splitter::State::new(), splitter::State::new());
    let mut ui = Simulator::with_size(support::settings(), (640.0, 360.0), catalog(&outer, &inner));
    ui.tap_key(Named::Tab);
    ui.point_at(Point::new(427.5, 300.0));
    let snapshot = ui.snapshot(theme).expect("snapshot");

    support::golden!(&snapshot, name);
}

#[test]
fn splitter_light() {
    snapshot(&Theme::light(), "splitter_light");
}

#[test]
fn splitter_dark() {
    snapshot(&Theme::dark(), "splitter_dark");
}

#[test]
fn splitter_light_high_contrast() {
    let theme = Theme::base(Brightness::Light, Accent::default().color(), Contrast::High);

    snapshot(&theme, "splitter_light_high_contrast");
}

/// The size of a pane and whether it is collapsed.
type Pane = (f32, bool);

/// A paned view of a 1000 by 600 window whose pane, on the start side, is
/// at least 200 pixels wide and collapses.
fn collapsible(side: Side) -> Live<Pane, Message> {
    let view: fn(&Pane) -> Element<'static, Message> = match side {
        Side::End => |pane| collapsible_view(pane, Side::End),
        _ => |pane| collapsible_view(pane, Side::Start),
    };

    Live::new(
        (1000.0, 600.0),
        (300.0, false),
        view,
        |pane, message| match message {
            Message::Resized(size) => pane.0 = *size,
            Message::Collapsed(collapsed) => pane.1 = *collapsed,
            Message::Split(_) => {}
        },
    )
}

fn collapsible_view(pane: &Pane, side: Side) -> Element<'static, Message> {
    focus::navigation(
        paned_view::paned_view(block("pane", "Pane"), block("page", "Page"), pane.0)
            .side(side)
            .min_pane_size(200.0)
            .min_page_size(400.0)
            .collapsed(pane.1)
            .on_resize(Message::Resized)
            .on_collapsed_change(Message::Collapsed),
    )
    .into()
}

#[test]
fn dragging_past_half_the_smallest_size_collapses_and_back_expands() {
    for (side, sign, edge) in [(Side::Start, 1.0, 1.0), (Side::End, -1.0, 999.0)] {
        let mut live = collapsible(side);
        let divider = if side == Side::Start { 300.5 } else { 699.5 };

        live.drag(
            Point::new(divider, 300.0),
            iced::Vector::new(-150.0 * sign, 0.0),
        );
        assert_eq!(live.state, (200.0, false), "the smallest size holds");

        live.state.0 = 300.0;
        live.rebuild();
        live.drag(
            Point::new(divider, 300.0),
            iced::Vector::new(-250.0 * sign, 0.0),
        );
        assert!(live.state.1, "collapsed");
        assert!(!live.messages.contains(&Message::Collapsed(false)));

        live.settle();
        assert!(live.find(selector::id("pane")).is_none());
        assert_eq!(live.find(selector::id("page")).expect("page").width, 1000.0);

        live.drag(Point::new(edge, 300.0), iced::Vector::new(90.0 * sign, 0.0));
        assert!(live.state.1, "not far enough");

        live.drag(
            Point::new(edge, 300.0),
            iced::Vector::new(250.0 * sign, 0.0),
        );
        assert_eq!(live.state, (250.0, false));

        live.settle();
        assert_eq!(live.find(selector::id("pane")).expect("pane").width, 250.0);
    }
}

#[test]
fn the_keyboard_collapses_and_expands_the_pane() {
    let mut live = collapsible(Side::Start);

    live.state.0 = 210.0;
    live.rebuild();
    live.key(Named::Tab);
    live.key(Named::ArrowLeft);
    assert_eq!(live.state, (200.0, false), "first the smallest size");

    live.key(Named::ArrowLeft);
    assert_eq!(live.state, (200.0, true));

    live.key(Named::ArrowLeft);
    assert!(live.state.1, "already collapsed");

    live.key(Named::ArrowRight);
    assert_eq!(live.state, (200.0, false));

    for key in [Named::Enter, Named::Space] {
        live.key(key);
        assert!(live.state.1);
        live.key(key);
        assert!(!live.state.1);
    }
}

#[test]
fn a_double_click_collapses_the_pane_of_a_paned_view() {
    let mut live = collapsible(Side::Start);
    let divider = Point::new(300.5, 300.0);

    live.click(divider);
    assert!(live.messages.is_empty());

    live.click(divider);
    assert_eq!(live.messages, vec![Message::Collapsed(true)]);
}

#[test]
fn a_collapsing_pane_slides_and_keeps_its_size() {
    let mut live = collapsible(Side::Start);
    let now = std::time::Instant::now();

    live.state.1 = true;
    live.rebuild();
    live.frame(now);
    live.frame(now + std::time::Duration::from_millis(100));

    let page = live.find(selector::id("page")).expect("page");
    assert!(page.x > 0.0 && page.x < 301.0, "{page:?}");
    assert_eq!(live.find(selector::id("pane")).expect("pane").width, 300.0);
}

#[test]
fn a_key_held_down_toggles_the_pane_once() {
    for key in [Named::Enter, Named::Space] {
        let mut live = collapsible(Side::Start);

        live.key(Named::Tab);
        live.hold(key);

        assert_eq!(live.messages, [Message::Collapsed(true)]);
    }
}

#[test]
fn new_limits_move_the_sizes_within_them() {
    type Limits = (splitter::State, f32);

    fn view((state, max): &Limits) -> Element<'static, Message> {
        splitter::splitter(
            state,
            vec![
                splitter::pane(block("a", "A")).fraction(0.5).max_size(*max),
                splitter::pane(block("b", "B")),
            ],
        )
        .on_change(Message::Split)
        .into()
    }

    let mut live: Live<Limits, Message> = Live::new(
        (801.0, 300.0),
        (splitter::State::new(), 1000.0),
        view,
        |state, message| {
            if let Message::Split(new) = message {
                state.0 = new.clone();
            }
        },
    );

    live.drag(Point::new(400.5, 150.0), iced::Vector::new(100.0, 0.0));
    let before = live.find(selector::id("a")).expect("pane").width;
    assert!(before > 450.0, "{before}");

    live.state.1 = 300.0;
    live.rebuild();

    assert_eq!(live.find(selector::id("a")).expect("pane").width, 300.0);
    assert_eq!(live.find(selector::id("b")).expect("pane").width, 500.0);
}
