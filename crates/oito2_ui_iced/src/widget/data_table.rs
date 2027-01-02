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

use crate::collections::{SortDescriptor, SortDirection, reordered_index};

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

/// The ids of `columns` in the order the user chose: `order` first, without
/// the ids that match no column or repeat, then the columns it leaves out.
/// With `first_fixed`, the first of `columns` stays first.
fn arranged<'a>(columns: &[&'a str], order: &[&str], first_fixed: bool) -> Vec<&'a str> {
    let mut arranged: Vec<&str> = Vec::with_capacity(columns.len());
    let fixed = columns.first().copied().filter(|_| first_fixed);
    let chosen = order
        .iter()
        .filter_map(|id| columns.iter().copied().find(|column| column == id));

    for column in fixed
        .into_iter()
        .chain(chosen)
        .chain(columns.iter().copied())
    {
        if !arranged.contains(&column) {
            arranged.push(column);
        }
    }

    arranged
}

/// The ids of the columns a table shows, in order.
///
/// `columns` are the ids as the app declares them, `order` the order the user
/// chose, empty for the declared one, and `hidden` the columns left out.
/// `order` and `hidden` may hold ids that match no column. With
/// `first_fixed`, the first declared column always shows first. At least one
/// column shows.
#[must_use]
pub fn visible_columns<'a>(
    columns: &[&'a str],
    order: &[&str],
    hidden: &[&str],
    first_fixed: bool,
) -> Vec<&'a str> {
    let arranged = arranged(columns, order, first_fixed);
    let shown: Vec<&str> = arranged
        .iter()
        .enumerate()
        .filter(|(index, id)| (first_fixed && *index == 0) || !hidden.contains(id))
        .map(|(_, id)| *id)
        .collect();

    if shown.is_empty() {
        arranged.into_iter().take(1).collect()
    } else {
        shown
    }
}

/// How many of `shown` columns stay in place for `pinned` requested: at least
/// one column scrolls.
#[must_use]
pub fn pinned_columns(shown: usize, pinned: usize) -> usize {
    pinned.min(shown.saturating_sub(1))
}

/// The first and the last gap the column at `index` can move to, among
/// `shown` columns with the first `pinned` in place; `None` when it does not
/// move. A gap is the number of columns before it.
#[must_use]
pub fn column_gaps(
    index: usize,
    shown: usize,
    pinned: usize,
    first_fixed: bool,
) -> Option<(usize, usize)> {
    let pinned = pinned_columns(shown, pinned);
    let fixed = usize::from(first_fixed);

    if index >= shown || index < fixed {
        None
    } else if index < pinned {
        Some((fixed, pinned))
    } else {
        Some((pinned.max(fixed), shown))
    }
}

/// The ids of all the columns, hidden ones included, after the user moves
/// `column` to `gap` among the columns shown; `None` when it does not move.
///
/// `columns`, `order`, `hidden` and `first_fixed` are the ones of
/// [`visible_columns`], and the first `pinned` columns shown stay in place:
/// they move only among themselves.
#[must_use]
pub fn move_column<'a>(
    columns: &[&'a str],
    order: &[&str],
    hidden: &[&str],
    pinned: usize,
    first_fixed: bool,
    column: &str,
    gap: usize,
) -> Option<Vec<&'a str>> {
    let shown = visible_columns(columns, order, hidden, first_fixed);
    let index = shown.iter().position(|id| *id == column)?;
    let (first, last) = column_gaps(index, shown.len(), pinned, first_fixed)?;

    if gap < first || gap > last {
        return None;
    }

    reordered_index(index, gap)?;

    let moved = shown[index];
    let mut moved_order = arranged(columns, order, first_fixed);
    moved_order.retain(|id| *id != moved);

    let position = match shown.get(gap) {
        Some(next) => moved_order.iter().position(|id| id == next)?,
        None => moved_order.iter().position(|id| Some(id) == shown.last())? + 1,
    };
    moved_order.insert(position, moved);

    Some(moved_order)
}
