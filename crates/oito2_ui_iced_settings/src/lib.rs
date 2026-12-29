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

//! Follows the desktop settings in OITO2 UI for Iced apps: the accent color, the
//! light or dark preference, high contrast, the window control style and the
//! window button layout.
//!
//! [`read`] returns the current settings; [`subscription`] yields them once
//! right away and again after every change, so an app keeps them in its
//! model and rebuilds its theme with [`theme`]:
//!
//! ```no_run
//! use iced::{Element, Subscription};
//! use oito2_ui_iced::Theme;
//! use oito2_ui_iced::theme::Brightness;
//! use oito2_ui_iced_settings::SystemSettings;
//!
//! struct App {
//!     settings: SystemSettings,
//! }
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Settings(SystemSettings),
//! }
//!
//! impl App {
//!     fn subscription(&self) -> Subscription<Message> {
//!         oito2_ui_iced_settings::subscription().map(Message::Settings)
//!     }
//!
//!     fn theme(&self) -> Theme {
//!         oito2_ui_iced_settings::theme(&self.settings, None, Brightness::Light)
//!     }
//! #   fn view(&self) -> Element<'_, Message, Theme> { iced::widget::text("").into() }
//! }
//! ```

#![deny(missing_docs)]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/icon-oito2_ui_iced-256.png"
)]
#![doc(
    html_favicon_url = "https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/icon-oito2_ui_iced-32.png"
)]

use iced::Subscription;
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream, StreamExt};
use oito2_ui_iced::Theme;
use oito2_ui_iced::appearance::Appearance;
use oito2_ui_iced::preferences::{AppearancePreferences, ThemeMode};
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_platform::RawSettings;

pub use oito2_ui_platform::{ColorScheme, Platform, SystemSettings};

/// The function a watcher calls with the settings it read.
type OnChange = Box<dyn Fn(&RawSettings) + Send>;

/// The current desktop settings of the running platform.
pub fn read() -> SystemSettings {
    oito2_ui_platform::read_system_settings()
}

/// Yields the desktop settings once right away and again after every
/// change, until the subscription is dropped.
///
/// When the platform cannot be watched, only the first reading is yielded.
pub fn subscription() -> Subscription<SystemSettings> {
    Subscription::run(watch)
}

/// The stream behind [`subscription`], over the watcher of the running
/// platform.
fn watch() -> impl Stream<Item = SystemSettings> {
    follow(|on_change| oito2_ui_platform::watch(on_change))
}

/// Starts a watcher with `start` and yields the settings each time it calls
/// the function it is given; the watcher itself reports the current settings
/// first and lives as long as the stream. When it does not start, yields one
/// reading and ends.
fn follow<W, E>(
    start: impl FnOnce(OnChange) -> Result<W, E> + Send + 'static,
) -> impl Stream<Item = SystemSettings>
where
    W: Send + 'static,
    E: Send + 'static,
{
    iced::stream::channel(8, async move |mut output| {
        let (sender, mut changes) = mpsc::unbounded();
        let platform = Platform::current();

        let watcher = start(Box::new(move |raw| {
            let _ = sender.unbounded_send(SystemSettings::compose(raw, platform));
        }));

        let Ok(_watcher) = watcher else {
            let _ = output.send(read()).await;
            return;
        };

        while let Some(settings) = changes.next().await {
            if output.send(settings).await.is_err() {
                break;
            }
        }
    })
}

/// The brightness the settings ask for, or `fallback` when the system
/// states no preference.
pub fn brightness(settings: &SystemSettings, fallback: Brightness) -> Brightness {
    match settings.color_scheme {
        Some(ColorScheme::Light) => Brightness::Light,
        Some(ColorScheme::Dark) => Brightness::Dark,
        None => fallback,
    }
}

/// The contrast level the settings ask for.
pub fn contrast(settings: &SystemSettings) -> Contrast {
    if settings.high_contrast {
        Contrast::High
    } else {
        Contrast::Standard
    }
}

/// The accent color of the settings, parsed from `#RRGGBB`, or `None` when
/// the system has none or it is not a valid color.
pub fn accent(settings: &SystemSettings) -> Option<iced::Color> {
    let color = oito2_ui_platform::foundation::Color::from_hex(settings.accent_color.as_deref()?)?;
    let [r, g, b, _] = color.to_rgba8();

    Some(iced::Color::from_rgb8(r, g, b))
}

