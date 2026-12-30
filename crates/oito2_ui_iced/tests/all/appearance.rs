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

//! The appearance preferences: the radii and spacing of each level, the text
//! scale, reduced motion and golden snapshots of a page with the main
//! widgets. Run with `ICED_TEST_BACKEND=tiny-skia`; refresh the goldens with
//! `OITO2_UPDATE_GOLDENS=1`.

use std::time::{Duration, Instant};

use oito2_ui_iced_test_utils as support;

use iced::advanced::clipboard;
use iced::advanced::renderer::Headless;
use iced::widget::{Space, column, row};
use iced::{Event, Length, Size, mouse, window};
use iced_test::runtime::{UserInterface, user_interface};
use iced_test::{selector, simulator};
use oito2_ui_iced::animation::motion_duration;
use oito2_ui_iced::appearance::{self, Appearance, Density, InputDensity, Roundness};
use oito2_ui_iced::date::Date;
use oito2_ui_iced::icon::lucide;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::tokens::{motion, typography};
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::{
    alert, button, calendar, chips, containers, controls, dialog, expandable, info, list_tile,
    navigation_rail, number_entry, pagination, pin_entry, progress, search, segment_group, sidebar,
    skeleton, slider, steps, tab_bar, text_field, toggle_group, toggles,
};
use oito2_ui_iced::window::header_bar;
use oito2_ui_iced::{Element, Theme, density};

/// Sets the preferences of the test and restores the default ones at its end.
struct Preferences;

impl Preferences {
    fn set(appearance: Appearance) -> Self {
        appearance::set(appearance);
        Self
    }
}

impl Drop for Preferences {
    fn drop(&mut self) {
        appearance::set(Appearance::DEFAULT);
    }
}

#[test]
fn each_roundness_has_its_radii() {
    let radii = |roundness| {
        let _preferences = Preferences::set(Appearance {
            roundness,
            ..Appearance::DEFAULT
        });
        let shape = appearance::shape();
        [shape.xs, shape.s, shape.m, shape.l, shape.full]
    };

    assert_eq!(radii(Roundness::Round), [4.0, 8.0, 16.0, 32.0, 9999.0]);
    assert_eq!(radii(Roundness::SlightlyRound), [2.0, 8.0, 8.0, 8.0, 8.0]);
    assert_eq!(radii(Roundness::Square), [2.0; 5]);
}

#[test]
fn each_density_has_its_spacing_and_touch_keeps_the_standard_one() {
    let steps = |density, input_density| {
        let spacing = Appearance {
            density,
            input_density,
            ..Appearance::DEFAULT
        }
        .spacing();
        [
            spacing.xs,
            spacing.sm,
            spacing.md,
            spacing.lg,
            spacing.xl,
            spacing.xxl,
            spacing.xxxl,
        ]
    };
    let standard = [4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0];

    assert_eq!(
        steps(Density::Compact, InputDensity::Pointer),
        [4.0, 4.0, 8.0, 8.0, 16.0, 24.0, 32.0]
    );
    assert_eq!(steps(Density::Standard, InputDensity::Pointer), standard);
    assert_eq!(
        steps(Density::Spacious, InputDensity::Pointer),
        [8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0]
    );
    assert_eq!(steps(Density::Compact, InputDensity::Touch), standard);
    assert_eq!(steps(Density::Spacious, InputDensity::Touch), standard);
}

#[test]
fn the_theme_carries_the_preferences() {
    let theme = Theme::dark()
        .with_roundness(Roundness::Square)
        .with_density(Density::Compact)
        .with_input_density(InputDensity::Touch)
        .with_reduce_motion(true)
        .with_text_scale(1.5)
        .with_name("Mine");

    assert_eq!(
        theme.appearance(),
        Appearance {
            roundness: Roundness::Square,
            density: Density::Compact,
            input_density: InputDensity::Touch,
            reduce_motion: true,
            text_scale: 1.5,
        }
    );
    assert_eq!(theme.shape().m, 2.0);
    assert_eq!(Theme::dark().appearance(), Appearance::DEFAULT);
}

