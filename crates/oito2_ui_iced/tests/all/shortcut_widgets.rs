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

//! Shortcut labels, the shortcut recorder and the shortcuts help, with
//! golden snapshots. Run with `ICED_TEST_BACKEND=tiny-skia`; refresh the
//! goldens with `OITO2_UPDATE_GOLDENS=1`.

use std::time::Instant;

use oito2_ui_iced_test_utils as support;

use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::widget::{Space, button as native_button, column, container, row};
use iced::{Event, Length, Rectangle, Vector};
use iced_test::{selector, simulator};
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::shortcuts::{Command, OperatingSystem, Shortcut};
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::shortcut_label::shortcut_label;
use oito2_ui_iced::widget::shortcut_recorder::shortcut_recorder;
use oito2_ui_iced::widget::shortcuts_help::{shortcuts_help, shortcuts_help_dialog};
use oito2_ui_iced::{Element, Theme, focus};

use crate::live::Live;

const LINUX: OperatingSystem = OperatingSystem::Linux;

fn shortcut(text: &str) -> Shortcut {
    Shortcut::parse(text).expect("shortcut")
}

/// The press and the release of `key` with `held` modifiers.
fn chord(key: Key, held: Modifiers) -> Vec<Event> {
    let mut events: Vec<Event> = simulator::tap_key(key, None).collect();

    for event in &mut events {
        if let Event::Keyboard(
            keyboard::Event::KeyPressed { modifiers, .. }
            | keyboard::Event::KeyReleased { modifiers, .. },
        ) = event
        {
            *modifiers = held;
        }
    }

    events
}

#[derive(Debug, Clone, PartialEq)]
enum Record {
    Changed(Option<Shortcut>),
    Other,
}

/// A recorder, enabled when the second value is true, above a button.
fn recorder(value: Option<&str>, enabled: bool) -> Live<(Option<Shortcut>, bool), Record> {
    Live::new(
        (400.0, 200.0),
        (value.map(shortcut), enabled),
        |(value, enabled)| {
            let recorder = shortcut_recorder(&Localizations::en(), value.as_ref())
                .on_change_maybe(enabled.then_some(Record::Changed))
                .os(LINUX)
                .id("recorder");
            let other = native_button("Other").on_press(Record::Other);

            focus::navigation(column![recorder, other].spacing(40).padding(20)).into()
        },
        |(value, _), message| {
            if let Record::Changed(new) = message {
                *value = new.clone();
            }
        },
    )
}

type Recorder = Live<(Option<Shortcut>, bool), Record>;

fn is_recording(ui: &mut Recorder) -> bool {
    ui.find(Localizations::en().press_shortcut()).is_some()
}

fn start(ui: &mut Recorder) {
    let field = ui.find(selector::id("recorder")).expect("recorder");
    ui.click(field.center());
    assert!(is_recording(ui));
}

#[test]
fn a_click_records_the_next_chord_with_the_primary_modifier() {
    let mut ui = recorder(None, true);
    assert!(ui.find(Localizations::en().no_shortcut()).is_some());
    start(&mut ui);

    // A modifier on its own keeps recording.
    ui.send(chord(Key::Named(Named::Control), Modifiers::CTRL));
    assert!(is_recording(&mut ui));

    ui.send(chord(
        Key::Character("k".into()),
        Modifiers::CTRL | Modifiers::SHIFT,
    ));
    assert_eq!(
        ui.messages,
        [Record::Changed(Some(shortcut("Mod+Shift+K")))]
    );
    assert!(!is_recording(&mut ui));
    for cap in ["Ctrl", "Shift", "K"] {
        assert!(ui.find(cap).is_some(), "{cap}");
    }
}

#[test]
fn a_tap_records_and_a_finger_that_leaves_or_a_disabled_field_does_not() {
    let mut ui = recorder(None, true);
    let field = ui.find(selector::id("recorder")).expect("recorder");

    ui.swipe(field.center(), Vector::new(0.0, 100.0));
    assert!(!is_recording(&mut ui));
    ui.tap(field.center());
    assert!(is_recording(&mut ui));
    ui.key(Named::F5);
    assert_eq!(ui.messages, [Record::Changed(Some(shortcut("F5")))]);

    let mut ui = recorder(None, false);
    ui.tap(field.center());
    ui.click(field.center());
    ui.key(Named::Tab);
    ui.key(Named::Enter);
    assert!(!is_recording(&mut ui));
    assert!(ui.messages.is_empty());
}

