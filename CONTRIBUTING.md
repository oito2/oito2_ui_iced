# Contributing to OITO2 UI for Iced

🌐 **Language:** English · [Português](docs/pt-br/contribuindo.md)

Thanks for your interest in OITO2 UI for Iced. This guide covers the development environment, the checks every change must pass, the rules for tests and golden images, the generators, and how changes reach the repository.

## Table of Contents

- [Before you start](#before-you-start)
- [Development environment](#development-environment)
- [Repository layout](#repository-layout)
- [Checks](#checks)
- [Tests and golden images](#tests-and-golden-images)
- [Conformance vectors](#conformance-vectors)
- [Lucide icons](#lucide-icons)
- [Fonts](#fonts)
- [Code conventions](#code-conventions)
- [Documentation and changelogs](#documentation-and-changelogs)
- [Pull requests](#pull-requests)
- [Release process](#release-process)

## Before you start

- **Design changes start in [OITO2 UI](https://github.com/oito2/oito2_ui).** Colors, radii, heights, strings and behavior are defined there and reach this repository through its specification and conformance vectors; this project never invents a color, a radius or a height.
- Open an issue before a large change, so the approach can be agreed first.
- By contributing you agree that your code is licensed under the GPL-3.0-or-later and your documentation under the CC BY-SA 4.0, like the rest of the project, and you follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Development environment

1. Install [rustup](https://rustup.rs). The repository pins Rust **1.99.0** with `rustfmt` and `clippy` in `rust-toolchain.toml`; rustup installs it on the first `cargo` call.
2. On Linux, install the development files the build needs (the CI installs the same ones):

   ```bash
   sudo apt install libxkbcommon-dev libglib2.0-dev
   ```

3. Install [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) for the dependency check, and the minimum supported Rust version for the MSRV check:

   ```bash
   cargo install --locked cargo-deny
   rustup toolchain install 1.97 --profile minimal
   ```

4. Clone and run the showcase:

   ```bash
   git clone https://github.com/oito2/oito2_ui_iced.git
   cd oito2_ui_iced
   cargo run -p oito2_ui_iced_showcase
   ```

The [prerequisites page](docs/en/getting-started/prerequisites.md) has the details per system.

## Repository layout

| Path | Contents |
|---|---|
| `crates/oito2_ui_iced` | Core crate: theme, tokens, fonts, icons, focus, overlay, widgets, window chrome |
| `crates/oito2_ui_iced_settings`, `_themes`, `_syntax`, `_extras`, `_files` | Satellite crates |
| `crates/oito2_ui_iced_test_utils` | Test helpers (not published): simulator settings, snapshot pixels, the `golden!` macro, the runner of the conformance vectors |
| `apps/showcase` | The showcase app (`oito2_ui_iced_showcase`) |
| `examples/desktop` | `oito2_ui_iced_desktop_example`: the code of the desktop [recipes](docs/en/guides/recipes/index.md) (tray icon, notifications, autostart) |
| `tools/sync-conformance.sh` | Copies the conformance vectors of an OITO2 UI release |
| `tools/icons` | `oito2_ui_iced_icons`: generates the Lucide icon module |
| `tools/gen_docs` | `oito2_ui_iced_gen_docs`: generates the API reference of the showcase |
| `tools/fonts` | `make_instances.py`: the static font instances |
| `docs/en`, `docs/pt-br` | This documentation, in English and Brazilian Portuguese |

## Checks

Run every check before opening a pull request; the CI runs the same ones on Linux, and the tests also on Windows and macOS.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
cargo deny check
cargo run -p oito2_ui_iced_gen_docs --locked -- --check
ICED_TEST_BACKEND=tiny-skia cargo test --workspace --all-features --locked
cargo +1.97 check --workspace --all-features --locked
```

Code that differs per platform is also linted for Windows and macOS (add the targets once with `rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin`):

```bash
cargo clippy --workspace --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings
cargo clippy --workspace --all-features --locked --target aarch64-apple-darwin -- -D warnings
```

Linking the test binaries of a crate that depends on all of Iced takes a lot of memory. On a machine with 16 GB of RAM or less, limit the parallel jobs, for example with `-j 6`.

## Tests and golden images

- **One test binary per crate.** Integration tests live in `crates/<crate>/tests/all/main.rs`, which declares one module per area (`tests/all/<area>.rs`). Never add a top-level `tests/<name>.rs`: each one is a separate binary linked with all of Iced.
- **Behavior tests** use the `iced_test` simulator: clicks, typed text, Tab and Enter. Keyboard traversal runs through the `focus::navigation` widget, so the simulator exercises it.
- **Golden images** live in `crates/*/tests/goldens/<name>-<renderer>.png` and are compared with a 0.5 % tolerance by the `golden!` macro of `oito2_ui_iced_test_utils`. Always run the tests with `ICED_TEST_BACKEND=tiny-skia`, the renderer the goldens are made with.
- A **missing golden fails** the test. Create or refresh goldens with `OITO2_UPDATE_GOLDENS=1`, then **look at every new or changed image** before committing it.
- A failing golden writes `<name>.actual.png` next to it (ignored by Git); the CI uploads these files as an artifact.
- **Fonts in tests** are the embedded static instances (family `OITO2 Inter`), so a copy of Inter installed on the system never changes the result.
- Every fix of observable behavior gets a regression test that fails without the fix.

## Conformance vectors

The vectors in `crates/*/tests/vectors/` are copies of the `conformance/` folder of an OITO2 UI release and are never edited by hand. Copy them from an `oito2_ui` checkout that has the release tag:

```bash
tools/sync-conformance.sh <path to oito2_ui> <tag>
```

`tests/all/conformance.rs` of each crate lists its suites with the function that answers each one, and every case must pass. See [Conformance and generators](docs/en/architecture/parity-and-generators.md).

## Lucide icons

`crates/oito2_ui_iced/src/icon/lucide.rs` is generated and never edited by hand. Generate it from a Lucide checkout at the release tag OITO2 UI uses (recorded in `tools/icons/source.json`):

```bash
cargo run -p oito2_ui_iced_icons -- generate <path to lucide>
cargo run -p oito2_ui_iced_icons -- check <path to lucide>
```

## Fonts

The embedded fonts are static instances of the variable fonts, made by `tools/fonts/make_instances.py` (requires `fontTools`):

```bash
python3 tools/fonts/make_instances.py <Variable.ttf> <Variable-Italic.ttf> <output dir>
python3 tools/fonts/make_instances.py --jetbrains-mono <Variable.ttf> <Variable-Italic.ttf> <output dir>
```

Never embed a variable font: the Iced text stack matches faces by exact weight, so the other weights would fall back to a system font.

## Code conventions

- Every hand-written `.rs` file starts with the GPL-3.0 header `Copyright (C) 2026  OITO2`, as in `crates/oito2_ui_iced/src/lib.rs`.
- Comments are in English and describe what the code does.
- Every public item has rustdoc (`#![deny(missing_docs)]`).
- The workspace lints forbid `unsafe` code and deny `unwrap`, `panic!` and `todo!`; `clippy.toml` relaxes them only inside `#[test]` functions, so test helpers use `assert!`.
- Public type names carry no `Oito2` prefix. Style classes are enums with the OITO2 variants plus `Custom(StyleFn)`, and implement `From<StyleFn>`.
- Verify every Iced call against Iced **0.14**: the API changed a lot between 0.12, 0.13 and 0.14. Code from other projects is never copied into this GPL project.

## Documentation and changelogs

- A change to a public API or to user-visible behavior updates the documentation in the same pull request: rustdoc, the showcase page, and `docs/en` and `docs/pt-br` (both trees keep the same files).
- Run `cargo run -p oito2_ui_iced_gen_docs` after changing a public item or its rustdoc: it updates the API reference of the showcase.
- Each published crate has a `CHANGELOG.md` in the [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) format; add user-facing changes under `[Unreleased]` of the crate they touch. The root [`CHANGELOG.md`](CHANGELOG.md) keeps the summary of each release.

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Make the change with its tests, documentation and changelog entry.
3. Run every check of the [Checks](#checks) section.
4. Open a pull request and fill in the template.

## Release process

Every published crate shares the workspace version (`[workspace.package] version` in `Cargo.toml`), and the satellite crates depend on the exact version of `oito2_ui_iced`. Until 1.0.0 the minor version is the minor version of the OITO2 UI specification. Only repository administrators can create, move or delete `v*` tags, and a published version can't change: a bad release is fixed with a new version.

1. Set the new version in `Cargo.toml` (`[workspace.package]` and the `oito2_ui_iced*` entries of `[workspace.dependencies]`), run `cargo check --workspace` to update `Cargo.lock`, change the version in the READMEs, in `docs/` and in the showcase, move the `[Unreleased]` section of each `CHANGELOG.md` to the version with its date, and commit to `main`.
2. With the CI green, tag the commit and push the tag:

   ```bash
   git tag -a vX.Y.Z -m "Release X.Y.Z"
   git push origin vX.Y.Z
   ```

3. The **Release** workflow checks that the tag equals the workspace version and that its commit is on `main`. Once a maintainer approves the `release` environment, it publishes to crates.io, through trusted publishing, the crates whose version isn't there yet, and drafts a GitHub release with the changelog, marked as a pre-release for an `X.Y.Z-alpha.N` version. Publish the draft after reviewing it.

Trusted publishing can only be configured for a crate that already exists on crates.io, so the first version of a new crate is published by hand, before its tag is pushed:

1. Create a short-lived crates.io API token with the `publish-new` and `publish-update` scopes and run `cargo login`.
2. Publish in dependency order, from the release commit:

   ```bash
   cargo publish -p oito2_ui_iced --locked
   cargo publish -p oito2_ui_iced_settings --locked
   cargo publish -p oito2_ui_iced_themes --locked
   cargo publish -p oito2_ui_iced_syntax --locked
   cargo publish -p oito2_ui_iced_extras --locked
   cargo publish -p oito2_ui_iced_files --locked
   ```

3. Revoke the token. On each crate's crates.io page, add a trusted publisher (*Settings → Trusted Publishing*): owner `oito2`, repository `oito2_ui_iced`, workflow `release.yml`, environment `release`.
4. Push the tag as in step 2 above: the workflow finds the versions already published, skips them and drafts the release.
