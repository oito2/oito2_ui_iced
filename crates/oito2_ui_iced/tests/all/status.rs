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

//! State and notices: busy buttons, alerts and their stack, status pills,
//! status pages and skeletons, with golden snapshots. Run with
//! `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens with
//! `OITO2_UPDATE_GOLDENS=1`.

use std::time::{Duration, Instant};

use oito2_ui_iced_test_utils as support;

use iced::keyboard::key::Named;
use iced::widget::{Space, column, container, row, text};
use iced::{Event, Length, Point, mouse};
use iced_test::{selector, simulator};
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::alert::{alert, alert_stack};
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::status_page::status_page;
use oito2_ui_iced::widget::status_pill::status_pill;
use oito2_ui_iced::widget::{button, skeleton};
use oito2_ui_iced::{Element, Theme, focus};

use crate::live::Live;

/// A window with a "Save" button that may be busy.
fn save_button(busy: bool) -> Live<bool, ()> {
    Live::new(
        (300.0, 100.0),
        busy,
        |busy| {
            let save = button::filled("Save").busy(*busy).on_press(()).id("save");

            focus::navigation(container(save).padding(20)).into()
        },
        |_, ()| {},
    )
}

#[test]
fn a_busy_button_ignores_presses_and_keeps_its_size_and_focus() {
    let mut ui = save_button(false);
    let idle = ui.find(selector::id("save")).expect("button");
    ui.key(Named::Tab);

    ui.state = true;
    ui.rebuild();
    let busy = ui.find(selector::id("save")).expect("button");
    assert_eq!(idle, busy);

    ui.key(Named::Enter);
    ui.key(Named::Space);
    ui.tap(busy.center());
    ui.click(busy.center());
    assert!(ui.messages.is_empty());
    assert!(ui.find(selector::is_focused()).is_some());

    ui.state = false;
    ui.rebuild();
    ui.key(Named::Enter);
    assert_eq!(ui.messages.len(), 1, "the focus stayed on the button");
}

#[test]
fn a_press_that_ends_on_a_busy_button_does_nothing() {
    let mut ui = save_button(false);
    let place = ui.find(selector::id("save")).expect("button").center();
    let release = || Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));

    ui.point_at(place);
    ui.send([Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    ))]);
    ui.state = true;
    ui.rebuild();
    ui.send([release()]);

    // The button does not stay pressed either.
    ui.state = false;
    ui.rebuild();
    ui.send([release()]);
    assert!(ui.messages.is_empty());
}

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Retry(u32),
    Dismiss(u32),
    Expand(bool),
}

/// The alerts of a stack, and whether all of them show.
type Alerts = (Vec<(u32, InfoType)>, bool);

/// A stack of `alerts` titled by their keys, two of which show.
fn stack(alerts: &[(u32, InfoType)]) -> Live<Alerts, Message> {
    let mut ui = Live::new(
        (400.0, 700.0),
        (alerts.to_vec(), false),
        |(alerts, expanded)| {
            let l10n = Localizations::en();
            let alerts = alerts.iter().map(|(key, kind)| {
                let alert = alert(*kind)
                    .title(format!("Alert {key}"))
                    .message("What happened")
                    .action("Retry", Message::Retry(*key))
                    .on_dismiss(&l10n, Message::Dismiss(*key));

                (*key, alert)
            });

            focus::navigation(column![
                alert_stack(&l10n, alerts)
                    .max_visible(2)
                    .expanded(*expanded)
                    .on_expand(Message::Expand),
                text("End"),
            ])
            .into()
        },
        |(alerts, expanded), message| match message {
            Message::Dismiss(key) => alerts.retain(|(other, _)| other != key),
            Message::Expand(all) => *expanded = *all,
            Message::Retry(_) => {}
        },
    );
    ui.frame(Instant::now());
    ui
}

/// The top of `label`, or `None` when it does not show.
fn top(ui: &mut Live<Alerts, Message>, label: &'static str) -> Option<f32> {
    ui.find(label).map(|bounds| bounds.y)
}

