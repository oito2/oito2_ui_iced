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

//! Data tables: the sort a column header starts and the widths of the
//! columns.

use std::collections::HashMap;

use crate::collections::{SortDescriptor, SortDirection};

/// The sort of a table after its header `activated` is pressed, from its
/// `current` sort: ascending, then descending, then none. Another column
/// always starts ascending.
#[must_use]
pub fn next_sort(current: Option<&SortDescriptor>, activated: &str) -> Option<SortDescriptor> {
    match current {
        Some(sort) if sort.column == activated => match sort.direction {
            SortDirection::Ascending => {
                Some(SortDescriptor::new(activated).with_direction(SortDirection::Descending))
            }
            SortDirection::Descending => None,
        },
        _ => Some(SortDescriptor::new(activated)),
    }
}

/// The width of a table column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColumnWidth {
    /// A fixed width.
    Fixed(f32),
    /// Shares of the space that the fixed columns leave.
    Flex {
        /// How many shares the column takes; above zero.
        flex: f32,
        /// The least width of the column.
        min: f32,
    },
}

impl Default for ColumnWidth {
    fn default() -> Self {
        Self::Flex {
            flex: 1.0,
            min: 0.0,
        }
    }
}

/// The widths of `columns`, each with its id, in `available` space.
/// `overrides` holds the widths the user gave to columns, by id.
///
/// Fixed and overridden columns never shrink, and flexible ones never go
/// below their minimum, so the widths may add up to more than `available`.
#[must_use]
pub fn column_widths(
    columns: &[(&str, ColumnWidth)],
    available: f32,
    overrides: &HashMap<String, f32>,
) -> Vec<f32> {
    let mut fixed_total = 0.0;
    let mut flex_total = 0.0;

    for (id, width) in columns {
        match (overrides.get(*id), width) {
            (Some(width), _) | (None, ColumnWidth::Fixed(width)) => fixed_total += width,
            (None, ColumnWidth::Flex { flex, .. }) => flex_total += flex,
        }
    }

    let free = (available - fixed_total).max(0.0);

    columns
        .iter()
        .map(|(id, width)| match (overrides.get(*id), width) {
            (Some(width), _) | (None, ColumnWidth::Fixed(width)) => *width,
            (None, ColumnWidth::Flex { flex, min }) => (free * flex / flex_total).max(*min),
        })
        .collect()
}
