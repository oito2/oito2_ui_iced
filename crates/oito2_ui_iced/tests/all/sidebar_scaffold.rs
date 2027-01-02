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
//! The layout of a window with a sidebar: beside the content with room, in a
//! drawer without, what closes the drawer, the content that keeps its state,
//! the reading direction and golden snapshots. Run with
//! `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens with
//! `OITO2_UPDATE_GOLDENS=1`.

#![cfg(feature = "svg")]

use oito2_ui_iced_test_utils as support;

use iced::keyboard::key::Named;
use iced::widget::{container, text, text_input};
use iced::{Length, Point};
use iced_test::{selector, simulator};
use oito2_ui_iced::density::{self, InputDensity};
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::theme::Brightness;
use oito2_ui_iced::theme::container::Class;
use oito2_ui_iced::tokens::{Accent, layout, spacing};
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::island::island;
use oito2_ui_iced::widget::sidebar::{item, section, sidebar, sidebar_toggle};
use oito2_ui_iced::widget::sidebar_scaffold::{SidebarForm, sidebar_scaffold};
use oito2_ui_iced::{Element, Theme, focus};

use crate::live::Live;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Go(&'static str),
    Collapse,
    Drawer(bool),
    Typed,
}

#[derive(Default)]
struct App {
    drawer: bool,
    collapsed: bool,
    right_to_left: bool,
}

const WIDE: (f32, f32) = (800.0, 400.0);
const NARROW: (f32, f32) = (480.0, 400.0);

fn view(app: &App) -> Element<'static, Message> {
    let collapsed = app.collapsed;
    let direction = if app.right_to_left {
        ReadingDirection::RightToLeft
    } else {
        ReadingDirection::LeftToRight
    };
    let scaffold = sidebar_scaffold(
        app.drawer,
        move |_| {
            sidebar(&Localizations::en(), Some("inbox"), Message::Go)
                .section(section([
                    item("inbox", lucide::INBOX, "Inbox").count(3),
                    item("sent", lucide::SEND, "Sent"),
                ]))
                .collapsed(collapsed)
        },
        |form| {
            let name = match form {
                SidebarForm::Inline => "Inline",
                SidebarForm::Drawer => "Drawer",
            };

            container(
                island(iced::widget::column![
                    text(name),
                    text_input("Search", "")
                        .on_input(|_| Message::Typed)
                        .id("field"),
                ])
                .padding(spacing::LG),
            )
            .padding(spacing::SM)
            .into()
        },
    )
    .bar(move |form| {
        container(match form {
            SidebarForm::Inline => {
                sidebar_toggle(&Localizations::en(), collapsed).on_press(Message::Collapse)
            }
            SidebarForm::Drawer => sidebar_toggle(&Localizations::en(), true)
                .on_press(Message::Drawer(true))
                .id("open"),
        })
        .padding(spacing::XS)
        .into()
    })
    .on_close(Message::Drawer(false))
    .direction(direction);

    focus::navigation(
        container(Element::from(scaffold))
            .class(Class::Frame)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .into()
}

fn update(app: &mut App, message: &Message) {
    match message {
        Message::Go(_) => app.drawer = false,
        Message::Collapse => app.collapsed = !app.collapsed,
        Message::Drawer(open) => app.drawer = *open,
        Message::Typed => {}
    }
}

fn live(size: (f32, f32), app: App) -> Live<App, Message> {
    Live::new(size, app, view, update)
}

/// A narrow window whose drawer was opened with its button.
fn opened() -> Live<App, Message> {
    let mut ui = live(NARROW, App::default());
    let button = ui.find(selector::id("open")).expect("button").center();

    ui.click(button);
    ui.settle();
    assert!(ui.state.drawer);
    ui
}

#[test]
fn the_sidebar_is_beside_the_content_from_the_breakpoint() {
    let mut ui = live((layout::DRAWER_BREAKPOINT, 400.0), App::default());
    let sidebar = ui.find("Inbox").expect("the sidebar shows");
    let content = ui.find("Inline").expect("the content");
    assert!(sidebar.x + sidebar.width <= content.x);

    ui.resize((layout::DRAWER_BREAKPOINT - 1.0, 400.0));
    assert!(ui.find("Inbox").is_none());
    assert!(ui.find("Drawer").expect("the content").x < content.x);
}

