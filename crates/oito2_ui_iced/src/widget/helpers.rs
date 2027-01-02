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

//! Small helpers shared by the widgets: double-click detection, reading
//! direction, type-ahead, check box and radio state transitions, and motion
//! durations.

use std::time::{Duration, Instant};

use iced::advanced::Shell;
use iced::advanced::graphics::geometry::{self, Frame};
use iced::advanced::layout::Node;
use iced::keyboard::{self, key::Named};
use iced::{Color, Event, Point, touch, window};

use crate::l10n::{Locale, Localizations};
use crate::tokens::motion;

/// How far one line of the mouse wheel scrolls, in pixels.
pub(crate) const WHEEL_LINE: f32 = 60.0;

/// How far a finger may move before a touch is a drag, not a tap.
pub(crate) const TOUCH_SLOP: f32 = 18.0;

/// How long a finger rests on a target before the touch is a long press.
pub(crate) const LONG_PRESS_TIMEOUT: Duration = motion::DELAY_LONG_PRESS;

/// Moves a divider by `delta` pixels and returns the size to show, between
/// `min` and `max`, if there is a largest one.
///
/// `dragged` is the size before the limits: the size shown when the drag
/// starts, which the same drag passes again on each movement. The divider
/// therefore waits at a limit until the pointer comes back to it.
#[must_use]
pub fn drag_divider(dragged: &mut f32, delta: f32, min: f32, max: Option<f32>) -> f32 {
    *dragged += delta;
    dragged.min(max.unwrap_or(f32::INFINITY)).max(min)
}

/// Copies to `shell` the requests of `local`, but not its messages.
pub(crate) fn absorb<A, B>(shell: &mut Shell<'_, A>, local: &Shell<'_, B>) {
    absorb_without_input_method(shell, local);
    shell.request_input_method(local.input_method());
}

/// Copies to `shell` the requests of `local`, but neither its messages nor
/// its input method.
pub(crate) fn absorb_without_input_method<A, B>(shell: &mut Shell<'_, A>, local: &Shell<'_, B>) {
    if local.is_event_captured() {
        shell.capture_event();
    }

    shell.request_redraw_at(local.redraw_request());

    if local.is_layout_invalid() {
        shell.invalidate_layout();
    }

    if local.are_widgets_invalid() {
        shell.invalidate_widgets();
    }
}

/// Draws the geometry of `frame` with its origin at `origin`.
pub(crate) fn draw_frame<Renderer>(renderer: &mut Renderer, frame: Frame<Renderer>, origin: Point)
where
    Renderer: geometry::Renderer,
{
    let geometry = frame.into_geometry();

    renderer.with_translation(origin - Point::ORIGIN, |renderer| {
        renderer.draw_geometry(geometry);
    });
}

/// The width of `content` on one line in the text style `style`, rounded up.
pub(crate) fn text_width<Renderer>(
    content: &str,
    style: crate::tokens::typography::TextStyle,
) -> f32
where
    Renderer: iced::advanced::text::Renderer<Font = iced::Font>,
{
    use iced::advanced::text::{self, Paragraph as _};

    Renderer::Paragraph::with_text(text::Text {
        content,
        bounds: iced::Size::INFINITE,
        size: iced::Pixels(style.scaled_size()),
        line_height: text::LineHeight::Absolute(iced::Pixels(style.scaled_line_height())),
        font: crate::font::inter(style.weight),
        align_x: text::Alignment::Default,
        align_y: iced::alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    })
    .min_bounds()
    .width
    .ceil()
}

/// The style of a button without a background of its own, in the variant
/// text color, with corners of `radius`.
#[cfg(feature = "svg")]
pub(crate) fn flat_button(
    theme: &crate::Theme,
    status: iced::widget::button::Status,
    radius: f32,
) -> iced::widget::button::Style {
    use crate::theme::{HOVER_OPACITY, PRESSED_OPACITY};
    use iced::widget::button::{Status, Style};

    let roles = theme.roles();
    let layer = match status {
        Status::Hovered => Some(HOVER_OPACITY),
        Status::Pressed => Some(PRESSED_OPACITY),
        Status::Active | Status::Disabled => None,
    };

    Style {
        background: layer.map(|opacity| roles.on_surface.scale_alpha(opacity).into()),
        text_color: roles.on_surface_variant,
        border: iced::Border::default().rounded(radius),
        ..Style::default()
    }
}

