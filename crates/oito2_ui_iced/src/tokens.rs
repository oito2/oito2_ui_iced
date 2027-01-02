// Copyright (C) 2026  OITO2
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! Design tokens: the values of the `oito2_ui` crate in the types of Iced.
//!
//! One module per token group, with the accent colors and the neutral and
//! status palettes.

use iced::Color;
use oito2_ui::tokens::color;

/// `color` as an Iced color.
pub(crate) const fn convert(color: oito2_ui::Color) -> Color {
    Color::from_rgba8(color.r, color.g, color.b, color.a as f32 / 255.0)
}

/// Corner radii per roundness profile (the COSMIC Roundness scale).
pub mod radius {
    use oito2_ui::tokens::radius as product;

    /// Check boxes, and menus and dropdown lists with their items.
    pub const ROUND_XS: f32 = product::ROUND_XS as f32;

    /// Text fields, navigation and sidebar items, chips, tooltips and islands.
    pub const ROUND_S: f32 = product::ROUND_S as f32;

    /// Cards, popovers, dialogs and sheets.
    pub const ROUND_M: f32 = product::ROUND_M as f32;

    /// Large app surfaces.
    pub const ROUND_L: f32 = product::ROUND_L as f32;

    /// Buttons, the command search button and badges: a pill at the round level.
    pub const ROUND_FULL: f32 = product::ROUND_FULL as f32;

    /// Check boxes, and menus and dropdown lists with their items.
    pub const SLIGHTLY_ROUND_XS: f32 = product::SLIGHTLY_ROUND_XS as f32;

    /// Text fields, navigation and sidebar items, chips, tooltips and islands.
    pub const SLIGHTLY_ROUND_S: f32 = product::SLIGHTLY_ROUND_S as f32;

    /// Cards, popovers, dialogs and sheets.
    pub const SLIGHTLY_ROUND_M: f32 = product::SLIGHTLY_ROUND_M as f32;

    /// Large app surfaces.
    pub const SLIGHTLY_ROUND_L: f32 = product::SLIGHTLY_ROUND_L as f32;

    /// Buttons, the command search button and badges: a pill at the round level.
    pub const SLIGHTLY_ROUND_FULL: f32 = product::SLIGHTLY_ROUND_FULL as f32;

    /// Check boxes, and menus and dropdown lists with their items.
    pub const SQUARE_XS: f32 = product::SQUARE_XS as f32;

    /// Text fields, navigation and sidebar items, chips, tooltips and islands.
    pub const SQUARE_S: f32 = product::SQUARE_S as f32;

    /// Cards, popovers, dialogs and sheets.
    pub const SQUARE_M: f32 = product::SQUARE_M as f32;

    /// Large app surfaces.
    pub const SQUARE_L: f32 = product::SQUARE_L as f32;

    /// Buttons, the command search button and badges: a pill at the round level.
    pub const SQUARE_FULL: f32 = product::SQUARE_FULL as f32;
}

/// Fixed spacing scale on a 4 px grid (2 px for xxs); page is the page margin.
pub mod spacing {
    use oito2_ui::tokens::spacing as product;

    /// The smallest fixed spacing.
    pub const XXS: f32 = product::XXS as f32;

    /// Extra-small fixed spacing.
    pub const XS: f32 = product::XS as f32;

    /// Small fixed spacing.
    pub const SM: f32 = product::SM as f32;

    /// Medium fixed spacing.
    pub const MD: f32 = product::MD as f32;

    /// Large fixed spacing.
    pub const LG: f32 = product::LG as f32;

    /// The default padding around page content.
    pub const PAGE: f32 = product::PAGE as f32;

    /// Extra-large fixed spacing.
    pub const XL: f32 = product::XL as f32;

    /// Extra-extra-large fixed spacing.
    pub const XXL: f32 = product::XXL as f32;

    /// The largest fixed spacing.
    pub const XXXL: f32 = product::XXXL as f32;
}

/// Spacing per density profile (the COSMIC Density scale); standard equals the fixed scale.
pub mod density {
    use oito2_ui::tokens::density as product;

    /// Extra-small spacing at the compact density.
    pub const COMPACT_XS: f32 = product::COMPACT_XS as f32;

