🌐 [Português](../../pt-br/guides/layout-and-density.md) | **English** | 🏠 [Index](../index.md)

---

# Layout and density

How to size and space an app so it lines up with the OITO2 widgets, on a pointer or a touch screen, in a wide or a narrow window.

## Appearance preferences

Five preferences change the shape and the size of every widget. Iced lays widgets out without the theme, so they live in `oito2_ui_iced::appearance`, and the app sets them at the start of every `view` from the ones its theme carries:

```rust
use oito2_ui_iced::appearance;

fn view(&self) -> Element<'_, Message, Theme> {
    appearance::set(self.theme().appearance());
    // build the view
}
```

| Preference | Values | Changes |
|---|---|---|
| `roundness` | `Round`, `SlightlyRound`, `Square` | The corner radii of every widget |
| `density` | `Compact`, `Standard`, `Spacious` | The space inside and between the widgets |
| `input_density` | `Pointer`, `Touch` | The size of icons and targets; touch always uses the standard spacing |
| `reduce_motion` | `true`, `false` | With `true`, every widget shows its final state at once |
| `text_scale` | 1 for the normal size | The texts, and the controls and title bars that hold them |

`oito2_ui_iced_settings::theme` takes them from the system. To let the user choose, set them on the theme: `with_roundness`, `with_density`, `with_input_density`, `with_reduce_motion`, `with_text_scale`, or `with_appearance` for all five.

For your own views, `appearance::spacing()` gives the spacing scale of the density (`xs` to `xxxl`) and `appearance::shape()` the radii of the roundness (`xs`, `s`, `m`, `l` and `full`). `styled_text` follows the text scale; a plain Iced `text` doesn't, so give it `typography::BODY_LARGE.scaled_size()` or another scaled style.

| Function | Returns |
|---|---|
| `density::control_height()` | 40, or more when the text scale needs it |
| `density::title_bar_height()` | 40, or more when the text scale needs it |
| `density::icon_size()` | 16 (pointer) or 20 (touch) |
| `density::navigation_icon_size()` | The icons of the navigation: 20 (pointer) or 24 (touch) |
| `control_height_of(density)`, `icon_size_of(density)` | The sizes of a given input density, at the normal text size |

With touch, the controls keep their drawn size and answer in an area of at least 48 pixels. `widget::touch_target::touch_target(content)` gives the same area to a control of yours.

## Spacing, radii and sizes

Use the tokens instead of numbers, so custom layouts line up with the widgets:

| Module | Values |
|---|---|
| `tokens::spacing` | `XXS` 2, `XS` 4, `SM` 8, `MD` 12, `LG` 16, `PAGE` 20, `XL` 24, `XXL` 32, `XXXL` 48 |
| `tokens::radius` | `ROUND_XS` 4, `ROUND_S` 8, `ROUND_M` 16, `ROUND_L` 32, `ROUND_FULL` |
| `tokens::size` | `BUTTON_HEIGHT` 40, `TITLE_BAR_HEIGHT` 40, `ICON_SIZE` 16, `ICON_SIZE_LARGE` 20, `MIN_POINTER_TARGET` 24, `MIN_TOUCH_TARGET` 48 |

```rust
use iced::widget::{column, container};
use oito2_ui_iced::tokens::spacing;

let page = container(column![title, body].spacing(spacing::MD)).padding(spacing::PAGE);
```

## Surfaces

The window surfaces come from the theme's chrome colors, through container classes:

| Area | Class |
|---|---|
| Sidebar | `container::Class::Sidebar` |
| Main toolbar area | `container::Class::Mainbar` |
| Window frame, around the islands | `container::Class::Frame` |
| Content over the frame | `island::island`, or `container::Class::Island` |
| Cards and groups | `container::Class::Card`, or `containers::border_container` |
| Title bar | drawn by `window::title_bar` and `window::header_bar` |

`widget::containers` also has `section` (a headline over grouped content), `tile` and `tile_list` (rows of a settings page) and `watermark`.

## Frame and islands

An application in this layout has five zones: the title bar, the sidebar and the status bar in the frame color, and the content and an optional context panel on islands.

```rust
use iced::widget::{column, container, row};
use oito2_ui_iced::theme::container::Class;
use oito2_ui_iced::widget::island::island;
use oito2_ui_iced::widget::status_bar::status_bar;

let window = container(column![
    header_bar.frame(),
    row![sidebar, container(island(page)).padding(spacing::SM)].height(Length::Fill),
    status_bar().start("Synced"),
])
.class(Class::Frame);
```

The sidebar collapses to 56 px with `collapsed(true)`. `sidebar_scaffold::sidebar_scaffold` places it beside the content, and in a narrow window or with touch in a drawer that the application opens. The App Skeleton page of the showcase has the whole example.

## Scrolling

`scroll_area::scroll_area(content)` is a `scrollable` with the OITO2 scrollbars; `.undershoot(true)` adds soft shadows at the edges that have more content beyond them. `scroll_area::undershoot` adds them to any scrollable built by hand.

## Adaptive layouts

Several widgets switch layout by their own width:

| Widget | Wide | Narrow |
|---|---|---|
| `master_detail` | List and detail side by side, with a resizable divider (from 620 px, `DEFAULT_BREAKPOINT`) | List, then detail with a back button |
| `navigation_page` | Labelled or extended navigation rail beside the content | Below 600 px (`COMPACT_BREAKPOINT`): a compact rail, or, with touch and two or more destinations, a bottom navigation bar, with the ends of the rail in a title bar above the page |
| `sidebar_scaffold` | The sidebar beside the content | Below 620 px (`DRAWER_BREAKPOINT`), or with touch: the sidebar in a drawer over the content |
| `pagination` | Page numbers with ellipses | Below 420 px (`COMPACT_WIDTH`), or when the page buttons do not fit: a counter between the previous and next buttons |
| `command_palette`, `shortcuts_help_dialog` | At least 40 px from the sides of the window | In a window below 600 px: 12 px from every edge |
| `floating_panel` | Where the user left it | In an area that got smaller: moved and then shrunk to fit, until the area grows again |
| `menu_bar` | One button per menu | Below 600 px of room, or with touch: one button with every menu as a submenu |
| `command_search` | Icon, hint and keys, up to 420 px | Below 160 px, or with touch: only the icon |

For layouts of your own, use Iced's `responsive` widget, which gives the available size to a closure.

## Resizable panes

- `splitter::splitter(&state, panes)` lays two or more panes side by side or stacked, with draggable, keyboard-operable dividers, minimum and maximum sizes and collapsible panes; the sizes live in a `splitter::State` the app keeps.
- `paned_view` is the two-pane form with a fixed side; with `on_collapsed_change` its pane collapses and expands.
- Iced's `pane_grid` is styled too, for free-form tiling.

## Right-to-left

Widgets that point somewhere (sheets, splitters, menus, popovers, calendars, carousels, tabs, segment and toggle groups, chip bars, sliders, tags fields, ratings, progress indicators and more) take `.direction(ReadingDirection::RightToLeft)` to mirror; see [Localization](./localization.md#reading-direction).