#[test]
fn the_text_scale_grows_the_texts_and_the_controls() {
    let height = |text_scale| {
        let _preferences = Preferences::set(Appearance {
            text_scale,
            ..Appearance::DEFAULT
        });
        (
            typography::BODY_MEDIUM.scaled_size(),
            density::control_height(),
        )
    };

    assert_eq!(height(1.0), (14.0, 40.0));
    assert_eq!(height(1.5), (21.0, 44.0));
    assert_eq!(height(2.0), (28.0, 56.0));

    for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(height(invalid), (14.0, 40.0), "{invalid}");
    }
}

#[test]
fn setting_the_input_density_keeps_the_other_preferences() {
    let _preferences = Preferences::set(Appearance {
        roundness: Roundness::Square,
        ..Appearance::DEFAULT
    });

    density::set(InputDensity::Touch);

    assert_eq!(appearance::get().roundness, Roundness::Square);
    assert_eq!(appearance::get().input_density, InputDensity::Touch);
}

#[test]
fn reduced_motion_drops_the_durations() {
    assert_eq!(
        motion_duration(motion::DURATION_NORMAL),
        motion::DURATION_NORMAL
    );

    let _preferences = Preferences::set(Appearance {
        reduce_motion: true,
        ..Appearance::DEFAULT
    });

    assert_eq!(motion_duration(motion::DURATION_NORMAL), Duration::ZERO);
}

/// The name of a widget that animates and how to build it in its first or
/// its second state.
type Moving = (&'static str, fn(bool) -> Element<'static, ()>);

const MOVING: [Moving; 12] = [
    ("checkbox", |on| {
        toggles::checkbox(on).on_change(|_| ()).into()
    }),
    ("radio", |on| {
        toggles::radio(1, on.then_some(1)).on_change(|_| ()).into()
    }),
    ("switch", |on| toggles::switch(on).on_toggle(|_| ()).into()),
    ("tab bar", |on| {
        tab_bar::tab_bar([tab_bar::tab("One"), tab_bar::tab("Two")], usize::from(on))
            .on_select(|_| ())
            .into()
    }),
    ("segment group", |on| {
        segment_group::segment_group(
            [
                segment_group::segment(false, "One"),
                segment_group::segment(true, "Two"),
            ],
            Some(on),
        )
        .on_change(|_| ())
        .into()
    }),
    ("expandable", |on| {
        expandable::expandable("Details", "Content", on)
            .on_toggle(|_| ())
            .into()
    }),
    ("sidebar", |on| {
        sidebar::sidebar(&Localizations::en(), Some(0), |_| ())
            .section(sidebar::section([sidebar::item(0, lucide::INBOX, "Inbox")]))
            .collapsed(on)
            .into()
    }),
    ("linear progress", |_| {
        progress::linear_indeterminate().into()
    }),
    ("skeleton", |_| skeleton::text(1).into()),
    ("skeleton switcher", |on| {
        skeleton::switcher(!on, Space::new().height(12), "Content").into()
    }),
    ("alert stack", |on| {
        alert::alert_stack(
            &Localizations::en(),
            on.then(|| (0, alert::alert(InfoType::Danger).title("Failed"))),
        )
        .into()
    }),
    ("circular progress", |_| {
        progress::circular_indeterminate().into()
    }),
];

fn renderer() -> iced::Renderer {
    let backend = std::env::var("ICED_TEST_BACKEND").ok();

    iced_test::futures::futures::executor::block_on(<iced::Renderer as Headless>::new(
        oito2_ui_iced::font::INTER,
        iced::Pixels(16.0),
        backend.as_deref(),
    ))
    .expect("headless renderer")
}

