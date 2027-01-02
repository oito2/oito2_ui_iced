🌐 [Português](../../pt-br/reference/crates-and-features.md) | **English** | 🏠 [Index](../index.md)

---

# Crates and features

Every crate of the workspace, its public modules, Cargo features and dependencies. All crates share version `0.10.0-alpha.1`, edition 2024, `rust-version = "1.97"` and the GPL-3.0-or-later license. The six crates below are published on crates.io, with their API on [docs.rs](https://docs.rs/oito2_ui_iced); in a clone, the same reference comes from `cargo doc --workspace --no-deps --all-features --open`.

## `oito2_ui_iced`

Path `crates/oito2_ui_iced`. The core crate.

| Module | Contents |
|---|---|
| `theme` | `Theme`, `ColorRoles` (with `ChromeColors`, `SemanticColors`, `SyntaxColors`), `Palette`, `FamilyColors`, `Brightness`, `Contrast`, `contrast` helpers, one catalog submodule per native widget with its `Class` |
| `tokens` | `radius`, `spacing`, `density`, `size`, `layout`, `motion`, `opacity`, `typography`, `Accent`, `Neutrals`, `Status` |
| `font` | The eight embedded Inter faces (`INTER_FONTS`), `INTER`, `inter(weight)`, `inter_italic(weight)`, `INTER_FAMILY` |
| `icon` | `Icon`, `lucide` (every Lucide icon, generated), `Freedesktop` (freedesktop.org names), `icon` and `Glyph` (with `svg`), `placeholder`, `animated` |
| `appearance` | `Appearance`, `set`, `get`, `shape`, `spacing`, `reduce_motion`, `text_scale` and the `Roundness`, `Density` and `InputDensity` re-exports |
| `density` | `set`, `get`, `control_height`, `title_bar_height`, `icon_size` and the `InputDensity` re-export |
| `focus` | `navigation`, `focusable`, `ring`, `edge_interceptor`, `operations` |
| `overlay` | `anchored`, `place`, `Placement`, `Alignment`, `Side` |
| `widget` | Every OITO2 widget, one module per family; see [Components](./components.md). `data_table` and `week_schedule` have only the rules of their widgets so far; `touch_target` gives a control its touch area |
| `window` | `title_bar`, `header_bar`, `header_search`, `controls`, `window_control`, `resize_handles`, `Action`, `perform`, `perform_latest`, `WindowState`, `Labels` |
| `adaptation` | `AdaptiveComponent`: the width and the input that give a component its form for little room |
| `animation` | Material easing curves and durations over Iced's `Animation` |
| `collections` | `ListCollection`, `SelectionController`, `TreeCollection`, `AsyncListController`, `fold_text`, and the rules of the order of a list: `group_order`, `page_rows`, `page_move`, `reordered_index` |
| `format` | `Format`: numbers and reading of typed numbers, byte sizes, compact numbers, relative times |
| `shortcuts` | `KeyChord`, `Shortcut`, `Command`, `CommandRegistry`, `SequenceMatcher`, `matching_commands` |
| `password` | `PasswordStrength`: the strength of a password and the hints to improve it |
| `preferences` | `AppearancePreferences` and `ThemeMode`: the appearance the user chose, read from and written as JSON |
| `l10n` | `Localizations` in English and Brazilian Portuguese |
| `date` | `Date` and `Time` |
| `foundation` | Re-export of `oito2_ui_core`: platform, desktop environment, window control style and button layout |

The crate root also exports `Theme` and the alias `Element<'a, Message>` (an Iced element with the OITO2 theme).

### Features

| Feature | Default | Enables | Needed by |
|---|---|---|---|
| `svg` | Yes | Iced's `svg`: the SVG style catalog and the Lucide glyphs | Icon buttons and FAB, `icon::icon`, copy button and field, password and search fields, calendar, date picker and date/time entries, pagination, and the icons of menus, tabs, toasts, info boxes and other widgets |
| `image` | No | Iced's `image` | Photos in `avatar` |
| `qr_code` | No | Iced's `qr_code` | The QR code style catalog (used by `oito2_ui_iced_extras`) |
| `markdown` | No | Iced's `markdown` | The Markdown style catalog |

Iced is a dependency without default features plus `advanced`, `canvas`, `x11`, `wayland` and `thread-pool`; the app enables a renderer (`wgpu` and/or `tiny-skia`, both in Iced's defaults).

## `oito2_ui_iced_settings`

Path `crates/oito2_ui_iced_settings`. Depends on `oito2_ui_iced` and `oito2_ui_platform` (feature `watch`).

| Item | Description |
|---|---|
| `read()` | The current `SystemSettings` |
| `subscription()` | The settings at once and after every change |
| `theme(&settings, accent, fallback)` | The base theme that follows the settings |
| `theme_with_preferences(&settings, &preferences, fallback)` | The base theme with the choices of an `AppearancePreferences` |
| `with_preferences(&settings, &preferences)` | The settings with those choices in place of the system's |
| `brightness`, `contrast`, `accent` | Each rule alone |
| `SystemSettings`, `ColorScheme`, `Platform` | Re-exports of `oito2_ui_platform` |

## `oito2_ui_iced_themes`

Path `crates/oito2_ui_iced_themes`. Depends on `oito2_ui_iced` and `catppuccin`.

| Item | Description |
|---|---|
| `Preset` | The 13 presets: `ALL`, `label`, `name`, `from_name`, `is_dark`, `brightness`, `with_brightness`, `family`, `palette`, `theme(contrast)` |
| `palettes` | The official palettes of Catppuccin, Dracula/Alucard, Everforest, Nord and Rosé Pine |

## `oito2_ui_iced_syntax`

Path `crates/oito2_ui_iced_syntax`. Depends on `oito2_ui_iced`, `syntect` and `two-face`.

| Module | Contents |
|---|---|
| `code_block` | `code_block(&l10n, code)`: line numbers, copy button, horizontal scrolling, JetBrains Mono |
| `highlighter` | `highlight`, `highlight_cached`, `Highlighter` for Iced's `text_editor::highlight_with` |
| `language` | `LANGUAGES` (28 languages with aliases), `find`, `supports` |
| `role` | `Role` (11 token roles) and the TextMate and highlight.js scope tables |
| `gitignore` | `Gitignore`: the rules of a gitignore text and the rule that decides a path |
| `font` | Four JetBrains Mono faces (`JETBRAINS_MONO_FONTS`), `JETBRAINS_MONO`, `JETBRAINS_MONO_LICENSE` |

## `oito2_ui_iced_extras`

Path `crates/oito2_ui_iced_extras`. Depends on `oito2_ui_iced` (features `image` and `qr_code`), `qrcode` and `image`.

| Module | Contents |
|---|---|
| `qr_code` | `qr_code`: square or rounded modules, center image, error levels |
| `signature_pad` | `signature_pad` and the `Signature` model, with SVG and PNG export |
| `image_cropper` | `image_cropper`, `preview` and the `Crop` model; `crop()` returns the cropped image |
| `navigation_menu` | `navigation_menu` with link and panel items, and the `MenuState` model |

## `oito2_ui_iced_files`

Path `crates/oito2_ui_iced_files`. Depends on `oito2_ui_iced` and `rfd` (features `xdg-portal` and `wayland`).

| Item | Contents |
|---|---|
| `pick` | The file chooser, as a `Task` |
| `file` | `File`, `TypeGroup`, `matches_types` |
| `drop_zone` | `drop_zone`, `can_drop_files` |
| `upload` | `Controller`, `file_upload`, `RejectedFile`, `Rejection` |
| `download` | `save`, `download_trigger`, `is_supported`, `Error` |

## Not published

| Crate | Path | Purpose |
|---|---|---|
| `oito2_ui_iced_test_utils` | `crates/oito2_ui_iced_test_utils` | Simulator settings with the embedded fonts, snapshot pixels, tolerant goldens (`golden!`), cursor reading, the runner of the conformance vectors |
| `oito2_ui_iced_showcase` | `apps/showcase` | The showcase app |
| `oito2_ui_iced_desktop_example` | `examples/desktop` | The code of the desktop [recipes](../guides/recipes/index.md): tray icon, notifications, autostart |
| `oito2_ui_iced_icons` | `tools/icons` | Lucide icon module |
| `oito2_ui_iced_gen_docs` | `tools/gen_docs` | API reference of the showcase |
