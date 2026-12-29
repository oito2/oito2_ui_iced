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
//! The frame of a window: menu bar, submenus, header bar, sidebar, islands,
//! status bar, command search button and preferences, with golden images of
//! the whole frame. Run with `ICED_TEST_BACKEND=tiny-skia`; refresh the
//! goldens with `OITO2_UPDATE_GOLDENS=1`.

use oito2_ui_iced_test_utils as support;

use iced::keyboard::key::Named;
use iced::widget::{Space, column, row};
use iced::{Length, Padding, Point};
use iced_test::selector::{self, Candidate};
use iced_test::simulator::Simulator;
use oito2_ui_iced::appearance::{Density, Roundness};
use oito2_ui_iced::density::{self, InputDensity};
use oito2_ui_iced::foundation::OperatingSystem;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::preferences::{AppearancePreferences, ThemeMode};
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::command_search::command_search;
use oito2_ui_iced::widget::menu_bar::{MenuBar, menu, menu_bar};
use oito2_ui_iced::widget::tab_bar::{tab, tab_bar};
use oito2_ui_iced::widget::{button, island, menu, preferences, sidebar, status_bar};
use oito2_ui_iced::window::{self, DecorationMode, header_bar, header_search};
use oito2_ui_iced::{Element, Theme};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Menu(Option<usize>),
    Main(bool),
    New,
    Recent,
    Undo,
    Window,
    Searching(bool),
    Query(String),
    Tab(usize),
    Open(&'static str),
    Folders,
    Add,
    Toggle,
    Palette,
    Preferences(AppearancePreferences),
    Volume(bool),
}

type Ui<'a> = Simulator<'a, Message, Theme>;

/// Restores the pointer density when a test ends.
struct Touch;

impl Touch {
    fn set() -> Self {
        density::set(InputDensity::Touch);
        Self
    }
}

impl Drop for Touch {
    fn drop(&mut self) {
        density::set(InputDensity::Pointer);
    }
}

fn en() -> Localizations {
    Localizations::en()
}

fn ui<'a>(size: (f32, f32), view: impl Into<Element<'a, Message>>) -> Ui<'a> {
    Simulator::with_size(
        support::settings(),
        size,
        oito2_ui_iced::focus::navigation(view.into()),
    )
}

fn messages(ui: Ui<'_>) -> Vec<Message> {
    ui.into_messages().collect()
}

fn shows(ui: &mut Ui<'_>, text: &'static str) -> bool {
    ui.find(text).is_ok()
}

/// The bounds of the focusable elements, in layout order.
fn focusables(ui: &mut Ui<'_>) -> Vec<iced::Rectangle> {
    let mut found = Vec::new();
    let _ = ui.find(|candidate: Candidate<'_>| -> Option<()> {
        if let Candidate::Focusable { bounds, .. } = candidate {
            found.push(bounds);
        }
        None
    });
    found
}

fn focused(ui: &mut Ui<'_>) -> Option<iced::Rectangle> {
    ui.find(selector::is_focused())
        .ok()
        .map(|target| target.bounds())
}

fn menus(open: Option<usize>) -> MenuBar<'static, Message> {
    menu_bar(&en(), open, Message::Menu)
        .menu(menu(
            "File",
            [
                menu::item("New")
                    .icon(lucide::PLUS)
                    .shortcut("Ctrl+N")
                    .on_press(Message::New),
                menu::submenu(
                    "Open recent",
                    [
                        menu::item("Unavailable"),
                        menu::item("Report").on_press(Message::Recent),
                    ],
                ),
                menu::separator(),
                menu::submenu("Export", []),
            ],
        ))
        .menu(menu("Edit", [menu::item("Undo").on_press(Message::Undo)]))
}

const WIDE: (f32, f32) = (900.0, 500.0);

#[test]
fn the_menu_bar_opens_moves_and_closes_its_menus() {
    let mut bar = ui(WIDE, menus(None));
    bar.click("Edit").expect("button");
    assert_eq!(messages(bar), [Message::Menu(Some(1))]);

    let mut bar = ui(WIDE, menus(Some(0)));
    assert!(shows(&mut bar, "Ctrl+N"));
    let edit = bar.find("Edit").expect("button").bounds();
    bar.point_at(edit.center());
    let _ = bar.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
        position: edit.center(),
    })]);
    assert_eq!(messages(bar), [Message::Menu(Some(1))]);

    let mut bar = ui(WIDE, menus(Some(0)));
    bar.click("File").expect("button");
    assert_eq!(messages(bar), [Message::Menu(None)]);

    let mut bar = ui(WIDE, menus(Some(0)));
    bar.tap_key(Named::Escape);
    assert_eq!(messages(bar), [Message::Menu(None)]);
}