#[test]
fn a_held_key_records_once_and_does_not_start_again() {
    let mut ui = recorder(None, true);

    ui.key(Named::Tab);
    ui.hold(Named::Enter);
    assert!(is_recording(&mut ui), "the repeats of Enter are ignored");

    ui.hold(Named::Enter);
    assert_eq!(ui.messages, [Record::Changed(Some(shortcut("Enter")))]);
    assert!(!is_recording(&mut ui));

    ui.key(Named::Space);
    assert!(is_recording(&mut ui), "the field kept the focus");
}

#[test]
fn tab_is_recorded_without_moving_the_focus() {
    let mut ui = recorder(None, true);
    start(&mut ui);
    let focused = ui.find(selector::is_focused()).map(|found| found.center());
    assert!(focused.is_some());

    ui.key(Named::Tab);
    assert_eq!(ui.messages, [Record::Changed(Some(shortcut("Tab")))]);
    assert_eq!(
        ui.find(selector::is_focused()).map(|found| found.center()),
        focused
    );
}

#[test]
fn escape_cancels_and_backspace_clears() {
    let mut ui = recorder(Some("Mod+K"), true);

    start(&mut ui);
    ui.key(Named::Escape);
    assert!(!is_recording(&mut ui));
    assert!(ui.messages.is_empty());

    start(&mut ui);
    ui.key(Named::Backspace);
    assert_eq!(ui.messages, [Record::Changed(None)]);
    assert!(ui.find(Localizations::en().no_shortcut()).is_some());
}

#[test]
fn the_clear_button_clears_and_leaves_the_focus_on_the_field() {
    let mut ui = recorder(Some("F1"), true);

    ui.key(Named::Tab);
    ui.key(Named::Tab);
    ui.key(Named::Enter);
    assert_eq!(ui.messages, [Record::Changed(None)]);

    ui.key(Named::Enter);
    assert!(is_recording(&mut ui));
}

#[test]
fn a_press_elsewhere_cancels_the_recording() {
    let mut ui = recorder(Some("F1"), true);
    start(&mut ui);

    let other = ui.find("Other").expect("button").center();
    ui.click(other);
    ui.send(chord(Key::Character("k".into()), Modifiers::CTRL));
    assert_eq!(ui.messages, [Record::Other]);
    assert!(!is_recording(&mut ui));
}

#[test]
fn a_recorder_disabled_while_recording_records_nothing() {
    let mut ui = recorder(Some("F1"), true);
    start(&mut ui);

    ui.state.1 = false;
    ui.rebuild();
    ui.key(Named::F2);
    ui.state.1 = true;
    ui.rebuild();
    ui.key(Named::F2);
    assert!(ui.messages.is_empty());
    assert!(!is_recording(&mut ui));
}

#[derive(Debug, Clone, PartialEq)]
enum Help {
    Query(String),
    Close,
    Open,
}

fn commands() -> Vec<Command<()>> {
    let command = |label: &str, group: Option<&str>, keys: &str| {
        let mut command = Command::new(label, label, ()).with_shortcut(shortcut(keys));
        command.group = group.map(str::to_owned);
        command
    };

    vec![
        command("New file", Some("File"), "Mod+N"),
        command("Open file", Some("File"), "Mod+O")
            .with_description("Chooses a file of this device"),
        command("Save", Some("File"), "Mod+S").with_enabled(false),
        command("Go to the start", Some("Navigation"), "G H")
            .with_alternate_shortcuts([shortcut("Alt+Home")]),
        Command::new("none", "Without a shortcut", ()),
        command("Search", Some("Navigation"), "Mod+K"),
        command("Keyboard shortcuts", None, "F1"),
    ]
}

