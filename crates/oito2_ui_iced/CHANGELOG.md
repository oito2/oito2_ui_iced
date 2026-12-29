# Changelog

All notable changes to `oito2_ui_iced` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- A `draggable` stays inside its bounds; `Draggable::bounded(false)` lets it move past them.
- The crate is now `oito2_ui_iced` (it was `oito2_iced`), at version `0.9.0-alpha.1`: the minor version follows the OITO2 UI specification.
- `foundation` re-exports `oito2_ui_core` 0.9.0-alpha.1 in place of `oito2_foundation`; `density::Density` is now `density::InputDensity`, and `Platform::density` is `Platform::input_density`.
- The design tokens come from the `oito2_ui` crate 0.9.0. `tokens::sizes` is now `tokens::size`, and the radii are `tokens::radius::ROUND_XS` to `ROUND_FULL` with their `SLIGHTLY_ROUND_*` and `SQUARE_*` levels.
- New values of the specification: controls and title bars 40 pixels tall, 16-pixel icons (20 in the navigation), pill-shaped buttons, 16-pixel corners on cards, dialogs and popovers, new neutral, status and accent colors, and new animation durations.
- `tokens::Accent` has the six accents of the specification: blue, cyan, green, orange, purple and pink.
- `animation` has one easing curve, `STANDARD`, in place of the Material curves; the durations are in `tokens::motion`.
- `avatar::color_for` returns `None` for a blank name.
- `Theme::with_density` takes the spacing `Density`; the pointer or touch sizes are in `with_input_density`, and `Theme::density` is now part of `Theme::appearance`.
- `animation::motion_duration` takes only the duration and reads reduced motion from the appearance.
- `controls::TOGGLE_BUTTON_PADDING` is now the function `toggle_button_padding`, and `NavigationRailStyle::width` is no longer `const`.
- The track of a vertical toggle or segment group is a rounded rectangle.
- `Localizations` takes its texts from the catalog of the `oito2_ui` crate: each text is a method (`close_window()`), `locale().tag()` replaces `locale_name`, and `MaterialStrings`, `SUPPORTED_LOCALES`, `KEYS`, `get` and `narrow_weekdays` are gone. Some wordings changed, such as "Enter a valid date" and "Pesquisar".
- Focus rings show only after a navigation key, in an application whose root is `focus::navigation` or that calls `focus::set_keyboard_modality`; a press of the pointer hides them.
- Rows of lists and trees, menu items, autocomplete options and command palette results show the focus as a background, with the ring only at high contrast.
- Selected rows, list tiles and navigation destinations use the selection colors, and the label of a selected row is stronger. Menu items and options have rounded corners and a margin.
- `shortcuts::SequenceMatcher::press` takes whether the press is a repeat of a key held down, which never runs a command; `KeyChord::from_event` and `matches_event` take the position of the key.
- While a text input has the focus, only shortcuts with a function key, Command, or Control without Alt run.
- A disabled command leaves its shortcut to the next command that has it, and hides an outer command with the same id.
- `CommandRegistry::search` ranks commands as the command palette does.
- `timer::format_duration` takes milliseconds, which may be negative, and whether they are of a countdown.
- `navigation_page::arrangement` takes the number of destinations: the bottom bar needs two or more. With the bar, the ends of the rail move to a title bar above the page.
- With touch, controls keep their size and answer in an area of at least 48 pixels.
- `window::resize_handles` takes the `WindowState`: the handles are gone while the window is maximized, full screen or decorated by the system, and on macOS. The corners are an L with 16-pixel arms (`window::RESIZE_CORNER`).
- `WindowState` has the new fields `decoration_mode` and `system_decorated`; while the system decorates the window, `TitleBar` is a plain toolbar.
- The chips of a `choice_chip_bar` are connected segments in one outline, and `ChoiceChipBar::pill` is gone; `spacing` is only the space between rows.
- `TreeView::on_activate` no longer replaces opening and closing: Enter or a double click on a branch does both. A disabled node is not activated.
- `editable_label` also submits a blank text, as an empty one.
- `json_tree_view::DEFAULT_ROOT_LABEL` is gone: take the label of the root from `Localizations::json_root`. An object or array more than 256 levels deep is a leaf.
- The text of an obscured `copy_field` leaves the clipboard 60 seconds after a copy (`copy::SECRET_CLEAR_DELAY`).
- A password shown in a password field hides when the window loses the focus.
- `pin_entry` needs messages that are `Clone`.
- `steps::description` takes the current step and whether the step has an error, in place of its state: a current step with an error says both.
- An `option_button` is as tall as the control height of the density.
- A text segment of a `segmented_entry` is wide enough for wide letters.
- `AsyncListController::set_sort` returns no request when the sort is the current one, and after a cancelled reload there is no further page until the next `reload`.
- `KeyChord::new` lower-cases a character key, as `KeyChord::character` does.
- In a tree view, a name being edited is kept while its row is out of view; scrolling no longer ends it, and F2 brings the row into view.

