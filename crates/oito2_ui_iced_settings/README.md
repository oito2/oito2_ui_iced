![OITO2 UI for Iced by OITO2 Labs — themes, components and window chrome for Iced apps](https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/github-header-light.png)

# oito2_ui_iced_settings

Follows the desktop settings in OITO2 UI for Iced apps: accent color, light or dark preference, high contrast, reduced motion, text scale, window control style and button layout, on Linux, Windows and macOS.

Part of [OITO2 UI for Iced](https://github.com/oito2/oito2_ui_iced), the Rust SDK of the [OITO2 UI](https://github.com/oito2/oito2_ui) design system for native desktop apps, Linux first.

## Usage

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"
oito2_ui_iced_settings = "=0.10.0-alpha.1"
```

`read` returns the current settings, and `subscription` delivers them at once and after every change:

```rust
use iced::{Element, Subscription};
use oito2_ui_iced::Theme;
use oito2_ui_iced::theme::Brightness;
use oito2_ui_iced_settings::SystemSettings;

struct App {
    settings: SystemSettings,
}

#[derive(Debug, Clone)]
enum Message {
    Settings(SystemSettings),
}

impl App {
    fn subscription(&self) -> Subscription<Message> {
        oito2_ui_iced_settings::subscription().map(Message::Settings)
    }

    fn theme(&self) -> Theme {
        oito2_ui_iced_settings::theme(&self.settings, None, Brightness::Light)
    }
}
```

On Linux, building needs the GLib development files (`libglib2.0-dev` on Debian and Ubuntu, `glib2-devel` on Fedora).

## Documentation

- [Documentation](https://github.com/oito2/oito2_ui_iced/blob/main/docs/en/index.md): installation, guides, architecture and reference.
- [API reference](https://docs.rs/oito2_ui_iced_settings) and [changelog](https://github.com/oito2/oito2_ui_iced/blob/main/crates/oito2_ui_iced_settings/CHANGELOG.md).

## License

GPL-3.0-or-later — see [LICENSE](LICENSE): an app that uses this crate must be distributed under a compatible license.