/// The color `share` of the way from `from` to `to`.
pub(crate) fn mix(from: Color, to: Color, share: f32) -> Color {
    let share = share.clamp(0.0, 1.0);

    Color {
        r: from.r + (to.r - from.r) * share,
        g: from.g + (to.g - from.g) * share,
        b: from.b + (to.b - from.b) * share,
        a: from.a + (to.a - from.a) * share,
    }
}

/// `value` with the decimal separator of `localizations`: whole values
/// without decimals, other values with one.
pub(crate) fn decimal_text(value: f32, localizations: &Localizations) -> String {
    if value.fract() == 0.0 {
        return format!("{value:.0}");
    }

    let number = format!("{value:.1}");

    if localizations.locale() == Locale::PtBr {
        number.replace('.', ",")
    } else {
        number
    }
}

/// The text typed over a list to find an item by the start of its label.
#[derive(Debug, Clone, Default)]
pub(crate) struct TypeAhead {
    text: String,
    typed_at: Option<Instant>,
}

impl TypeAhead {
    /// Adds the `character` typed at `now`, starting over after a pause; the
    /// same character again keeps the text, to go through its matches.
    /// Returns whether the search starts after the current item instead of
    /// at it.
    pub(crate) fn push(&mut self, character: &str, now: Instant) -> bool {
        if self
            .typed_at
            .is_none_or(|at| now.saturating_duration_since(at) >= motion::DELAY_TYPE_AHEAD)
        {
            self.text.clear();
        }
        self.typed_at = Some(now);

        let repeat = self.text == character;
        if !repeat {
            self.text.push_str(character);
        }

        repeat || self.text.chars().count() == 1
    }

    /// The text to search.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }
}

/// The longest time between two clicks on the same target that still makes
/// a double click.
pub const DOUBLE_CLICK_TIMEOUT: Duration = Duration::from_millis(300);

/// Tells a double click from two single clicks on the same target, without
/// delaying the single clicks.
///
/// A click completes a double click when it lands on the same target as the
/// previous one less than [`DOUBLE_CLICK_TIMEOUT`] after it. The caller
/// passes the time of each click, so the detector never reads the clock.
#[derive(Debug, Clone, Default)]
pub struct DoubleClick<T> {
    pending: Option<(T, Instant)>,
}

impl<T: PartialEq> DoubleClick<T> {
    /// A detector without a pending click.
    pub fn new() -> Self {
        Self { pending: None }
    }

    /// Records a click on `target` at `now` and returns whether it completes
    /// a double click. A completed double click leaves no pending click.
    pub fn click(&mut self, target: T, now: Instant) -> bool {
        if let Some((pending, at)) = &self.pending
            && *pending == target
            && now.saturating_duration_since(*at) < DOUBLE_CLICK_TIMEOUT
        {
            self.pending = None;
            return true;
        }

        self.pending = Some((target, now));
        false
    }

    /// Forgets the pending click.
    pub fn cancel(&mut self) {
        self.pending = None;
    }

    /// Forgets the pending click when `event` presses a key between the two
    /// clicks. A modifier key keeps it.
    pub(crate) fn follow_keys(&mut self, event: &Event) {
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event
            && !is_modifier(key)
        {
            self.cancel();
        }
    }
}

/// Whether `key` is a modifier key, such as Control or Shift.
fn is_modifier(key: &keyboard::Key) -> bool {
    matches!(
        key,
        keyboard::Key::Named(
            Named::Alt
                | Named::AltGraph
                | Named::CapsLock
                | Named::Control
                | Named::Fn
                | Named::FnLock
                | Named::Hyper
                | Named::Meta
                | Named::NumLock
                | Named::ScrollLock
                | Named::Shift
                | Named::Super
                | Named::Symbol
                | Named::SymbolLock
        )
    )
}

