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

use std::time::Duration;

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
    fn curves_start_at_zero_and_end_at_one() {
        for curve in [standard, ease_out, ease_out_back] {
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
