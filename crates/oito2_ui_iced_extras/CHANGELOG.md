# Changelog

All notable changes to `oito2_ui_iced_extras` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The crate is now `oito2_ui_iced_extras` (it was `oito2_iced_extras`), at version `0.9.0-alpha.1`.

### Fixed

- A `navigation_menu` wider than its space scrolls, by the wheel, by touch and to the focused or selected item, instead of cutting off its last items.
- The toolbar of `image_cropper` is centered.
- A change in the number of items of a `navigation_menu` cancels the panel that was about to open or close.

### Added

- `qr_code`: QR codes with the same matrices as OITO2 UI, square or rounded modules, a center image and error correction levels.
- `signature_pad`: a signature pad with stroke width by speed, undo and clear, and export to SVG and PNG.
- `image_cropper`: zoom, pan, quarter turns, mirroring, aspect ratios and a circular mask, with a live preview and a `crop` function that returns the cropped image.
- `navigation_menu`: a navigation menu with link and panel items, hover delays, a sliding selection line and keyboard support.
