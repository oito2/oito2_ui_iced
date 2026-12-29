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

//! The preview of an image file, decoded and shrunk outside the interface
//! thread.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use iced::advanced::image::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, image as picture, renderer};
use iced::{Event, Length, Radians, Rectangle, Size, mouse, window};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, imageops::FilterType};
use oito2_ui_iced::{Element, Theme, appearance};

use crate::upload::THUMBNAIL_SIZE;

/// The largest file that gets a preview, in bytes.
const MAX_BYTES: u64 = 20 * 1024 * 1024;

/// The largest picture that gets a preview, in pixels.
const MAX_PIXELS: u64 = 64 * 1024 * 1024;

/// The side of the decoded preview, sharp on screens of up to four pixels
/// per logical pixel.
const SIDE: u32 = 160;

/// How often a widget asks whether its preview is ready.
const POLL: Duration = Duration::from_millis(50);

/// Held while a preview is decoded, so only one picture at a time is in
/// memory at its full size.
static DECODING: Mutex<()> = Mutex::new(());

/// The preview of the image at `path`, a square of [`THUMBNAIL_SIZE`] that
/// shows `fallback` until the picture is ready and when it can't be shown.
pub(crate) fn thumbnail<'a, Message: 'a>(
    path: &Path,
    fallback: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    Element::new(Thumbnail {
        path: path.to_owned(),
        fallback: fallback.into(),
    })
}

/// The center square of the image at `path`, at most [`SIDE`] pixels wide
/// and turned as its metadata says, or `None` when the file is not a
/// readable picture within the limits.
fn decode(path: &Path) -> Option<DynamicImage> {
    let metadata = fs::metadata(path).ok()?;

    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return None;
    }

    let reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;

    if !matches!(
        reader.format()?,
        ImageFormat::Png
            | ImageFormat::Jpeg
            | ImageFormat::Gif
            | ImageFormat::WebP
            | ImageFormat::Bmp
    ) {
        return None;
    }

    let mut decoder = reader.into_decoder().ok()?;
    let (width, height) = decoder.dimensions();

    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }

    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let side = width.min(height);
    let mut square = DynamicImage::from_decoder(decoder).ok()?.crop_imm(
        (width - side) / 2,
        (height - side) / 2,
        side,
        side,
    );

    if side > SIDE {
        square = square.resize_exact(SIDE, SIDE, FilterType::Triangle);
    }

    square.apply_orientation(orientation);

    Some(square)
}

/// Decodes the image at `path` in a thread of its own.
fn load(path: PathBuf) -> Receiver<Option<picture::Handle>> {
    let (sender, receiver) = mpsc::channel();

    // Without the thread the channel closes, which shows the fallback.
    let _ = thread::Builder::new()
        .name("thumbnail".to_owned())
        .spawn(move || {
            let _guard = DECODING.lock().unwrap_or_else(PoisonError::into_inner);
            let handle = decode(&path).map(|square| {
                let pixels = square.into_rgba8();

                picture::Handle::from_rgba(pixels.width(), pixels.height(), pixels.into_raw())
            });

            let _ = sender.send(handle);
        });

    receiver
}

/// The state of a preview.
#[derive(Debug)]
enum Preview {
    /// Not asked for yet.
    Idle,
    /// Being decoded.
    Loading(Receiver<Option<picture::Handle>>),
    /// The decoded picture, or `None` when it can't be shown.
    Done(Option<picture::Handle>),
}

/// The tree state of a thumbnail.
#[derive(Debug)]
struct State {
    path: PathBuf,
    preview: Preview,
}