#[test]
fn the_arrow_keys_move_between_the_menus() {
    for (open, key, target) in [
        (0, Named::ArrowRight, 1),
        (1, Named::ArrowRight, 0),
        (0, Named::ArrowLeft, 1),
    ] {
        let mut bar = ui(WIDE, menus(Some(open)));
        bar.tap_key(key);
        let button = focusables(&mut bar)[target];
        assert_eq!(focused(&mut bar), Some(button));
        assert_eq!(messages(bar), [Message::Menu(Some(target))]);
    }
}

#[test]
fn a_submenu_opens_with_the_keyboard_and_runs_its_items() {
    let mut bar = ui(WIDE, menus(Some(0)));
    assert!(!shows(&mut bar, "Report"));

    bar.tap_key(Named::ArrowDown);
    bar.tap_key(Named::ArrowDown);
    bar.tap_key(Named::ArrowRight);
    // The first enabled item of the submenu is highlighted.
    bar.tap_key(Named::Enter);

    assert_eq!(messages(bar), [Message::Recent, Message::Menu(None)]);
}

#[test]
fn a_submenu_closes_before_its_menu() {
    for key in [Named::ArrowLeft, Named::Escape] {
        let mut bar = ui(WIDE, menus(Some(0)));
        bar.tap_key(Named::ArrowDown);
        bar.tap_key(Named::ArrowDown);
        bar.tap_key(Named::Enter);
        bar.tap_key(key);
        assert_eq!(messages(bar), [], "{key:?} closes only the submenu");
    }

    let mut bar = ui(WIDE, menus(Some(0)));
    bar.tap_key(Named::ArrowDown);
    bar.tap_key(Named::ArrowDown);
    bar.tap_key(Named::Enter);
    bar.tap_key(Named::Escape);
    bar.tap_key(Named::Escape);
    assert_eq!(messages(bar), [Message::Menu(None)]);
}

#[test]
fn a_submenu_opens_under_the_pointer_and_a_click_runs_its_items() {
    let mut bar = ui(WIDE, menus(Some(0)));
    let move_to = |ui: &mut Ui<'_>, position: Point| {
        ui.point_at(position);
        let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position,
        })]);
    };
    // The rows are 32 pixels tall or more, below the bar.
    let theme = Theme::light();
    let _ = bar.snapshot(&theme);
    let mut y = 40.0;
    while y < 160.0 {
        move_to(&mut bar, Point::new(60.0, y));
        y += 4.0;
        if shows(&mut bar, "Report") {
            break;
        }
    }

    bar.click("Report").expect("the submenu is open");
    assert_eq!(messages(bar), [Message::Recent, Message::Menu(None)]);
}

#[test]
fn a_narrow_or_touch_menu_bar_is_one_button() {
    let mut bar = ui((400.0, 300.0), menus(None));
    assert!(!shows(&mut bar, "File"));
    let button = focusables(&mut bar);
    assert_eq!(button.len(), 1);
    bar.point_at(button[0].center());
    let _ = bar.simulate(iced_test::simulator::click());
    assert_eq!(messages(bar), [Message::Menu(Some(0))]);

    let mut bar = ui((400.0, 300.0), menus(Some(0)));
    bar.tap_key(Named::ArrowDown);
    bar.tap_key(Named::ArrowDown);
    bar.tap_key(Named::ArrowRight);
    bar.tap_key(Named::Enter);
    assert_eq!(messages(bar), [Message::Undo, Message::Menu(None)]);

    let mut bar = ui((400.0, 300.0), menus(None).collapsed(false));
    assert!(shows(&mut bar, "File"));

    let _touch = Touch::set();
    let mut bar = ui(WIDE, menus(None));
    assert!(!shows(&mut bar, "File"));
}

fn search(active: bool, value: &str) -> window::HeaderSearch<'static, Message> {
    header_search(&en(), value, active, Message::Searching).on_input(Message::Query)
}

#[test]
fn the_search_of_a_header_bar_opens_and_closes() {
    let bar = |active| {
        header_bar(|_| Message::Window)
            .title("Files")
            .control_style(oito2_ui_iced::foundation::WindowControlStyle::None)
            .header_search(search(active, ""))
    };

    let mut closed = ui(WIDE, bar(false));
    assert!(shows(&mut closed, "Files"));
    closed.tap_key(Named::Tab);
    closed.tap_key(Named::Enter);
    assert_eq!(messages(closed), [Message::Searching(true)]);

    let mut open = ui(WIDE, bar(true));
    assert!(!shows(&mut open, "Files"));
    // The open search has the focus, so the text goes to the field.
    let _ = open.typewrite("a");
    open.tap_key(Named::Escape);
    assert_eq!(
        messages(open),
        [Message::Query("a".to_owned()), Message::Searching(false)]
    );
}