    /// Small spacing at the compact density.
    pub const COMPACT_SM: f32 = product::COMPACT_SM as f32;

    /// Medium spacing at the compact density.
    pub const COMPACT_MD: f32 = product::COMPACT_MD as f32;

    /// Large spacing at the compact density.
    pub const COMPACT_LG: f32 = product::COMPACT_LG as f32;

    /// Extra-large spacing at the compact density.
    pub const COMPACT_XL: f32 = product::COMPACT_XL as f32;

    /// Extra-extra-large spacing at the compact density.
    pub const COMPACT_XXL: f32 = product::COMPACT_XXL as f32;

    /// The largest spacing at the compact density.
    pub const COMPACT_XXXL: f32 = product::COMPACT_XXXL as f32;

    /// Extra-small spacing at the standard (the default) density.
    pub const STANDARD_XS: f32 = product::STANDARD_XS as f32;

    /// Small spacing at the standard (the default) density.
    pub const STANDARD_SM: f32 = product::STANDARD_SM as f32;

    /// Medium spacing at the standard (the default) density.
    pub const STANDARD_MD: f32 = product::STANDARD_MD as f32;

    /// Large spacing at the standard (the default) density.
    pub const STANDARD_LG: f32 = product::STANDARD_LG as f32;

    /// Extra-large spacing at the standard (the default) density.
    pub const STANDARD_XL: f32 = product::STANDARD_XL as f32;

    /// Extra-extra-large spacing at the standard (the default) density.
    pub const STANDARD_XXL: f32 = product::STANDARD_XXL as f32;

    /// The largest spacing at the standard (the default) density.
    pub const STANDARD_XXXL: f32 = product::STANDARD_XXXL as f32;

    /// Extra-small spacing at the spacious density.
    pub const SPACIOUS_XS: f32 = product::SPACIOUS_XS as f32;

    /// Small spacing at the spacious density.
    pub const SPACIOUS_SM: f32 = product::SPACIOUS_SM as f32;

    /// Medium spacing at the spacious density.
    pub const SPACIOUS_MD: f32 = product::SPACIOUS_MD as f32;

    /// Large spacing at the spacious density.
    pub const SPACIOUS_LG: f32 = product::SPACIOUS_LG as f32;

    /// Extra-large spacing at the spacious density.
    pub const SPACIOUS_XL: f32 = product::SPACIOUS_XL as f32;

    /// Extra-extra-large spacing at the spacious density.
    pub const SPACIOUS_XXL: f32 = product::SPACIOUS_XXL as f32;

    /// The largest spacing at the spacious density.
    pub const SPACIOUS_XXXL: f32 = product::SPACIOUS_XXXL as f32;
}

/// Component sizes.
pub mod size {
    use oito2_ui::tokens::size as product;

    /// Height of buttons and single-line controls on pointer platforms.
    pub const BUTTON_HEIGHT: f32 = product::BUTTON_HEIGHT as f32;

    /// Height of buttons and single-line controls on touch platforms.
    pub const TOUCH_BUTTON_HEIGHT: f32 = product::TOUCH_BUTTON_HEIGHT as f32;

    /// Height of the window title bar.
    pub const TITLE_BAR_HEIGHT: f32 = product::TITLE_BAR_HEIGHT as f32;

    /// Height of controls inside the title bar on pointer platforms.
    pub const TITLE_BAR_ITEM_HEIGHT: f32 = product::TITLE_BAR_ITEM_HEIGHT as f32;

    /// Height of the status bar.
    pub const STATUS_BAR_HEIGHT: f32 = product::STATUS_BAR_HEIGHT as f32;

    /// Default icon size.
    pub const ICON_SIZE: f32 = product::ICON_SIZE as f32;

    /// Large icon size.
    pub const ICON_SIZE_LARGE: f32 = product::ICON_SIZE_LARGE as f32;

    /// Icon size of navigation destinations on touch platforms.
    pub const ICON_SIZE_TOUCH: f32 = product::ICON_SIZE_TOUCH as f32;

    /// Thickness of linear progress indicators.
    pub const PROGRESS_HEIGHT: f32 = product::PROGRESS_HEIGHT as f32;

    /// Width of the focus ring.
    pub const FOCUS_BORDER_WIDTH: f32 = product::FOCUS_BORDER_WIDTH as f32;

