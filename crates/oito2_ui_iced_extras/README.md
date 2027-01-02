![OITO2 UI for Iced by OITO2 Labs — themes, components and window chrome for Iced apps](https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/github-header-light.png)

# oito2_ui_iced_extras

Extra components of OITO2 UI for Iced: QR code, signature pad with SVG and PNG export, image cropper, and a navigation menu with panels.

Part of [OITO2 UI for Iced](https://github.com/oito2/oito2_ui_iced), the Rust SDK of the [OITO2 UI](https://github.com/oito2/oito2_ui) design system for native desktop apps, Linux first.

## Usage

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"
oito2_ui_iced_extras = "=0.10.0-alpha.1"
```

```rust
use oito2_ui_iced::Element;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced_extras::qr_code::qr_code;

fn link<'a>(localizations: &Localizations) -> Element<'a, ()> {
    qr_code("https://github.com/oito2/oito2_ui_iced")
        .localizations(localizations)
        .into()
}
```

## Documentation

- [Documentation](https://github.com/oito2/oito2_ui_iced/blob/main/docs/en/index.md): installation, guides, architecture and reference.
- [API reference](https://docs.rs/oito2_ui_iced_extras) and [changelog](https://github.com/oito2/oito2_ui_iced/blob/main/crates/oito2_ui_iced_extras/CHANGELOG.md).

## License

GPL-3.0-or-later — see [LICENSE](LICENSE): an app that uses this crate must be distributed under a compatible license.
