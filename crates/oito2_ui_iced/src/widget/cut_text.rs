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
//! Text that ends with an ellipsis where it does not fit.

use std::borrow::Cow;

use iced::advanced::layout::{self, Layout};
use iced::advanced::text::{self, paragraph::Plain};
use iced::advanced::widget::text::{self as native, Format};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Renderer as _, renderer};
use iced::{Color, Element, Length, Pixels, Rectangle, Size, mouse};
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

use crate::Theme;
use crate::tokens::typography::TextStyle;

type Paragraph = <iced::Renderer as text::Renderer>::Paragraph;

/// What a cut text ends with.
const ELLIPSIS: &str = "\u{2026}";

/// The joiner that makes one sign of two.
const JOINER: char = '\u{200d}';

/// The largest difference between two lengths that counts as equal.
const TOLERANCE: f32 = 0.1;

/// `content` in `style`, in the text color of its parent, on up to `lines`
/// lines; what does not fit gives way to an ellipsis.
pub(crate) fn cut_text<'a>(
    content: impl Into<Cow<'a, str>>,
    style: TextStyle,
    lines: usize,
) -> CutText<'a> {
    CutText {
        content: content.into(),
        style,
        lines,
        align: text::Alignment::Default,
        reserve: 0.0,
        color: None,
    }
}

/// The color of a text in a theme.
type ColorFn<'a> = Box<dyn Fn(&Theme) -> Color + 'a>;

/// A text cut where it does not fit. See [`cut_text`].
pub(crate) struct CutText<'a> {
    content: Cow<'a, str>,
    style: TextStyle,
    lines: usize,
    align: text::Alignment,
    reserve: f32,
    color: Option<ColorFn<'a>>,
}

impl<'a> CutText<'a> {
    /// Sets the alignment of the lines.
    pub(crate) fn align_x(mut self, align: impl Into<text::Alignment>) -> Self {
        self.align = align.into();
        self
    }

    /// Leaves `width` free for what comes after the text in its row.
    #[cfg(feature = "svg")]
    pub(crate) fn reserve(mut self, width: f32) -> Self {
        self.reserve = width;
        self
    }

    /// Sets the color of the text.
    pub(crate) fn color(mut self, color: impl Fn(&Theme) -> Color + 'a) -> Self {
        self.color = Some(Box::new(color));
        self
    }

    /// The wrapping for the number of lines.
    fn wrapping(&self) -> text::Wrapping {
        if self.lines > 1 {
            text::Wrapping::WordOrGlyph
        } else {
            text::Wrapping::None
        }
    }

    /// Whether `content` fits in `width`.
    fn fits(&self, content: &str, width: f32) -> bool {
        let line_height = self.style.scaled_line_height();
        let size = measure::<Paragraph>(text::Text {
            content,
            bounds: Size::new(width, f32::INFINITY),
            size: Pixels(self.style.scaled_size()),
            line_height: text::LineHeight::Absolute(Pixels(line_height)),
            font: crate::font::inter(self.style.weight),
            align_x: text::Alignment::Default,
            align_y: iced::alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: self.wrapping(),
        });

        size.width <= width + TOLERANCE
            && size.height <= self.lines as f32 * line_height + TOLERANCE
    }

    /// The longest start of the content that fits in `width` with an
    /// ellipsis, or the whole content when it fits.
    fn cut(&self, width: f32) -> String {
        if width.is_infinite() && self.lines == 1 || self.fits(&self.content, width) {
            return self.content.to_string();
        }

        let ends = ends(&self.content);
        let with_ellipsis = |end: usize| format!("{}{ELLIPSIS}", self.content[..end].trim_end());
        // The ends before `fitting` fit, and the ones from `over` do not.
        let (mut fitting, mut over) = (0, ends.len());

        while fitting < over {
            let middle = usize::midpoint(fitting, over);

            if self.fits(&with_ellipsis(ends[middle]), width) {
                fitting = middle + 1;
            } else {
                over = middle;
            }
        }

        with_ellipsis(fitting.checked_sub(1).map_or(0, |index| ends[index]))
    }
}

