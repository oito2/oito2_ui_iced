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

//! The account in use, as a button that opens a menu to switch to another
//! one; made for the leading place of a navigation rail or page.
//!
//! The button shows the avatar with its status, the name, a second line and
//! the count of pending items. Where there are less than [`COMPACT_WIDTH`]
//! pixels, or with [`AccountSwitcher::compact`], it shows only the avatar,
//! with the count over its corner and the name as a tooltip.
//!
//! The menu lists the accounts, with a check mark on the current one, then
//! "Add account" and the actions of the application. As in the other menus,
//! the open state lives in the application. A click, Enter, Space and the
//! Down arrow open the menu.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::widget::account_switcher::{account, account_switcher};
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     MenuOpen(bool),
//!     Switch(usize),
//!     Add,
//! }
//!
//! # fn view<'a>(current: usize, open: bool) -> oito2_ui_iced::Element<'a, Message> {
//! account_switcher(
//!     &Localizations::en(),
//!     [
//!         account("Ana Souza").subtitle("ana@example.com").count(3),
//!         account("Team").subtitle("team@example.com"),
//!     ],
//!     current,
//! )
//! .open(open)
//! .on_open_change(Message::MenuOpen)
//! .on_select(Message::Switch)
//! .on_add(Message::Add)
//! .into()
//! # }
//! ```

use iced::advanced::widget::Id;
use iced::font::Weight;
use iced::widget::text::Wrapping;
use iced::widget::{Column, Row, Space, Stack, button, container};
use iced::{Alignment, Length, Padding};

use super::arrange::adaptive;
use super::avatar::{Avatar, Status, avatar};
use super::helpers::{ReadingDirection, flat_button, text_width};
use super::menu::{self, CustomItem, KeyOpener};
use super::sidebar::count_badge;
use super::{focusable, styled_text, tooltip};
use crate::format::Format;
use crate::icon::{icon, lucide};
use crate::l10n::Localizations;
use crate::theme::text::Class as TextClass;
use crate::tokens::typography::{self, TextStyle};
use crate::tokens::{size, spacing};
use crate::{Element, Theme, appearance};

/// The width below which the button shows only the avatar.
pub const COMPACT_WIDTH: f32 = crate::tokens::layout::ACCOUNT_SWITCHER_COMPACT_WIDTH;

/// The largest count shown in full, by default; larger ones show as "99+".
pub const MAX_COUNT: u32 = 99;

/// The least width of the menu, by default.
pub const MENU_WIDTH: f32 = 280.0;

/// The sides of the avatar in the button, in the compact button and in the
/// menu.
const AVATAR_SIZE: f32 = 32.0;
const COMPACT_AVATAR_SIZE: f32 = 36.0;
const MENU_AVATAR_SIZE: f32 = 28.0;

/// The style of the name in the button.
const NAME: TextStyle = TextStyle {
    weight: Weight::Semibold,
    ..typography::LABEL_LARGE
};

/// An account of a switcher. See [`account`].
#[derive(Debug, Clone)]
pub struct Account {
    name: String,
    subtitle: Option<String>,
    status: Option<Status>,
    count: u32,
    #[cfg(feature = "image")]
    image: Option<iced::widget::image::Handle>,
}

/// An account called `name`, whose initials show in the avatar.
#[must_use]
pub fn account(name: impl Into<String>) -> Account {
    Account {
        name: name.into(),
        subtitle: None,
        status: None,
        count: 0,
        #[cfg(feature = "image")]
        image: None,
    }
}

impl Account {
    /// Shows `subtitle`, such as an email address or a server, below the
    /// name.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Shows `status` on the avatar.
    #[must_use]
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// Sets the number of pending items, such as unread messages; zero, the
    /// default, shows no badge.
    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }

    /// Shows a picture in the avatar, in place of the initials.
    #[cfg(feature = "image")]
    #[must_use]
    pub fn image(mut self, handle: impl Into<iced::widget::image::Handle>) -> Self {
        self.image = Some(handle.into());
        self
    }

    /// The avatar of the account, `size` pixels wide.
    fn avatar(&self, size: f32) -> Avatar {
        let avatar = avatar()
            .name(self.name.clone())
            .size(size)
            .status_maybe(self.status);

        #[cfg(feature = "image")]
        if let Some(image) = &self.image {
            return avatar.image(image.clone());
        }

        avatar
    }

    /// The name in the style `name` over the subtitle, each on one line, cut
    /// where they don't fit.
    fn texts<'a, Message: 'a>(
        &self,
        name: TextStyle,
        direction: ReadingDirection,
    ) -> Column<'a, Message, Theme> {
        let line =
            |content: &str, style| styled_text(content.to_owned(), style).wrapping(Wrapping::None);
        let subtitle = self.subtitle.as_ref().map(|subtitle| {
            container(line(subtitle, typography::BODY_SMALL).class(TextClass::Variant)).clip(true)
        });

        Column::new()
            .push(container(line(&self.name, name).class(TextClass::Default)).clip(true))
            .push(subtitle)
            .align_x(direction.start())
    }
}

