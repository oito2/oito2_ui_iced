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

//! Gitignore files: the rules of a text and which of them decides whether a
//! path is ignored, as Git does.
//!
//! ```
//! use oito2_ui_iced_syntax::gitignore::Gitignore;
//!
//! let gitignore = Gitignore::parse("*.log\n!keep.log\n", false);
//!
//! assert!(gitignore.is_ignored("logs/today.log", false));
//! assert!(!gitignore.is_ignored("logs/keep.log", false));
//! ```

/// The rules of a gitignore text.
#[derive(Debug, Clone, Default)]
pub struct Gitignore {
    rules: Vec<GitignoreRule>,
    ignore_case: bool,
}

/// One rule of a gitignore text.
#[derive(Debug, Clone)]
pub struct GitignoreRule {
    line: usize,
    pattern: String,
    negated: bool,
    directory_only: bool,
    anchored: bool,
    tokens: Option<Vec<Token>>,
}

/// The rule that decides a path. See [`Gitignore::find`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitignoreMatch<'a> {
    /// The position of the rule in [`Gitignore::rules`].
    pub index: usize,
    /// The path that the rule matches: the one asked about or a directory
    /// that holds it.
    pub path: &'a str,
}

/// A part of a compiled pattern. Characters are UTF-16 code units.
#[derive(Debug, Clone, PartialEq)]
enum Token {
    /// One character.
    Unit(u16),
    /// Any character but a slash.
    AnyUnit,
    /// Any run of characters without slashes.
    Run,
    /// Zero or more whole directories, with their slashes.
    Directories,
    /// Everything that is left.
    Rest,
    /// One character in, or out of, a set of ranges.
    Set {
        negated: bool,
        ranges: Vec<(u16, u16)>,
    },
}

const SLASH: u16 = b'/' as u16;
const ASTERISK: u16 = b'*' as u16;
const BACKSLASH: u16 = b'\\' as u16;
const OPEN: u16 = b'[' as u16;
const CLOSE: u16 = b']' as u16;
const COLON: u16 = b':' as u16;
const DASH: u16 = b'-' as u16;

/// Returns `line`, without its line feed, as a rule is read: without one
/// carriage return at the end and without trailing spaces, but for a space
/// after a backslash that escapes it.
#[must_use]
pub fn trim_trailing_spaces(line: &str) -> &str {
    let mut line = line.strip_suffix('\r').unwrap_or(line);

    while let Some(rest) = line.strip_suffix(' ') {
        let backslashes = rest.len() - rest.trim_end_matches('\\').len();

        if backslashes % 2 == 1 {
            break;
        }

        line = rest;
    }

    line
}

impl Gitignore {
    /// Reads the rules of `text`. With `ignore_case`, the ASCII letters of
    /// the patterns match in either case.
    #[must_use]
    pub fn parse(text: &str, ignore_case: bool) -> Self {
        let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
        let rules = text
            .split('\n')
            .enumerate()
            .filter_map(|(index, line)| GitignoreRule::parse(index + 1, line))
            .collect();

        Self { rules, ignore_case }
    }

    /// The rules, in the order of the text; blank lines and comments have
    /// none.
    #[must_use]
    pub fn rules(&self) -> &[GitignoreRule] {
        &self.rules
    }

    /// Finds the rule that decides `path`, relative to the folder of the
    /// gitignore file and with slashes; `None` when no rule matches it. A
    /// path that ends with a slash is a directory whatever `is_directory`.
    ///
    /// The last rule that matches wins, and the content of an ignored
    /// directory is decided by the rule of the directory.
    #[must_use]
    pub fn find<'a>(&self, path: &'a str, is_directory: bool) -> Option<GitignoreMatch<'a>> {
        let is_directory = is_directory || path.ends_with('/');
        let mut parts: Vec<(usize, &str)> = Vec::new();
        let mut start = 0;

        for part in path.split('/') {
            if !part.is_empty() {
                parts.push((start, part));
            }
            start += part.len() + 1;
        }
        if parts.first().is_some_and(|(_, part)| *part == ".") {
            parts.remove(0);
        }

        let first = parts.first()?.0;
        let mut units: Vec<u16> = Vec::new();

        for (depth, (start, part)) in parts.iter().enumerate() {
            if depth > 0 {
                units.push(SLASH);
            }
            units.extend(part.encode_utf16());

            let whole = depth + 1 == parts.len();
            let decided = self
                .rules
                .iter()
                .rposition(|rule| rule.matches(&units, !whole || is_directory, self.ignore_case));

            if let Some(index) = decided
                && (whole || !self.rules[index].negated)
            {
                return Some(GitignoreMatch {
                    index,
                    path: &path[first..start + part.len()],
                });
            }
        }

        None
    }

    /// Whether `path` is ignored. See [`Gitignore::find`].
    #[must_use]
    pub fn is_ignored(&self, path: &str, is_directory: bool) -> bool {
        self.find(path, is_directory)
            .is_some_and(|found| !self.rules[found.index].negated)
    }
}