/// Shows the first state of `view`, then the second one, and returns what
/// the third frame asks for.
fn redraw_after_a_change(view: fn(bool) -> Element<'static, ()>) -> window::RedrawRequest {
    // Loads the fonts of the tests.
    let _ = simulator::Simulator::<(), Theme>::with_settings(support::settings(), view(false));
    let mut renderer = renderer();
    let size = Size::new(400.0, 600.0);
    let start = Instant::now();
    let mut cache = user_interface::Cache::default();
    let mut request = window::RedrawRequest::Wait;

    for (second, at) in [(false, 0), (true, 16), (true, 32)] {
        let mut ui = UserInterface::build(view(second), size, cache, &mut renderer);
        let (state, _) = ui.update(
            &[Event::Window(window::Event::RedrawRequested(
                start + Duration::from_millis(at),
            ))],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        request = match state {
            user_interface::State::Updated { redraw_request, .. } => redraw_request,
            user_interface::State::Outdated => window::RedrawRequest::NextFrame,
        };
        cache = ui.into_cache();
    }

    request
}

#[test]
fn with_reduced_motion_no_widget_asks_for_animation_frames() {
    for (name, view) in MOVING {
        assert_eq!(
            redraw_after_a_change(view),
            window::RedrawRequest::NextFrame,
            "{name}"
        );
    }

    let _preferences = Preferences::set(Appearance {
        reduce_motion: true,
        ..Appearance::DEFAULT
    });

    for (name, view) in MOVING {
        assert_eq!(
            redraw_after_a_change(view),
            window::RedrawRequest::Wait,
            "{name}"
        );
    }
}

#[test]
fn a_widget_cannot_turn_the_motion_back_on() {
    let _preferences = Preferences::set(Appearance {
        reduce_motion: true,
        ..Appearance::DEFAULT
    });
    let mut ui = simulator::Simulator::<(), Theme>::with_settings(
        support::settings(),
        progress::linear_indeterminate().animated(true),
    );
    let first = ui.snapshot(&Theme::light()).expect("snapshot");
    let _ = ui.simulate([Event::Window(window::Event::RedrawRequested(
        Instant::now() + Duration::from_millis(400),
    ))]);
    let second = ui.snapshot(&Theme::light()).expect("snapshot");

    assert_eq!(
        support::pixels(&first, "still").rgba,
        support::pixels(&second, "still").rgba
    );
}

/// A page with the main widgets.
fn page() -> Element<'static, ()> {
    let localizations = Localizations::en();
    let left = column![
        row![
            button::filled("Save").on_press(()),
            button::outlined("Cancel").on_press(()),
            button::icon_button(lucide::SETTINGS).on_press(()),
        ]
        .spacing(appearance::spacing().sm),
        text_field::text_field("Name", "Typed value")
            .label("Name")
            .helper("Helper text")
            .on_input(|_| ())
            .id("field"),
        number_entry::number_entry(&localizations, 12.0).on_change(|_| ()),
        search::search_field(&localizations, "").on_input(|_| ()),
        chips::choice_chip_bar(["All", "Images", "Videos"], &[false, true, false])
            .on_select(|_| ()),
        controls::check_button(
            toggles::checkbox(true).on_change(|_| ()),
            "Show hidden files"
        ),
        controls::switch_button(toggles::switch(true).on_toggle(|_| ()), "Dark style"),
        pagination::pagination(2, 4).on_change(|_| ()),
    ]
    .spacing(appearance::spacing().md)
    .width(Length::FillPortion(1));
    let right = column![
        tab_bar::tab_bar([tab_bar::tab("General"), tab_bar::tab("Advanced")], 0).on_select(|_| ()),
        row![
            toggle_group::toggle_group(
                [
                    toggle_group::item("left", "Left"),
                    toggle_group::item("right", "Right")
                ],
                &["right"],
            )
            .vertical(true)
            .on_change(|_| ()),
            segment_group::segment_group(
                [
                    segment_group::segment(0, "List"),
                    segment_group::segment(1, "Grid")
                ],
                Some(1),
            )
            .on_change(|_| ()),
        ]
        .spacing(appearance::spacing().sm),
        containers::border_container(column![
            list_tile::list_tile()
                .title("Documents")
                .subtitle("12 files")
                .selected(true)
                .on_press(()),
            list_tile::list_tile().title("Pictures").on_press(()),
        ])
        .width(Length::Fill),
        info::info_box(InfoType::Warning)
            .title("Low space")
            .subtitle("The disk is almost full."),
        info::info_badge(InfoType::Success, "Saved"),
        expandable::expandable("Details", "Content of the details", true).on_toggle(|_| ()),
    ]
    .spacing(appearance::spacing().md)
    .width(Length::FillPortion(1));

    iced::widget::container(row![left, right].spacing(appearance::spacing().lg))
        .padding(appearance::spacing().lg)
        .into()
}