### Fixed

- The shadows of `scroll_area` cover rows with a background; the list of `master_detail` and the navigation rails show them too.
- Choosing AM or PM in a `date_time_entry` without a date changes the time in the field.
- `Format` rounds the decimal digits of numbers and byte sizes, not their binary approximation.
- `avatar::initials` and searches handle letters, marks and spaces outside the basic alphabets.
- The date range of a narrow date picker stays on one line.
- With `animated(false)`, expandables and scroll areas no longer ask for animation frames.
- With a finger, menus run their items, list boxes select, trees and tab strips scroll, and a tap outside closes menus, popovers and hover cards.
- Dragging a slider or another control inside a sheet no longer drags and dismisses the sheet.
- A modifier key released while a dialog, sheet, tour or command palette is open no longer stays pressed for the view behind it, where typing a letter could run a shortcut of the field.
- The actions of a dialog stay visible when its content is taller than the window.
- Opening the search of a header bar takes the focus from the field that had it.
- After a refused character, Backspace in a PIN or segmented entry deletes the last accepted one.
- The buttons of a carousel no longer press the page under them, and a page that no longer shows gives its focus to the carousel.
- Carousels, diagonal clips, draggables, expandables, splitters and swaps are clipped by the scrollable around them.
- The picture of an avatar covers its initials.
- The hover and press layers of transparent controls have the color of the content in place of a gray that darkened them in the dark theme.
- A `border_container` around content that fills the width no longer disappears.
- The labels of the marks at the ends of a slider stay inside it.
- The forward arrow key no longer ends a tour on its last step.
- A number entry keeps the text being typed when the application rebuilds the view.
- Resizing a floating panel at the edge of its area keeps its top left corner.
- A progress of `NaN` shows as 0%.
- Views with a search host handle the events of their overlays.
- A drag of a pane divider no longer counts as the first click of a double click.
- A tree view that takes the focus makes the first enabled row active, and the keys and the arrow of a disabled branch do nothing on disabled nodes.
- Enter or Space held down on the handle of a pane or a sheet, or on a day of a calendar, acts once.
- A calendar drops a range in progress when its mode or its selected range changes.
- A splitter keeps its panes within limits that change.
- A toast dismissed before it was first shown no longer stays on the screen.
- The description of a toast keeps the contrast of a text.
- The focused chip of a tags field shows the accent in the filled style too.
- A toggle group without `on_change` is dimmed.
- The ring of a selected transparent `color_disk` shows.
- The focus ring of the handles of panes and sheets and of floating panels shows only after a navigation key, and that of a carousel only while the carousel itself has the focus.
- The page numbers of a pagination have the group separator of the locale.
- `Localizations::parse_time` refuses a text longer than 32 characters.
- A PIN entry asks the keyboard not to learn the code.
- `Date::from_unix_days` returns `None` for any number of days out of range, and `Format::parse_number` for a number too large.
- Control, Alt or Command with Tab are left to the application by `focus::navigation`.
- The placeholder of a disabled text editor is dimmed.
- After a dialog, sheet or command palette closes, the focus returns to the widget that had it.
- A sheet or dialog that the application keeps open after a dismissing drag goes back to its place.
- A press outside a popover that stays open moves the keyboard to the widget pressed.
- The highlighted item of a menu taller than the window scrolls into view.
- A floating panel shown inside a smaller area drags and resizes from where it shows.
- Pane dividers follow the pointer inside a scrolled page, and a double click opens a middle pane collapsed to nothing.
- Content hidden by a pane, page, swap or alternative arrangement gives up the focus, and so does a disabled `focusable`.
- Tags fields, PIN entries, password fields and number entries follow the value of the application when it refuses, clears or limits a change.
- The "x" of a tag answers to touch.
- A disabled text, password, search or autocomplete field no longer submits.
- A date typed in a date entry is written again when the language changes, in place of being read with the day and month swapped.
- Leaving a channel field of the color picker applies its value.
- Escape on an empty search field is left to the dialog around it.
- A touchpad over a number entry steps once per line, not once per event.
- Picking an option of an autocomplete field closes its list whatever text the application shows.
- Tab and chip bars leave the wheel to the page when they cannot move, and the first turn of the wheel over them scrolls.
- The arrows of a scrolling chip bar answer to touch, and the forward arrow is gone at the end.
- The arrow keys of a tab bar start at the tab the application selected.
- The focus of a widget inside a tree row follows its row while the tree scrolls, and popovers inside such popovers show.
- Selecting a radio list tile keeps its animation and focus.
- A slider without length has only its start in place of an invalid value.
- A press on the part of a draggable cut off by its container goes to what shows there.
- The status dot of an avatar partly scrolled out of view stays inside the scrollable.
- A timer or an automatic carousel with a very long time no longer ends the application.