/// The roundness, density, reduced motion, text scale and pointer or touch
/// sizes the settings ask for; round corners, the standard density, motion
/// and unscaled text when the system states no preference.
pub fn appearance(settings: &SystemSettings) -> Appearance {
    Appearance {
        roundness: settings.roundness.unwrap_or(Appearance::DEFAULT.roundness),
        density: settings.density.unwrap_or(Appearance::DEFAULT.density),
        input_density: settings.platform.input_density(),
        reduce_motion: settings.reduce_motion == Some(true),
        text_scale: text_scale(settings),
    }
}

/// The text scale to apply to the texts, or 1 when the system states none.
///
/// On X11 the window takes its scale factor from the font resolution of the
/// desktop, which already includes the text scale, so the scale is 1 there.
pub fn text_scale(settings: &SystemSettings) -> f32 {
    let set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    let wayland = set("WAYLAND_DISPLAY") || set("WAYLAND_SOCKET");
    let x11 = settings.platform.is_linux() && !wayland;

    // This variable replaces the font resolution as the source of the scale.
    text_scale_with(settings, x11 && !set("WINIT_X11_SCALE_FACTOR"))
}

/// The text scale of the settings, or 1 when it is `applied` already.
fn text_scale_with(settings: &SystemSettings, applied: bool) -> f32 {
    match settings.text_scale_factor {
        Some(factor) if !applied && factor.is_finite() && factor > 0.0 => factor as f32,
        _ => 1.0,
    }
}

/// The base theme that follows the settings: `accent`, or the system accent
/// color, or the fallback accent; the system light or dark preference, or
/// `fallback`; the system high-contrast preference; and the
/// [`appearance`] of the settings.
pub fn theme(
    settings: &SystemSettings,
    accent: Option<iced::Color>,
    fallback: Brightness,
) -> Theme {
    let color = accent
        .or_else(|| self::accent(settings))
        .unwrap_or_else(|| Accent::default().color());

    Theme::base(brightness(settings, fallback), color, contrast(settings))
        .with_appearance(appearance(settings))
}

/// The settings with the choices of `preferences` in place of those of the
/// system: the light or dark style, high contrast, which adds to that of
/// the system, the corners and the spacing. The accent color stays only when
/// the preferences follow it.
pub fn with_preferences(
    settings: &SystemSettings,
    preferences: &AppearancePreferences,
) -> SystemSettings {
    let mut settings = settings.clone();

    match preferences.theme_mode {
        ThemeMode::System => {}
        ThemeMode::Light => settings.color_scheme = Some(ColorScheme::Light),
        ThemeMode::Dark => settings.color_scheme = Some(ColorScheme::Dark),
    }

    settings.high_contrast |= preferences.high_contrast;
    settings.roundness = preferences.roundness.or(settings.roundness);
    settings.density = preferences.density.or(settings.density);

    if !preferences.follow_system_accent {
        settings.accent_color = None;
    }

    settings
}