/// The switcher of `accounts`, with the one at the index `current` in use,
/// and the texts in the language of `localizations`.
pub fn account_switcher<'a, Message>(
    localizations: &Localizations,
    accounts: impl IntoIterator<Item = Account>,
    current: usize,
) -> AccountSwitcher<'a, Message> {
    AccountSwitcher {
        localizations: *localizations,
        accounts: accounts.into_iter().collect(),
        current,
        open: false,
        on_open_change: None,
        on_select: None,
        on_add: None,
        actions: Vec::new(),
        compact: None,
        max_count: MAX_COUNT,
        menu_width: MENU_WIDTH,
        id: None,
        direction: ReadingDirection::LeftToRight,
    }
}

/// A button with a menu of accounts. See [`account_switcher`].
pub struct AccountSwitcher<'a, Message> {
    localizations: Localizations,
    accounts: Vec<Account>,
    current: usize,
    open: bool,
    on_open_change: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    on_select: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    on_add: Option<Message>,
    actions: Vec<menu::Item<'a, Message>>,
    compact: Option<bool>,
    max_count: u32,
    menu_width: f32,
    id: Option<Id>,
    direction: ReadingDirection,
}

impl<'a, Message> AccountSwitcher<'a, Message> {
    /// Shows or hides the menu.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the closure that turns the requested open state of the menu into
    /// a message. Without it the button is disabled.
    #[must_use]
    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_open_change = Some(Box::new(on_open_change));
        self
    }

    /// Sets the message produced from the index of the account chosen in the
    /// menu; without it the accounts are disabled.
    #[must_use]
    pub fn on_select(mut self, on_select: impl Fn(usize) -> Message + 'a) -> Self {
        self.on_select = Some(Box::new(on_select));
        self
    }

    /// Shows "Add account" after the accounts, and sets its message.
    #[must_use]
    pub fn on_add(mut self, message: Message) -> Self {
        self.on_add = Some(message);
        self
    }

    /// Adds `actions`, such as "Manage accounts", at the end of the menu.
    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = menu::Item<'a, Message>>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// Sets whether the button shows only the avatar, whatever its width.
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = Some(compact);
        self
    }

    /// Sets the largest count shown in full.
    #[must_use]
    pub fn max_count(mut self, max: u32) -> Self {
        self.max_count = max;
        self
    }

    /// Sets the least width of the menu.
    #[must_use]
    pub fn menu_width(mut self, width: f32) -> Self {
        self.menu_width = width;
        self
    }

    /// Sets the widget [`Id`] of the button.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the reading direction, which orders the content and places the
    /// menu.
    #[must_use]
    pub fn direction(mut self, direction: ReadingDirection) -> Self {
        self.direction = direction;
        self
    }
}

/// `count` as a badge shows it, up to `max`; `None` for zero.
fn count_text(localizations: &Localizations, count: u32, max: u32) -> Option<String> {
    let number = |count: u32| Format::new(localizations.locale().tag()).number(f64::from(count), 0);

    match count {
        0 => None,
        count if count > max => Some(format!("{}+", number(max))),
        count => Some(number(count)),
    }
}

/// Draws the text of a container in the main text color.
fn strong(theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(theme.roles().on_surface),
        ..container::Style::default()
    }
}

/// The avatar, the texts, the count and the chevrons of `account`.
fn wide<'a, Message: 'a>(
    account: &Account,
    count: Option<String>,
    direction: ReadingDirection,
) -> Element<'a, Message> {
    let spacing = appearance::spacing();
    let mut parts: Vec<Element<'a, Message>> = vec![
        account.avatar(AVATAR_SIZE).into(),
        container(account.texts(NAME, direction).width(Length::Fill))
            .style(strong)
            .into(),
    ];
    parts.extend(count.map(count_badge));
    parts.push(icon(lucide::CHEVRONS_UP_DOWN).size(size::ICON_SIZE).into());

    container(
        Row::with_children(direction.arrange(parts))
            .spacing(spacing.sm)
            .align_y(Alignment::Center),
    )
    .padding(Padding::from([spacing.xs, spacing.sm]))
    .into()
}

/// The avatar of `account`, with the count over its corner.
fn compact<'a, Message: 'a>(
    account: &Account,
    count: Option<String>,
    direction: ReadingDirection,
) -> Element<'a, Message> {
    let side = COMPACT_AVATAR_SIZE + 2.0 * spacing::XXS;
    let badge = count.map(|count| {
        container(count_badge(count))
            .width(Length::Fill)
            .align_x(direction.arrange([Alignment::Start, Alignment::End])[1])
    });

    container(
        Stack::new()
            .push(container(account.avatar(COMPACT_AVATAR_SIZE)).center(Length::Fill))
            .push(badge)
            .width(side)
            .height(side),
    )
    .into()
}

