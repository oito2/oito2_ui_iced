🌐 [Português](../../pt-br/architecture/animation.md) | **English** | 🏠 [Index](../index.md)

---

# Animation

How OITO2 widgets animate, and how an app animates its own state with the same motion. Code: `crates/oito2_ui_iced/src/animation.rs`, plus each animated widget.

## OITO2 motion on Iced's `Animation`

Iced 0.14 has `iced::animation::Animation<T>`, built on the `lilt` crate, with an `Easing::Custom(fn(f32) -> f32)` variant. `oito2_ui_iced::animation` re-exports `Animation` and `Easing` and adds the motion of oito2_ui:

| Item | Value |
|---|---|
| `STANDARD`, `standard(t)` | The easing curve of the design tokens, cubic Bézier (0.2, 0, 0, 1): a fast start and a long deceleration |
| `ease_out(t)`, `ease_out_back(t)` | The curves of the animated icons |
| `tokens::motion::DURATION_FAST`, `_NORMAL`, `_SLOW`, `_EMPHASIS` | 100, 160, 240 and 360 ms |
| `motion_duration(duration)` | `duration`, or zero when the appearance asks for reduced motion |

The curves are tested at their ends, at the midpoint and for monotonicity.

## Inside the widgets

Animated widgets keep their progress in their tree state and ask Iced for a redraw only while something moves; they read the time from the redraw events, so an app needs **no subscription** for them. A widget drawn for the first time shows its final state, so pages don't animate on load.

| Widget | Motion |
|---|---|
| Checkbox, radio, switch | 100 ms on every change |
| Segment group, tab bar | The selection marker slides (segments: 100 ms, tab bar: 160 ms) |
| Expandable | The chevron turns and the content height eases in and out over 160 ms |
| Scroll area undershoot | Edge shadows fade in and out over 160 ms |
| Toasts, sheets | Slide in over 240 ms; toasts also slide out |
| Rating | Fill over 700 ms |
| Carousel, page indicator | Page slide over 360 ms and dot change over 240 ms |
| Swap | Fade, scale, rotate or flip between two children over 160 ms |
| Marquee | Scrolls at 40 px/s, paused on hover, on focus and by a click, Enter or Space |
| Tour | The spotlight moves over 240 ms |
| Animated icons | Ten icons drawn on a canvas, played once, repeated or still |
| Progress indicators | Indeterminate linear and circular cycles |

## Reduced motion

With `reduce_motion` in the [appearance preferences](../guides/layout-and-density.md) every widget shows its final state at once and asks for no animation frame. `oito2_ui_iced_settings` fills it from the system. A single widget can also stand still with `.animated(false)` (carousel, expandable, marquee, page indicator, progress, rating, scroll area, swap, tour, tree view and the animated icons); `.animated(true)` never overrides reduced motion. For its own animations, an app passes the duration through `motion_duration`.

## Animating app state

For state the app owns, keep an `Animation` in the model and subscribe to `iced::window::frames()` only while it runs:

```rust
use iced::time::Instant;
use iced::{Subscription, window};
use oito2_ui_iced::animation::{self, Animation};
use oito2_ui_iced::tokens::motion;

struct App {
    open: Animation<bool>,
}

#[derive(Debug, Clone)]
enum Message {
    Toggle,
    Frame(Instant),
}

impl App {
    fn new() -> Self {
        Self {
            open: Animation::new(false)
                .duration(motion::DURATION_NORMAL)
                .easing(animation::STANDARD),
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Toggle => {
                let next = !self.open.value();
                self.open.go_mut(next, Instant::now());
            }
            Message::Frame(_) => {}
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.open.is_animating(Instant::now()) {
            window::frames().map(Message::Frame)
        } else {
            Subscription::none()
        }
    }

    fn height(&self) -> f32 {
        self.open.interpolate(0.0, 120.0, Instant::now())
    }
}
```

## Limits of Iced 0.14

Iced 0.14 can't draw a subtree with opacity or rotation. Where the Flutter SDK fades or rotates, oito2_ui_iced approximates: toasts slide without a fade, dialogs and sheets disappear without an exit animation, and the swap effects show the more visible child at each moment or scale and clip it.
