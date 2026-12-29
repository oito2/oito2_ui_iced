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

//! Breadcrumbs: which segments of a path show and which collapse into the
//! menu of the "…" button.

use std::ops::Range;

/// The width of the chevron between two items.
pub const SEPARATOR_WIDTH: f32 = 20.0;

/// The width of the "…" button and of the edit button for a pointer.
pub const BUTTON_WIDTH: f32 = 28.0;

/// The gap between the segments and the edit button.
pub const EDIT_GAP: f32 = 4.0;

/// The space around the segments of a breadcrumb. See [`collapse`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreadcrumbMetrics {
    /// The width of the "…" button.
    pub button_width: f32,
    /// The least width of every segment but the last.
    pub min_segment_width: f32,
    /// The width kept free at the end for the edit button and its gap.
    pub edit_width: f32,
}

impl Default for BreadcrumbMetrics {
    fn default() -> Self {
        Self {
            button_width: BUTTON_WIDTH,
            min_segment_width: 0.0,
            edit_width: 0.0,
        }
    }
}

/// How a breadcrumb fits its space. See [`collapse`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BreadcrumbCollapse {
    /// The segments in the menu of the "…" button, which stands in the
    /// place of the first of them; empty without the button.
    pub collapsed: Range<usize>,
    /// Whether the last segment is cut with an ellipsis.
    pub last_truncated: bool,
}

/// Fits segments of the given `widths`, from the root to the current
/// location, in `max_width`.
///
/// The segments after the first collapse, as few as needed for the last
/// ones to fit. When not even the first and the last fit, every segment but
/// the last collapses.
#[must_use]
pub fn collapse(widths: &[f32], max_width: f32, metrics: BreadcrumbMetrics) -> BreadcrumbCollapse {
    let count = widths.len();
    let available = max_width - metrics.edit_width;
    let row_width = |collapsed: &Range<usize>| {
        let mut width = 0.0;
        let mut items = 0u16;

        for (index, segment) in widths.iter().enumerate() {
            if !collapsed.contains(&index) {
                let last = index + 1 == count;
                width += if last {
                    *segment
                } else {
                    segment.max(metrics.min_segment_width)
                };
                items = items.saturating_add(1);
            }
        }
        if !collapsed.is_empty() {
            width += metrics.button_width;
            items = items.saturating_add(1);
        }

        width + f32::from(items.saturating_sub(1)) * SEPARATOR_WIDTH
    };
    let fits = |collapsed: &Range<usize>| row_width(collapsed) <= available;

    let collapsed = if count < 2 || fits(&(0..0)) {
        0..0
    } else {
        (2..count)
            .map(|end| 1..end)
            .find(fits)
            .unwrap_or(0..count - 1)
    };

    BreadcrumbCollapse {
        last_truncated: count > 0 && !fits(&collapsed),
        collapsed,
    }
}