#[test]
fn a_stack_shows_the_most_urgent_alerts_and_expands() {
    let mut ui = stack(&[
        (1, InfoType::Information),
        (2, InfoType::Danger),
        (3, InfoType::Warning),
    ]);

    assert!(top(&mut ui, "Alert 2") < top(&mut ui, "Alert 3"));
    assert_eq!(top(&mut ui, "Alert 1"), None);

    let more = ui
        .find(Localizations::en().show_more(1))
        .expect("the button")
        .center();
    ui.click(more);
    ui.settle();
    assert_eq!(ui.messages, [Message::Expand(true)]);
    assert!(top(&mut ui, "Alert 3") < top(&mut ui, "Alert 1"));

    let fewer = ui
        .find(Localizations::en().show_fewer())
        .expect("the button")
        .center();
    ui.click(fewer);
    assert_eq!(top(&mut ui, "Alert 1"), None);
}

#[test]
fn a_removed_alert_shrinks_out_and_an_added_one_grows_in() {
    let mut ui = stack(&[(1, InfoType::Danger)]);
    let rest = top(&mut ui, "End").expect("the end");
    assert!(rest > 50.0, "alerts of the first view show at once");

    let start = Instant::now();
    ui.state.0.push((2, InfoType::Information));
    ui.rebuild();
    assert_eq!(top(&mut ui, "End"), Some(rest));
    ui.frame(start);
    ui.frame(start + Duration::from_millis(40));
    let growing = top(&mut ui, "End").expect("the end");
    ui.settle();
    let both = top(&mut ui, "End").expect("the end");
    assert!(rest < growing && growing < both);

    // One that shrinks out is no longer there for the user.
    let start = Instant::now() + Duration::from_secs(60);
    ui.state.0.remove(0);
    ui.rebuild();
    assert_eq!(top(&mut ui, "Alert 1"), None);
    assert_eq!(top(&mut ui, "End"), Some(both));
    ui.frame(start);
    ui.frame(start + Duration::from_millis(40));
    let shrinking = top(&mut ui, "End").expect("the end");
    assert!(shrinking < both);
    ui.frame(start + Duration::from_secs(1));
    assert!((top(&mut ui, "End").expect("the end") - rest).abs() < 1.0);
    assert_eq!(top(&mut ui, "Alert 2").map(|top| top < 30.0), Some(true));
}

#[test]
fn an_alert_that_comes_back_while_it_leaves_grows_again() {
    let mut ui = stack(&[(1, InfoType::Danger), (2, InfoType::Danger)]);
    let rest = top(&mut ui, "End");
    let start = Instant::now();

    let removed = ui.state.0.remove(0);
    ui.rebuild();
    ui.frame(start);
    ui.frame(start + Duration::from_millis(40));
    ui.state.0.push(removed);
    ui.rebuild();
    ui.settle();

    assert_eq!(top(&mut ui, "End"), rest);
    assert!(
        top(&mut ui, "Alert 1") < top(&mut ui, "Alert 2"),
        "it keeps its place"
    );
}

#[test]
fn the_buttons_of_an_alert_work_by_pointer_and_keyboard() {
    let mut ui = stack(&[(7, InfoType::Warning)]);

    let retry = ui.find("Retry").expect("action");
    let message = ui.find("What happened").expect("message");
    assert!(
        (retry.x - message.x).abs() < 1.0,
        "the label lines up with the message"
    );
    ui.click(retry.center());
    ui.key(Named::Tab);
    ui.key(Named::Enter);
    assert!(ui.messages.contains(&Message::Retry(7)));

    ui.key(Named::Tab);
    ui.key(Named::Space);
    ui.settle();
    assert_eq!(ui.messages.last(), Some(&Message::Dismiss(7)));
    assert_eq!(top(&mut ui, "Alert 7"), None);
}

#[test]
fn a_repeated_key_shows_once() {
    let mut ui = stack(&[(1, InfoType::Danger), (1, InfoType::Danger)]);
    let one = stack(&[(1, InfoType::Danger)]).find("End");

    assert_eq!(ui.find("End"), one);
}