/// The widget of [`thumbnail`].
struct Thumbnail<'a, Message> {
    path: PathBuf,
    fallback: Element<'a, Message>,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Thumbnail<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            path: self.path.clone(),
            preview: Preview::Idle,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.fallback)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();

        if state.path != self.path {
            state.path.clone_from(&self.path);
            state.preview = Preview::Idle;
        }

        tree.diff_children(std::slice::from_ref(&self.fallback));
    }

    fn size(&self) -> Size<Length> {
        Size::new(THUMBNAIL_SIZE.into(), THUMBNAIL_SIZE.into())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(THUMBNAIL_SIZE, THUMBNAIL_SIZE, Size::ZERO);
        let fallback = self
            .fallback
            .as_widget_mut()
            .layout(
                &mut tree.children[0],
                renderer,
                &layout::Limits::new(Size::ZERO, size),
            )
            .align(iced::Alignment::Center, iced::Alignment::Center, size);

        layout::Node::with_children(size, vec![fallback])
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();

        if matches!(state.preview, Preview::Idle) {
            state.preview = Preview::Loading(load(state.path.clone()));
        }

        if let Preview::Loading(receiver) = &state.preview {
            match receiver.try_recv() {
                Ok(handle) => {
                    state.preview = Preview::Done(handle);
                    shell.request_redraw();
                }
                Err(TryRecvError::Disconnected) => state.preview = Preview::Done(None),
                Err(TryRecvError::Empty) => shell.request_redraw_at(*now + POLL),
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();

        if let Preview::Done(Some(handle)) = &tree.state.downcast_ref::<State>().preview {
            renderer.draw_image(
                picture::Image {
                    handle: handle.clone(),
                    filter_method: picture::FilterMethod::Linear,
                    rotation: Radians(0.0),
                    border_radius: appearance::shape().s.into(),
                    opacity: 1.0,
                    snap: true,
                },
                bounds,
                bounds,
            );
        } else if let Some(fallback) = layout.children().next() {
            self.fallback.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                fallback,
                cursor,
                viewport,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of the temporary directory, removed when dropped.
    struct TempFile(PathBuf);

    impl TempFile {
        fn new(name: &str) -> Self {
            Self(std::env::temp_dir().join(format!("oito2_{}_{name}", std::process::id())))
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    #[test]
    fn large_pictures_shrink_to_a_square() {
        for name in ["wide.png", "wide.jpg", "wide.gif", "wide.webp", "wide.bmp"] {
            let file = TempFile::new(name);
            DynamicImage::new_rgb8(400, 200)
                .save(&file.0)
                .expect("the picture is written");

            let square = decode(&file.0).expect("the picture is decoded");

            assert_eq!((square.width(), square.height()), (SIDE, SIDE), "{name}");
        }
    }

    #[test]
    fn small_pictures_keep_their_pixels() {
        let file = TempFile::new("small.png");
        DynamicImage::new_rgb8(3, 9)
            .save(&file.0)
            .expect("the picture is written");

        let square = decode(&file.0).expect("the picture is decoded");

        assert_eq!((square.width(), square.height()), (3, 3));
    }

    #[test]
    fn what_is_not_a_picture_has_no_preview() {
        let file = TempFile::new("bad.png");
        fs::write(&file.0, b"not an image").expect("the file is written");

        assert!(decode(&file.0).is_none());
        assert!(decode(&std::env::temp_dir()).is_none());
        assert!(decode(Path::new("missing.png")).is_none());
    }

    #[test]
    fn files_and_pictures_past_the_limits_have_no_preview() {
        let file = TempFile::new("heavy.png");
        DynamicImage::new_rgb8(4, 4)
            .save(&file.0)
            .expect("the picture is written");
        fs::File::options()
            .write(true)
            .open(&file.0)
            .and_then(|file| file.set_len(MAX_BYTES + 1))
            .expect("the file grows");
        assert!(decode(&file.0).is_none());

        let file = TempFile::new("huge.bmp");
        DynamicImage::new_rgb8(4, 4)
            .save(&file.0)
            .expect("the picture is written");
        let mut bytes = fs::read(&file.0).expect("the file is read");
        bytes[18..22].copy_from_slice(&10_000_i32.to_le_bytes());
        bytes[22..26].copy_from_slice(&10_000_i32.to_le_bytes());
        fs::write(&file.0, bytes).expect("the file is written");
        assert!(decode(&file.0).is_none());
    }
}
