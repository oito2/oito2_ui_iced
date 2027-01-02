🌐 [Português](../../pt-br/architecture/system-settings.md) | **English** | 🏠 [Index](../index.md)

---

# System settings

How an app learns the desktop's accent, light or dark preference, high contrast and window buttons, and keeps following them. Code: `crates/oito2_ui_iced_settings/src/lib.rs`, over the `oito2_ui_platform` and `oito2_ui_core` crates (version 0.10.0-alpha.1, on crates.io, from the [oito2_ui_platform](https://github.com/oito2/oito2_ui_platform) repository).

## Layers

```text
oito2_ui_platform (platform readers)
  Linux:   GSettings, configuration files (KDE, Xfce, COSMIC…) and the
           settings portal, through GIO
  Windows: Windows Runtime
  macOS:   AppKit and the user defaults
        │  RawSettings
        ▼
oito2_ui_core (rules, no I/O)
  desktop environment, window control style, button layout,
  accent color, color scheme, high contrast  ──►  SystemSettings
        │
        ▼
oito2_ui_iced_settings (Iced glue)
  read(), subscription(), theme(), brightness(), contrast(), accent()
```

Every reader is safe to call from any thread and never fails: a store that can't be read leaves its values empty, and the composition falls back to the defaults of the desktop. The same two crates serve the Tauri plugins of oito2_ui_svelte, so every OITO2 Rust app reads the system the same way.

## `SystemSettings`

| Field | Meaning |
|---|---|
| `platform` | Operating system and touch input; `platform.input_density()` gives the pointer or touch density |
| `desktop_environment` | GNOME, KDE, Xfce, Budgie, COSMIC, Cinnamon, MATE, LXQt, Pantheon, Unity or Unknown; `None` outside native Linux |
| `window_control_style` | The visual family of the window buttons |
| `window_button_layout` | Which buttons appear and on which side |
| `accent_color` | The system accent as `#RRGGBB`, or `None` |
| `color_scheme` | `Some(Light)`, `Some(Dark)` or `None` when the system states no preference |
| `high_contrast` | Whether the system asks for high contrast |
| `roundness`, `density` | The corner roundness and the spacing density of the desktop, or `None` |
| `reduce_motion` | Whether the system asks for less motion, or `None` |
| `text_scale_factor` | The text scale of the system, or `None` |

## The Iced side

- `read()` returns the current settings; call it when the app starts.
- `subscription()` is a `Subscription::run` over the stream of `oito2_ui_platform::watch`, a background watcher that reports the current settings when it starts and again after each change, and lives as long as the subscription. When the platform can't be watched, the subscription yields one reading of `read()`.
- `theme(&settings, accent, fallback)` builds the base theme: the explicit `accent`, else the system accent, else the fallback (blue) accent; the system light or dark preference, else `fallback`; high contrast when the system asks; and the preferences of `appearance`.
- `appearance(&settings)` gives the roundness, density, pointer or touch sizes, reduced motion and text scale, with round corners, the standard density, motion and unscaled text when the system states no preference. On X11 the text scale is 1: the window already takes it from the font resolution of the desktop.
- `brightness`, `contrast` and `accent` expose each rule on its own, for apps that build their theme differently (for example from a preset: `Preset::theme(contrast(&settings))`).

## What the app does with them

The app keeps `SystemSettings` in its model and rebuilds what depends on it in `theme` and `view`: the theme, the preferences passed to `appearance::set`, and the `control_style` and `button_layout` of the header bar. The showcase also lets the user override each choice in its settings dialog (mode, preset, accent, contrast, roundness, density, input, motion, text size, simulated desktop).

## Tests

The rules live in `oito2_ui_core` and are tested there. `oito2_ui_iced_settings` has unit tests for the theme rules (fallbacks, system preferences, explicit accent, appearance and text scale) and for the stream (what the watcher reports, and the single reading when it does not start), and a doc test of the subscription.
