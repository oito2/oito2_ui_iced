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

//! Extra widgets of OITO2 UI for Iced: QR code, signature pad,
//! image cropper and navigation menu.

#![deny(missing_docs)]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/icon-oito2_ui_iced-256.png"
)]
#![doc(
    html_favicon_url = "https://raw.githubusercontent.com/oito2/oito2_ui_iced/main/docs/img/icon-oito2_ui_iced-32.png"
)]

pub mod image_cropper;
pub mod navigation_menu;
mod pointer;
pub mod qr_code;
pub mod signature_pad;
