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

//! Breadcrumbs and account switchers, with golden snapshots. Run with
//! `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens with
//! `OITO2_UPDATE_GOLDENS=1`.

use oito2_ui_iced_test_utils as support;

use iced::keyboard::key::Named;
use iced::widget::{Space, column, container};
use iced::{Length, Point};
use iced_test::{selector, simulator};
use oito2_ui_iced::density::{self, InputDensity};
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::account_switcher::{
    Account, AccountSwitcher, account, account_switcher,
};
use oito2_ui_iced::widget::avatar::Status;
use oito2_ui_iced::widget::breadcrumb::{Breadcrumb, breadcrumb, item};
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::menu;
use oito2_ui_iced::{Element, Theme, focus};

use crate::live::Live;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Select(usize),
    Submit(String),
    Open(bool),
    Add,
    Manage,
}

const PATH: [&str; 5] = ["Home", "Documents", "Projects", "Reports", "2026"];

fn path() -> Breadcrumb<'static, Message> {
    breadcrumb(&Localizations::en(), PATH.map(item)).on_select(Message::Select)
}

type Bar = Live<ReadingDirection, Message>;

/// A breadcrumb in a window of `width`, which can be edited.
fn bar(width: f32) -> Bar {
    directed(width, ReadingDirection::LeftToRight)
}

fn directed(width: f32, direction: ReadingDirection) -> Bar {
    Live::new(
        (width, 300.0),
        direction,
        |direction| {
            let bar = path()
                .on_submit(Message::Submit)
                .path("/home/ana")
                .id("path")
                .direction(*direction);

            focus::navigation(column![bar, Space::new().height(Length::Fill)]).into()
        },
        |_, _| {},
    )
}

/// Which segments show.
fn shown(ui: &mut Bar) -> Vec<&'static str> {
    PATH.into_iter()
        .filter(|label| ui.find(*label).is_some())
        .collect()
}

fn focused(ui: &mut Bar) -> Option<Point> {
    ui.find(selector::is_focused()).map(|found| found.center())
}

fn is_editing(ui: &mut Bar) -> bool {
    ui.find(selector::id("path")).is_some()
}

#[test]
fn a_wide_breadcrumb_shows_every_segment_and_selects_them() {
    let mut ui = bar(600.0);
    assert_eq!(shown(&mut ui), PATH);

    let segment = ui.find("Documents").expect("segment").center();
    ui.click(segment);
    ui.tap(segment);

    assert_eq!(ui.messages, [Message::Select(1), Message::Select(1)]);
    assert!(!is_editing(&mut ui));
}

#[test]
fn a_narrow_breadcrumb_moves_the_middle_into_a_menu() {
    let mut ui = bar(340.0);
    assert_eq!(shown(&mut ui), ["Home", "Reports", "2026"]);

    let home = ui.find("Home").expect("segment");
    ui.click(Point::new(home.x + home.width + 42.0, home.center_y()));
    ui.settle();
    assert_eq!(shown(&mut ui), PATH);

    let hidden = ui.find("Projects").expect("item").center();
    ui.click(hidden);
    ui.settle();
    assert_eq!(ui.messages, [Message::Select(2)]);
    assert_eq!(shown(&mut ui), ["Home", "Reports", "2026"]);
}

#[test]
fn the_menu_opens_and_runs_from_the_keyboard() {
    let mut ui = bar(340.0);

    ui.key(Named::Tab);
    ui.key(Named::ArrowRight);
    ui.key(Named::Enter);
    ui.settle();
    for key in [Named::ArrowDown, Named::ArrowDown, Named::Enter] {
        ui.key(key);
    }

    assert_eq!(ui.messages, [Message::Select(2)]);
}

#[test]
fn a_very_narrow_breadcrumb_keeps_the_last_segment() {
    let mut ui = bar(130.0);
    assert_eq!(shown(&mut ui), ["2026"]);
}

#[test]
fn the_arrows_move_between_the_buttons_and_stop_at_the_ends() {
    let mut ui = bar(600.0);
    let home = ui.find("Home").expect("segment").center();
    let documents = ui.find("Documents").expect("segment").center();

    ui.key(Named::Tab);
    ui.key(Named::ArrowLeft);
    assert!(focused(&mut ui).expect("focus").distance(home) < 1.0);

    ui.key(Named::ArrowRight);
    assert!(focused(&mut ui).expect("focus").distance(documents) < 1.0);

    for _ in 0..6 {
        ui.key(Named::ArrowRight);
    }
    ui.key(Named::Enter);
    assert!(is_editing(&mut ui), "the edit button is the last one");
}

#[test]
fn the_path_is_edited_and_submitted() {
    let mut ui = bar(600.0);

    // The empty area starts the edit, with the whole path selected.
    ui.click(Point::new(500.0, 20.0));
    ui.settle();
    assert!(is_editing(&mut ui));
    ui.typewrite("/tmp");
    ui.key(Named::Enter);
    ui.settle();

    assert_eq!(ui.messages, [Message::Submit("/tmp".to_owned())]);
    assert!(!is_editing(&mut ui));
    assert!(
        focused(&mut ui).expect("focus").x > 560.0,
        "the edit button"
    );
}

#[test]
fn escape_and_leaving_the_field_cancel_the_edit() {
    for leave in [false, true] {
        let mut ui = bar(600.0);
        ui.click(Point::new(500.0, 20.0));
        ui.settle();
        ui.typewrite("x");

        if leave {
            ui.click(Point::new(300.0, 200.0));
        } else {
            ui.key(Named::Escape);
        }
        ui.settle();

        assert!(!is_editing(&mut ui), "{leave}");
        assert!(ui.messages.is_empty(), "{leave}");
        assert_eq!(focused(&mut ui).is_none(), leave);
    }
}