/// The size that `text` takes.
fn measure<P: text::Paragraph>(text: text::Text<&str, P::Font>) -> Size {
    P::with_text(text).min_bounds()
}

/// The places where `content` can be cut: before each character that does
/// not join the one before it.
fn ends(content: &str) -> Vec<usize> {
    let mut joined = true;

    content
        .char_indices()
        .filter_map(|(index, character)| {
            let together = joined
                || character == JOINER
                || character.general_category_group() == GeneralCategoryGroup::Mark;
            joined = character == JOINER;

            (!together).then_some(index)
        })
        .collect()
}

/// The tree state of a [`CutText`].
#[derive(Default)]
struct State {
    paragraph: Plain<Paragraph>,
    /// The content, the width and the scaled style of the last cut.
    measured: Option<(String, f32, TextStyle)>,
    /// The text the last cut left.
    shown: String,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for CutText<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        let limits = limits.shrink(Size::new(self.reserve, 0.0));
        let width = limits.max().width;
        let style = TextStyle {
            size: self.style.scaled_size(),
            line_height: self.style.scaled_line_height(),
            ..self.style
        };
        let known = state
            .measured
            .as_ref()
            .is_some_and(|(content, at, in_style)| {
                *content == self.content && *at == width && *in_style == style
            });

        if !known {
            state.shown = self.cut(width);
            state.measured = Some((self.content.to_string(), width, style));
        }

        native::layout(
            &mut state.paragraph,
            renderer,
            &limits,
            &state.shown,
            Format {
                width: Length::Shrink,
                height: Length::Shrink,
                size: Some(Pixels(style.size)),
                font: Some(crate::font::inter(style.weight)),
                line_height: text::LineHeight::Absolute(Pixels(style.line_height)),
                align_x: self.align,
                align_y: iced::alignment::Vertical::Top,
                shaping: text::Shaping::default(),
                wrapping: self.wrapping(),
            },
        )
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.content);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        defaults: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let paint = |renderer: &mut iced::Renderer| {
            native::draw(
                renderer,
                defaults,
                bounds,
                tree.state.downcast_ref::<State>().paragraph.raw(),
                native::Style {
                    color: self.color.as_ref().map(|color| color(theme)),
                },
                viewport,
            );
        };

        // Less room than the ellipsis needs.
        if tree
            .state
            .downcast_ref::<State>()
            .paragraph
            .min_bounds()
            .width
            > bounds.width + TOLERANCE
        {
            if let Some(clip) = bounds.intersection(viewport) {
                renderer.with_layer(clip, paint);
            }
        } else {
            paint(renderer);
        }
    }
}

impl<'a, Message: 'a> From<CutText<'a>> for Element<'a, Message, Theme> {
    fn from(text: CutText<'a>) -> Self {
        Element::new(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::typography;

    fn label(content: &str) -> CutText<'_> {
        cut_text(content, typography::LABEL_LARGE, 1)
    }

    #[test]
    fn a_text_that_fits_stays_whole() {
        assert_eq!(label("Settings").cut(200.0), "Settings");
        assert_eq!(label("Settings").cut(f32::INFINITY), "Settings");
    }

    #[test]
    fn a_long_text_keeps_the_longest_start_that_fits() {
        let text = label("The settings of the application");
        let cut = text.cut(100.0);
        let start = cut.strip_suffix(ELLIPSIS).expect("an ellipsis");

        assert!(!start.is_empty() && text.content.starts_with(start));
        assert!(text.fits(&cut, 100.0));
        assert!(!start.ends_with(' '));
        assert_eq!(text.cut(1.0), ELLIPSIS);
    }

    #[test]
    fn two_lines_take_more_than_one() {
        let content = "The settings of the application and of every window it has";
        let one = cut_text(content, typography::BODY_SMALL, 1).cut(120.0);
        let two = cut_text(content, typography::BODY_SMALL, 2).cut(120.0);

        assert!(two.len() > one.len());
        assert!(two.ends_with(ELLIPSIS));
    }

    #[test]
    fn a_character_keeps_its_marks() {
        assert_eq!(ends("e\u{301}a"), [3]);
        assert_eq!(ends("\u{1f468}\u{200d}\u{1f469}b"), [11]);
    }
}
