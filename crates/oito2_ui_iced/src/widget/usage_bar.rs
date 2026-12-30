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

//! Usage bars: how much of a quota is in use, such as the storage of an
//! account, with a title and a "1.2 GB of 15 GB" label.
//!
//! From [`DEFAULT_WARNING_AT`] of the total the bar and its label take the
//! warning tone, and from [`DEFAULT_DANGER_AT`] the danger tone. Over the
//! quota the bar stays full.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::usage_bar;
//!
//! # fn view<'a>() -> oito2_ui_iced::Element<'a, ()> {
//! usage_bar::usage_bar_bytes(&Localizations::en(), 11_200_000_000, 15_000_000_000)
//!     .title("Storage")
//!     .into()
//! # }
//! ```

use std::borrow::Cow;

use iced::widget::progress_bar;
use iced::widget::text::{IntoFragment, Wrapping};
use iced::widget::{Column, container, text};
use iced::{Color, Length, Point, Size};

use super::arrange::arrange;
use super::info::InfoType;
use super::{progress, styled_text};
use crate::format::{ByteUnits, Format};
use crate::l10n::Localizations;
use crate::tokens::typography;
use crate::{Element, Theme};

/// The fraction from which a bar takes the warning tone, by default.
pub const DEFAULT_WARNING_AT: f64 = 0.7;

/// The fraction from which a bar takes the danger tone, by default.
pub const DEFAULT_DANGER_AT: f64 = 0.9;

/// The tone of a usage bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UsageTone {
    /// Plenty of the quota is left.
    #[default]
    Neutral,
    /// The quota is running out.
    Warning,
    /// The quota is nearly or fully used.
    Danger,
}

impl UsageTone {
    /// The kind of message with the colors of the tone; `None` when neutral.
    fn kind(self) -> Option<InfoType> {
        match self {
            Self::Neutral => None,
            Self::Warning => Some(InfoType::Warning),
            Self::Danger => Some(InfoType::Danger),
        }
    }
}

/// The fraction of `total` that `value` uses: negative for a negative value,
/// above 1 over the quota, and 0 when `total` is not positive.
#[must_use]
pub fn fraction(value: f64, total: f64) -> f64 {
    if total <= 0.0 { 0.0 } else { value / total }
}

/// The part of the bar that is filled for a `fraction`, from 0 to 1.
#[must_use]
pub fn fill(fraction: f64) -> f64 {
    if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The tone of a bar at `fraction`: danger from `danger_at` or over the
/// quota, warning from `warning_at`.
#[must_use]
pub fn tone(fraction: f64, warning_at: f64, danger_at: f64) -> UsageTone {
    if fraction > 1.0 || fraction >= danger_at {
        UsageTone::Danger
    } else if fraction >= warning_at {
        UsageTone::Warning
    } else {
        UsageTone::Neutral
    }
}

/// The height of the bar of a compact usage bar.
const COMPACT_HEIGHT: f32 = 4.0;

/// The space between the title and the label.
const TEXT_GAP: f32 = 8.0;

/// How the default label writes the amounts.
enum Amounts<'a> {
    /// As numbers of the language, or as one percentage when the total is 1.
    Numbers,
    /// As sizes in bytes.
    Bytes(ByteUnits),
    /// With a function of the application.
    Custom(Box<dyn Fn(f64) -> String + 'a>),
}

/// A bar of the fraction `value` of a quota, from 0 to 1, labelled with its
/// percentage in the language of `localizations`. With
/// [`UsageBar::total`], `value` is an amount and the label reads "3 of 5".
pub fn usage_bar<'a>(localizations: &Localizations, value: f64) -> UsageBar<'a> {
    UsageBar {
        localizations: *localizations,
        value,
        total: 1.0,
        amounts: Amounts::Numbers,
        title: None,
        label: None,
        warning_at: DEFAULT_WARNING_AT,
        danger_at: DEFAULT_DANGER_AT,
        compact: false,
    }
}

/// A bar of `used` out of `total` bytes, labelled with both sizes, such as
/// "1.2 GB of 15 GB".
pub fn usage_bar_bytes<'a>(localizations: &Localizations, used: u64, total: u64) -> UsageBar<'a> {
    UsageBar {
        total: total as f64,
        amounts: Amounts::Bytes(ByteUnits::default()),
        ..usage_bar(localizations, used as f64)
    }
}

/// A bar of the part of a quota in use. See [`usage_bar`].
pub struct UsageBar<'a> {
    localizations: Localizations,
    value: f64,
    total: f64,
    amounts: Amounts<'a>,
    title: Option<Cow<'a, str>>,
    label: Option<Cow<'a, str>>,
    warning_at: f64,
    danger_at: f64,
    compact: bool,
}

