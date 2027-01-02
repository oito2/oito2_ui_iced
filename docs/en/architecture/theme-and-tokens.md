🌐 [Português](../../pt-br/architecture/theme-and-tokens.md) | **English** | 🏠 [Index](../index.md)

---

# Theme and tokens

How `oito2_ui_iced` turns an accent or a preset into the colors of every widget, and where the shared numbers live. Code: `crates/oito2_ui_iced/src/{tokens.rs,theme/,font.rs,density.rs}` and `crates/oito2_ui_iced_themes/src/`.

## Tokens

`tokens.rs` gives the design tokens of the `oito2_ui` crate in the types of Iced; no value is written in this repository:

| Module | Contents |
|---|---|
| `tokens::radius` | Three roundness levels, `ROUND_*` (the one the widgets use), `SLIGHTLY_ROUND_*` and `SQUARE_*`, each with `XS`, `S`, `M`, `L` and `FULL`; `ROUND_XS` 4 (menus, check boxes), `ROUND_S` 8 (fields, rows, tabs), `ROUND_M` 16 (cards, popovers, dialogs), `ROUND_L` 32, `ROUND_FULL` (buttons) |
| `tokens::spacing` | `XXS` 2, `XS` 4, `SM` 8, `MD` 12, `LG` 16, `PAGE` 20, `XL` 24, `XXL` 32, `XXXL` 48 |
| `tokens::density` | The spacing scale at three densities, `COMPACT_*`, `STANDARD_*` and `SPACIOUS_*` |
| `tokens::size` | Button height 40, title bar 40, icons 16, 20 (large) and 24 (touch), focus border 2, window control 24, progress 6, minimum targets 24 (pointer) and 48 (touch) |
| `tokens::layout` | Navigation rail and sidebar widths, the breakpoints, the widths at which components change form, the largest widths of the panels, and the pane limits |
| `tokens::motion` | `DURATION_FAST` 100 ms, `DURATION_NORMAL` 160, `DURATION_SLOW` 240, `DURATION_EMPHASIS` 360, and the delays of tooltips, hover cards, toasts, copy feedback, type-ahead and long presses |
| `tokens::opacity` | Hover, focus, pressed, selected, disabled, scrim and inactive window opacities |
| `tokens::typography` | The 15 Material type styles (`DISPLAY_LARGE` … `LABEL_SMALL`), the emphasis weight and the font fallback list |
| `tokens::Accent` | The six accents (blue, cyan, green, orange, purple, pink) and their colors |
| `tokens::Neutrals`, `tokens::Status` | The neutral surfaces and the status colors, light and dark |

## From an accent to the color roles

```text
accent color + brightness + contrast
        │
        ▼
material-colors: SchemeTonalSpot (HCT)    ── tonal palettes from the seed
        │
        ▼
theme::roles: compose the Material 3 roles over the OITO2 neutrals,
              chrome, semantic and syntax colors
        │
        ▼
contrast::ensure: move each text role until it reaches its WCAG target
              against the surfaces it sits on
        │
        ▼
ColorRoles  ──►  Theme
```

- `ColorRoles::base(brightness, accent, contrast)` builds the roles of the OITO2 base themes; `ColorRoles::resolve(&Palette, contrast)` builds them from the raw colors of a family (`Palette`), which is how presets work.
- `theme::SelectionColors::over(background, &roles)` gives the colors of a selected or focused item on any background; `fill` and `foreground` pick the pair of a state. List rows, tree rows, menu items and navigation destinations use them.
- `theme::contrast` holds the WCAG helpers: `ratio`, `foreground_for`, `min_ratio`, `ensure`, and the targets `TEXT_AA` (4.5), `NON_TEXT_AA` (3.0) and `TEXT_AAA` (7.0).
- The tests compare every role of the base themes with the `schemes/base` conformance vectors; the contrast vectors run in `oito2_ui_core`, whose formulas `theme::contrast` uses.

## The `Theme`

`Theme` holds the resolved `ColorRoles`, a name and the appearance preferences, behind a shared pointer so cloning is cheap.

| Constructor | Builds |
|---|---|
| `Theme::new(brightness, Accent)` | A base theme from one of the six accents |
| `Theme::base(brightness, Color, Contrast)` | A base theme from any accent color and a contrast level |
| `Theme::light()`, `Theme::dark()` | The base themes with the fallback (blue) accent |
| `Theme::from_palette(name, &Palette, Contrast)` | A theme from the raw colors of a family |
| `Theme::from_roles(name, ColorRoles)` | A theme from roles built by hand |

`with_appearance` (and `with_roundness`, `with_density`, `with_input_density`, `with_reduce_motion`, `with_text_scale`), `with_name`, `brightness`, `contrast`, `appearance`, `shape`, `spacing`, `roles`, `control_height`, `icon_size` and `focus_ring` complete it. `Theme` implements `iced::theme::Base`, so Iced can also pick a light or dark default by itself.

## Style catalogs and classes

`theme/` has one submodule per native Iced widget: `button`, `checkbox`, `container`, `float`, `menu`, `pane_grid`, `pick_list`, `progress_bar`, `radio`, `rule`, `scrollable`, `slider`, `table`, `text`, `text_editor`, `text_input`, `toggler`, and behind features `svg`, `qr_code` and `markdown`. Each one implements the widget's `Catalog` for `Theme` with a `Class` enum:

```rust
pub enum Class<'a> {
    Filled,
    Tonal,
    Elevated,
    Outlined,
    Text,
    Danger,
    Chrome,
    Fab,
    Icon,
    Custom(StyleFn<'a, Theme>),
}
```

`impl From<StyleFn> for Class` keeps the `.style(|theme, status| …)` builder of each Iced widget working; choosing a class with `.class(…)` needs Iced's `advanced` feature, which `oito2_ui_iced` enables. State layers follow Material: `HOVER_OPACITY` 0.08, `PRESSED_OPACITY` 0.10, disabled containers at 0.12 and disabled content at 0.38.

## Presets

`oito2_ui_iced_themes::Preset` lists the 13 presets. Each one has its official palette (`palettes::catppuccin` reads the `catppuccin` crate, the others are written out), turned into `FamilyColors`, then into a `Palette` (`Palette::from_family`), then into `ColorRoles` with the same contrast rules as the base themes. The tests run the `schemes/presets` conformance vectors, 13 presets × standard and high contrast, and compare the 212 palette colors they list.

## Fonts

`font.rs` embeds eight static instances of Inter (Regular, Medium, SemiBold, Bold and their italics) in the family `OITO2 Inter`; `oito2_ui_iced_syntax::font` embeds four of JetBrains Mono (Regular, Bold and italics) in `OITO2 JetBrains Mono`. Static instances are required: Iced's text stack matches a face by exact weight, so the other weights of a variable font fall back to a system font. The own family names keep a copy of Inter installed on the system from replacing them. The fonts are under the SIL Open Font License (`assets/fonts/OFL.txt`).

## Appearance

`appearance::set(Appearance)` stores the roundness, the density, the pointer or touch sizes, reduced motion and the text scale in a thread-local; widgets read `appearance::shape()`, `appearance::spacing()`, `density::control_height()` and the scaled type styles while they lay out, and the style catalogs read the same values from the theme. The app calls it at the start of `view`, with the appearance of its theme, so layout and style agree.