#[test]
fn a_touch_search_takes_the_whole_bar() {
    let _touch = Touch::set();
    let bar = header_bar(|_| Message::Window)
        .title("Files")
        .control_style(oito2_ui_iced::foundation::WindowControlStyle::None)
        .start(button::text("Start").on_press(Message::New))
        .end(button::text("End").on_press(Message::New))
        .header_search(search(true, ""));
    let mut bar = ui((500.0, 300.0), bar);
    assert!(!shows(&mut bar, "Start"));
    assert!(!shows(&mut bar, "End"));

    let back = focusables(&mut bar)[0];
    bar.point_at(back.center());
    let _ = bar.simulate(iced_test::simulator::click());
    assert_eq!(messages(bar), [Message::Searching(false)]);
}

#[test]
fn the_main_menu_and_the_tabs_of_a_header_bar() {
    let bar = |open| {
        header_bar(|_| Message::Window)
            .control_style(oito2_ui_iced::foundation::WindowControlStyle::None)
            .tabs(tab_bar([tab("One"), tab("Two")], 0).on_select(Message::Tab))
            .menu(
                &en(),
                [menu::item("About").on_press(Message::New)],
                open,
                Message::Main,
            )
    };

    let mut closed = ui(WIDE, bar(false));
    let one = closed.find("One").expect("tab").bounds();
    let two = closed.find("Two").expect("tab").bounds();
    let middle = (one.center_x() + two.center_x()) / 2.0;
    assert!((middle - WIDE.0 / 2.0).abs() < 2.0, "centered at {middle}");
    assert!((two.center_x() - one.center_x() - window::TAB_WIDTH).abs() < 8.0);
    closed.click("Two").expect("tab");
    let button = focusables(&mut closed).pop().expect("menu button");
    closed.point_at(button.center());
    let _ = closed.simulate(iced_test::simulator::click());
    assert_eq!(messages(closed), [Message::Tab(1), Message::Main(true)]);

    let mut open = ui(WIDE, bar(true));
    open.click("About").expect("item");
    assert_eq!(messages(open), [Message::New, Message::Main(false)]);
}

#[test]
fn a_narrow_touch_window_has_the_end_items_at_the_bottom() {
    let bar = || {
        header_bar(|_| Message::Window)
            .title("Files")
            .control_style(oito2_ui_iced::foundation::WindowControlStyle::None)
            .end(button::text("Share").on_press(Message::New))
            .header_search(search(false, ""))
    };
    assert!(bar().with_bottom_bar(400.0).1.is_none(), "with a pointer");

    let _touch = Touch::set();
    assert!(bar().with_bottom_bar(600.0).1.is_none(), "in a wide window");

    let (top, bottom) = bar().with_bottom_bar(400.0);
    let bottom = bottom.expect("a bottom bar");
    let mut view = ui(
        (400.0, 400.0),
        column![top, Space::new().height(Length::Fill), bottom],
    );
    let share = view.find("Share").expect("end item").bounds();
    assert!(share.y > 300.0);
    assert_eq!(focusables(&mut view).len(), 2);
}

fn places(collapsed: bool, expanded: bool) -> sidebar::Sidebar<'static, &'static str, Message> {
    sidebar::sidebar(&en(), Some("inbox"), Message::Open)
        .header(
            button::outlined("Compose")
                .width(Length::Fill)
                .on_press(Message::New),
        )
        .collapsed_header(button::icon_button(lucide::PLUS).on_press(Message::New))
        .section(sidebar::section([
            sidebar::item("inbox", lucide::INBOX, "Inbox").count(1200),
            sidebar::item("sent", lucide::SEND, "Sent"),
        ]))
        .section(
            sidebar::section([sidebar::item("work", lucide::FOLDER, "Work")])
                .title("Folders")
                .collapsible(expanded, Message::Folders)
                .on_add(Message::Add),
        )
        .footer(sidebar::section([sidebar::item(
            "settings",
            lucide::SETTINGS,
            "Settings",
        )]))
        .collapsed(collapsed)
}

