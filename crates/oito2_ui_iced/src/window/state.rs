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

//! The state of a window as the chrome shows it.

use iced::Task;
use iced::window::{self, Event, Id, Mode};

use crate::foundation::{Decoration, DecorationMode, DesktopEnvironment, Platform};

/// The state of a window as the chrome shows it: the maximize button turns
/// into a restore button while the window is maximized, and the title bar
/// dims while the window is not focused.
///
/// The application keeps one in its model and feeds it the events of
/// [`iced::window::events`]: [`WindowState::update`] applies the focus
/// changes and tells when the maximized and full-screen flags must be
/// queried again with [`WindowState::query`], whose result goes to
/// [`WindowState::apply`].
///
/// It also knows who draws the title bar and the borders: create it with
/// [`WindowState::new`], open the window with its
/// [`WindowState::system_decorated`] flag as the `decorations` of the
/// window settings, and switch while the application runs with
/// [`WindowState::set_decoration_mode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowState {
    /// Whether the window fills the work area.
    pub maximized: bool,
    /// Whether the window has the input focus.
    pub focused: bool,
    /// Whether the window is in full-screen mode.
    pub fullscreen: bool,
    /// The decoration the application asks for.
    pub decoration_mode: DecorationMode,
    /// Whether the system draws the title bar and the borders of the
    /// window: the title bar of the application is then a plain toolbar,
    /// and the window has no resize handles of its own.
    pub system_decorated: bool,
}

impl Default for WindowState {
    /// A focused window that is neither maximized nor full screen, with the
    /// title bar and the borders of the application.
    fn default() -> Self {
        Self {
            maximized: false,
            focused: true,
            fullscreen: false,
            decoration_mode: DecorationMode::ClientSide,
            system_decorated: false,
        }
    }
}

/// The maximized and full-screen flags of a window, read by
/// [`WindowState::query`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Placement {
    /// Whether the window fills the work area.
    pub maximized: bool,
    /// Whether the window is in full-screen mode.
    pub fullscreen: bool,
}

/// The decoration that `mode` gives on the running platform and desktop.
fn decoration(mode: DecorationMode) -> Decoration {
    let platform = Platform::current();
    let desktop = platform.is_linux().then(|| {
        let variable = |name| std::env::var(name).ok();

        DesktopEnvironment::detect(
            variable("XDG_CURRENT_DESKTOP").as_deref(),
            variable("DESKTOP_SESSION").as_deref(),
        )
    });

    mode.resolve(platform, desktop)
}

impl WindowState {
    /// The state of a window about to open with the decoration `mode`, on
    /// the running platform and desktop. [`DecorationMode::Auto`] gives the
    /// decoration the other applications of the desktop have.
    #[must_use]
    pub fn new(mode: DecorationMode) -> Self {
        Self {
            decoration_mode: mode,
            system_decorated: decoration(mode) == Decoration::ServerSide,
            ..Self::default()
        }
    }

    /// Asks for the decoration `mode` for the open window `id`. The task
    /// shows or hides the decoration of the system, and does nothing when
    /// the window already has the decoration that `mode` gives.
    pub fn set_decoration_mode<T>(&mut self, id: Id, mode: DecorationMode) -> Task<T> {
        if self.change_decoration(mode, decoration(mode)) {
            window::toggle_decorations(id)
        } else {
            Task::none()
        }
    }

    /// Stores `mode` and the decoration it `resolved` to, and returns
    /// whether the decoration of the window has to change.
    fn change_decoration(&mut self, mode: DecorationMode, resolved: Decoration) -> bool {
        let system_decorated = resolved == Decoration::ServerSide;
        let changed = system_decorated != self.system_decorated;

        self.decoration_mode = mode;
        self.system_decorated = system_decorated;
        changed
    }

    /// Applies a window `event`: [`Event::Focused`] and
    /// [`Event::Unfocused`] set [`WindowState::focused`].
    ///
    /// Returns `true` for the events after which the maximized and
    /// full-screen flags may have changed ([`Event::Opened`],
    /// [`Event::Resized`] and [`Event::Moved`]); the application then runs
    /// [`WindowState::query`] for the window.
    pub fn update(&mut self, event: &Event) -> bool {
        match event {
            Event::Focused => {
                self.focused = true;
                false
            }
            Event::Unfocused => {
                self.focused = false;
                false
            }
            Event::Opened { .. } | Event::Resized(_) | Event::Moved(_) => true,
            _ => false,
        }
    }

    /// Reads the maximized and full-screen flags of the window `id`.
    pub fn query(id: Id) -> Task<Placement> {
        window::is_maximized(id).then(move |maximized| {
            window::mode(id).map(move |mode| Placement {
                maximized,
                fullscreen: mode == Mode::Fullscreen,
            })
        })
    }

    /// Stores the flags read by [`WindowState::query`].
    pub fn apply(&mut self, placement: Placement) {
        self.maximized = placement.maximized;
        self.fullscreen = placement.fullscreen;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::OperatingSystem;

    const LINUX: Platform = Platform::new(OperatingSystem::Linux, false);

    #[test]
    fn a_new_window_has_the_decoration_of_its_mode() {
        for (mode, system) in [
            (DecorationMode::ClientSide, false),
            (DecorationMode::ServerSide, true),
        ] {
            let state = WindowState::new(mode);

            assert_eq!(state.decoration_mode, mode);
            assert_eq!(state.system_decorated, system);
        }
    }

    #[test]
    fn auto_follows_every_desktop() {
        for desktop in DesktopEnvironment::ALL {
            let system = !matches!(
                desktop,
                DesktopEnvironment::Gnome
                    | DesktopEnvironment::Cosmic
                    | DesktopEnvironment::Kde
                    | DesktopEnvironment::Budgie
                    | DesktopEnvironment::Pantheon
            );
            let mode = DecorationMode::Auto;
            let mut state = WindowState::default();

            assert_eq!(
                state.change_decoration(mode, mode.resolve(LINUX, Some(desktop))),
                system,
                "{desktop}"
            );
            assert_eq!(state.system_decorated, system, "{desktop}");
        }

        for os in [OperatingSystem::Windows, OperatingSystem::Macos] {
            let decoration = DecorationMode::Auto.resolve(Platform::new(os, false), None);

            assert_eq!(decoration, Decoration::ClientSide);
        }
    }

    #[test]
    fn the_window_changes_only_when_the_decoration_does() {
        let gnome = Some(DesktopEnvironment::Gnome);
        let mut state = WindowState::default();
        let mut set = |mode: DecorationMode| {
            let changed = state.change_decoration(mode, mode.resolve(LINUX, gnome));
            (changed, state.decoration_mode, state.system_decorated)
        };

        use DecorationMode::{Auto, ClientSide, ServerSide};

        assert_eq!(set(Auto), (false, Auto, false));
        assert_eq!(set(ClientSide), (false, ClientSide, false));
        assert_eq!(set(ServerSide), (true, ServerSide, true));
        assert_eq!(set(ServerSide), (false, ServerSide, true));
        assert_eq!(set(Auto), (true, Auto, false));
    }
}