impl<'a> UsageBar<'a> {
    /// Sets the quota (1 by default, for a value that is a fraction).
    #[must_use]
    pub fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }

    /// Sets the units of the sizes of a [`usage_bar_bytes`] (powers of 1000
    /// by default); it changes nothing in other bars.
    #[must_use]
    pub fn units(mut self, units: ByteUnits) -> Self {
        if let Amounts::Bytes(own) = &mut self.amounts {
            *own = units;
        }
        self
    }

    /// Writes the amounts of the label with `format`.
    #[must_use]
    pub fn format(mut self, format: impl Fn(f64) -> String + 'a) -> Self {
        self.amounts = Amounts::Custom(Box::new(format));
        self
    }

    /// Shows `title`, the name of what is measured, opposite the label.
    #[must_use]
    pub fn title(mut self, title: impl IntoFragment<'a>) -> Self {
        self.title = Some(title.into_fragment());
        self
    }

    /// Replaces the label with the amounts.
    #[must_use]
    pub fn label(mut self, label: impl IntoFragment<'a>) -> Self {
        self.label = Some(label.into_fragment());
        self
    }

    /// Sets the fraction from which the bar takes the warning tone.
    #[must_use]
    pub fn warning_at(mut self, fraction: f64) -> Self {
        self.warning_at = fraction;
        self
    }

    /// Sets the fraction from which the bar takes the danger tone.
    #[must_use]
    pub fn danger_at(mut self, fraction: f64) -> Self {
        self.danger_at = fraction;
        self
    }

    /// Sets whether the bar is thin, over one line of small text, for
    /// navigation rails and side panes (false by default).
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// The text of the default label.
    fn amounts(&self) -> String {
        let format = Format::new(self.localizations.locale().tag());
        let write: &dyn Fn(f64) -> String = match &self.amounts {
            Amounts::Numbers if self.total == 1.0 => {
                let used = fraction(self.value, self.total);
                let used = if used.is_finite() { used } else { 0.0 };

                return format!("{}%", format.decimal(used * 100.0, 0));
            }
            Amounts::Numbers => &|amount| {
                if amount.is_finite() {
                    format.decimal(amount, 3)
                } else {
                    format.number(amount, 0)
                }
            },
            Amounts::Bytes(units) => &|amount| format.bytes(amount as i64, *units, 1),
            Amounts::Custom(custom) => custom,
        };

        self.localizations
            .usage_of(&write(self.value), &write(self.total))
    }
}