### Added

- `direction` for right-to-left text on `tab_bar`, `vertical_tab_bar`, `vertical_tabs`, `toggle_group`, `segment_group`, `choice_chip_bar`, `slider`, `range_slider` and `tags_field`, and `Toasts::with_direction`.
- `scroll_area::edge_shadow` draws the shadow of a scroll view for widgets that scroll their own content.
- `OptionButton::in_title_bar`: an option button as tall as the items of a title bar.
- `widget::island` and `page_header`, `widget::sidebar`, `widget::menu_bar`, `widget::status_bar` and `widget::command_search`: the parts of a window in the frame and islands layout, with the container classes `Frame` and `Island`.
- `menu::submenu` and `Item::shortcut`: menus inside menus, and the keys of a command at the end of its item.
- `TitleBar::tabs`, `header_search`, `menu`, `frame` and `with_bottom_bar`, and `IconButton::in_title_bar` for the buttons of the app in a bar.
- `preferences::AppearancePreferences`: the appearance the user chose, read from and written as JSON; `widget::preferences` has the appearance panel and the groups and rows of a settings page.
- `window::DecorationMode`: the app or the system draws the title bar and the borders, by default as the other applications of the desktop. `WindowState::new` resolves it and `WindowState::set_decoration_mode` switches the open window.
- `shortcuts::Command::with_alternate_shortcuts`: more than one shortcut for a command.
- `password::PasswordStrength`: the strength of a password, with hints to improve it.
- `Freedesktop::for_mime_type`: the icon of a file type.
- `l10n::first_day_of_week`: the first day of the week of a language tag.
- `widget::touch_target`: the touch area of a control.
- The rules of widgets to come: `widget::alert`, `breadcrumb`, `data_table`, `sparkline`, `usage_bar` and `week_schedule`; and `InfoType::severity`.
- `appearance`: the roundness, density, pointer or touch sizes, reduced motion and text scale of every widget, set per thread with `appearance::set` and carried by the theme.
- `density::title_bar_height`, and `scaled_size` and `scaled_line_height` of the type styles.
- `tokens::density`, `layout`, `motion` and `opacity`, and `density::navigation_icon_size`.
- `theme::SelectionColors`: the colors of a selected or focused item over any background, with `fill` and `foreground` for a state.
- `focus::keyboard_modality` and `focus::set_keyboard_modality`: whether the focus shows.
- `Localizations::full_date`: a date in words; `parse_time` also reads forms such as `9:30 p.m.`.
- `ColorRoles::chrome` has the frame, island, island outline and selection colors.
- `Format::number` and `Format::parse_number`: numbers with fixed decimals in the format of the locale, and reading of typed numbers.
- The layout rules of the adaptive pages as functions: `navigation_page::arrangement`, `master_detail::is_wide` and `paned_view::clamp_pane_size`.
- **Theme**: `Theme` with the OITO2 color roles of OITO2 UI — the Material 3 roles plus window surfaces, status colors and syntax colors — for six accents or any accent color, light and dark, standard and high contrast; builders from a palette or from hand-made roles; a density per theme.
- **Style catalogs** for every native Iced widget, with classes as enums (`Filled`, `Tonal`, `Sidebar`, `Variant`…) plus `Custom`, so Iced's `style` builders keep working.
- **Contrast** helpers with the WCAG formulas: ratio, foreground choice and `ensure`.
- **Tokens**: radii, spacing, density, sizes, layout, motion, opacity, the Material type scale, accents, neutrals and status colors.
- **Fonts**: Inter embedded as eight static faces (four weights, upright and italic) in the family `OITO2 Inter`.
- **Icons**: every Lucide 1.70.0 icon as a constant, freedesktop.org icon names mapped to Lucide, a placeholder icon, and ten animated icons drawn on a canvas.
- **Density**: pointer and touch sizes of controls, icons and targets, set per thread with `density::set`.
- **Keyboard focus** for every control: the `focusable` wrapper with focus ring and Enter/Space activation, Tab and Shift+Tab with `focus::navigation`, arrow-key groups, and extra focus operations.
- **Anchored overlay**: placement on four sides, alignment, flip, clamping to the window, optional arrow, dismissal on Escape or a click outside, and nesting.
- **Window chrome** for undecorated windows: title bar, header bar with start, end and search slots, window controls in the GNOME, Breeze, Xfwm, COSMIC, Windows and macOS styles, resize handles on every edge and corner, and the window state.
- **Buttons and controls**: filled, tonal, elevated, outlined, text and danger buttons, floating action button, icon, back and close buttons, checkbox, radio and switch, toggle, check, radio, switch and option buttons, list tiles with controls, toggle group, segment group, choice chip bar, slider and range slider, angle slider, rating and color disk.
- **Entries**: text field with label, helper, error and icons, search and title search fields, password field with Caps Lock warning, number entry, editable label, PIN entry, tags field, segmented entry, date, time and date-time entries, autocomplete, copy button and copy field, and highlighted text.
- **Pickers**: calendar and date picker, color picker and color picker button.
- **Containers and layout**: border container, section, tile and tile list, watermark, info box, info badge and banner, selectable container, expandable and expansion panel, scroll area with undershoot shadows, splitter, paned view, master-detail page, diagonal clip and draggable.
- **Navigation**: navigation rail, navigation page, tab bar and vertical tabs, steps, pagination and table of contents.
- **Menus and overlays**: popup menus with checked and multi-select items, select, context menu, split button, popover, hover card, tooltip, dialogs with a title bar, side and bottom sheets, toasts, command palette, guided tour and floating panel.
- **Data and display**: list box, virtualized tree view, JSON tree view, avatar and avatar group, linear and circular progress indicators, timer text, swap, carousel with page indicator, and marquee.
- **Animation**: the easing curve and durations of the design tokens over Iced's `Animation`.
- **Utilities without a user interface**: list, selection, tree and asynchronous list collections with text folding; byte size, compact number and relative time formats; key chords, shortcuts and a command registry; strings in English and Brazilian Portuguese; `Date` and `Time` types with localized formats.
- **Platform rules**: re-export of `oito2_ui_core` (desktop environment, window control style, button layout).
- **Features**: `svg` (default), `image` (avatar photos), `qr_code` and `markdown` style catalogs.
- `PanedView::collapsed` and `on_collapsed_change`: the pane collapses and expands with a drag, the arrow keys, a double click, Enter or Space.
- `TreeView::on_context_menu`, `check_state` with `on_check_change`, and `pending`; `TreeState::reload_children`.
- `context_menu` opens with a long press; `ContextMenu::position` opens it from the application and `highlight_first` highlights its first item.
- `CopyButton::clear_after`: clears the clipboard some time after a copy.
- `PinEntry::paste_label`: a menu with the paste action.
- A marquee pauses and resumes with a click, Enter or Space, and `Marquee::id`.
- `direction` on date, time, date and time, and number entries; the bar of a detail page follows its direction too.