#[test]
fn the_sidebar_publishes_its_items_and_section_actions() {
    let mut places = ui(WIDE, places(false, true));
    assert!(shows(&mut places, "1,200"));
    places.click("Sent").expect("item");
    places.click("Folders").expect("section title");
    places.click("Settings").expect("footer item");
    // Compose, Inbox, Sent, Folders, its "+" button, Work and Settings.
    let stops = focusables(&mut places);
    assert_eq!(stops.len(), 7);
    places.point_at(stops[4].center());
    let _ = places.simulate(iced_test::simulator::click());

    assert_eq!(
        messages(places),
        [
            Message::Open("sent"),
            Message::Folders,
            Message::Open("settings"),
            Message::Add,
        ]
    );
}

#[test]
fn a_collapsed_section_hides_its_items() {
    let mut places = ui(WIDE, places(false, false));
    assert!(shows(&mut places, "Folders"));
    assert!(!shows(&mut places, "Work"));
}

#[test]
fn a_collapsed_sidebar_shows_only_icons() {
    let mut places = ui(WIDE, row![places(true, true), "Content"]);
    assert!(!shows(&mut places, "Sent"));
    assert!(!shows(&mut places, "Folders"));
    assert_eq!(places.find("Content").expect("text").bounds().x, 56.0);

    // The "+" button of the header, the four items.
    let stops = focusables(&mut places);
    assert_eq!(stops.len(), 5);
    places.point_at(stops[2].center());
    let _ = places.simulate(iced_test::simulator::click());
    assert_eq!(messages(places), [Message::Open("sent")]);
}

#[test]
fn the_command_search_button_shrinks_to_its_icon() {
    let hint = en().search_or_run_command();
    let view = || {
        command_search(&en())
            .operating_system(OperatingSystem::Linux)
            .on_press(Message::Palette)
    };

    let mut wide = ui(WIDE, view());
    assert!(shows(&mut wide, "Ctrl"));
    assert_eq!(focusables(&mut wide)[0].width, 420.0);
    wide.click(hint).expect("button");
    assert_eq!(messages(wide), [Message::Palette]);

    let mut narrow = ui((150.0, 300.0), view());
    assert!(!shows(&mut narrow, hint));
    narrow.tap_key(Named::Tab);
    narrow.tap_key(Named::Enter);
    assert_eq!(messages(narrow), [Message::Palette]);
}

#[test]
fn the_status_bar_shares_its_width_and_is_absent_on_touch() {
    let view = || {
        status_bar::status_bar::<Message>()
            .start("Saved")
            .end("Line 1")
            .end("UTF-8")
    };
    let mut bar = ui(WIDE, view());
    let end = bar.find("UTF-8").expect("end item").bounds();
    assert!((end.x + end.width - (WIDE.0 - 12.0)).abs() < 1.0);
    assert_eq!(bar.find("Saved").expect("start item").bounds().x, 12.0);

    let _touch = Touch::set();
    let mut bar = ui(WIDE, view());
    assert!(!shows(&mut bar, "Saved"));
}

#[test]
fn a_preferences_row_wraps_its_control() {
    let row = |width| {
        let mut row = ui(
            (width, 300.0),
            preferences::preferences_group().title("Sound").row(
                preferences::preferences_row("Volume", button::outlined("Change the volume"))
                    .subtitle("Of the alerts"),
            ),
        );
        let title = row.find("Volume").expect("title").bounds();
        let control = row.find("Change the volume").expect("control").bounds();
        (title, control)
    };

    let (title, control) = row(600.0);
    assert!(control.x > title.x + 200.0);
    let (title, control) = row(200.0);
    assert!(control.y > title.y + title.height);
}

#[test]
fn a_switch_row_is_one_stop_that_toggles() {
    let mut row = ui(
        WIDE,
        preferences::switch_row("Alerts", false, Message::Volume),
    );
    assert_eq!(focusables(&mut row).len(), 1);
    row.click("Alerts").expect("row");
    row.tap_key(Named::Tab);
    row.tap_key(Named::Space);
    assert_eq!(
        messages(row),
        [Message::Volume(true), Message::Volume(true)]
    );
}