impl GitignoreRule {
    /// Reads the rule of `line`, the one numbered `number`; `None` for a
    /// blank line or a comment.
    fn parse(number: usize, line: &str) -> Option<Self> {
        let pattern = trim_trailing_spaces(line);

        if pattern.is_empty() || pattern.starts_with('#') {
            return None;
        }

        let (negated, rest) = match pattern.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, pattern),
        };
        let (directory_only, rest) = match rest.strip_suffix('/') {
            Some(rest) => (true, rest),
            None => (false, rest),
        };
        let anchored = rest.contains('/');
        let rest = rest.strip_prefix('/').unwrap_or(rest);
        let tokens = if rest.is_empty() {
            None
        } else {
            compile(&rest.encode_utf16().collect::<Vec<_>>()).map(|mut tokens| {
                if !anchored {
                    tokens.insert(0, Token::Directories);
                }
                tokens
            })
        };

        Some(Self {
            line: number,
            pattern: pattern.to_owned(),
            negated,
            directory_only,
            anchored,
            tokens,
        })
    }

    /// The line of the rule, from 1.
    #[must_use]
    pub fn line(&self) -> usize {
        self.line
    }

    /// The rule as written, without its trailing spaces.
    #[must_use]
    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    /// Whether the rule starts with `!`, so it takes paths back.
    #[must_use]
    pub fn is_negated(&self) -> bool {
        self.negated
    }

    /// Whether the rule ends with `/`, so it matches only directories.
    #[must_use]
    pub fn is_directory_only(&self) -> bool {
        self.directory_only
    }

    /// Whether the rule is relative to the folder of the file, and not a
    /// name at any depth.
    #[must_use]
    pub fn is_anchored(&self) -> bool {
        self.anchored
    }

    /// Whether the pattern is well formed; an invalid rule matches nothing.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.tokens.is_some()
    }

    /// Whether the rule matches the whole of `path`.
    fn matches(&self, path: &[u16], is_directory: bool, ignore_case: bool) -> bool {
        if self.directory_only && !is_directory {
            return false;
        }

        self.tokens
            .as_ref()
            .is_some_and(|tokens| matches_whole(tokens, path, ignore_case))
    }
}

/// Compiles a pattern without its `!` and its outer slashes; `None` when it
/// is malformed.
fn compile(pattern: &[u16]) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut at = 0;

    while let Some(&unit) = pattern.get(at) {
        match unit {
            ASTERISK => {
                let end = at + pattern[at..].iter().take_while(|u| **u == ASTERISK).count();
                let whole_part = end - at == 2 && (at == 0 || pattern[at - 1] == SLASH);

                match pattern.get(end) {
                    Some(&SLASH) if whole_part => {
                        tokens.push(Token::Directories);
                        at = end + 1;
                        continue;
                    }
                    None if whole_part => tokens.push(Token::Rest),
                    _ => tokens.push(Token::Run),
                }
                at = end;
            }
            BACKSLASH => {
                tokens.push(Token::Unit(*pattern.get(at + 1)?));
                at += 2;
            }
            OPEN => {
                let (set, end) = compile_set(pattern, at + 1)?;
                tokens.push(set);
                at = end;
            }
            _ => {
                tokens.push(if unit == u16::from(b'?') {
                    Token::AnyUnit
                } else {
                    Token::Unit(unit)
                });
                at += 1;
            }
        }
    }

    Some(tokens)
}

/// Compiles the bracket expression whose content starts at `at`, and
/// returns it with the position after its `]`.
fn compile_set(pattern: &[u16], mut at: usize) -> Option<(Token, usize)> {
    let negated =
        matches!(pattern.get(at), Some(&u) if u == u16::from(b'!') || u == u16::from(b'^'));
    if negated {
        at += 1;
    }

    let start = at;
    let mut ranges = Vec::new();

    loop {
        let mut unit = *pattern.get(at)?;

        if unit == CLOSE && at > start {
            return Some((Token::Set { negated, ranges }, at + 1));
        }

        if unit == OPEN && pattern.get(at + 1) == Some(&COLON) {
            let name = &pattern[at + 2..];
            let length = name.windows(2).position(|pair| pair == [COLON, CLOSE])?;
            ranges.extend_from_slice(class(&String::from_utf16_lossy(&name[..length]))?);
            at += 2 + length + 2;
            continue;
        }

        if unit == BACKSLASH {
            at += 1;
            unit = *pattern.get(at)?;
        }
        at += 1;

        let mut last = unit;

        if pattern.get(at) == Some(&DASH) && pattern.get(at + 1).is_some_and(|u| *u != CLOSE) {
            at += 1;
            last = pattern[at];
            if last == BACKSLASH {
                at += 1;
                last = *pattern.get(at)?;
            }
            at += 1;
        }

        if last >= unit {
            ranges.push((unit, last));
        }
    }
}

