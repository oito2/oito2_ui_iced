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

//! The marker behind the selected item of a group, which slides when the
//! selection moves.

use std::time::{Duration, Instant};

use iced::{Point, Rectangle};

use crate::animation::{Clock, standard};
use crate::appearance;

/// The marker of a group of items.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SlidingMarker {
    index: usize,
    /// The rectangle the marker slides from, relative to the group; `None`
    /// at rest.
    from: Option<Rectangle>,
    clock: Clock,
}

impl SlidingMarker {
    /// Moves `marker` to the item at `target` when it is behind another:
    /// sliding when `slide`, or at once, as the first marker shows. `origin`
    /// is the position of the group and `bounds_of` gives the bounds of the
    /// marker behind an item. Returns whether it starts to slide.
    pub(crate) fn sync(
        marker: &mut Option<Self>,
        target: Option<usize>,
        slide: bool,
        origin: Point,
        bounds_of: impl Fn(usize) -> Option<Rectangle>,
    ) -> bool {
        let Some(index) = target else {
            *marker = None;
            return false;
        };

        if marker.is_some_and(|marker| marker.index == index) {
            return false;
        }

        let previous = marker.filter(|_| slide);
        let from = previous.and_then(|previous| {
            let bounds = previous.bounds(origin, bounds_of(previous.index)?);

            Some(Rectangle {
                x: bounds.x - origin.x,
                y: bounds.y - origin.y,
                ..bounds
            })
        });

        *marker = Some(Self {
            index,
            from,
            clock: Clock::default(),
        });

        previous.is_some()
    }

    /// Moves the slide to the frame at `now`, and returns whether it goes
    /// on.
    pub(crate) fn advance(&mut self, now: Instant, duration: Duration) -> bool {
        if self.from.is_none() {
            return false;
        }

        let running = self.clock.advance(now, duration) && !appearance::reduce_motion();

        if !running {
            self.from = None;
        }

        running
    }

    /// Whether the marker is behind the item at `index`, or on the way to
    /// it.
    pub(crate) fn is_at(&self, index: usize) -> bool {
        self.index == index
    }

    /// The bounds of the marker in a group at `origin`, given its bounds at
    /// rest, `target`.
    pub(crate) fn bounds(&self, origin: Point, target: Rectangle) -> Rectangle {
        let Some(from) = self.from else {
            return target;
        };

        let t = standard(self.clock.progress());
        let lerp = |a: f32, b: f32| a + (b - a) * t;

        Rectangle {
            x: lerp(origin.x + from.x, target.x),
            y: lerp(origin.y + from.y, target.y),
            width: lerp(from.width, target.width),
            height: lerp(from.height, target.height),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DURATION: Duration = Duration::from_millis(100);

    /// Items 10 pixels wide in a row that starts at 5.
    fn item(index: usize) -> Option<Rectangle> {
        (index < 3).then_some(Rectangle {
            x: 5.0 + 10.0 * index as f32,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        })
    }

    #[test]
    fn slides_between_items_after_showing_at_once() {
        let origin = Point::new(5.0, 0.0);
        let start = Instant::now();
        let mut marker = None;
        let at = |marker: &Option<SlidingMarker>, index: usize| {
            marker
                .zip(item(index))
                .map(|(marker, item)| marker.bounds(origin, item).x)
        };

        assert!(!SlidingMarker::sync(
            &mut marker,
            Some(0),
            true,
            origin,
            item
        ));
        assert_eq!(at(&marker, 0), Some(5.0));

        assert!(SlidingMarker::sync(
            &mut marker,
            Some(2),
            true,
            origin,
            item
        ));
        assert_eq!(at(&marker, 2), Some(5.0));

        let mut advance = |time| marker.as_mut().is_some_and(|m| m.advance(time, DURATION));
        assert!(advance(start));
        assert!(advance(start + DURATION / 2));
        assert!(at(&marker, 2).is_some_and(|x| x > 5.0 && x < 25.0));

        let mut advance = |time| marker.as_mut().is_some_and(|m| m.advance(time, DURATION));
        assert!(!advance(start + DURATION));
        assert_eq!(at(&marker, 2), Some(25.0));

        assert!(!SlidingMarker::sync(
            &mut marker,
            Some(1),
            false,
            origin,
            item
        ));
        assert_eq!(at(&marker, 1), Some(15.0));
        SlidingMarker::sync(&mut marker, None, true, origin, item);
        assert!(marker.is_none());
    }
}
