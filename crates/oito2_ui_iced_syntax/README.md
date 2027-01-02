![OITO2 UI for Iced by OITO2 Labs — themes, components and window chrome for Iced apps](https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/github-header-light.png)

# oito2_ui_iced_syntax

Syntax highlighting of OITO2 UI for Iced: a code block, a highlighter for the Iced text editor and gitignore rules, in the syntax colors of the theme, with the JetBrains Mono font embedded.

Part of [OITO2 UI for Iced](https://github.com/oito2/oito2_ui_iced), the Rust SDK of the [OITO2 UI](https://github.com/oito2/oito2_ui) design system for native desktop apps, Linux first.

## Usage

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"
oito2_ui_iced_syntax = "=0.10.0-alpha.1"
```

```rust
use oito2_ui_iced::Element;
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced_syntax::code_block;

fn example<'a>(localizations: &Localizations) -> Element<'a, ()> {
    code_block::code_block(localizations, "fn main() {}")
        .language("rust")
        .into()
}
```

Register the faces of `oito2_ui_iced_syntax::font::JETBRAINS_MONO_FONTS` in the app, as it does with the Inter faces.

## Documentation

- [Documentation](https://github.com/oito2/oito2_ui_iced/blob/main/docs/en/index.md): installation, guides, architecture and reference.
- [API reference](https://docs.rs/oito2_ui_iced_syntax) and [changelog](https://github.com/oito2/oito2_ui_iced/blob/main/crates/oito2_ui_iced_syntax/CHANGELOG.md).

## License

GPL-3.0-or-later — see [LICENSE](LICENSE): an app that uses this crate must be distributed under a compatible license. The embedded JetBrains Mono fonts are under the SIL Open Font License.