/// The ranges of the POSIX character class `name`.
fn class(name: &str) -> Option<&'static [(u16, u16)]> {
    Some(match name {
        "alnum" => &[(0x30, 0x39), (0x41, 0x5A), (0x61, 0x7A)],
        "alpha" => &[(0x41, 0x5A), (0x61, 0x7A)],
        "blank" => &[(0x20, 0x20), (0x09, 0x09)],
        "cntrl" => &[(0x00, 0x1F), (0x7F, 0x7F)],
        "digit" => &[(0x30, 0x39)],
        "graph" => &[(0x21, 0x7E)],
        "lower" => &[(0x61, 0x7A)],
        "print" => &[(0x20, 0x7E)],
        "punct" => &[(0x21, 0x2F), (0x3A, 0x40), (0x5B, 0x60), (0x7B, 0x7E)],
        "space" => &[(0x20, 0x20), (0x09, 0x0D)],
        "upper" => &[(0x41, 0x5A)],
        "xdigit" => &[(0x30, 0x39), (0x41, 0x46), (0x61, 0x66)],
        _ => return None,
    })
}

/// `unit` with the case of an ASCII letter inverted.
fn other_case(unit: u16) -> u16 {
    match unit {
        0x41..=0x5A => unit + 0x20,
        0x61..=0x7A => unit - 0x20,
        _ => unit,
    }
}

/// Whether `tokens` match the whole of `path`, in time proportional to the
/// length of both.
fn matches_whole(tokens: &[Token], path: &[u16], ignore_case: bool) -> bool {
    // Whether the tokens so far match the path up to each position.
    let mut reached = vec![false; path.len() + 1];
    reached[0] = true;
    let mut next = vec![false; path.len() + 1];

    for token in tokens {
        next.fill(false);

        match token {
            Token::Run => {
                let mut open = false;

                for at in 0..=path.len() {
                    open = reached[at] || (open && path[at - 1] != SLASH);
                    next[at] = open;
                }
            }
            Token::Directories => {
                let mut open = false;

                for at in 0..=path.len() {
                    next[at] = reached[at] || (open && path[at - 1] == SLASH);
                    open |= reached[at];
                }
            }
            Token::Rest => {
                next[path.len()] = reached.contains(&true);
            }
            Token::Unit(_) | Token::AnyUnit | Token::Set { .. } => {
                for (at, unit) in path.iter().enumerate() {
                    next[at + 1] = reached[at] && token.matches_unit(*unit, ignore_case);
                }
            }
        }

        std::mem::swap(&mut reached, &mut next);
    }

    reached[path.len()]
}

impl Token {
    /// Whether a token of one character matches `unit`.
    fn matches_unit(&self, unit: u16, ignore_case: bool) -> bool {
        let either = |matches: &dyn Fn(u16) -> bool| {
            matches(unit) || (ignore_case && matches(other_case(unit)))
        };

        match self {
            Token::Unit(own) => either(&|unit| unit == *own),
            Token::AnyUnit => unit != SLASH,
            Token::Set { negated, ranges } => {
                let within = |unit| {
                    ranges
                        .iter()
                        .any(|(first, last)| (*first..=*last).contains(&unit))
                };

                unit != SLASH && either(&within) != *negated
            }
            Token::Run | Token::Directories | Token::Rest => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_asterisks_stay_fast_on_long_paths() {
        let gitignore = Gitignore::parse(&format!("{}b", "*a".repeat(50)), false);

        assert!(!gitignore.is_ignored(&"a".repeat(5_000), false));
    }

    #[test]
    fn the_match_names_the_ignored_directory() {
        let gitignore = Gitignore::parse("logs/\n!logs/keep.log", false);
        let found = gitignore.find("./logs//keep.log", false);

        assert_eq!(
            found,
            Some(GitignoreMatch {
                index: 0,
                path: "logs"
            })
        );
        assert_eq!(gitignore.find("", true), None);
    }
}
