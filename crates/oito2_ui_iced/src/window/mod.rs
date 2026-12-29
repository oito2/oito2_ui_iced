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

//! Window chrome: a title bar and a header bar that drag, maximize and open
//! the system menu, window control buttons in the visual family of each
//! desktop, and resize handles on the edges.
//!
//! A [`DecorationMode`] says who draws the title bar and the borders. In a
//! window the system decorates, the bars are plain toolbars and the handles
//! are gone.
//!
//! The chrome publishes [`Action`] values through the `on_action` mapping
//! of each builder; the application turns them into window tasks with
//! [`perform`] (or [`perform_latest`] for a single-window application).
//! The chrome follows the [`WindowState`] the application keeps from the
//! window events.

mod control;
#[cfg(feature = "svg")]
mod header_search;
mod state;
mod title_bar;

pub use crate::foundation::{Decoration, DecorationMode};
pub use control::{ControlType, Labels, WindowControl, controls, window_control};
#[cfg(feature = "svg")]
pub use header_search::{HeaderSearch, SEARCH_FIELD_WIDTH, header_search};
pub use state::{Placement, WindowState};
#[cfg(feature = "svg")]
pub use title_bar::{BOTTOM_BAR_BREAKPOINT, TAB_WIDTH};
pub use title_bar::{INACTIVE_OPACITY, TitleBar, header_bar, title_bar};

use iced::widget::{Space, column, mouse_area, row, stack};
use iced::window::{self, Direction};
use iced::{Element, Length, Task, mouse};

use crate::Theme;
use crate::foundation::Platform;

/// Thickness of the edge resize handles, in logical pixels.
pub const RESIZE_BORDER: f32 = 6.0;
/// Length of each arm of the corner resize handles, in logical pixels. The
/// arms are as thick as the edges.
pub const RESIZE_CORNER: f32 = 16.0;

/// A request from the window chrome.
#[derive(Debug, Clone, Copy)]
pub enum Action {
    /// Moves the window with the pointer.
    Drag,
    /// Resizes the window with the pointer, from an edge or a corner.
    Resize(Direction),
    /// Maximizes or restores the window.
    ToggleMaximize,
    /// Minimizes the window.
    Minimize,
    /// Closes the window.
    Close,
    /// Opens the window menu of the desktop.
    ShowSystemMenu,
}

/// The window task for an [`Action`] on the window `id`.
pub fn perform<T>(id: window::Id, action: Action) -> Task<T> {
    match action {
        Action::Drag => window::drag(id),
        Action::Resize(direction) => window::drag_resize(id, direction),
        Action::ToggleMaximize => window::toggle_maximize(id),
        Action::Minimize => window::minimize(id, true),
        Action::Close => window::close(id),
        Action::ShowSystemMenu => window::show_system_menu(id),
    }
}

/// The window task for an [`Action`] on the most recently opened window.
pub fn perform_latest<T>(action: Action) -> Task<T>
where
    T: Send + 'static,
{
    window::latest().and_then(move |id| perform(id, action))
}

/// Whether a window in `state` on `platform` needs its own resize handles:
/// not while it is maximized, full screen or decorated by the system, nor on
/// macOS, where undecorated windows keep their native resize borders.
fn has_resize_handles(state: WindowState, platform: Platform) -> bool {
    !(state.maximized || state.fullscreen || state.system_decorated || platform.is_macos())
}

/// Wraps the whole window `content` with eight invisible handles that resize
/// the window: a band along each edge and an L in each corner.
///
/// The handles are gone while the window in `state` is maximized, full
/// screen or decorated by the system, and on macOS, where the system resizes
/// undecorated windows; `content` keeps its state meanwhile.
pub fn resize_handles<'a, Message>(
    content: impl Into<Element<'a, Message, Theme>>,
    state: WindowState,
    on_action: impl Fn(Action) -> Message + 'a,
) -> Element<'a, Message, Theme>
where
    Message: Clone + 'a,
{
    let handles = if has_resize_handles(state, Platform::current()) {
        handles(on_action)
    } else {
        Space::new().into()
    };

    stack![content.into(), handles].into()
}

/// The handles over the edges and corners of the window.
fn handles<'a, Message>(on_action: impl Fn(Action) -> Message + 'a) -> Element<'a, Message, Theme>
where
    Message: Clone + 'a,
{
    let handle = |direction: Direction, width: Length, height: Length| {
        let interaction = match direction {
            Direction::North | Direction::South => mouse::Interaction::ResizingVertically,
            Direction::East | Direction::West => mouse::Interaction::ResizingHorizontally,
            Direction::NorthWest | Direction::SouthEast => {
                mouse::Interaction::ResizingDiagonallyDown
            }
            Direction::NorthEast | Direction::SouthWest => mouse::Interaction::ResizingDiagonallyUp,
        };

        mouse_area(Space::new().width(width).height(height))
            .interaction(interaction)
            .on_press(on_action(Action::Resize(direction)))
    };

    let edge = Length::Fixed(RESIZE_BORDER);
    let arm = Length::Fixed(RESIZE_CORNER);
    let rest = Length::Fixed(RESIZE_CORNER - RESIZE_BORDER);
    let horizontal = |start, middle, end| {
        row![
            handle(start, arm, edge),
            handle(middle, Length::Fill, edge),
            handle(end, arm, edge),
        ]
    };
    let vertical = |start, end, height| {
        row![
            handle(start, edge, height),
            Space::new().width(Length::Fill).height(height),
            handle(end, edge, height),
        ]
        .height(height)
    };

    column![
        horizontal(Direction::NorthWest, Direction::North, Direction::NorthEast),
        vertical(Direction::NorthWest, Direction::NorthEast, rest),
        vertical(Direction::West, Direction::East, Length::Fill),
        vertical(Direction::SouthWest, Direction::SouthEast, rest),
        horizontal(Direction::SouthWest, Direction::South, Direction::SouthEast),
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::OperatingSystem;

    #[test]
    fn handles_are_absent_when_the_system_resizes_the_window() {
        let platform = |os| Platform::new(os, false);
        let linux = platform(OperatingSystem::Linux);
        let normal = WindowState::default();

        assert!(has_resize_handles(normal, linux));
        assert!(has_resize_handles(
            normal,
            platform(OperatingSystem::Windows)
        ));
        assert!(!has_resize_handles(
            normal,
            platform(OperatingSystem::Macos)
        ));

        for state in [
            WindowState {
                maximized: true,
                ..normal
            },
            WindowState {
                fullscreen: true,
                ..normal
            },
            WindowState {
                system_decorated: true,
                ..normal
            },
        ] {
            assert!(!has_resize_handles(state, linux), "{state:?}");
        }
    }
}
