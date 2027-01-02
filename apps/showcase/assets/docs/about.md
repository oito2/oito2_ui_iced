# About

OITO2 UI for Iced is the Rust SDK of the OITO2 UI design system: the same look and behavior as the SDKs for Flutter and Svelte, for desktop apps that run without a webview.

## Principles

- **Desktop first, touch ready.** Density, control sizes and targets follow the platform: 40-pixel controls, with larger icons and targets on touch screens.
- **One design, checked.** Tokens, colors, contrast, strings and formats come from OITO2 UI, and the tests run the conformance vectors of its specification, version 0.10; text and controls reach the WCAG 2.2 AA contrast ratios on every scheme.
- **Keyboard first.** Every control takes the keyboard focus, shows a focus ring and works with Tab, the arrow keys, Enter, Space and Escape. Iced 0.14 has no accessibility tree yet, so screen readers can't read the components.
- **Iced underneath.** The theme styles the native Iced widgets too, so an app can mix them with OITO2 components.
- **Window chrome of each desktop.** The app or the system draws the title bar, as each desktop does. Title bars and window controls follow GNOME, KDE, Xfce, COSMIC, Windows and macOS, and the theme follows the desktop accent, dark style and high contrast while the app runs.

## Platforms

| Platform | Status |
|---|---|
| Linux (X11 and Wayland, every desktop environment) | Supported, primary |
| Windows | Best effort: builds and passes the tests in CI |
| macOS | Best effort: builds and passes the tests in CI |

## Inspiration

The catalogue and its behavior follow OITO2 UI for Flutter, whose components follow the yaru.dart widgets of Ubuntu and the Ark UI headless components; this showcase is organized like the Flutter one.

## License

OITO2 UI for Iced is free software under the GNU General Public License, version 3 or later, and its documentation is under the Creative Commons Attribution-ShareAlike 4.0 license. The Inter and JetBrains Mono fonts it bundles are under the SIL Open Font License, and the Lucide icons under the ISC License.

## Source

The source code, the issue tracker and the documentation are on [GitHub](https://github.com/oito2/oito2_ui_iced).