/// Tells a long press of one finger from a tap and from a drag, timed by the
/// redraw events of the window.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LongPress {
    press: Option<Resting>,
}

/// A finger that rests where it was pressed.
#[derive(Debug, Clone, Copy)]
struct Resting {
    finger: touch::Finger,
    /// Where the press was, in the coordinates of its event.
    start: Point,
    /// Where the press was, in the coordinates of the caller.
    target: Point,
    /// The first frame after the press.
    since: Option<Instant>,
}

impl LongPress {
    /// Follows `event`, after the content handled it: `target` is where the
    /// cursor is, or `None` when a press there does not count. Returns the
    /// finger and the target of its press once it has rested long enough;
    /// the event is then captured, so only the innermost target takes it.
    pub(crate) fn update<Message>(
        &mut self,
        event: &Event,
        target: Option<Point>,
        shell: &mut Shell<'_, Message>,
    ) -> Option<(touch::Finger, Point)> {
        match event {
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                self.press = match (self.press, target) {
                    (None, Some(target)) => {
                        shell.request_redraw();
                        Some(Resting {
                            finger: *id,
                            start: *position,
                            target,
                            since: None,
                        })
                    }
                    // A second finger starts another gesture.
                    _ => None,
                };
                None
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                if self.press.is_some_and(|press| {
                    press.finger == *id && press.start.distance(*position) > TOUCH_SLOP
                }) {
                    self.press = None;
                }
                None
            }
            Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                self.press = None;
                None
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let press = self.press.as_mut()?;
                let until = *press.since.get_or_insert(*now) + LONG_PRESS_TIMEOUT;

                if *now < until {
                    shell.request_redraw_at(until);
                    return None;
                }

                let press = self.press.take()?;

                if shell.is_event_captured() {
                    return None;
                }

                shell.capture_event();
                Some((press.finger, press.target))
            }
            _ => None,
        }
    }
}

/// The reading direction of the text and of directional layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ReadingDirection {
    /// Left to right.
    #[default]
    LeftToRight,
    /// Right to left.
    RightToLeft,
}

/// The side a chevron or an arrow points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// Points left.
    Left,
    /// Points right.
    Right,
}

impl ReadingDirection {
    /// The side a chevron points to: toward the end of the reading direction
    /// when `forward`, toward its start otherwise.
    pub fn chevron(self, forward: bool) -> Side {
        if forward == (self == ReadingDirection::LeftToRight) {
            Side::Right
        } else {
            Side::Left
        }
    }

    /// The arrow keys that move toward the start (`back`) and the end
    /// (`forward`) of the reading direction, as `(back, forward)`.
    pub fn arrows(self) -> (Named, Named) {
        match self {
            ReadingDirection::LeftToRight => (Named::ArrowLeft, Named::ArrowRight),
            ReadingDirection::RightToLeft => (Named::ArrowRight, Named::ArrowLeft),
        }
    }

    /// Whether the text reads right to left.
    pub(crate) fn is_rtl(self) -> bool {
        self == ReadingDirection::RightToLeft
    }

    /// The horizontal alignment of the start of the reading direction.
    #[cfg(feature = "svg")]
    pub(crate) fn start(self) -> iced::Alignment {
        if self.is_rtl() {
            iced::Alignment::End
        } else {
            iced::Alignment::Start
        }
    }

    /// `children`, given from the start to the end of a row, in the order
    /// they stand from left to right.
    pub(crate) fn arrange<T, C: AsMut<[T]>>(self, mut children: C) -> C {
        if self.is_rtl() {
            children.as_mut().reverse();
        }

        children
    }

    /// `node` with its children, laid out from left to right, mirrored
    /// across its width in right-to-left text.
    pub(crate) fn mirror(self, node: Node) -> Node {
        if !self.is_rtl() {
            return node;
        }

        let size = node.size();
        let children = node
            .children()
            .iter()
            .map(|child| {
                let bounds = child.bounds();

                child
                    .clone()
                    .move_to(Point::new(size.width - bounds.x - bounds.width, bounds.y))
            })
            .collect();

        Node::with_children(size, children)
    }
}