/// The menu item of `account`, in a menu at least `menu_width` wide.
fn entry<'a, Message: 'a>(
    account: Account,
    checked: bool,
    count: Option<String>,
    menu_width: f32,
    direction: ReadingDirection,
) -> menu::Item<'a, Message> {
    menu::custom_item(move || {
        let spacing = appearance::spacing();
        let badge = count.as_ref().map_or(0.0, |count| {
            text_width::<iced::Renderer>(count, typography::LABEL_SMALL)
                + 2.0 * spacing::XS
                + spacing.sm
        });
        let around = 2.0 * (spacing.md + spacing.xs)
            + badge
            + MENU_AVATAR_SIZE
            + menu::label_gap()
            + spacing.lg
            + size::ICON_SIZE;
        let mark: Element<'a, Message> = if checked {
            container(icon(lucide::CHECK).size(size::ICON_SIZE))
                .style(strong)
                .into()
        } else {
            Space::new()
                .width(size::ICON_SIZE)
                .height(size::ICON_SIZE)
                .into()
        };
        let mut trailing: Vec<Element<'a, Message>> = Vec::new();
        trailing.extend(count.clone().map(count_badge));
        trailing.push(mark);

        CustomItem {
            leading: account.avatar(MENU_AVATAR_SIZE).into(),
            label: container(
                account
                    .texts(typography::BODY_MEDIUM, direction)
                    .push(Space::new().width((menu_width - around).max(0.0))),
            )
            .padding(Padding::from([spacing.sm, 0.0]))
            .into(),
            trailing: Row::with_children(direction.arrange(trailing))
                .spacing(spacing.sm)
                .align_y(Alignment::Center)
                .into(),
        }
    })
}

impl<'a, Message: Clone + 'a> From<AccountSwitcher<'a, Message>> for Element<'a, Message> {
    fn from(switcher: AccountSwitcher<'a, Message>) -> Self {
        let AccountSwitcher {
            localizations,
            accounts,
            current,
            open,
            on_open_change,
            on_select,
            on_add,
            actions,
            compact: only_avatar,
            max_count,
            menu_width,
            id,
            direction,
        } = switcher;

        let account = accounts
            .get(current)
            .cloned()
            .unwrap_or_else(|| account(""));
        let count = |account: &Account| count_text(&localizations, account.count, max_count);
        let request = |open: bool| on_open_change.as_ref().map(|message| message(open));
        let open = open && on_open_change.is_some();
        let toggle = request(!open);

        let button = |content: Element<'a, Message>| {
            let radius = appearance::shape().s;
            let mut control = focusable(
                button(content)
                    .padding(0)
                    .on_press_maybe(toggle.clone())
                    .style(move |theme: &Theme, status| flat_button(theme, status, radius)),
            )
            .radius(radius)
            .enabled(toggle.is_some());

            if let Some(message) = toggle.clone() {
                control = control.on_activate(message);
            }
            if let Some(id) = &id {
                control = control.id(id.clone());
            }

            control
        };
        let wide = || button(wide(&account, count(&account), direction));
        let narrow = || {
            tooltip(
                button(compact(&account, count(&account), direction)),
                account.name.clone(),
            )
        };
        let control: Element<'a, Message> = match only_avatar {
            Some(true) => narrow().into(),
            Some(false) => wide().into(),
            None => adaptive(wide(), narrow(), COMPACT_WIDTH).into(),
        };
        let opener = Element::new(KeyOpener {
            content: control,
            message: if open { None } else { request(true) },
        });

        let extras = on_add.is_some() || !actions.is_empty();
        let mut items: Vec<menu::Item<'a, Message>> = accounts
            .iter()
            .enumerate()
            .map(|(index, account)| {
                entry(
                    account.clone(),
                    index == current,
                    count(account),
                    menu_width,
                    direction,
                )
                .on_press_maybe(on_select.as_ref().map(|message| message(index)))
            })
            .collect();

        if extras {
            items.push(menu::separator());
        }
        if let Some(message) = on_add {
            items.push(
                menu::item(localizations.add_account())
                    .icon(lucide::USER_PLUS)
                    .on_press(message),
            );
        }
        items.extend(actions);

        let mut anchor = menu::anchor(opener, items).open(open).direction(direction);
        if let Some(close) = request(false) {
            anchor = anchor.on_close(close);
        }

        container(anchor)
            .padding(Padding::from([spacing::XXS, appearance::spacing().sm]))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_is_capped_and_zero_shows_nothing() {
        let en = Localizations::en();
        let text = |count| count_text(&en, count, 99);

        assert_eq!(text(0), None);
        assert_eq!(text(99).as_deref(), Some("99"));
        assert_eq!(text(100).as_deref(), Some("99+"));
    }
}
