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

//! Skeletons: placeholder shapes shown while content loads, and the change
//! from them to the content.
//!
//! Every skeleton of the window fades with the same slow pulse. They stand
//! still with reduced motion and ask for no frames while out of view.
//!
//! ```no_run
//! use oito2_ui_iced::widget::skeleton;
//!
//! # fn view<'a>(name: Option<&'a str>) -> oito2_ui_iced::Element<'a, ()> {
//! skeleton::switcher(
//!     name.is_none(),
//!     iced::widget::row![skeleton::circle(40.0), skeleton::text(2)].spacing(12),
//!     iced::widget::text(name.unwrap_or_default()),
//! )
//! .into()
//! # }
//! ```

use std::cell::Cell;
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::{Border, Element as IcedElement, Event, Length, Point, Rectangle, Size, mouse, window};

use super::swap::{Swap, swap};
use crate::animation::ease_in_out;
use crate::{Element, Theme, appearance};

/// The width of a skeleton that fills its space where the width has no
/// limit.
pub const UNBOUNDED_WIDTH: f32 = 200.0;

/// How long one fade of the pulse takes.
pub const PULSE_DURATION: Duration = Duration::from_millis(900);

/// The opacity at the faintest point of the pulse.
const FAINTEST: f32 = 0.45;

/// The space between two lines of text, as a share of their height.
const LINE_GAP: f32 = 0.6;

thread_local! {
    /// When the pulse shared by the skeletons started.
    static STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// The opacity of the shared pulse at `now`.
fn opacity_at(now: Instant) -> f32 {
    let started = STARTED.get().unwrap_or(now);
    STARTED.set(Some(started));

    pulse(now.saturating_duration_since(started))
}

/// The opacity of the pulse after `elapsed`: from full to the faintest in
/// one [`PULSE_DURATION`] and back in the next.
fn pulse(elapsed: Duration) -> f32 {
    let cycle = PULSE_DURATION.as_secs_f64() * 2.0;
    let phase = (elapsed.as_secs_f64() % cycle / PULSE_DURATION.as_secs_f64()) as f32;

    FAINTEST + (1.0 - FAINTEST) * ease_in_out((1.0 - phase).abs())
}

/// The shape of a [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Text {
        lines: usize,
        line_height: f32,
        last_line: f32,
    },
    Circle {
        size: f32,
    },
    Rectangle {
        width: Length,
        height: f32,
        radius: f32,
    },
}

/// A placeholder shape. See [`text`], [`circle`] and [`rectangle`].
#[derive(Debug, Clone, Copy)]
pub struct Skeleton {
    shape: Shape,
    animated: bool,
}

impl Skeleton {
    fn new(shape: Shape) -> Self {
        Self {
            shape,
            animated: !appearance::reduce_motion(),
        }
    }

    /// Sets the height of each line of [`text`], 12 pixels by default.
    #[must_use]
    pub fn line_height(mut self, height: f32) -> Self {
        if let Shape::Text { line_height, .. } = &mut self.shape {
            *line_height = height.max(0.0);
        }
        self
    }

    /// Sets the share of the width that the last of several lines of
    /// [`text`] takes, 0.6 by default.
    #[must_use]
    pub fn last_line_width(mut self, share: f32) -> Self {
        if let Shape::Text { last_line, .. } = &mut self.shape {
            *last_line = share.clamp(0.0, 1.0);
        }
        self
    }

    /// Sets the width of a [`rectangle`], which fills its space by default.
    #[must_use]
    pub fn width(mut self, value: impl Into<Length>) -> Self {
        if let Shape::Rectangle { width, .. } = &mut self.shape {
            *width = value.into();
        }
        self
    }

    /// Sets the corner radius of a [`rectangle`], the small radius by
    /// default.
    #[must_use]
    pub fn radius(mut self, value: f32) -> Self {
        if let Shape::Rectangle { radius, .. } = &mut self.shape {
            *radius = value.max(0.0);
        }
        self
    }