/// The value of a check box after a click: unchecked (`Some(false)`) becomes
/// checked; checked becomes mixed (`None`) when `tristate`, unchecked
/// otherwise; mixed becomes unchecked.
pub fn next_check_value(value: Option<bool>, tristate: bool) -> Option<bool> {
    match value {
        Some(false) => Some(true),
        Some(true) if tristate => None,
        Some(true) | None => Some(false),
    }
}

/// The new value of a radio group after the radio of `value` is activated
/// while the group shows `selected`.
///
/// Returns `Some(Some(value))` to select it, `Some(None)` to clear the group
/// when it is already selected and `toggleable`, and `None` when nothing
/// changes.
pub fn activate_radio<T: PartialEq>(
    value: T,
    selected: Option<&T>,
    toggleable: bool,
) -> Option<Option<T>> {
    if selected != Some(&value) {
        Some(Some(value))
    } else if toggleable {
        Some(None)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_interpolates_every_channel() {
        let color = mix(Color::BLACK, Color::WHITE, 0.25);

        assert!((color.r - 0.25).abs() < 1e-6);
        assert!((color.a - 1.0).abs() < 1e-6);
        assert_eq!(mix(Color::BLACK, Color::WHITE, 2.0), Color::WHITE);
    }

    #[test]
    fn decimals_follow_the_language() {
        assert_eq!(decimal_text(3.0, &Localizations::pt_br()), "3");
        assert_eq!(decimal_text(3.5, &Localizations::pt_br()), "3,5");
        assert_eq!(decimal_text(3.5, &Localizations::en()), "3.5");
    }

    #[test]
    fn type_ahead_grows_repeats_and_starts_over() {
        let start = Instant::now();
        let mut typed = TypeAhead::default();

        assert!(typed.push("s", start));
        assert!(typed.push("s", start), "the same letter looks further");
        assert_eq!(typed.text(), "s");
        assert!(!typed.push("a", start), "a longer text stays at its match");
        assert_eq!(typed.text(), "sa");

        assert!(typed.push("b", start + motion::DELAY_TYPE_AHEAD));
        assert_eq!(typed.text(), "b");
    }

    #[test]
    fn two_clicks_on_the_same_target_in_time_make_a_double_click() {
        let mut detector = DoubleClick::new();
        let start = Instant::now();

        assert!(!detector.click("a", start));
        assert!(detector.click("a", start + Duration::from_millis(200)));
        assert!(!detector.click("a", start + Duration::from_millis(250)));
    }

    #[test]
    fn late_clicks_and_other_targets_start_over() {
        let mut detector = DoubleClick::new();
        let start = Instant::now();

        assert!(!detector.click("a", start));
        assert!(!detector.click("a", start + DOUBLE_CLICK_TIMEOUT));
        assert!(!detector.click("b", start + Duration::from_millis(350)));
        assert!(detector.click("b", start + Duration::from_millis(400)));
    }

    #[test]
    fn chevrons_and_arrows_follow_the_reading_direction() {
        assert_eq!(ReadingDirection::LeftToRight.chevron(true), Side::Right);
        assert_eq!(ReadingDirection::RightToLeft.chevron(true), Side::Left);
        assert_eq!(ReadingDirection::RightToLeft.chevron(false), Side::Right);
        assert_eq!(
            ReadingDirection::RightToLeft.arrows(),
            (Named::ArrowRight, Named::ArrowLeft)
        );
    }

    #[test]
    fn check_values_cycle() {
        assert_eq!(next_check_value(Some(false), false), Some(true));
        assert_eq!(next_check_value(Some(true), false), Some(false));
        assert_eq!(next_check_value(Some(true), true), None);
        assert_eq!(next_check_value(None, true), Some(false));
    }

    #[test]
    fn radios_select_and_toggle() {
        assert_eq!(activate_radio(1, Some(&2), false), Some(Some(1)));
        assert_eq!(activate_radio(1, None, false), Some(Some(1)));
        assert_eq!(activate_radio(1, Some(&1), false), None);
        assert_eq!(activate_radio(1, Some(&1), true), Some(None));
    }
}
