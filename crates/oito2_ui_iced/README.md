![OITO2 UI for Iced by OITO2 Labs — themes, components and window chrome for Iced apps](https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/github-header-light.png)

# oito2_ui_iced

The core of the OITO2 UI design system for [Iced](https://iced.rs) 0.14: a Material 3 theme for every Iced widget, 103 components with keyboard focus, and window chrome in the style of GNOME, KDE, Xfce, COSMIC, Windows and macOS.

Part of [OITO2 UI for Iced](https://github.com/oito2/oito2_ui_iced), the Rust SDK of the [OITO2 UI](https://github.com/oito2/oito2_ui) design system for native desktop apps, Linux first.

## Usage

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"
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

## Features

| Feature | Default | Effect |
|---|---|---|
| `svg` | yes | The SVG style catalog and the Lucide icons, used by many components |
| `image` | no | Photos in avatars |
| `qr_code` | no | The style catalog of the Iced QR code widget |
| `markdown` | no | The style catalog of the Iced Markdown widget |

The crate enables no renderer: the app chooses `wgpu`, `tiny-skia` or both, which are in the default features of Iced.

## Accessibility

Every control works from the keyboard. Iced 0.14 has no accessibility tree, so screen readers can't read the components.

## Documentation

- [Documentation](https://github.com/oito2/oito2_ui_iced/blob/main/docs/en/index.md): installation, guides, architecture and reference.
- [API reference](https://docs.rs/oito2_ui_iced) and [changelog](https://github.com/oito2/oito2_ui_iced/blob/main/crates/oito2_ui_iced/CHANGELOG.md).

## License

GPL-3.0-or-later — see [LICENSE](LICENSE): an app that uses this crate must be distributed under a compatible license. The embedded Inter fonts are under the SIL Open Font License, and the Lucide icons under the ISC License.
