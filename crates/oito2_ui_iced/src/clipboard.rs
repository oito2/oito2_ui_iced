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

//! The timed emptying of the clipboard after a copy.

use std::cell::Cell;
#[cfg(feature = "svg")]
use std::time::Duration;

use iced::advanced::clipboard::Kind;
use iced::advanced::{Clipboard, Shell};
use iced::time::Instant;
use iced::{Event, window};

thread_local! {
    /// When the clipboard is emptied, or `None` while it is not going to be.
    static CLEAR_AT: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Empties the clipboard `delay` from now. The last call decides when.
#[cfg(feature = "svg")]
pub(crate) fn clear_after(delay: Duration) {
    CLEAR_AT.set(Instant::now().checked_add(delay));
}

/// Empties the clipboard at the first frame after its time has come, and
/// asks for that frame until then.
pub(crate) fn settle<Message>(
    event: &Event,
    clipboard: &mut dyn Clipboard,
    shell: &mut Shell<'_, Message>,
) {
    let Event::Window(window::Event::RedrawRequested(now)) = event else {
        return;
    };
    let Some(at) = CLEAR_AT.get() else {
        return;
    };

    if *now < at {
        shell.request_redraw_at(at);
    } else {
        CLEAR_AT.set(None);
        clipboard.write(Kind::Standard, String::new());
    }
}
