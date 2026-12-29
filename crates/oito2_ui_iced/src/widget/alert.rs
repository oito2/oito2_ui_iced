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

//! Alerts: which ones of a stack show, by urgency.

use std::cmp::Reverse;

use super::info::InfoType;

/// How many alerts of a stack show while it is collapsed, by default.
pub const DEFAULT_MAX_VISIBLE: usize = 3;

/// The alerts of a stack that show. See [`arrange`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AlertArrangement {
    /// The positions of the alerts that show, from top to bottom.
    pub visible: Vec<usize>,
    /// How many alerts the button below the stack reveals, or hides again
    /// while the stack is expanded; without any, there is no button.
    pub hidden: usize,
}

/// Arranges the alerts of a stack, given their `types` in the order they
/// were added.
///
/// The most severe alerts come first, and those of equal severity in the
/// order they were added. At most `max_visible` show, or every one when
/// `expanded`. The alerts at the positions `leaving` are shrinking out: they
/// still show among the others, without taking a place.
#[must_use]
pub fn arrange(
    types: &[InfoType],
    max_visible: usize,
    expanded: bool,
    leaving: &[usize],
) -> AlertArrangement {
    let mut order: Vec<usize> = (0..types.len()).collect();
    order.sort_by_key(|index| Reverse(types[*index].severity()));

    let mut visible = Vec::new();
    let mut count = 0;

    for index in order {
        if expanded || count < max_visible {
            visible.push(index);
        }
        if !leaving.contains(&index) {
            count += 1;
        }
    }

    AlertArrangement {
        visible,
        hidden: count.saturating_sub(max_visible),
    }
}
