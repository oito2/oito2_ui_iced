![OITO2 UI for Iced by OITO2 Labs — themes, components and window chrome for Iced apps](https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/github-header-light.png)

# oito2_ui_iced_themes

The 13 color presets of OITO2 UI for Iced: Everforest (light and dark), Rosé Pine (main, Moon and Dawn), Nord (dark and light), Dracula and Alucard, and Catppuccin (Latte, Frappé, Macchiato and Mocha), each with standard and high contrast.

Part of [OITO2 UI for Iced](https://github.com/oito2/oito2_ui_iced), the Rust SDK of the [OITO2 UI](https://github.com/oito2/oito2_ui) design system for native desktop apps, Linux first.

## Usage

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"
oito2_ui_iced_themes = "=0.10.0-alpha.1"
```

```rust
use oito2_ui_iced::Theme;
use oito2_ui_iced::theme::Contrast;
use oito2_ui_iced_themes::Preset;

fn theme() -> Theme {
    Preset::Dracula.theme(Contrast::Standard)
}
```

`Preset::ALL` lists the presets; `name` and `from_name` give a stable identifier for settings files.

## Documentation

- [Documentation](https://github.com/oito2/oito2_ui_iced/blob/main/docs/en/index.md): installation, guides, architecture and reference.
- [API reference](https://docs.rs/oito2_ui_iced_themes) and [changelog](https://github.com/oito2/oito2_ui_iced/blob/main/crates/oito2_ui_iced_themes/CHANGELOG.md).

## License

GPL-3.0-or-later — see [LICENSE](LICENSE): an app that uses this crate must be distributed under a compatible license.
