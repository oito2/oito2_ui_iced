🌐 [Português](../../pt-br/architecture/parity-and-generators.md) | **English** | 🏠 [Index](../index.md)

---

# Conformance and generators

How the behavior stays equal to the OITO2 UI specification, which files are generated, and what the CI runs. Code: `tools/sync-conformance.sh`, `crates/oito2_ui_iced_test_utils/src/conformance.rs`, `tools/icons`, `tools/fonts`, `.github/workflows/`.

## Conformance vectors

OITO2 UI publishes the expected results of its rules as JSON suites in `conformance/`; every SDK runs them. The script copies the suites this repository runs from a release tag:

```bash
tools/sync-conformance.sh <path to oito2_ui> <tag>
```

It reads the files of the tag, so the checkout may be on any branch, and writes the tag and its commit to `crates/oito2_ui_iced/tests/vectors/source.json`. It fails when the release has a suite that neither this repository nor `oito2_ui_platform` runs. The vectors are never edited by hand, and `tests/` stays out of the published packages.

| Crate | Suites |
|---|---|
| `oito2_ui_iced` | `schemes/base`, `schemes/selection`, `color/format-hex`, `color/parse-hex`, `files/mime-icon`, `password/strength` and all of `adaptation`, `collections`, `dates`, `format`, `l10n`, `layout`, `search`, `shortcuts` and `widgets` |
| `oito2_ui_iced_themes` | `schemes/presets` |
| `oito2_ui_iced_syntax` | `syntax/scope-roles`, `files/gitignore-match`, `files/gitignore-trim` |
| `oito2_ui_iced_extras` | `qr/encode` |
| `oito2_ui_iced_files` | `files/accept` |

The other 12 suites (contrast, platform and window buttons) run in the `oito2_ui_platform` repository; a test checks that no suite of `index.json` is left out.

### The table of suites

`tests/all/conformance.rs` of each crate is a table: each suite with the function that answers its cases. The test fails when:

- a case fails;
- a file in `tests/vectors/` has no line in the table, or the reverse.

The message lists the failing cases with their input, the expected and the actual result. A suite answered by layout code in single precision is marked with `single_precision()`, which allows its rounding.

A rule therefore changes in OITO2 UI first, is released there, and reaches this repository with the script.

### Known divergence: syntax tokens

The Flutter SDK highlights code with highlight.js; oito2_ui_iced uses TextMate grammars (`syntect` with the `two-face` grammar set), so token boundaries differ. The tokenization is measured as character agreement with the highlight.js samples in `crates/oito2_ui_iced_syntax/tests/data/highlight_js.json` (at least 60 % per language and 80 % overall) instead of compared exactly.

## Lucide icons

`crates/oito2_ui_iced/src/icon/lucide.rs` holds every Lucide icon as an `Icon` constant (`folder-open` is `FOLDER_OPEN`). It is generated from a Lucide checkout at a release tag — the tag OITO2 UI uses — and never edited by hand:

```bash
cargo run -p oito2_ui_iced_icons -- generate <path to lucide>
cargo run -p oito2_ui_iced_icons -- check <path to lucide>
```

`generate` writes the module, copies the Lucide license next to it (`LICENSE-LUCIDE`) and records the tag and the icon count in `tools/icons/source.json`; `check` exits with status 1 when the module differs. The linker drops the icons an app doesn't use. `icon::Freedesktop` maps freedesktop.org icon names to Lucide icons, as OITO2 UI does.

## Fonts

`tools/fonts/make_instances.py` writes static instances of the Inter and JetBrains Mono variable fonts with fontTools, in the families `OITO2 Inter` and `OITO2 JetBrains Mono`. See [Theme and tokens](./theme-and-tokens.md#fonts) for why static instances are required.

## API reference of the showcase

The showcase shows an API reference at the end of the component pages, generated from the public items and doc comments of the workspace crates into `apps/showcase/src/generated/api_reference.rs` by the `oito2_ui_iced_gen_docs` tool in `tools/gen_docs`. The CI runs it with `--check`, which fails when the file is out of date.

## CI workflows

| Workflow | Trigger | Jobs |
|---|---|---|
| `ci.yml` | Push to `main`, pull requests, manual | **checks**: `cargo fmt`, `cargo clippy` (`-D warnings`), `cargo doc` (`-D warnings`), `cargo deny`, `oito2_ui_iced_gen_docs --check`; **test**: the workspace tests with `ICED_TEST_BACKEND=tiny-skia` on Ubuntu, Windows and macOS (Windows and macOS don't fail the workflow), uploading failing snapshots; **msrv**: `cargo +1.97 check` |
| `conformance.yml` | Push to `main`, pull requests, every Monday, manual | The vectors equal the OITO2 UI release that `source.json` names; weekly and on demand, also the newest release |
| `release.yml` | Push of a `v*` tag | Checks that the tag is the workspace version and is on `main` with its CI passed, builds the packages, publishes to crates.io the crates whose version is not there yet, and drafts the GitHub release |

Actions are pinned by commit SHA, permissions are read-only except where the release needs more, and every job has a timeout. See the [release process](../../../CONTRIBUTING.md#release-process).