    /// Size of the window control buttons (close, maximize, minimize).
    pub const WINDOW_CONTROL_SIZE: f32 = product::WINDOW_CONTROL_SIZE as f32;

    /// Width of the window control buttons on Windows.
    pub const WINDOWS_WINDOW_CONTROL_WIDTH: f32 = product::WINDOWS_WINDOW_CONTROL_WIDTH as f32;

    /// Minimum target size on pointer platforms.
    pub const MIN_POINTER_TARGET: f32 = product::MIN_POINTER_TARGET as f32;

    /// Minimum target size on touch platforms.
    pub const MIN_TOUCH_TARGET: f32 = product::MIN_TOUCH_TARGET as f32;
}

/// Widths and breakpoints of the app layout: navigation, sidebar, panes, and the widths at which
/// components change form.
pub mod layout {
    use oito2_ui::tokens::layout as product;

    /// Width of a navigation rail with icons only.
    pub const RAIL_WIDTH: f32 = product::RAIL_WIDTH as f32;

    /// Width of a navigation rail with labels under the icons.
    pub const RAIL_WIDTH_LABELLED: f32 = product::RAIL_WIDTH_LABELLED as f32;

    /// Width of an expanded navigation rail, with labels beside the icons.
    pub const RAIL_WIDTH_EXPANDED: f32 = product::RAIL_WIDTH_EXPANDED as f32;

    /// Default width of the sidebar.
    pub const SIDEBAR_WIDTH: f32 = product::SIDEBAR_WIDTH as f32;

    /// Width of a collapsed sidebar, with icons only.
    pub const SIDEBAR_WIDTH_COLLAPSED: f32 = product::SIDEBAR_WIDTH_COLLAPSED as f32;

    /// Height of a sidebar item on pointer platforms; on touch platforms it is size.minTouchTarget.
    pub const SIDEBAR_ITEM_HEIGHT: f32 = product::SIDEBAR_ITEM_HEIGHT as f32;

    /// Window width from which a master-detail layout shows both panes side by side.
    pub const MASTER_DETAIL_BREAKPOINT: f32 = product::MASTER_DETAIL_BREAKPOINT as f32;

    /// Default width of the master pane.
    pub const MASTER_PANE_SIZE: f32 = product::MASTER_PANE_SIZE as f32;

    /// Smallest width a resizable pane can take.
    pub const MIN_PANE_SIZE: f32 = product::MIN_PANE_SIZE as f32;

    /// Smallest width left to the page beside a resizable pane.
    pub const MIN_PAGE_SIZE: f32 = product::MIN_PAGE_SIZE as f32;

    /// Distance a pane divider moves for each arrow key press.
    pub const PANE_RESIZE_STEP: f32 = product::PANE_RESIZE_STEP as f32;

    /// Distance the edge of a table column moves for each arrow key press.
    pub const COLUMN_RESIZE_STEP: f32 = product::COLUMN_RESIZE_STEP as f32;

    /// Width below which a window is compact: the navigation loses its labels and the menu bar becomes
    /// a button.
    pub const COMPACT_BREAKPOINT: f32 = product::COMPACT_BREAKPOINT as f32;

    /// Window width below which the sidebar is a drawer over the content.
    pub const DRAWER_BREAKPOINT: f32 = product::DRAWER_BREAKPOINT as f32;

    /// Width of the sidebar in a drawer.
    pub const DRAWER_WIDTH: f32 = product::DRAWER_WIDTH as f32;

    /// Width below which a pagination shows a page counter instead of page buttons.
    pub const PAGINATION_COMPACT_WIDTH: f32 = product::PAGINATION_COMPACT_WIDTH as f32;

    /// Width below which a property list shows each label above its value.
    pub const PROPERTY_LIST_STACKED_WIDTH: f32 = product::PROPERTY_LIST_STACKED_WIDTH as f32;

    /// Smallest width of the command search field; with less room it is an icon button.
    pub const COMMAND_SEARCH_MIN_WIDTH: f32 = product::COMMAND_SEARCH_MIN_WIDTH as f32;

    /// Largest width of the command search field.
    pub const COMMAND_SEARCH_MAX_WIDTH: f32 = product::COMMAND_SEARCH_MAX_WIDTH as f32;

