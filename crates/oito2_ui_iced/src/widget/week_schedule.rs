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

//! Week schedules: the order of the days and the place of a slot in the
//! list of values.
//!
//! A schedule is a flat list with the slots of Monday, then those of
//! Tuesday, up to Sunday, whatever the first day of the week of the locale.

/// How many slots a day has, by default: one for each hour.
pub const DEFAULT_SLOTS_PER_DAY: usize = 24;

/// The position in a schedule of the slot `slot` of `day`, from 0 (Monday)
/// to 6 (Sunday).
#[must_use]
pub const fn index_of(day: usize, slot: usize, slots_per_day: usize) -> usize {
    day * slots_per_day + slot
}

/// The day, from 0 (Monday) to 6 (Sunday), on the row `row` of a week that
/// starts on `first_day_of_week`, from 0 (Sunday) to 6 (Saturday).
#[must_use]
pub const fn day_of_row(row: usize, first_day_of_week: u32) -> usize {
    (first_day_of_week as usize + row + 6) % 7
}
