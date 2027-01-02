# Changelog

All notable changes to `oito2_ui_iced_settings` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The crate is now `oito2_ui_iced_settings` (it was `oito2_iced_settings`), at version `0.10.0-alpha.1`.
- The settings come from `oito2_ui_platform` 0.10.0-alpha.1 in place of `oito2_settings`; `SystemSettings` can no longer be built with a struct literal: start from `SystemSettings::fallback`.
- `subscription` yields the first settings when the watcher reports them, without an extra reading; when the platform cannot be watched, it yields one reading.

### Added

- `theme_with_preferences` and `with_preferences`: the theme and the settings with the choices of an `AppearancePreferences` in place of the system's.
- `read` returns the current desktop settings: accent color, light or dark preference, high contrast, window control style and button layout.
- `subscription` yields the settings at once and again after every change, on Linux, Windows and macOS.
- `theme` builds the OITO2 base theme that follows the settings, with an optional accent of the app and a fallback brightness, with the appearance preferences of the system.
- `appearance` and `text_scale` give the roundness, density, pointer or touch sizes, reduced motion and text scale of the system.
- `brightness`, `contrast` and `accent` expose each rule on its own.
- Re-exports `SystemSettings`, `ColorScheme` and `Platform`.