#[test]
fn the_appearance_panel_publishes_the_new_preferences() {
    let base = AppearancePreferences::default();
    let size = (900.0, 1200.0);
    let panel =
        || preferences::appearance_panel(&en(), base, Message::Preferences).decoration(true);

    for (label, expected) in [
        (
            "Dark",
            AppearancePreferences {
                theme_mode: ThemeMode::Dark,
                ..base
            },
        ),
        (
            en().appearance_high_contrast(),
            AppearancePreferences {
                high_contrast: true,
                ..base
            },
        ),
        (
            en().appearance_system_accent(),
            AppearancePreferences {
                follow_system_accent: true,
                ..base
            },
        ),
        (
            en().appearance_square(),
            AppearancePreferences {
                roundness: Some(Roundness::Square),
                ..base
            },
        ),
        (
            en().appearance_compact(),
            AppearancePreferences {
                density: Some(Density::Compact),
                ..base
            },
        ),
        (
            en().appearance_decoration_app(),
            AppearancePreferences {
                decoration: DecorationMode::ClientSide,
                ..base
            },
        ),
    ] {
        let mut ui = ui(size, panel());
        ui.click(label).expect(label);
        assert_eq!(messages(ui), [Message::Preferences(expected)], "{label}");
    }

    let mut without = ui(
        size,
        preferences::appearance_panel(&en(), base, Message::Preferences),
    );
    assert!(!shows(&mut without, en().appearance_decoration()));

    let _touch = Touch::set();
    let mut touch = ui(size, panel());
    assert!(!shows(&mut touch, en().appearance_spacing()));
}

/// The whole frame of a window with a sidebar and an open submenu.
fn frame(open: Option<usize>, collapsed: bool) -> Element<'static, Message> {
    let bar = header_bar(|_| Message::Window)
        .frame()
        .start(sidebar::sidebar_toggle(&en(), collapsed).on_press(Message::Toggle))
        .start(menus(open))
        .title_element(
            command_search(&en())
                .operating_system(OperatingSystem::Linux)
                .on_press(Message::Palette),
        )
        .end(button::icon_button(lucide::CONTRAST).on_press(Message::New));
    let page = island::island(
        column![
            island::page_header("Inbox")
                .subtitle("1,200 unread")
                .action(button::icon_button(lucide::ELLIPSIS).on_press(Message::New)),
            "Content",
        ]
        .spacing(12),
    )
    .padding(16);

    iced::widget::container(column![
        bar,
        row![
            places(collapsed, true),
            iced::widget::container(page).padding(Padding {
                right: 8.0,
                ..Padding::ZERO
            }),
        ]
        .height(Length::Fill),
        status_bar::status_bar()
            .start("Saved")
            .end("Line 12, column 4")
            .end("UTF-8"),
    ])
    .class(oito2_ui_iced::theme::container::Class::Frame)
    .into()
}

#[test]
fn frame_goldens() {
    let blue = Accent::Blue.color();
    let light = Theme::base(Brightness::Light, blue, Contrast::Standard);

    for (name, theme, size, open, collapsed) in [
        ("frame_light", light.clone(), (1100.0, 480.0), None, false),
        (
            "frame_dark",
            Theme::base(Brightness::Dark, blue, Contrast::Standard),
            (1100.0, 480.0),
            Some(0),
            false,
        ),
        (
            "frame_high_contrast",
            Theme::base(Brightness::Light, blue, Contrast::High),
            (1100.0, 480.0),
            None,
            false,
        ),
        ("frame_720", light, (720.0, 480.0), None, true),
    ] {
        let mut ui = ui(size, frame(open, collapsed));
        if open.is_some() {
            ui.tap_key(Named::ArrowDown);
            ui.tap_key(Named::ArrowDown);
            ui.tap_key(Named::ArrowRight);
        }
        let snapshot = ui.snapshot(&theme).expect("snapshot");
        support::golden!(&snapshot, name);
    }
}

#[test]
fn appearance_panel_golden() {
    let mut ui = ui(
        (640.0, 760.0),
        iced::widget::container(
            preferences::appearance_panel(
                &en(),
                AppearancePreferences {
                    accent: Accent::Green,
                    high_contrast: true,
                    ..AppearancePreferences::default()
                },
                Message::Preferences,
            )
            .decoration(true),
        )
        .padding(16),
    );
    let snapshot = ui.snapshot(&Theme::light()).expect("snapshot");
    support::golden!(&snapshot, "appearance_panel");
}

#[test]
fn an_opened_search_takes_the_focus_from_the_page() {
    use iced::widget::text_input;

    let mut ui = crate::live::Live::new(
        (800.0, 300.0),
        false,
        |active| {
            oito2_ui_iced::focus::navigation(column![
                header_bar(|_| Message::Window)
                    .title("Files")
                    .header_search(search(*active, "")),
                text_input("", "").id("page").on_input(|_| Message::Undo),
            ])
            .into()
        },
        |_, _| {},
    );
    let field = ui.find(selector::id("page")).expect("field").center();
    ui.click(field);

    ui.state = true;
    ui.rebuild();
    ui.settle();
    ui.messages.clear();
    ui.typewrite("a");

    assert_eq!(ui.messages, [Message::Query("a".to_owned())]);
}