    /// Width below which an account switcher shows only the avatar.
    pub const ACCOUNT_SWITCHER_COMPACT_WIDTH: f32 = product::ACCOUNT_SWITCHER_COMPACT_WIDTH as f32;

    /// Default width of a side sheet.
    pub const SHEET_WIDTH: f32 = product::SHEET_WIDTH as f32;

    /// Largest width of a bottom sheet.
    pub const SHEET_MAX_WIDTH: f32 = product::SHEET_MAX_WIDTH as f32;

    /// Smallest width of the page left beside a side sheet.
    pub const SHEET_MIN_MARGIN: f32 = product::SHEET_MIN_MARGIN as f32;

    /// Default largest width of a popover.
    pub const POPOVER_MAX_WIDTH: f32 = product::POPOVER_MAX_WIDTH as f32;

    /// Default largest width of a hover card.
    pub const HOVER_CARD_MAX_WIDTH: f32 = product::HOVER_CARD_MAX_WIDTH as f32;

    /// Largest width of the card of a guided tour.
    pub const TOUR_CARD_MAX_WIDTH: f32 = product::TOUR_CARD_MAX_WIDTH as f32;

    /// Default largest width of a toast.
    pub const TOAST_MAX_WIDTH: f32 = product::TOAST_MAX_WIDTH as f32;

    /// Largest width of the command palette.
    pub const COMMAND_PALETTE_MAX_WIDTH: f32 = product::COMMAND_PALETTE_MAX_WIDTH as f32;

    /// Largest width of the shortcuts help dialog.
    pub const SHORTCUTS_HELP_MAX_WIDTH: f32 = product::SHORTCUTS_HELP_MAX_WIDTH as f32;

    /// Largest width of the content of a status page.
    pub const STATUS_PAGE_MAX_WIDTH: f32 = product::STATUS_PAGE_MAX_WIDTH as f32;
}

/// Opacities, from 0 (transparent) to 1 (opaque): disabled controls, state layers and scrims.
pub mod opacity {
    use oito2_ui::tokens::opacity as product;

    /// A whole widget that is disabled, faded as one piece.
    pub const DISABLED: f32 = product::DISABLED as f32;

    /// Text and icons of a disabled control, applied to the content color.
    pub const DISABLED_CONTENT: f32 = product::DISABLED_CONTENT as f32;

    /// State layer of a control under the pointer.
    pub const HOVER: f32 = product::HOVER as f32;

    /// State layer of a control that has the keyboard focus.
    pub const FOCUS: f32 = product::FOCUS as f32;

    /// State layer of a control being pressed.
    pub const PRESSED: f32 = product::PRESSED as f32;

    /// State layer of a selected item.
    pub const SELECTED: f32 = product::SELECTED as f32;

    /// Black layer that dims the content behind a modal, a tour step or outside a crop area.
    pub const SCRIM: f32 = product::SCRIM as f32;

    /// Title bar content of a window that is not focused.
    pub const INACTIVE_WINDOW: f32 = product::INACTIVE_WINDOW as f32;
}

/// Animation durations and delays. The easing curve is
/// [`animation::STANDARD`](crate::animation::STANDARD).
pub mod motion {
    use std::time::Duration;

    use oito2_ui::tokens::motion as product;

    /// Small state changes, such as hover and press.
    pub const DURATION_FAST: Duration = product::DURATION_FAST;

    /// Default transitions.
    pub const DURATION_NORMAL: Duration = product::DURATION_NORMAL;

    /// Larger movements, such as panels and sheets.
    pub const DURATION_SLOW: Duration = product::DURATION_SLOW;

    /// Emphasized transitions.
    pub const DURATION_EMPHASIS: Duration = product::DURATION_EMPHASIS;

    /// Time the pointer rests on a control before its tooltip appears.
    pub const DELAY_TOOLTIP: Duration = product::DELAY_TOOLTIP;

    /// Time the pointer rests on an element before its hover card opens.
    pub const DELAY_HOVER_CARD_OPEN: Duration = product::DELAY_HOVER_CARD_OPEN;

    /// Time a hover card stays open after the pointer leaves it and its element.
    pub const DELAY_HOVER_CARD_CLOSE: Duration = product::DELAY_HOVER_CARD_CLOSE;

