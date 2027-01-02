<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/github-header-dark.svg">
  <img alt="OITO2 UI for Iced by OITO2 Labs — themes, components and window chrome for Iced apps" src="docs/img/github-header-light.svg" width="100%">
</picture>

# OITO2 UI for Iced

The Rust SDK of [OITO2 UI](https://github.com/oito2/oito2_ui) for native desktop apps built on [Iced](https://iced.rs) 0.14, Linux first: a theme for every Iced widget, 104 components with full keyboard use, 13 color presets, WCAG-checked contrast and window chrome in six styles.

[![CI](https://github.com/oito2/oito2_ui_iced/actions/workflows/ci.yml/badge.svg)](https://github.com/oito2/oito2_ui_iced/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/oito2_ui_iced?label=crates.io)](https://crates.io/crates/oito2_ui_iced)
[![Rust](https://img.shields.io/badge/rust-1.97%2B-orange?logo=rust)](https://www.rust-lang.org)
[![Iced](https://img.shields.io/badge/iced-0.14-3645FF)](https://iced.rs)
[![Platform](https://img.shields.io/badge/platform-Linux-informational?logo=linux)](docs/en/getting-started/installation.md)
[![License](https://img.shields.io/github/license/oito2/oito2_ui_iced?label=license)](LICENSE)

🌐 **Language:** English · [Português](docs/pt-br/leiame.md)

## Table of Contents

- [Overview](#overview)
- [Prerequisites & Quick Installation](#prerequisites--quick-installation)
- [Update & Maintenance](#update--maintenance)
- [Documentation](#documentation)
- [License](#license)

## Overview

[OITO2 UI](https://github.com/oito2/oito2_ui) is the design system of the OITO2 apps: it defines the tokens, the texts and the behavior, and one SDK implements it for each technology — Flutter ([oito2_ui_flutter](https://github.com/oito2/oito2_ui_flutter)), Svelte with Tauri v2 ([oito2_ui_svelte](https://github.com/oito2/oito2_ui_svelte)) and Iced, in this repository. OITO2 UI for Iced is for desktop apps in pure Rust, with no webview.

It implements version 0.10 of the [OITO2 UI specification](https://github.com/oito2/oito2_ui/tree/main/spec) and passes its conformance vectors, which the tests run on every change. Until 1.0.0 the minor version of the crates is the minor version of the specification. The current version, `0.10.0-alpha.1`, is a pre-release: the API can still change before `0.10.0`.

What it offers:

- **A theme for every Iced widget** — `oito2_ui_iced::Theme` implements the style catalog of every native Iced widget, with the Material 3 color roles, the window surfaces, status colors and syntax colors of OITO2 UI, light and dark, six accents, standard and high contrast.
- **104 components in the core crate** — buttons, toggles, entries, pickers, menus with submenus, popovers, dialogs, sheets, toasts, tabs, sidebar, navigation rail, menu bar, status bar, command palette, master-detail, list box, tree view, carousel, tour, floating panel and more; every interactive one has keyboard focus, Tab traversal and a focus ring.
- **Window chrome** — title bar, header bar, window controls in the GNOME, Breeze, Xfwm, COSMIC, Windows and macOS styles, and resize handles. Each window is decorated by the app or by the system, chosen by desktop or by the app.
- **Frame and islands layout** — title bar, sidebar and status bar on the frame, content on islands, down to narrow windows and touch screens.
- **System settings** — accent color, light or dark preference, high contrast, reduced motion, text scale, window control style and button layout, read from the desktop and followed while the app runs.
- **Appearance preferences** — roundness, density, text size, motion, theme and accent, with a ready-made settings panel and saved as JSON.
- **English and Brazilian Portuguese** — every text the widgets show, dates, numbers and sizes.
- **Presets** — Everforest, Rosé Pine, Nord, Dracula and Alucard, and Catppuccin, 13 in all.
- **Satellite crates** — syntax highlighting with code blocks, QR codes, a signature pad, an image cropper, a navigation menu, and file upload, drop zone and download.
- **No assistive technology support yet** — Iced 0.14 has no accessibility tree (no AccessKit upstream), so screen readers can't read the widgets. Every control can be used from the keyboard.

OITO2 UI for Iced is licensed under the GPL-3.0-or-later: an app that uses it must be distributed under a compatible license.

<!-- TODO: capture a screenshot of the showcase main window
![The OITO2 UI for Iced showcase](docs/img/showcase.png)
-->

### Crates

| Crate | Contents |
|---|---|
| [`oito2_ui_iced`](crates/oito2_ui_iced) | Theme, tokens, fonts, icons, focus, overlay, widgets, window chrome, animation, collections, formats, shortcuts, preferences and strings |
| [`oito2_ui_iced_settings`](crates/oito2_ui_iced_settings) | Desktop settings as an Iced subscription, and the theme that follows them |
| [`oito2_ui_iced_themes`](crates/oito2_ui_iced_themes) | The 13 color presets |
| [`oito2_ui_iced_syntax`](crates/oito2_ui_iced_syntax) | Syntax highlighting, the code block and the JetBrains Mono font |
| [`oito2_ui_iced_extras`](crates/oito2_ui_iced_extras) | QR code, signature pad, image cropper and navigation menu |
| [`oito2_ui_iced_files`](crates/oito2_ui_iced_files) | Drop zone, file upload, file chooser and download |

## Prerequisites & Quick Installation

### Supported systems

| OS | Status | Minimum version / distributions | Runtime dependencies |
|---|---|---|---|
| Linux | Supported (primary) | X11 or Wayland; built and tested on Ubuntu (GitHub `ubuntu-latest`) | `libxkbcommon`, GLib, a Vulkan or OpenGL driver (or the software renderer) |
| Windows | Best effort | Builds and passes the tests in CI (`windows-latest`); no promise of native integration | — |
| macOS | Best effort | Builds and passes the tests in CI (`macos-latest`); no promise of native integration | — |

The project ships as crates for crates.io; the showcase is built from source. There are no installers or binaries.

### Requirements

- [rustup](https://rustup.rs): the repository pins Rust **1.99.0** in `rust-toolchain.toml`, which rustup installs on first use. The crates build with Rust **1.97** or newer.
- On Linux, the development files of `libxkbcommon` and GLib:

  ```bash
  # Debian / Ubuntu
  sudo apt install libxkbcommon-dev libglib2.0-dev
  # Fedora
  sudo dnf install libxkbcommon-devel glib2-devel
  ```

The [installation guide](docs/en/getting-started/installation.md) covers every system and the [quickstart](docs/en/getting-started/quickstart.md) builds a first app.

### Try the showcase

```bash
git clone https://github.com/oito2/oito2_ui_iced.git
cd oito2_ui_iced
cargo run -p oito2_ui_iced_showcase
```

Set `ICED_BACKEND=tiny-skia` to force the software renderer.

### Add the crates to an app

> **Not on crates.io yet.** Until the first pre-release is out, replace each version below with `{ git = "https://github.com/oito2/oito2_ui_iced" }`.

Add Iced and the crates you need. A pre-release is pinned to its exact version:

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"
# Optional crates, as you need them:
oito2_ui_iced_settings = "=0.10.0-alpha.1"
oito2_ui_iced_themes = "=0.10.0-alpha.1"
```

Register the embedded fonts, use the OITO2 theme and wrap the view in the focus navigation:

```rust
use iced::Element;
use oito2_ui_iced::{Theme, focus, font};
use oito2_ui_iced::widget::button;

fn main() -> iced::Result {
    font::INTER_FONTS
        .into_iter()
        .fold(iced::application(App::default, App::update, App::view), |app, bytes| {
            app.font(bytes)
        })
        .default_font(font::INTER)
        .theme(|_: &App| Theme::light())
        .run()
}

#[derive(Default)]
struct App {
    count: u32,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.count += 1,
        }
    }

    fn view(&self) -> Element<'_, Message, Theme> {
        focus::navigation(
            button::filled(format!("Clicked {} times", self.count)).on_press(Message::Increment),
        )
        .into()
    }
}
```

## Update & Maintenance

- **An app** moves to a new version by changing it in `Cargo.toml`, the same one for every `oito2_ui_iced*` crate: they are released together. Read the changelog first; before 1.0.0 a minor version can break compatibility.
- **The showcase** built from a clone updates with `git pull` followed by `cargo run -p oito2_ui_iced_showcase`.

The [changelog](CHANGELOG.md) summarizes each release and links the changelog of each crate.

## Documentation

- [Documentation index](docs/en/index.md) — everything below, and more.
- [Installation](docs/en/getting-started/installation.md) and [Quickstart](docs/en/getting-started/quickstart.md).
- [Why OITO2 UI for Iced](docs/en/concepts/why-oito2_ui_iced.md) — including when to choose another SDK.
- [Architecture overview](docs/en/concepts/architecture.md).
- [Guides](docs/en/index.md#-guides) — theming, layout and density, localization, files and desktop integration.
- [Crates and features](docs/en/reference/crates-and-features.md) and the full API on [docs.rs](https://docs.rs/oito2_ui_iced).
- [Components](docs/en/reference/components.md) — every showcase page and the Rust module behind it.
- [Contributing](CONTRIBUTING.md), [Code of Conduct](CODE_OF_CONDUCT.md) and [Security Policy](SECURITY.md).

## License

Code: GPL-3.0 — see [LICENSE](LICENSE). Documentation: CC BY-SA 4.0 — see [LICENSE-DOCS](LICENSE-DOCS).