/// The help dialog of the commands over a button.
fn help_dialog(open: bool, query: &str) -> Element<'static, Help> {
    let commands = commands();
    let commands: Vec<&Command<()>> = commands.iter().collect();
    let base = container(native_button("Behind").on_press(Help::Open)).padding(20);

    focus::navigation(
        shortcuts_help_dialog(
            base,
            &Localizations::en(),
            open,
            &commands,
            query,
            Help::Query,
            Help::Close,
        )
        .os(LINUX),
    )
    .into()
}

type Dialog = Live<(bool, String), Help>;

fn dialog(size: (f32, f32)) -> Dialog {
    let mut ui = Live::new(
        size,
        (false, String::new()),
        |(open, query)| help_dialog(*open, query),
        |(open, query), message| match message {
            Help::Query(new) => query.clone_from(new),
            Help::Close => *open = false,
            Help::Open => *open = true,
        },
    );
    ui.state.0 = true;
    ui.rebuild();
    ui
}

fn focused(ui: &mut Dialog) -> Rectangle {
    ui.find(selector::is_focused()).expect("focus")
}

/// Whether the focus is on the row with the key cap `cap`.
fn on_row(ui: &mut Dialog, cap: &'static str) -> bool {
    let row = focused(ui);
    let cap = ui.find(cap).expect("key cap").center();

    row.contains(cap)
}

#[test]
fn the_dialog_opens_with_the_focus_in_the_search() {
    let mut ui = dialog((900.0, 700.0));

    ui.typewrite("f");
    ui.typewrite("ile");
    assert_eq!(ui.state.1, "file");
    assert!(ui.find("O").is_some());
    assert!(ui.find("K").is_none(), "Search is filtered out");

    // The first Escape clears the text and the second closes.
    ui.key(Named::Escape);
    assert_eq!(ui.state, (true, String::new()));
    ui.key(Named::Escape);
    assert!(!ui.state.0);
}

#[test]
fn disabled_commands_and_those_without_a_group_show() {
    let mut ui = dialog((900.0, 700.0));

    assert!(ui.find("S").is_some(), "disabled commands stay");
    assert!(ui.find(Localizations::en().general_shortcuts()).is_some());

    ui.typewrite("zzz");
    assert!(ui.find(Localizations::en().no_shortcuts_found()).is_some());
}

#[test]
fn the_arrows_move_between_the_search_and_the_rows() {
    let mut ui = dialog((900.0, 700.0));
    let search = focused(&mut ui);

    ui.key(Named::ArrowUp);
    assert_eq!(focused(&mut ui), search);

    for cap in ["N", "O", "S", "G", "K", "F1"] {
        ui.key(Named::ArrowDown);
        assert!(on_row(&mut ui, cap), "{cap}");
    }
    let last = focused(&mut ui);
    ui.key(Named::ArrowDown);
    assert_eq!(focused(&mut ui), last, "the last row keeps the focus");

    for _ in 0..6 {
        ui.key(Named::ArrowUp);
    }
    assert_eq!(focused(&mut ui), search);

    // The clear button between the search and the rows is skipped.
    ui.typewrite("file");
    ui.key(Named::ArrowDown);
    assert!(on_row(&mut ui, "N"));
    ui.key(Named::Escape);
    assert_eq!(ui.messages.last(), Some(&Help::Close));
}

#[test]
fn a_wide_help_takes_two_columns() {
    let mut wide = dialog((900.0, 700.0));
    let first = wide.find("File").expect("row");
    let second = wide.find("Navigation").expect("row");
    assert!(second.x > first.x + 300.0);

    let mut narrow = dialog((500.0, 700.0));
    let first = narrow.find("File").expect("row");
    let second = narrow.find("Navigation").expect("row");
    assert_eq!(first.x, second.x);
    assert!(second.y > first.y);
}