#[test]
fn a_breadcrumb_reads_right_to_left() {
    let mut ui = directed(600.0, ReadingDirection::RightToLeft);
    let home = ui.find("Home").expect("segment").center();
    let documents = ui.find("Documents").expect("segment").center();
    assert!(home.x > documents.x);

    ui.key(Named::Tab);
    ui.key(Named::ArrowLeft);
    assert!(focused(&mut ui).expect("focus").distance(documents) < 1.0);
}

#[test]
fn a_breadcrumb_without_messages_is_plain_text() {
    let mut ui: Live<(), Message> = Live::new(
        (600.0, 100.0),
        (),
        |()| focus::navigation(breadcrumb(&Localizations::en(), PATH.map(item))).into(),
        |(), _| {},
    );
    let home = ui.find("Home").expect("segment").center();

    ui.click(home);
    ui.click(Point::new(560.0, 20.0));
    ui.key(Named::Tab);

    assert!(ui.messages.is_empty());
    assert!(ui.find(selector::is_focused()).is_none());
}

#[test]
fn the_segments_have_room_for_a_finger() {
    density::set(InputDensity::Touch);
    let mut ui = bar(600.0);
    ui.key(Named::Tab);
    let segment = ui.find("Home").expect("segment").center();

    ui.tap(Point::new(segment.x, 3.0));
    assert_eq!(ui.messages, [Message::Select(0)]);
    density::set(InputDensity::Pointer);
}

fn accounts() -> [Account; 3] {
    [
        account("Ana Souza")
            .subtitle("ana@example.com")
            .status(Status::Online)
            .count(120),
        account("Team").subtitle("team@example.com").count(3),
        account("Personal"),
    ]
}

fn switcher(open: bool) -> AccountSwitcher<'static, Message> {
    account_switcher(&Localizations::en(), accounts(), 0)
        .open(open)
        .on_open_change(Message::Open)
        .on_select(Message::Select)
        .on_add(Message::Add)
        .actions([menu::item("Manage accounts").on_press(Message::Manage)])
        .id("switcher")
}

/// A switcher in a window of `width`.
fn switching(width: f32) -> Live<bool, Message> {
    Live::new(
        (width, 400.0),
        false,
        |open| {
            focus::navigation(column![switcher(*open), Space::new().height(Length::Fill)]).into()
        },
        |open, message| {
            if let Message::Open(new) = message {
                *open = *new;
            }
        },
    )
}

#[test]
fn a_click_opens_the_accounts_and_one_is_chosen() {
    let mut ui = switching(400.0);
    let name = ui.find("Ana Souza").expect("name").center();
    assert!(ui.find("99+").is_some());
    assert!(ui.find("Team").is_none());

    ui.click(name);
    ui.settle();
    let team = ui.find("Team").expect("account").center();
    ui.click(team);

    assert_eq!(
        ui.messages,
        [
            Message::Open(true),
            Message::Select(1),
            Message::Open(false)
        ]
    );
}

#[test]
fn the_down_arrow_opens_the_menu_and_the_entries_run() {
    let mut ui = switching(400.0);
    ui.key(Named::Tab);
    ui.key(Named::ArrowDown);
    ui.settle();
    assert_eq!(ui.messages, [Message::Open(true)]);
    assert!(ui.find(Localizations::en().add_account()).is_some());

    ui.key(Named::End);
    ui.key(Named::Enter);
    assert_eq!(ui.messages[1..], [Message::Manage, Message::Open(false)]);
}

#[test]
fn a_narrow_switcher_shows_only_the_avatar() {
    let mut ui = switching(120.0);
    assert!(ui.find("Ana Souza").is_none());

    let button = ui.find(selector::id("switcher")).expect("button");
    assert_eq!(button.width, 40.0);
    ui.tap(button.center());
    assert_eq!(ui.messages, [Message::Open(true)]);
}

fn catalog() -> Element<'static, Message> {
    let en = Localizations::en();
    let switchers = iced::widget::row![
        container(switcher(false)).width(260),
        container(switcher(false).compact(true)),
        container(
            account_switcher(&en, accounts(), 2)
                .on_open_change(Message::Open)
                .direction(ReadingDirection::RightToLeft)
        )
        .width(260),
    ];

    column![
        breadcrumb(
            &en,
            [
                item("Home").icon(lucide::HOUSE),
                item("Documents"),
                item("Reports")
            ]
        )
        .on_select(Message::Select)
        .on_submit(Message::Submit),
        container(path().on_submit(Message::Submit)).width(340),
        container(path()).width(100),
        path().direction(ReadingDirection::RightToLeft),
        switchers,
        container(switcher(true)).width(280),
    ]
    .spacing(12)
    .padding(16)
    .into()
}

fn snapshot(theme: &Theme, name: &str) {
    let mut ui: simulator::Simulator<'_, Message, Theme> =
        simulator::Simulator::with_size(support::settings(), (640.0, 640.0), catalog());
    let snapshot = ui.snapshot(theme).expect("snapshot");

    support::golden!(&snapshot, name);
}

#[test]
fn navigation_widgets_light() {
    snapshot(&Theme::light(), "navigation_widgets_light");
}

#[test]
fn navigation_widgets_dark() {
    snapshot(&Theme::dark(), "navigation_widgets_dark");
}

#[test]
fn navigation_widgets_light_high_contrast() {
    let theme = Theme::base(Brightness::Light, Accent::default().color(), Contrast::High);

    snapshot(&theme, "navigation_widgets_light_high_contrast");
}