/// The base theme of an application whose user chose `preferences`, under
/// the system `settings`. The accent is that of the preferences, unless they
/// follow the system and it has one; `fallback` is the brightness when
/// neither states any.
pub fn theme_with_preferences(
    settings: &SystemSettings,
    preferences: &AppearancePreferences,
    fallback: Brightness,
) -> Theme {
    let settings = with_preferences(settings, preferences);
    let color = accent(&settings).unwrap_or_else(|| preferences.accent.color());

    theme(&settings, Some(color), fallback)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::futures::executor::block_on;
    use oito2_ui_iced::appearance::{Density, Roundness};
    use oito2_ui_platform::foundation::{DesktopEnvironment, OperatingSystem};

    fn settings() -> SystemSettings {
        SystemSettings::fallback(
            Platform::new(OperatingSystem::Linux, false),
            Some(DesktopEnvironment::Gnome),
        )
    }

    #[test]
    fn without_preferences_the_fallbacks_apply() {
        let settings = settings();
        let theme = theme(&settings, None, Brightness::Dark);

        assert_eq!(theme.brightness(), Brightness::Dark);
        assert_eq!(theme.contrast(), Contrast::Standard);
        assert_eq!(
            theme,
            Theme::base(Brightness::Dark, Accent::Blue.color(), Contrast::Standard)
        );
    }

    #[test]
    fn the_system_preferences_drive_the_theme() {
        let mut settings = settings();
        settings.accent_color = Some("#12C6EE".to_owned());
        settings.color_scheme = Some(ColorScheme::Light);
        settings.high_contrast = true;
        let theme = theme(&settings, None, Brightness::Dark);

        assert_eq!(theme.brightness(), Brightness::Light);
        assert_eq!(theme.contrast(), Contrast::High);
        assert_eq!(
            theme.roles(),
            Theme::base(Brightness::Light, Accent::Cyan.color(), Contrast::High).roles()
        );
    }

    #[test]
    fn the_system_appearance_reaches_the_theme() {
        let mut settings = settings();
        assert_eq!(
            Appearance {
                input_density: appearance(&settings).input_density,
                ..Appearance::DEFAULT
            },
            appearance(&settings)
        );

        settings.roundness = Some(Roundness::Square);
        settings.density = Some(Density::Compact);
        settings.reduce_motion = Some(true);
        let appearance = theme(&settings, None, Brightness::Light).appearance();

        assert_eq!(appearance.roundness, Roundness::Square);
        assert_eq!(appearance.density, Density::Compact);
        assert!(appearance.reduce_motion);
    }

    #[test]
    fn the_text_scale_is_applied_only_once() {
        let mut settings = settings();
        assert_eq!(text_scale_with(&settings, false), 1.0);

        settings.text_scale_factor = Some(1.5);
        assert_eq!(text_scale_with(&settings, false), 1.5);
        assert_eq!(text_scale_with(&settings, true), 1.0);

        settings.text_scale_factor = Some(0.0);
        assert_eq!(text_scale_with(&settings, false), 1.0);
    }

    #[test]
    fn an_explicit_accent_wins_over_the_system_one() {
        let mut settings = settings();
        settings.accent_color = Some("#12C6EE".to_owned());
        let theme = theme(&settings, Some(Accent::Purple.color()), Brightness::Light);

        assert_eq!(
            theme.roles(),
            Theme::base(
                Brightness::Light,
                Accent::Purple.color(),
                Contrast::Standard
            )
            .roles()
        );
    }

    #[test]
    fn invalid_accents_are_ignored() {
        for text in ["", "2190A4", "#2190A", "#XYZXYZ"] {
            let mut settings = settings();
            settings.accent_color = Some(text.to_owned());

            assert_eq!(accent(&settings), None, "{text}");
        }
    }

    #[test]
    fn a_watcher_that_does_not_start_yields_one_reading() {
        let stream = follow(|_| Err::<(), _>("unsupported"));

        assert_eq!(block_on(stream.collect::<Vec<_>>()), [read()]);
    }

    #[test]
    fn the_stream_yields_only_what_the_watcher_reports() {
        let platform = Platform::current();
        let raw = |dark| {
            let mut raw = RawSettings::default();
            raw.color_scheme = Some(if dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            });
            raw
        };
        let expected = [
            SystemSettings::compose(&raw(true), platform),
            SystemSettings::compose(&raw(false), platform),
        ];

        let stream = follow(move |on_change| {
            on_change(&raw(true));
            on_change(&raw(false));
            Ok::<_, ()>(())
        });

        assert_eq!(block_on(stream.collect::<Vec<_>>()), expected);
        assert_ne!(expected[0], expected[1]);
    }

    #[test]
    fn preferences_come_before_the_system() {
        let mut settings = SystemSettings::fallback(Platform::current(), None);
        settings.color_scheme = Some(ColorScheme::Dark);
        settings.accent_color = Some("#0FA358".to_owned());
        settings.high_contrast = false;
        let chosen = AppearancePreferences {
            theme_mode: ThemeMode::Light,
            accent: Accent::Pink,
            roundness: Some(oito2_ui_iced::appearance::Roundness::Square),
            ..AppearancePreferences::default()
        };

        let theme = theme_with_preferences(&settings, &chosen, Brightness::Dark);
        assert_eq!(
            theme.roles(),
            Theme::base(Brightness::Light, Accent::Pink.color(), Contrast::Standard).roles()
        );
        assert_eq!(
            theme.appearance().roundness,
            oito2_ui_iced::appearance::Roundness::Square
        );

        let followed = AppearancePreferences {
            theme_mode: ThemeMode::System,
            follow_system_accent: true,
            high_contrast: true,
            ..chosen
        };
        assert_eq!(
            theme_with_preferences(&settings, &followed, Brightness::Light).roles(),
            Theme::base(Brightness::Dark, Accent::Green.color(), Contrast::High).roles()
        );

        settings.accent_color = None;
        settings.high_contrast = true;
        let theme = theme_with_preferences(
            &settings,
            &AppearancePreferences {
                high_contrast: false,
                ..followed
            },
            Brightness::Light,
        );
        assert_eq!(
            theme.roles(),
            Theme::base(Brightness::Dark, Accent::Pink.color(), Contrast::High).roles()
        );
    }
}