/// The widgets with fixed sizes that hold a text: bars, days, steps, marks
/// and cells.
fn fixed_sizes() -> Element<'static, ()> {
    let localizations = Localizations::en();
    let day = |day| Date::new(2026, 10, day).expect("valid date");

    column![
        header_bar(|_| ()).title("Documents"),
        dialog::title_bar().title("Preferences").on_close(()),
        steps::steps(
            [
                steps::step("Account").description("Your e-mail"),
                steps::step("Payment").error(true),
                steps::step("Done"),
            ],
            1,
        )
        .on_select(|_| ()),
        slider::slider(50.0)
            .range(0.0, 100.0)
            .marks([
                slider::mark(0.0).label("0%"),
                slider::mark(50.0).label("50%")
            ])
            .on_change(|_| ()),
        row![
            calendar::calendar(day(20))
                .limits(day(1), day(31))
                .localizations(&localizations)
                .on_select(|_| ()),
            navigation_rail::navigation_rail(
                vec![
                    navigation_rail::item(lucide::HOUSE, "Home"),
                    navigation_rail::item(lucide::SETTINGS, "Settings"),
                ],
                Some(0),
            )
            .style(navigation_rail::NavigationRailStyle::Labelled)
            .on_select(|_| ()),
            pin_entry::pin_entry("42").length(4).on_change(|_| ()),
        ]
        .spacing(appearance::spacing().md),
    ]
    .spacing(appearance::spacing().md)
    .into()
}

#[test]
fn the_bars_grow_with_the_title() {
    assert_eq!(density::title_bar_height(), 40.0);

    let _preferences = Preferences::set(Appearance {
        text_scale: 2.0,
        ..Appearance::DEFAULT
    });

    assert_eq!(density::title_bar_height(), 49.0);
}

#[test]
fn fixed_sizes_text_scale_golden() {
    let appearance = Appearance {
        text_scale: 2.0,
        ..Appearance::DEFAULT
    };
    let _preferences = Preferences::set(appearance);
    let mut ui = simulator::Simulator::with_size(
        support::settings(),
        Size::new(1100.0, 1000.0),
        fixed_sizes(),
    );
    let snapshot = ui
        .snapshot(&Theme::light().with_appearance(appearance))
        .expect("snapshot");

    support::golden!(&snapshot, "appearance_fixed_sizes_text_200");
}

fn snapshot(appearance: Appearance, name: &str) {
    let _preferences = Preferences::set(appearance);
    let scale = appearance.text_scale;
    let mut ui = simulator::Simulator::with_size(
        support::settings(),
        Size::new(720.0 * scale, 640.0 * scale),
        page(),
    );
    let field = ui.find(selector::id("field")).expect("field").bounds();
    let snapshot = ui
        .snapshot(&Theme::light().with_appearance(appearance))
        .expect("snapshot");

    assert!(field.height >= density::control_height());
    support::golden!(&snapshot, name);
}

#[test]
fn default_golden() {
    snapshot(Appearance::DEFAULT, "appearance_default");
}

#[test]
fn slightly_round_golden() {
    snapshot(
        Appearance {
            roundness: Roundness::SlightlyRound,
            ..Appearance::DEFAULT
        },
        "appearance_slightly_round",
    );
}

#[test]
fn square_golden() {
    snapshot(
        Appearance {
            roundness: Roundness::Square,
            ..Appearance::DEFAULT
        },
        "appearance_square",
    );
}

#[test]
fn compact_golden() {
    snapshot(
        Appearance {
            density: Density::Compact,
            ..Appearance::DEFAULT
        },
        "appearance_compact",
    );
}

#[test]
fn spacious_golden() {
    snapshot(
        Appearance {
            density: Density::Spacious,
            ..Appearance::DEFAULT
        },
        "appearance_spacious",
    );
}

#[test]
fn text_scale_goldens() {
    for (text_scale, name) in [(1.5, "appearance_text_150"), (2.0, "appearance_text_200")] {
        snapshot(
            Appearance {
                text_scale,
                ..Appearance::DEFAULT
            },
            name,
        );
    }
}