    /// Time a toast stays on screen before it closes by itself.
    pub const DELAY_TOAST: Duration = product::DELAY_TOAST;

    /// Time a copy button shows that the text was copied.
    pub const DELAY_COPIED: Duration = product::DELAY_COPIED;

    /// Pause after which the next key typed in a list or a tree starts a new search.
    pub const DELAY_TYPE_AHEAD: Duration = product::DELAY_TYPE_AHEAD;

    /// Time a finger rests on an element before it counts as a long press.
    pub const DELAY_LONG_PRESS: Duration = product::DELAY_LONG_PRESS;
}

/// Typography: font families, text sizes and the type scale.
pub mod typography {
    use iced::font::Weight;
    use oito2_ui::tokens::typography as product;

    /// The font families tried, in order, for glyphs the embedded font
    /// lacks.
    pub const FONT_FAMILY_FALLBACK: &[&str] = product::FONT_FAMILY_FALLBACK;

    /// Page title; the size of the titleLarge style.
    pub const FONT_SIZE_PAGE_TITLE: f32 = product::FONT_SIZE_PAGE_TITLE as f32;

    /// Section title; the size of the titleMedium style.
    pub const FONT_SIZE_SECTION_TITLE: f32 = product::FONT_SIZE_SECTION_TITLE as f32;

    /// Large body text; the size of the bodyLarge style.
    pub const FONT_SIZE_BODY_LARGE: f32 = product::FONT_SIZE_BODY_LARGE as f32;

    /// Body text; the size of the bodyMedium style.
    pub const FONT_SIZE_BODY_MEDIUM: f32 = product::FONT_SIZE_BODY_MEDIUM as f32;

    /// Small body text; the size of the bodySmall style.
    pub const FONT_SIZE_BODY_SMALL: f32 = product::FONT_SIZE_BODY_SMALL as f32;

    /// Caption; the size of the labelSmall style.
    pub const FONT_SIZE_CAPTION: f32 = product::FONT_SIZE_CAPTION as f32;

    /// Monospace text, such as code.
    pub const FONT_SIZE_MONO: f32 = product::FONT_SIZE_MONO as f32;

    /// Line height of code blocks and code editors, in pixels.
    pub const CODE_LINE_HEIGHT: f32 = product::CODE_LINE_HEIGHT as f32;

    /// Weight of headlines, titles and large labels.
    pub const FONT_WEIGHT_EMPHASIS: Weight = weight(product::FONT_WEIGHT_EMPHASIS);

