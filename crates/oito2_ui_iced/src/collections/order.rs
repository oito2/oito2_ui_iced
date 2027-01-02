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

//! The order of the items of a list: grouped, moved by pages and moved by
//! the user.

/// The indexes of items in the order a list shows them, from the `groups`
/// they belong to: the items of a group together, the groups by their first
/// item. `None` is one more group.
#[must_use]
pub fn group_order<G: PartialEq>(groups: &[G]) -> Vec<usize> {
    let mut found: Vec<(&G, Vec<usize>)> = Vec::new();

    for (index, group) in groups.iter().enumerate() {
        match found.iter_mut().find(|(known, _)| *known == group) {
            Some((_, indexes)) => indexes.push(index),
            None => found.push((group, vec![index])),
        }
    }

    found.into_iter().flat_map(|(_, indexes)| indexes).collect()
}

/// How many rows Page Up and Page Down move in a view `viewport` pixels tall
/// with rows of `row_height` pixels: the rows it shows less one, at least
/// one.
#[must_use]
pub fn page_rows(viewport: f32, row_height: f32) -> usize {
    // The conversion saturates: a view without height gives zero.
    ((viewport / row_height).floor() as usize)
        .saturating_sub(1)
        .max(1)
}

/// The row that becomes active when a page key moves `rows` rows from
/// `active`, toward the last of `count` rows when `forward`. Only the rows
/// that `is_enabled` accepts count.
///
/// The move stops at the last enabled row of its direction. Without an active
/// row it goes to the first enabled one. `None` when no row is enabled.
#[must_use]
pub fn page_move(
    active: Option<usize>,
    rows: usize,
    count: usize,
    forward: bool,
    is_enabled: impl Fn(usize) -> bool,
) -> Option<usize> {
    let first = || (0..count).find(|row| is_enabled(*row));
    let Some(active) = active else {
        return first();
    };
    let enabled = |row: &usize| is_enabled(*row);
    let target = if forward {
        (active.saturating_add(1)..count)
            .filter(enabled)
            .take(rows)
            .last()
    } else {
        (0..active.min(count))
            .rev()
            .filter(enabled)
            .take(rows)
            .last()
    };

    target.or_else(|| first().map(|_| active))
}

/// The index of the item at `from` after it is dropped in `gap`, the number
/// of items before the drop, counted with the item still in its place.
/// `None` in both gaps beside the item, which leave it where it is.
#[must_use]
pub fn reordered_index(from: usize, gap: usize) -> Option<usize> {
    if gap == from || gap == from + 1 {
        None
    } else if gap > from {
        Some(gap - 1)
    } else {
        Some(gap)
    }
}
