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

//! Motion: the standard easing curve and the curves of the animated icons,
//! for [`iced::animation::Animation`]. The durations are in
//! [`tokens::motion`](crate::tokens::motion).

use std::time::{Duration, Instant};

use oito2_ui::tokens::motion;

pub use iced::animation::{Animation, Easing};

/// The standard easing curve of the design tokens.
pub const STANDARD: Easing = Easing::Custom(standard);

/// Returns `duration`, or zero when the
/// [`appearance`](crate::appearance) of the current thread asks for reduced
/// motion, so the animation jumps to its end.
pub fn motion_duration(duration: Duration) -> Duration {
    if crate::appearance::reduce_motion() {
        Duration::ZERO
    } else {
        duration
    }
}

/// The standard curve at progress `t` (0 to 1).
pub fn standard(t: f32) -> f32 {
    let curve = motion::EASING_STANDARD;

    cubic(
        curve.x1 as f32,
        curve.y1 as f32,
        curve.x2 as f32,
        curve.y2 as f32,
        t,
    )
}

/// The Material ease-out curve: control points (0.25, 0.1) and (0.25, 1).
pub fn ease_out(t: f32) -> f32 {
    cubic(0.25, 0.1, 0.25, 1.0, t)
}

/// The ease-in-out curve: control points (0.42, 0) and (0.58, 1).
pub(crate) fn ease_in_out(t: f32) -> f32 {
    cubic(0.42, 0.0, 0.58, 1.0, t)
}

/// The clock of one transition, started by its first frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Clock {
    started: Option<Instant>,
    progress: f32,
}

impl Clock {
    /// Moves the clock to the frame at `now` of a transition that takes
    /// `duration`, and returns whether the transition goes on.
    pub(crate) fn advance(&mut self, now: Instant, duration: Duration) -> bool {
        let started = *self.started.get_or_insert(now);

        self.progress = if duration.is_zero() {
            1.0
        } else {
            (now.saturating_duration_since(started).as_secs_f32() / duration.as_secs_f32()).min(1.0)
        };

        self.progress < 1.0
    }

    /// The linear progress of the transition at the last frame, from 0 to 1.
    pub(crate) fn progress(&self) -> f32 {
        self.progress
    }

    /// Whether the first frame of the transition is still to come.
    pub(crate) fn is_waiting(&self) -> bool {
        self.started.is_none()
    }
}

/// The ease-out-back curve: control points (0.175, 0.885) and
/// (0.32, 1.275); it overshoots 1 before it settles.
pub fn ease_out_back(t: f32) -> f32 {
    cubic(0.175, 0.885, 0.32, 1.275, t)
}

/// A unit cubic Bézier from (0, 0) to (1, 1) with control points (a, b) and
/// (c, d), evaluated at x = `t` by bisection with an error below 0.001.
fn cubic(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    fn evaluate(p1: f32, p2: f32, m: f32) -> f32 {
        3.0 * p1 * (1.0 - m) * (1.0 - m) * m + 3.0 * p2 * (1.0 - m) * m * m + m * m * m
    }

    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }

    let (mut start, mut end) = (0.0_f32, 1.0_f32);

    for _ in 0..64 {
        let midpoint = (start + end) / 2.0;
        let estimate = evaluate(a, c, midpoint);

        if (t - estimate).abs() < 0.001 {
            return evaluate(b, d, midpoint);
        }

        if estimate < t {
            start = midpoint;
        } else {
            end = midpoint;
        }
    }

    evaluate(b, d, (start + end) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_starts_at_its_first_frame() {
        let duration = Duration::from_millis(200);
        let first = Instant::now();
        let mut clock = Clock::default();
        assert!(clock.is_waiting());

        assert!(clock.advance(first, duration));
        assert_eq!(clock.progress(), 0.0);
        assert!(!clock.is_waiting());

        assert!(clock.advance(first + duration / 2, duration));
        assert!((clock.progress() - 0.5).abs() < 1e-6);

        assert!(!clock.advance(first + duration * 2, duration));
        assert_eq!(clock.progress(), 1.0);
        assert!(!Clock::default().advance(first, Duration::ZERO));
    }

    #[test]
    fn curves_start_at_zero_and_end_at_one() {
        for curve in [standard, ease_out, ease_in_out, ease_out_back] {
            assert_eq!(curve(0.0), 0.0);
            assert_eq!(curve(1.0), 1.0);
        }
    }

    #[test]
    fn ease_out_back_overshoots() {
        assert!((0..100).any(|step| ease_out_back(step as f32 / 100.0) > 1.05));
    }

    #[test]
    fn standard_starts_fast_and_never_goes_back() {
        assert!(standard(0.25) > 0.5);

        let mut previous = 0.0;

        for step in 1..=100 {
            let value = standard(step as f32 / 100.0);
            assert!(value + 0.002 >= previous, "decreases at step {step}");
            previous = value;
        }
    }
}