    /// One style of the type scale.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct TextStyle {
        /// Font size at the normal text scale, in logical pixels.
        pub size: f32,
        /// Line height at the normal text scale, in logical pixels.
        pub line_height: f32,
        /// Font weight.
        pub weight: Weight,
        /// Extra space between letters, in logical pixels.
        pub letter_spacing: f32,
    }

    impl TextStyle {
        /// Font size at the text scale of the current thread.
        pub fn scaled_size(self) -> f32 {
            self.size * crate::appearance::text_scale()
        }

        /// Line height at the text scale of the current thread.
        pub fn scaled_line_height(self) -> f32 {
            self.line_height * crate::appearance::text_scale()
        }
    }

    /// The named weight closest to `value`, from 1 to 1000.
    const fn weight(value: u16) -> Weight {
        match value {
            0..=149 => Weight::Thin,
            150..=249 => Weight::ExtraLight,
            250..=349 => Weight::Light,
            350..=449 => Weight::Normal,
            450..=549 => Weight::Medium,
            550..=649 => Weight::Semibold,
            650..=749 => Weight::Bold,
            750..=849 => Weight::ExtraBold,
            _ => Weight::Black,
        }
    }

    const fn style(style: oito2_ui::TextStyle) -> TextStyle {
        TextStyle {
            size: style.font_size as f32,
            line_height: (style.font_size * style.line_height) as f32,
            weight: weight(style.font_weight),
            letter_spacing: style.letter_spacing as f32,
        }
    }

    /// The largest display text.
    pub const DISPLAY_LARGE: TextStyle = style(product::SCALE_DISPLAY_LARGE);

    /// Medium display text.
    pub const DISPLAY_MEDIUM: TextStyle = style(product::SCALE_DISPLAY_MEDIUM);

    /// Small display text.
    pub const DISPLAY_SMALL: TextStyle = style(product::SCALE_DISPLAY_SMALL);

    /// The largest headline.
    pub const HEADLINE_LARGE: TextStyle = style(product::SCALE_HEADLINE_LARGE);

    /// Medium headline.
    pub const HEADLINE_MEDIUM: TextStyle = style(product::SCALE_HEADLINE_MEDIUM);

    /// Small headline.
    pub const HEADLINE_SMALL: TextStyle = style(product::SCALE_HEADLINE_SMALL);

    /// Page title.
    pub const TITLE_LARGE: TextStyle = style(product::SCALE_TITLE_LARGE);

    /// Section title.
    pub const TITLE_MEDIUM: TextStyle = style(product::SCALE_TITLE_MEDIUM);

    /// Small title.
    pub const TITLE_SMALL: TextStyle = style(product::SCALE_TITLE_SMALL);

    /// Large body text, for reading-focused content.
    pub const BODY_LARGE: TextStyle = style(product::SCALE_BODY_LARGE);

    /// Body text, the default for the interface.
    pub const BODY_MEDIUM: TextStyle = style(product::SCALE_BODY_MEDIUM);

    /// Small body text, such as secondary lines.
    pub const BODY_SMALL: TextStyle = style(product::SCALE_BODY_SMALL);

    /// Labels of buttons and fields.
    pub const LABEL_LARGE: TextStyle = style(product::SCALE_LABEL_LARGE);

    /// Medium labels.
    pub const LABEL_MEDIUM: TextStyle = style(product::SCALE_LABEL_MEDIUM);

    /// Caption, the smallest text.
    pub const LABEL_SMALL: TextStyle = style(product::SCALE_LABEL_SMALL);

    /// Every style of the scale with its name, from display large to label
    /// small.
    pub const SCALE: [(&str, TextStyle); 15] = [
        ("displayLarge", DISPLAY_LARGE),
        ("displayMedium", DISPLAY_MEDIUM),
        ("displaySmall", DISPLAY_SMALL),
        ("headlineLarge", HEADLINE_LARGE),
        ("headlineMedium", HEADLINE_MEDIUM),
        ("headlineSmall", HEADLINE_SMALL),
        ("titleLarge", TITLE_LARGE),
        ("titleMedium", TITLE_MEDIUM),
        ("titleSmall", TITLE_SMALL),
        ("bodyLarge", BODY_LARGE),
        ("bodyMedium", BODY_MEDIUM),
        ("bodySmall", BODY_SMALL),
        ("labelLarge", LABEL_LARGE),
        ("labelMedium", LABEL_MEDIUM),
        ("labelSmall", LABEL_SMALL),
    ];
}

/// The accent colors a theme can use as its primary color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Accent {
    /// Blue, the default accent.
    #[default]
    Blue,
    /// Cyan.
    Cyan,
    /// Green.
    Green,
    /// Orange.
    Orange,
    /// Purple.
    Purple,
    /// Pink.
    Pink,
}

impl Accent {
    /// Every accent, in the order of the design tokens.
    pub const ALL: [Accent; 6] = [
        Accent::Blue,
        Accent::Cyan,
        Accent::Green,
        Accent::Orange,
        Accent::Purple,
        Accent::Pink,
    ];

    /// The raw accent color, before any contrast adjustment.
    pub const fn color(self) -> Color {
        convert(match self {
            Accent::Blue => color::ACCENT_BLUE,
            Accent::Cyan => color::ACCENT_CYAN,
            Accent::Green => color::ACCENT_GREEN,
            Accent::Orange => color::ACCENT_ORANGE,
            Accent::Purple => color::ACCENT_PURPLE,
            Accent::Pink => color::ACCENT_PINK,
        })
    }

    /// The lowercase name used by the design tokens.
    pub const fn name(self) -> &'static str {
        match self {
            Accent::Blue => "blue",
            Accent::Cyan => "cyan",
            Accent::Green => "green",
            Accent::Orange => "orange",
            Accent::Purple => "purple",
            Accent::Pink => "pink",
        }
    }
}

