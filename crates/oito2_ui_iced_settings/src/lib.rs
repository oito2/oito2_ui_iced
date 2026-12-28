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

use iced::Subscription;
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream, StreamExt};
use oito2_ui_iced::Theme;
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

/// The base theme that follows the settings: `accent`, or the system accent
/// color, or the fallback accent; the system light or dark preference, or
/// `fallback`; the system high-contrast preference; and the control density
/// of the platform.
pub fn theme(
    settings: &SystemSettings,
    accent: Option<iced::Color>,
    fallback: Brightness,
) -> Theme {
    let color = accent
        .or_else(|| self::accent(settings))
        .unwrap_or_else(|| Accent::default().color());

    Theme::base(brightness(settings, fallback), color, contrast(settings))
        .with_density(settings.platform.input_density())
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::futures::executor::block_on;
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
        settings.accent_color = Some("#2190A4".to_owned());
        settings.color_scheme = Some(ColorScheme::Light);
        settings.high_contrast = true;
        let theme = theme(&settings, None, Brightness::Dark);

        assert_eq!(theme.brightness(), Brightness::Light);
        assert_eq!(theme.contrast(), Contrast::High);
        assert_eq!(
            theme.roles(),
            Theme::base(Brightness::Light, Accent::Teal.color(), Contrast::High).roles()
        );
    }

    #[test]
    fn an_explicit_accent_wins_over_the_system_one() {
        let mut settings = settings();
        settings.accent_color = Some("#2190A4".to_owned());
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
}
