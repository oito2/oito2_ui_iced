![OITO2 UI for Iced by OITO2 Labs — themes, components and window chrome for Iced apps](https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/github-header-light.png)

# oito2_ui_iced_files

File components of OITO2 UI for Iced: file chooser, drop zone, file upload with validation, and download.

Part of [OITO2 UI for Iced](https://github.com/oito2/oito2_ui_iced), the Rust SDK of the [OITO2 UI](https://github.com/oito2/oito2_ui) design system for native desktop apps, Linux first.

## Usage

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"
oito2_ui_iced_files = "=0.10.0-alpha.1"
```

The widgets never open a dialog by themselves: the dialogs are tasks that the app runs.

```rust
use iced::Task;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced_files::upload::{self, Controller};

#[derive(Debug, Clone)]
enum Message {
    Upload(upload::Event),
}

fn update(controller: &mut Controller, message: Message) -> Task<Message> {
    match message {
        Message::Upload(event) => controller.update(event).map(Message::Upload),
    }
}

fn view(controller: &Controller) -> oito2_ui_iced::Element<'_, Message> {
    upload::file_upload(controller, &Localizations::en())
        .on_event(Message::Upload)
        .into()
}
```

On Linux the dialogs go through the XDG desktop portal, and Wayland reports no file drops (winit 0.30).

## Documentation

- [Documentation](https://github.com/oito2/oito2_ui_iced/blob/main/docs/en/index.md): installation, guides, architecture and reference.
- [API reference](https://docs.rs/oito2_ui_iced_files) and [changelog](https://github.com/oito2/oito2_ui_iced/blob/main/crates/oito2_ui_iced_files/CHANGELOG.md).

## License

GPL-3.0-or-later — see [LICENSE](LICENSE): an app that uses this crate must be distributed under a compatible license.
