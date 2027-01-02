# Changelog

All notable changes to `oito2_ui_iced_files` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The crate is now `oito2_ui_iced_files` (it was `oito2_iced_files`), at version `0.10.0-alpha.1`.

### Fixed

- Accepted extensions may have several parts, such as `tar.gz`, and an empty extension accepts no file.
- An image that can't be decoded shows the file icon in place of ending the application. Previews are decoded in the background, at most 20 MiB and 64 megapixels each, kept at a small size and turned as their metadata says.
- Files that are chosen or dropped have the MIME type of their extension, for the common formats, so accepting only `image/*` takes `photo.png`.
- A failed `download::save` leaves the file that was there as it was, where the folder takes a new file.
- A drop zone that stops taking files while one is over it loses its tint on the drop.
- The hint of an upload leaves out accepted types without a name.

### Added

- `pick` opens the file chooser of the platform (the XDG desktop portal on Linux) as an Iced task.
- `drop_zone`: a dashed zone that opens the chooser on a click, Enter or Space and receives the files dropped on the window (not under Wayland, where the windowing library reports no drops).
- `upload`: a controller that checks files against accepted types, a size limit and a largest number of files, and `file_upload`, which shows the zone, the refusals and the accepted files with image previews.
- `download`: `save` writes bytes through the "Save as" dialog, and `download_trigger` is the button that starts it.
- `File` and `TypeGroup` describe the files and the accepted types.
- `upload::Controller::accept_directories` accepts dropped folders, and `DropZone::accept_directories` invites them.
