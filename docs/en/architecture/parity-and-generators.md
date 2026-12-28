🌐 [Português](../../pt-br/architecture/parity-and-generators.md) | **English** | 🏠 [Index](../index.md)

---

# Conformance and generators

How the behavior stays equal to the oito2_ui specification, which files are generated, and what the CI runs. Code: `tools/sync-conformance.sh`, `crates/oito2_ui_iced_test_utils/src/conformance.rs`, `tools/icons`, `tools/fonts`, `.github/workflows/`.

## Conformance vectors

oito2_ui publishes the expected results of its rules as JSON suites in `conformance/`; every SDK runs them. The script copies the suites this repository runs from a release tag:

```bash
tools/sync-conformance.sh <path to oito2_ui> <tag>
```

It reads the files of the tag, so the checkout may be on any branch, and writes the tag and its commit to `crates/oito2_ui_iced/tests/vectors/source.json`. The vectors are never edited by hand, and `tests/` stays out of the published packages.

| Crate | Suites |
|---|---|
| `oito2_ui_iced` | `schemes/base`, `schemes/selection`, `color/format-hex`, `color/parse-hex`, `files/mime-icon`, `password/strength` and all of `dates`, `format`, `l10n`, `layout`, `search`, `shortcuts` and `widgets` |
| `oito2_ui_iced_themes` | `schemes/presets` |
| `oito2_ui_iced_syntax` | `syntax/scope-roles`, `files/gitignore-match`, `files/gitignore-trim` |
| `oito2_ui_iced_extras` | `qr/encode` |
| `oito2_ui_iced_files` | `files/accept` |

The other 12 suites (contrast, platform and window buttons) run in the `oito2_ui_platform` repository; a test checks that no suite of `index.json` is left out.

### Pending cases

`tests/all/conformance.rs` of each crate is a table: each suite with the function that answers its cases and, while the port is under way, the cases that don't pass yet and the phase that solves them. The test fails when:

- a case outside the list fails;
- a case of the list passes, so the list never gets out of date;
- a file in `tests/vectors/` has no line in the table, or the reverse.

The message lists every failing case with its input, the expected and the actual result, and the case numbers in the form the table takes. `Suite::missing` marks a suite that nothing in the crate answers yet; its cases are not run.

A rule therefore changes in oito2_ui first, is released there, and reaches this repository with the script.

### Known divergence: syntax tokens

The Flutter SDK highlights code with highlight.js; oito2_ui_iced uses TextMate grammars (`syntect` with the `two-face` grammar set), so token boundaries differ. The tokenization is measured as character agreement with the highlight.js samples in `crates/oito2_ui_iced_syntax/tests/data/highlight_js.json` (at least 60 % per language and 80 % overall) instead of compared exactly.

## Lucide icons

`crates/oito2_ui_iced/src/icon/lucide.rs` holds every Lucide icon as an `Icon` constant (`folder-open` is `FOLDER_OPEN`). It is generated from a Lucide checkout at a release tag — the tag oito2_ui uses — and never edited by hand:

```bash
cargo run -p oito2_ui_iced_icons -- generate <path to lucide>
cargo run -p oito2_ui_iced_icons -- check <path to lucide>
```

`generate` writes the module, copies the Lucide license next to it (`LICENSE-LUCIDE`) and records the tag and the icon count in `tools/icons/source.json`; `check` exits with status 1 when the module differs. The linker drops the icons an app doesn't use. `icon::Freedesktop` maps freedesktop.org icon names to Lucide icons, as oito2_ui does.

## Fonts

`tools/fonts/make_instances.py` writes static instances of the Inter and JetBrains Mono variable fonts with fontTools, in the families `OITO2 Inter` and `OITO2 JetBrains Mono`. See [Theme and tokens](./theme-and-tokens.md#fonts) for why static instances are required.

## API reference of the showcase

The showcase shows an API reference at the end of the component pages, generated from the public items and doc comments of the workspace crates into `apps/showcase/src/generated/api_reference.rs` by the `oito2_ui_iced_gen_docs` tool in `tools/gen_docs`. The CI runs it with `--check`, which fails when the file is out of date.

## CI workflows

| Workflow | Trigger | Jobs |
|---|---|---|
| `ci.yml` | Push to `main`, pull requests, manual | **checks**: `cargo fmt`, `cargo clippy` (`-D warnings`), `cargo doc` (`-D warnings`), `cargo deny`, `oito2_ui_iced_gen_docs --check`; **test**: the workspace tests with `ICED_TEST_BACKEND=tiny-skia` on Ubuntu, Windows and macOS (Windows and macOS don't fail the workflow), uploading failing snapshots; **msrv**: `cargo +1.97 check` |
| `conformance.yml` | Push to `main`, pull requests, every Monday, manual | The vectors equal the oito2_ui release that `source.json` names; weekly and on demand, also the newest release |

Actions are pinned by commit SHA, permissions are read-only and every job has a timeout. There is no release workflow yet.
