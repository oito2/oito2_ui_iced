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

//! The form a component takes for its room: the components that have two
//! forms, and the width and the input that pick one.

use crate::tokens::layout;

/// A component with two forms: one for little room and another otherwise.
///
/// Limits are in logical pixels and do not grow with the text scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AdaptiveComponent {
    /// The text menus of an app, or one menu button; by the window width.
    MenuBar,
    /// Everything in the header bar, or its end items in a bar at the bottom;
    /// by the window width.
    HeaderBar,
    /// The sidebar beside the content, or in a drawer over it; by the window
    /// width.
    Sidebar,
    /// The shortcuts in two columns, or in one; by the component width.
    ShortcutsHelp,
    /// The page buttons, or a page counter; by the component width.
    Pagination,
    /// Labels beside their values, or above them; by the component width.
    PropertyList,
    /// The look-alike of a search field, or an icon button; by the room left
    /// for it.
    CommandSearch,
    /// The avatar with the name, or the avatar alone; by the component width.
    AccountSwitcher,
}

impl AdaptiveComponent {
    /// The width below which the component has little room.
    #[must_use]
    pub const fn limit(self) -> f32 {
        match self {
            Self::MenuBar | Self::HeaderBar | Self::ShortcutsHelp => layout::COMPACT_BREAKPOINT,
            Self::Sidebar => layout::DRAWER_BREAKPOINT,
            Self::Pagination => layout::PAGINATION_COMPACT_WIDTH,
            Self::PropertyList => layout::PROPERTY_LIST_STACKED_WIDTH,
            Self::CommandSearch => layout::COMMAND_SEARCH_MIN_WIDTH,
            Self::AccountSwitcher => layout::ACCOUNT_SWITCHER_COMPACT_WIDTH,
        }
    }

    /// Whether the component takes the form for little room in `width`
    /// pixels, with `touch` as the primary input or not.
    #[must_use]
    pub fn has_little_room(self, width: f32, touch: bool) -> bool {
        let narrow = width < self.limit();

        match self {
            Self::MenuBar | Self::Sidebar | Self::CommandSearch => touch || narrow,
            Self::HeaderBar => touch && narrow,
            Self::ShortcutsHelp | Self::Pagination | Self::PropertyList | Self::AccountSwitcher => {
                narrow
            }
        }
    }
}