#[test]
fn the_drawer_shows_the_whole_sidebar_over_the_content() {
    let mut ui = live(
        NARROW,
        App {
            collapsed: true,
            ..App::default()
        },
    );
    let before = ui.find("Drawer").expect("the content");

    ui.state.drawer = true;
    ui.rebuild();
    ui.settle();

    assert!(ui.find("Inbox").is_some(), "the labels show");
    assert_eq!(ui.find("Drawer"), Some(before));
}

#[test]
fn escape_a_click_outside_and_an_item_close_the_drawer() {
    let mut ui = opened();
    ui.key(Named::Escape);
    assert!(!ui.state.drawer);

    let mut ui = opened();
    ui.click(Point::new(NARROW.0 - 10.0, 200.0));
    assert!(!ui.state.drawer);

    let mut ui = opened();
    let sent = ui.find("Sent").expect("item").center();
    ui.click(sent);
    assert_eq!(ui.messages.last(), Some(&Message::Go("sent")));
    assert!(!ui.state.drawer);
}

#[test]
fn the_focus_returns_to_the_button_of_the_drawer() {
    let mut ui = live(NARROW, App::default());
    let button = ui.find(selector::id("open")).expect("button");

    ui.key(Named::Tab);
    ui.key(Named::Enter);
    ui.settle();
    assert!(ui.state.drawer);

    ui.key(Named::Escape);
    ui.settle();
    assert_eq!(ui.find(selector::is_focused()), Some(button));
}

#[test]
fn a_window_that_gets_wide_closes_the_drawer_once() {
    let mut ui = opened();
    ui.messages.clear();
    ui.resize(WIDE);
    ui.settle();

    assert_eq!(ui.messages, [Message::Drawer(false)]);

    ui.resize(NARROW);
    ui.settle();
    assert!(ui.find("Inbox").is_none(), "it does not come back");
}

#[test]
fn the_content_keeps_its_state_in_both_forms() {
    let mut ui = live(WIDE, App::default());
    let field = ui.find(selector::id("field")).expect("field").center();
    ui.click(field);

    ui.resize(NARROW);
    let field = ui.find(selector::id("field")).expect("field");

    assert_eq!(ui.find(selector::is_focused()), Some(field));
}

#[test]
fn touch_always_uses_the_drawer() {
    density::set(InputDensity::Touch);
    let mut ui = live(WIDE, App::default());
    assert!(ui.find("Inbox").is_none());
    density::set(InputDensity::Pointer);
}

#[test]
fn the_sidebar_is_at_the_right_in_right_to_left_text() {
    let app = || App {
        right_to_left: true,
        ..App::default()
    };
    let mut ui = live(WIDE, app());
    assert!(ui.find("Inbox").expect("sidebar").x > WIDE.0 / 2.0);

    let mut ui = live(
        NARROW,
        App {
            drawer: true,
            ..app()
        },
    );
    ui.settle();
    assert!(ui.find("Inbox").expect("drawer").x > NARROW.0 - layout::DRAWER_WIDTH);
}

fn snapshot(theme: &Theme, name: &str, size: (f32, f32), drawer: bool) {
    let app = App {
        drawer,
        ..App::default()
    };
    let mut ui = simulator::Simulator::with_size(support::settings(), size, view(&app));
    let snapshot = ui.snapshot(theme).expect("snapshot");

    support::golden!(&snapshot, name);
}

#[test]
fn sidebar_scaffold_light() {
    snapshot(
        &Theme::light(),
        "sidebar_scaffold_light",
        (640.0, 300.0),
        false,
    );
}

#[test]
fn sidebar_scaffold_drawer_dark() {
    let theme = Theme::new(Brightness::Dark, Accent::default());

    snapshot(&theme, "sidebar_scaffold_drawer_dark", NARROW, true);
}
