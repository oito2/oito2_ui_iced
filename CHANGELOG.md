# Changelog

The releases of OITO2 UI for Iced. The crates are released together, with one version; each one keeps its own changelog with every change: [`oito2_ui_iced`](crates/oito2_ui_iced/CHANGELOG.md), [`oito2_ui_iced_settings`](crates/oito2_ui_iced_settings/CHANGELOG.md), [`oito2_ui_iced_themes`](crates/oito2_ui_iced_themes/CHANGELOG.md), [`oito2_ui_iced_syntax`](crates/oito2_ui_iced_syntax/CHANGELOG.md), [`oito2_ui_iced_extras`](crates/oito2_ui_iced_extras/CHANGELOG.md) and [`oito2_ui_iced_files`](crates/oito2_ui_iced_files/CHANGELOG.md).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

First pre-release of the crates, which implement version 0.10 of the OITO2 UI specification.

### Added

- `oito2_ui_iced`: the theme for every Iced widget, the design tokens, the embedded fonts and icons, keyboard focus, overlays, 90 components, window chrome in six styles drawn by the app or left to the system, the frame and islands layout, appearance preferences, and texts, dates and formats in English and Brazilian Portuguese.
- `oito2_ui_iced_settings`: the desktop settings as an Iced subscription, and the theme that follows them.
- `oito2_ui_iced_themes`: the 13 color presets.
- `oito2_ui_iced_syntax`: code blocks, a highlighter for the Iced text editor and gitignore rules.
- `oito2_ui_iced_extras`: QR code, signature pad, image cropper and navigation menu.
- `oito2_ui_iced_files`: file chooser, drop zone, file upload and download.