/// The focused row is found by the pixels of its focus ring.
#[test]
fn the_rows_scroll_to_the_focused_one() {
    let mut ui = dialog((500.0, 300.0));
    let theme = Theme::base(Brightness::Light, Accent::default().color(), Contrast::High);
    let ring = theme.focus_ring().into_rgba8();
    let shows_ring = |ui: &mut Dialog| {
        ui.frame(Instant::now());
        ui.frame(Instant::now());
        let pixel = ui.screenshot(&theme);

        (0..300).any(|y| {
            (0..500).any(|x| {
                let color = pixel(iced::Point::new(x as f32, y as f32));
                color == [ring[0], ring[1], ring[2]]
            })
        })
    };

    for _ in 0..6 {
        ui.key(Named::ArrowDown);
        assert!(shows_ring(&mut ui));
    }
}

#[test]
fn the_view_takes_all_its_height_in_a_page() {
    let commands = commands();
    let commands: Vec<&Command<()>> = commands.iter().collect();
    let page: Element<'_, Help> = iced::widget::scrollable(
        container(shortcuts_help(&Localizations::en(), &commands, "", Help::Query).os(LINUX))
            .id("help"),
    )
    .into();
    let mut ui: simulator::Simulator<'_, Help, Theme> =
        simulator::Simulator::with_size(support::settings(), (400.0, 200.0), page);
    let help = ui.find(selector::id("help")).expect("help").bounds();

    // Six rows of 48 pixels, three headings and the search field.
    assert!(help.height > 6.0 * 48.0, "{help:?}");
}

/// The labels on two systems and the states of the recorder.
fn catalog() -> Element<'static, ()> {
    let labels = |os| {
        row(["Mod+K", "Mod+Shift+P", "Alt+Enter", "G H"]
            .map(|text| shortcut_label(&shortcut(text)).os(os).into()))
        .spacing(24)
    };
    let recorder = |value: Option<&str>| {
        shortcut_recorder(&Localizations::en(), value.map(shortcut).as_ref()).os(LINUX)
    };
    let recorders = row![
        recorder(None).on_change(|_| ()).id("recorder"),
        recorder(None).on_change(|_| ()),
        recorder(Some("Mod+Shift+K")).on_change(|_| ()),
        recorder(Some("F1")),
    ]
    .spacing(12);

    column![
        labels(LINUX),
        labels(OperatingSystem::Macos),
        shortcut_label(&shortcut("Mod+K")).os(LINUX).enabled(false),
        recorders,
        Space::new().height(Length::Fill),
    ]
    .spacing(16)
    .padding(16)
    .into()
}

fn snapshot(theme: &Theme, name: &str) {
    let mut ui: simulator::Simulator<'_, (), Theme> =
        simulator::Simulator::with_size(support::settings(), (720.0, 200.0), catalog());
    ui.click(selector::id("recorder")).expect("recorder");
    let widgets = ui.snapshot(theme).expect("snapshot");
    support::golden!(&widgets, &format!("shortcut_widgets_{name}"));

    let mut ui: simulator::Simulator<'_, Help, Theme> = simulator::Simulator::with_size(
        support::settings(),
        (840.0, 480.0),
        help_dialog(true, "file"),
    );
    ui.tap_key(Named::ArrowDown);
    let found = ui.snapshot(theme).expect("snapshot");
    support::golden!(&found, &format!("shortcuts_help_found_{name}"));

    let mut ui: simulator::Simulator<'_, Help, Theme> =
        simulator::Simulator::with_size(support::settings(), (840.0, 480.0), help_dialog(true, ""));
    let help = ui.snapshot(theme).expect("snapshot");
    support::golden!(&help, &format!("shortcuts_help_{name}"));
}

#[test]
fn shortcut_widgets_light() {
    snapshot(&Theme::light(), "light");
}

#[test]
fn shortcut_widgets_dark() {
    snapshot(&Theme::dark(), "dark");
}

#[test]
fn shortcut_widgets_light_high_contrast() {
    let theme = Theme::base(Brightness::Light, Accent::default().color(), Contrast::High);

    snapshot(&theme, "light_high_contrast");
}

#[test]
fn a_narrow_window_keeps_less_space_around_the_help() {
    let content = |width| {
        let mut ui = dialog((width, 480.0));

        focused(&mut ui).width
    };

    // 12 pixels at each side instead of 40.
    assert_eq!(content(599.0) - content(600.0), 55.0);
}
