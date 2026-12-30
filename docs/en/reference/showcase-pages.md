🌐 [Português](../../pt-br/reference/showcase-pages.md) | **English** | 🏠 [Index](../index.md)

---

# Showcase pages

The showcase (`apps/showcase`, package `oito2_ui_iced_showcase`) lists its pages in `apps/showcase/src/catalog.rs`, in seven groups, in the order of the sidebar. Each page is a module of `apps/showcase/src/pages/` with the same name as its identifier, which the command palette also uses (`Go to <page>`).

```bash
cargo run -p oito2_ui_iced_showcase
```

## Overview

| Page | Identifier | Content |
|---|---|---|
| Getting Started | `getting_started` | Setting up an app (`apps/showcase/assets/docs/getting_started.md`) |
| Changelog | `changelog` | The `CHANGELOG.md` of every published crate |
| About | `about` | The project (`apps/showcase/assets/docs/about.md`) |

## Guides

The patterns every component shares, from `apps/showcase/assets/docs/guides/`.

| Page | Identifier |
|---|---|
| Styling | `styling` |
| App Skeleton | `app_skeleton` |
| Composition | `composition` |
| Component State | `component_state` |
| Animations | `animations` |
| Forms | `forms` |
| Refs | `refs` |

## Components, Extras and Files

103 component pages for `oito2_ui_iced`, four for `oito2_ui_iced_extras` and two for `oito2_ui_iced_files`. [Components](./components.md) lists them all with their Rust modules.

## Utilities

| Page | Identifier | Rust module |
|---|---|---|
| Collections | `collections` | `oito2_ui_iced::collections` |
| Commands | `commands` | `oito2_ui_iced::shortcuts`, `oito2_ui_iced::widget::command_palette` |
| Format | `format` | `oito2_ui_iced::format` |
| FreedesktopIcons | `freedesktop_icons` | `oito2_ui_iced::icon::Freedesktop` |

## Theme

| Page | Identifier | Rust module |
|---|---|---|
| Material theme | `material_theme` | `oito2_ui_iced::theme`, `oito2_ui_iced::tokens` |
| Foundation | `foundation` | `oito2_ui_iced::foundation` (re-export of `oito2_ui_core`) |

## Window-wide features

| Feature | How to open it |
|---|---|
| Search of the sidebar | Ctrl+F (Command+F on macOS), or the field at the top of the sidebar, which filters pages by title |
| Menus | Pages, View and Help in the title bar; below 600 pixels of room, one menu button |
| Drawer | In a window narrower than 620 pixels and with touch sizes, the toggle in the title bar opens the sidebar as a drawer |
| Light, dark or system style | Ctrl+Shift+L, or the first button at the end of the title bar |
| Source of a page | The button at the end of the page header |
| Command palette | Ctrl+K (Command+K on macOS) |
| Settings dialog | Ctrl+, (Command+, on macOS), the Settings entry of the sidebar or the Pages menu: the appearance panel, color theme (preset), input, motion, text size, language and simulated desktop |
| Software renderer | Start with `ICED_BACKEND=tiny-skia` |