/// The neutral surfaces and foregrounds of one brightness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Neutrals {
    /// Surface of cards and content.
    pub surface: Color,
    /// Lowest surface container.
    pub surface_container_lowest: Color,
    /// Low surface container; also the window background.
    pub surface_container_low: Color,
    /// Surface container: sidebars and popovers.
    pub surface_container: Color,
    /// High surface container: text inputs.
    pub surface_container_high: Color,
    /// Highest surface container: main bars.
    pub surface_container_highest: Color,
    /// Background of the window title bar.
    pub title_bar: Color,
    /// Text and icons on surfaces.
    pub on_surface: Color,
    /// Secondary text and icons on surfaces.
    pub on_surface_variant: Color,
    /// Borders of controls.
    pub outline: Color,
    /// Dividers and decorative borders.
    pub outline_variant: Color,
}

impl Neutrals {
    /// The light neutrals.
    pub const LIGHT: Neutrals = Neutrals {
        surface: convert(color::NEUTRAL_LIGHT_SURFACE),
        surface_container_lowest: convert(color::NEUTRAL_LIGHT_SURFACE_CONTAINER_LOWEST),
        surface_container_low: convert(color::NEUTRAL_LIGHT_SURFACE_CONTAINER_LOW),
        surface_container: convert(color::NEUTRAL_LIGHT_SURFACE_CONTAINER),
        surface_container_high: convert(color::NEUTRAL_LIGHT_SURFACE_CONTAINER_HIGH),
        surface_container_highest: convert(color::NEUTRAL_LIGHT_SURFACE_CONTAINER_HIGHEST),
        title_bar: convert(color::NEUTRAL_LIGHT_TITLE_BAR),
        on_surface: convert(color::NEUTRAL_LIGHT_ON_SURFACE),
        on_surface_variant: convert(color::NEUTRAL_LIGHT_ON_SURFACE_VARIANT),
        outline: convert(color::NEUTRAL_LIGHT_OUTLINE),
        outline_variant: convert(color::NEUTRAL_LIGHT_OUTLINE_VARIANT),
    };

    /// The dark neutrals.
    pub const DARK: Neutrals = Neutrals {
        surface: convert(color::NEUTRAL_DARK_SURFACE),
        surface_container_lowest: convert(color::NEUTRAL_DARK_SURFACE_CONTAINER_LOWEST),
        surface_container_low: convert(color::NEUTRAL_DARK_SURFACE_CONTAINER_LOW),
        surface_container: convert(color::NEUTRAL_DARK_SURFACE_CONTAINER),
        surface_container_high: convert(color::NEUTRAL_DARK_SURFACE_CONTAINER_HIGH),
        surface_container_highest: convert(color::NEUTRAL_DARK_SURFACE_CONTAINER_HIGHEST),
        title_bar: convert(color::NEUTRAL_DARK_TITLE_BAR),
        on_surface: convert(color::NEUTRAL_DARK_ON_SURFACE),
        on_surface_variant: convert(color::NEUTRAL_DARK_ON_SURFACE_VARIANT),
        outline: convert(color::NEUTRAL_DARK_OUTLINE),
        outline_variant: convert(color::NEUTRAL_DARK_OUTLINE_VARIANT),
    };
}

/// The status colors of one brightness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Status {
    /// Success.
    pub success: Color,
    /// Warning.
    pub warning: Color,
    /// Error.
    pub error: Color,
    /// Information.
    pub info: Color,
    /// Links.
    pub link: Color,
}

impl Status {
    /// The light status colors.
    pub const LIGHT: Status = Status {
        success: convert(color::STATUS_LIGHT_SUCCESS),
        warning: convert(color::STATUS_LIGHT_WARNING),
        error: convert(color::STATUS_LIGHT_ERROR),
        info: convert(color::STATUS_LIGHT_INFO),
        link: convert(color::STATUS_LIGHT_LINK),
    };

    /// The dark status colors.
    pub const DARK: Status = Status {
        success: convert(color::STATUS_DARK_SUCCESS),
        warning: convert(color::STATUS_DARK_WARNING),
        error: convert(color::STATUS_DARK_ERROR),
        info: convert(color::STATUS_DARK_INFO),
        link: convert(color::STATUS_DARK_LINK),
    };
}
