# Changelog

All notable changes to `oito2_ui_iced_syntax` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The crate is now `oito2_ui_iced_syntax` (it was `oito2_iced_syntax`), at version `0.10.0-alpha.1`.
- `code_block` text is 12 pixels with 18-pixel lines, from the design tokens.
- `code_block` shows code of more than 20,000 characters without syntax colors (`MAX_HIGHLIGHT_LENGTH`, or `CodeBlock::max_highlight_length`), and the code no longer runs under the copy button.

### Fixed

- The scrollbar of `code_block` ends before the rounded corners.
- A view with more than 32 code blocks no longer highlights all of them each time it is built: the cache keeps up to 2 MiB of code.
- Editing plain text in a text editor with `Highlighter` starts again from the changed line.

### Added

- `code_block`: code with the syntax colors of the theme, line numbers, a copy button, horizontal scrolling and right-to-left support; recolors on theme changes without highlighting again.
- `CodeBlock::highlighted_lines`: lines on a tint of the primary color, with a bar along their leading edge.
- `Highlighter` for Iced's `text_editor`, resuming from the changed line.
- `highlight` and `highlight_cached` return runs of tokens with their role.
- `gitignore::Gitignore`: the rules of a gitignore text and the rule that decides a path.
- `Role::of_highlight_js`: the role of a highlight.js scope.
- 28 languages with aliases, through the TextMate grammars of `two-face` on `syntect`.
- `Role` with the 11 token roles of OITO2 UI and the table from TextMate scopes to roles.
- JetBrains Mono embedded as four static faces (Regular, Bold and italics) in the family `OITO2 JetBrains Mono`, with its license.