/// `title` at the start and `label` at the end of a line. The label takes
/// at most three quarters of the width and the title what is left; each is
/// cut where it does not fit.
fn texts<'a, Message: 'a>(
    title: Option<Element<'a, Message>>,
    label: Element<'a, Message>,
) -> Element<'a, Message> {
    let titled = title.is_some();
    let children = std::iter::once(label).chain(title).collect();

    arrange(children, Length::Fill, move |slots, max| {
        let room = if titled {
            (max.width - TEXT_GAP) * 0.75
        } else {
            max.width
        };
        let label = slots.layout(0, Size::new(room, max.height));
        let label_size = label.size();

        if !titled {
            return iced::advanced::layout::Node::with_children(
                Size::new(max.width, label_size.height),
                vec![label],
            );
        }

        let left = max.width - label_size.width - TEXT_GAP;
        let title = slots.layout(1, Size::new(left, max.height));
        let height = label_size.height.max(title.size().height);
        let center = |node: Size| (height - node.height) / 2.0;
        let label_top = center(label_size);
        let title_top = center(title.size());

        iced::advanced::layout::Node::with_children(
            Size::new(max.width, height),
            vec![
                label.move_to(Point::new(max.width - label_size.width, label_top)),
                title.move_to(Point::new(0.0, title_top)),
            ],
        )
    })
    .into()
}

impl<'a, Message: 'a> From<UsageBar<'a>> for Element<'a, Message> {
    fn from(bar: UsageBar<'a>) -> Self {
        let used = fraction(bar.value, bar.total);
        let kind = tone(used, bar.warning_at, bar.danger_at).kind();
        let label = bar
            .label
            .clone()
            .unwrap_or_else(|| Cow::Owned(bar.amounts()));
        let (title_style, label_style, gap) = if bar.compact {
            (typography::LABEL_SMALL, typography::LABEL_SMALL, 4.0)
        } else {
            (typography::TITLE_SMALL, typography::BODY_SMALL, 6.0)
        };
        let line = |content: Cow<'a, str>, style, color: Box<dyn Fn(&Theme) -> Color + 'a>| {
            container(styled_text(content, style).wrapping(Wrapping::None).style(
                move |theme: &Theme| text::Style {
                    color: Some(color(theme)),
                },
            ))
            .clip(true)
            .into()
        };

        let label = line(
            label,
            label_style,
            Box::new(move |theme| {
                let roles = theme.roles();

                kind.map_or(roles.on_surface_variant, |kind| kind.colors(roles, 0.0).1)
            }),
        );
        let title = bar.title.map(|title| {
            line(
                title,
                title_style,
                Box::new(|theme| theme.roles().on_surface),
            )
        });
        let texts = texts(title, label);

        let mut progress = progress::linear(fill(used) as f32);
        if let Some(kind) = kind {
            progress = progress.class(progress::Class::Custom(Box::new(move |theme: &Theme| {
                progress_bar::Style {
                    bar: kind.color(theme.roles()).into(),
                    ..progress_bar::Catalog::style(theme, &progress::Class::Default)
                }
            })));
        }

        let children = if bar.compact {
            [progress.height(COMPACT_HEIGHT).into(), texts]
        } else {
            [texts, progress.into()]
        };

        Column::with_children(children)
            .spacing(gap)
            .width(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_writes_a_percentage_amounts_or_sizes() {
        let en = Localizations::en();

        assert_eq!(usage_bar(&en, 0.724).amounts(), "72%");
        assert_eq!(usage_bar(&en, f64::NAN).amounts(), "0%");
        assert_eq!(usage_bar(&en, 3.0).total(5.0).amounts(), "3 of 5");
        assert_eq!(
            usage_bar(&en, 3.0)
                .total(5.0)
                .format(|amount| format!("{amount} seats"))
                .amounts(),
            "3 seats of 5 seats"
        );

        let bytes = usage_bar_bytes(&en, 1024, 2048).units(ByteUnits::Iec);
        let format = Format::new("en");
        let size = |bytes| format.bytes(bytes, ByteUnits::Iec, 1);
        assert_eq!(bytes.amounts(), en.usage_of(&size(1024), &size(2048)));
    }

    #[test]
    fn the_fill_stays_inside_the_bar() {
        for (fraction, filled) in [(-0.5, 0.0), (0.25, 0.25), (1.5, 1.0), (f64::NAN, 0.0)] {
            assert!((fill(fraction) - filled).abs() < f64::EPSILON);
        }
    }
}