#[test]
fn a_status_page_centers_its_message_and_scrolls_what_does_not_fit() {
    let mut ui: Live<f32, ()> = Live::new(
        (400.0, 300.0),
        0.0,
        |height| {
            status_page("Nothing here")
                .content(column![
                    Space::new().height(*height),
                    button::filled("Last").on_press(()),
                ])
                .into()
        },
        |_, ()| {},
    );
    let title = ui.find("Nothing here").expect("title");
    let last = ui.find("Last").expect("button");
    assert!((title.center_x() - 200.0).abs() < 1.0);
    assert!(
        ((title.y + last.y + last.height) / 2.0 - 150.0).abs() < 12.0,
        "the content is in the middle"
    );

    ui.state = 900.0;
    ui.rebuild();
    let title = ui.find("Nothing here").expect("title");
    assert!(title.y < 60.0, "the start of the content shows");

    // Scrolled to the end, the button is at the bottom, over the padding.
    ui.point_at(Point::new(200.0, 150.0));
    ui.send([Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -2000.0 },
    })]);
    ui.click(Point::new(200.0, 255.0));
    assert_eq!(ui.messages.len(), 1);
}

#[test]
fn a_skeleton_switcher_changes_to_the_content() {
    let mut ui: Live<bool, ()> = Live::new(
        (300.0, 200.0),
        true,
        |loading| {
            focus::navigation(skeleton::switcher(
                *loading,
                skeleton::text(3),
                button::filled("Open").on_press(()).width(Length::Fill),
            ))
            .into()
        },
        |_, ()| {},
    );
    ui.key(Named::Tab);
    ui.key(Named::Enter);
    assert!(ui.messages.is_empty(), "the content waits");

    ui.state = false;
    ui.rebuild();
    ui.settle();
    let open = ui.find("Open").expect("content");
    assert!((open.center_x() - 150.0).abs() < 1.0, "it fills the width");
    ui.click(open.center());
    assert_eq!(ui.messages.len(), 1);
}

fn catalog() -> Element<'static, ()> {
    let l10n = Localizations::en();
    let pills = row![
        status_pill("Draft"),
        status_pill("Synced").kind(InfoType::Success),
        status_pill("Offline")
            .kind(InfoType::Danger)
            .icon(lucide::X),
        status_pill("Syncing")
            .kind(InfoType::Information)
            .busy(true),
    ]
    .spacing(8);
    let buttons = row![
        button::filled("Save").icon(lucide::SAVE).on_press(()),
        button::filled("Save")
            .icon(lucide::SAVE)
            .on_press(())
            .busy(true),
        button::outlined("Send").on_press(()).busy(true),
        button::icon_button(lucide::REFRESH_CW)
            .on_press(())
            .busy(true),
    ]
    .spacing(8);
    let alerts = alert_stack(
        &l10n,
        [
            (
                0,
                alert(InfoType::Information)
                    .title("Update available")
                    .message("Version 2.0 is ready.")
                    .compact(true)
                    .action("Restart", ())
                    .on_dismiss(&l10n, ()),
            ),
            (
                1,
                alert(InfoType::Danger)
                    .title("Sync failed")
                    .message("The server did not answer. Your changes are kept on this device.")
                    .action("Retry", ())
                    .action("Details", ())
                    .on_dismiss(&l10n, ()),
            ),
            (2, alert(InfoType::Success).title("Saved")),
        ],
    )
    .max_visible(2)
    .on_expand(|_| ());
    let skeletons = row![
        skeleton::circle(40.0),
        skeleton::text(3),
        skeleton::rectangle(48.0).width(80),
    ]
    .spacing(12);
    let pages = row![
        status_page("No files yet")
            .icon(lucide::FOLDER_OPEN)
            .description("Files that you add show up here.")
            .action(button::filled("Add files").on_press(()))
            .action(button::text("Learn more").on_press(())),
        status_page("No results")
            .icon(lucide::SEARCH)
            .description("Try another word.")
            .compact(true),
    ];

    column![pills, buttons, alerts, skeletons, pages]
        .spacing(16)
        .padding(16)
        .into()
}

fn snapshot(theme: &Theme, name: &str) {
    let mut ui: simulator::Simulator<'_, (), Theme> =
        simulator::Simulator::with_size(support::settings(), (560.0, 720.0), catalog());
    let snapshot = ui.snapshot(theme).expect("snapshot");

    support::golden!(&snapshot, name);
}

#[test]
fn status_light() {
    snapshot(&Theme::light(), "status_light");
}

#[test]
fn status_dark() {
    snapshot(&Theme::dark(), "status_dark");
}

#[test]
fn status_light_high_contrast() {
    let theme = Theme::base(Brightness::Light, Accent::default().color(), Contrast::High);

    snapshot(&theme, "status_light_high_contrast");
}