    /// Sets whether the skeleton pulses (true by default); false keeps it
    /// still, for reduced motion.
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated && !appearance::reduce_motion();
        self
    }

    /// The width and the height it asks for.
    fn lengths(&self) -> Size<Length> {
        match self.shape {
            Shape::Text {
                lines, line_height, ..
            } => {
                let gaps = lines.saturating_sub(1) as f32 * line_height * LINE_GAP;

                Size::new(
                    Length::Fill,
                    Length::Fixed(lines as f32 * line_height + gaps),
                )
            }
            Shape::Circle { size } => Size::new(Length::Fixed(size), Length::Fixed(size)),
            Shape::Rectangle { width, height, .. } => Size::new(width, Length::Fixed(height)),
        }
    }
}

/// `lines` lines of text that fill the width there is; the last of several
/// is shorter.
#[must_use]
pub fn text(lines: usize) -> Skeleton {
    Skeleton::new(Shape::Text {
        lines: lines.max(1),
        line_height: 12.0,
        last_line: 0.6,
    })
}

/// A circle `size` pixels wide, such as an avatar.
#[must_use]
pub fn circle(size: f32) -> Skeleton {
    Skeleton::new(Shape::Circle {
        size: size.max(0.0),
    })
}

/// A rectangle `height` pixels tall that fills the width there is, such as
/// a picture.
#[must_use]
pub fn rectangle(height: f32) -> Skeleton {
    Skeleton::new(Shape::Rectangle {
        width: Length::Fill,
        height: height.max(0.0),
        radius: appearance::shape().s,
    })
}

/// The time of the last frame of a skeleton.
#[derive(Debug, Clone, Copy, Default)]
struct State {
    now: Option<Instant>,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Skeleton {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        self.lengths()
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let lengths = self.lengths();
        let size = limits.resolve(
            lengths.width,
            lengths.height,
            Size::new(UNBOUNDED_WIDTH, 0.0),
        );
        let width = if size.width.is_finite() {
            size.width
        } else {
            UNBOUNDED_WIDTH
        };

        layout::Node::new(Size::new(width, size.height))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // One out of view goes on once a scroll, which draws a frame, brings
        // it back.
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && self.animated
            && layout.bounds().intersects(viewport)
        {
            tree.state.downcast_mut::<State>().now = Some(*now);
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();

        if !bounds.intersects(viewport) {
            return;
        }

        let opacity = match tree.state.downcast_ref::<State>().now {
            Some(now) if self.animated => opacity_at(now),
            _ => 1.0,
        };
        let color = theme.roles().surface_container_highest.scale_alpha(opacity);
        let mut fill = |bounds: Rectangle, radius: f32| {
            renderer.fill_quad(
                Quad {
                    bounds,
                    border: Border::default().rounded(radius),
                    ..Quad::default()
                },
                color,
            );
        };

        match self.shape {
            Shape::Text {
                lines,
                line_height,
                last_line,
            } => {
                for line in 0..lines {
                    let share = if lines > 1 && line == lines - 1 {
                        last_line
                    } else {
                        1.0
                    };

                    fill(
                        Rectangle::new(
                            Point::new(
                                bounds.x,
                                bounds.y + line as f32 * line_height * (1.0 + LINE_GAP),
                            ),
                            Size::new(bounds.width * share, line_height),
                        ),
                        appearance::shape().s,
                    );
                }
            }
            Shape::Circle { size } => fill(bounds, size / 2.0),
            Shape::Rectangle { radius, .. } => fill(bounds, radius),
        }
    }
}

impl<'a, Message: 'a> From<Skeleton> for Element<'a, Message> {
    fn from(skeleton: Skeleton) -> Self {
        IcedElement::new(skeleton)
    }
}

/// Shows `skeleton`, usually a layout of skeletons shaped like the content,
/// while `loading`, and `content` once it is not. The change is a [`Swap`]
/// with both at the top left, at once with reduced motion.
pub fn switcher<'a, Message: 'a>(
    loading: bool,
    skeleton: impl Into<Element<'a, Message>>,
    content: impl Into<Element<'a, Message>>,
) -> Swap<'a, Message> {
    swap(!loading, skeleton, content).top_left()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pulse_fades_and_comes_back() {
        assert_eq!(pulse(Duration::ZERO), 1.0);
        assert!((pulse(PULSE_DURATION) - FAINTEST).abs() < 1e-3);
        assert!((pulse(PULSE_DURATION * 2) - 1.0).abs() < 1e-3);
        assert!(pulse(PULSE_DURATION / 2) < 1.0);
    }
}
