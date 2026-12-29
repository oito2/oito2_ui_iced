# Animations

oito2_ui_iced components animate their changes, such as a sliding marker, an opening section or a toast, with the Material curves and durations of OITO2 UI, and keep every motion short so the interface stays responsive. They ask Iced for a frame only while something moves, so an app needs no subscription for them.

## Reduced motion

With `reduce_motion` in the appearance preferences, every component shows its final state at once and asks for no animation frame. The preference comes from the system through `oito2_ui_iced_settings::theme`, or from `Theme::with_reduce_motion`, and reaches the components with `appearance::set` at the start of `view`. Components whose motion matters also take `.animated(false)`, to stand still one by one:

```rust
use oito2_ui_iced::widget::expandable::expandable;

let details = expandable("Details", content, self.expanded)
    .on_toggle(Message::Expanded)
    .animated(false);
```

> Use the same preference in your own animations: `animation::motion_duration(duration)` returns zero when reduced motion is on, so the animation jumps to its end.

## Swapping content

`swap` switches between two elements with a fade, scale, rotation or flip, such as a play and a pause icon. It shows `on` while the value is true and `off` otherwise.

```rust
use oito2_ui_iced::icon::{self, lucide};
use oito2_ui_iced::widget::swap::{self, SwapEffect};

let play = swap::swap(self.playing, icon::icon(lucide::PLAY), icon::icon(lucide::PAUSE))
    .effect(SwapEffect::Rotate);
```

## Animated icons

`icon::animated::icon` plays a drawn icon once, in a loop, or holds it still.

```rust
use oito2_ui_iced::icon::animated::{self, Mode};

let heart = animated::icon(animated::HEART).mode(Mode::Repeat);
```

## Your own animations

`oito2_ui_iced::animation` adds the standard OITO2 curve (`STANDARD`) to Iced's `Animation`, and `tokens::motion` has the durations (`DURATION_FAST` to `DURATION_EMPHASIS`). Keep the animation in the model and subscribe to `window::frames()` only while it runs:

```rust
use iced::time::Instant;
use iced::{Subscription, window};
use oito2_ui_iced::animation::{self, Animation};
use oito2_ui_iced::tokens::motion;

struct Panel {
    open: Animation<bool>,
}

impl Panel {
    fn new() -> Self {
        Self {
            open: Animation::new(false)
                .duration(motion::DURATION_NORMAL)
                .easing(animation::STANDARD),
        }
    }

    fn toggle(&mut self) {
        let next = !self.open.value();
        self.open.go_mut(next, Instant::now());
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.open.is_animating(Instant::now()) {
            window::frames().map(Message::Frame)
        } else {
            Subscription::none()
        }
    }

    fn height(&self) -> f32 {
        self.open.interpolate(0.0, 240.0, Instant::now())
    }
}
```

## Page transitions

The master-detail page and the navigation page switch their content at once. Iced 0.14 can't draw a subtree with opacity or rotation, so fades are approximated: toasts slide in and out, and dialogs and sheets disappear without an exit animation.
