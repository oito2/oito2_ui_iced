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

//! The keyboard shortcuts of an application, searchable and grouped: a view
//! for a settings page and a dialog.
//!
//! Each command with a shortcut is a row with its label, its description and
//! its shortcuts, under the heading of its group; commands without a group
//! go under the localized "General". Groups follow the order in which they
//! first appear and rows the order of the commands. Disabled commands stay
//! in place, dimmed. From [`WIDE_WIDTH`] on, the groups take two columns.
//!
//! Typing keeps the commands whose label, description, group, keywords and
//! key names, such as `Ctrl` or `F1`, contain every word, ignoring case and
//! accents. The Down arrow moves the focus from the search field to the
//! rows, and the Up arrow back; the rows scroll to show the focused one.
//!
//! ```no_run
//! use oito2_ui_iced::l10n::Localizations;
//! use oito2_ui_iced::shortcuts::Command;
//! use oito2_ui_iced::widget::shortcuts_help;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Save,
//!     HelpQuery(String),
//!     CloseHelp,
//! }
//!
//! # fn view<'a>(
//! #     content: oito2_ui_iced::Element<'a, Message>,
//! #     help_open: bool,
//! #     commands: &[&Command<Message>],
//! #     query: &str,
//! # ) -> oito2_ui_iced::Element<'a, Message> {
//! shortcuts_help::shortcuts_help_dialog(
//!     content,
//!     &Localizations::en(),
//!     help_open,
//!     commands,
//!     query,
//!     Message::HelpQuery,
//!     Message::CloseHelp,
//! )
//! .into()
//! # }
//! ```

/// The narrowest width of the view that shows two columns, in logical
/// pixels.
pub const WIDE_WIDTH: f32 = crate::tokens::layout::COMPACT_BREAKPOINT;

/// The largest width of the dialog, in logical pixels.
pub const MAX_WIDTH: f32 = crate::tokens::layout::SHORTCUTS_HELP_MAX_WIDTH;

/// The largest height of the dialog, in logical pixels.
pub const MAX_HEIGHT: f32 = 600.0;

#[cfg(feature = "svg")]
pub use self::help::{ShortcutsHelp, ShortcutsHelpDialog, shortcuts_help, shortcuts_help_dialog};

#[cfg(feature = "svg")]
mod help {
    use std::borrow::Cow;
    use std::time::Duration;

    use iced::advanced::layout::{self, Layout};
    use iced::advanced::widget::operation::{self, Focusable, Operation, TextInput};
    use iced::advanced::widget::{Id, Tree, Widget, tree};
    use iced::advanced::{Clipboard, Shell, overlay, renderer};
    use iced::keyboard::{self, key};
    use iced::widget::text::{self, IntoFragment};
    use iced::widget::{Column, Row, container, scrollable};
    use iced::{Alignment, Event, Length, Padding, Point, Rectangle, Size, Vector, mouse, window};

    use super::{MAX_HEIGHT, MAX_WIDTH, WIDE_WIDTH};
    use crate::collections::{fold_text, is_space};
    use crate::l10n::Localizations;
    use crate::shortcuts::{Command, OperatingSystem, Shortcut};
    use crate::theme::DISABLED_CONTENT_OPACITY;
    use crate::theme::text::Class as TextClass;
    use crate::tokens::{size, spacing, typography};
    use crate::widget::arrange::{Arrange, arrange};
    use crate::widget::button::close_button;
    use crate::widget::command_palette::arrow_step;
    use crate::widget::dialog;
    use crate::widget::dialog::layer::{Inset, Layer, Placement, Surface};
    use crate::widget::highlighted_text::highlighted_text;
    use crate::widget::host::{Effects, Host, Msg, Reconcile, Signal, Target};
    use crate::widget::reveal::{ScrollTo, reveal_offset};
    use crate::widget::search::search_field;
    use crate::widget::shortcut_label::shortcut_label;
    use crate::widget::{Minimum, focusable, min_size, styled_text};
    use crate::{Element, Theme, appearance};

    /// The widget id of the rows, apart from the search field.
    const ROWS_ID: &str = "oito2-shortcuts-help-rows";

    /// The widget id of every row.
    const ROW_ID: &str = "oito2-shortcuts-help-row";

    /// The largest width of the shortcuts of a row.
    const SHORTCUTS_MAX_WIDTH: f32 = 220.0;

    /// A command as the help shows it.
    #[derive(Debug, Clone)]
    struct Entry {
        label: String,
        description: Option<String>,
        group: Option<String>,
        keywords: Vec<String>,
        shortcuts: Vec<Shortcut>,
        enabled: bool,
    }

    impl Entry {
        /// The entry of `command`, or `None` when it has no shortcut.
        fn new<C>(command: &Command<C>) -> Option<Self> {
            let shortcuts: Vec<Shortcut> = command.shortcuts().cloned().collect();

            (!shortcuts.is_empty()).then(|| Self {
                label: command.label.clone(),
                description: command.description.clone(),
                group: command.group.clone(),
                keywords: command.keywords.clone(),
                shortcuts,
                enabled: command.enabled,
            })
        }

        /// The folded text the search looks in, with the key names of `os`.
        fn searchable(&self, os: OperatingSystem) -> String {
            let mut words: Vec<String> = std::iter::once(&self.label)
                .chain(&self.description)
                .chain(&self.group)
                .chain(&self.keywords)
                .cloned()
                .collect();

            for shortcut in &self.shortcuts {
                words.push(shortcut.label(os));
                words.extend(shortcut.chords().iter().flat_map(|chord| chord.parts(os)));
            }

            fold_text(&words.join(" "))
        }
    }

    /// Keeps the `entries` that contain every word of `query` on `os`,
    /// grouped in the order in which the groups first appear.
    fn grouped(
        entries: Vec<Entry>,
        query: &str,
        os: OperatingSystem,
    ) -> Vec<(Option<String>, Vec<Entry>)> {
        let query = fold_text(query);
        let words: Vec<&str> = query
            .split(is_space)
            .filter(|word| !word.is_empty())
            .collect();
        let mut groups: Vec<(Option<String>, Vec<Entry>)> = Vec::new();

        for entry in entries {
            if !words.is_empty() {
                let text = entry.searchable(os);

                if !words.iter().all(|word| text.contains(word)) {
                    continue;
                }
            }

            match groups.iter_mut().find(|(group, _)| *group == entry.group) {
                Some((_, rows)) => rows.push(entry),
                None => groups.push((entry.group.clone(), vec![entry])),
            }
        }

        groups
    }

    /// How many of the items go in the first of two columns: up to the
    /// heading nearest the middle, or half of them when there is a single
    /// group. `headings` tells which items are headings.
    fn split(headings: &[bool]) -> usize {
        let count = headings.len();

        (1..count)
            .filter(|index| headings[*index])
            .min_by_key(|index| (2 * index).abs_diff(count))
            .unwrap_or(count.div_ceil(2))
    }

    /// A searchable list of the keyboard shortcuts of `commands`, those
    /// without a shortcut left out, that match `query`, in the language of
    /// `localizations`. The search field publishes `on_query` with the new
    /// text.
    ///
    /// With a bounded height the rows scroll below the search field;
    /// otherwise the view is as tall as all its rows.
    pub fn shortcuts_help<'a, Message, C>(
        localizations: &Localizations,
        commands: &[&Command<C>],
        query: &str,
        on_query: impl Fn(String) -> Message + 'a,
    ) -> ShortcutsHelp<'a, Message> {
        ShortcutsHelp {
            localizations: *localizations,
            entries: commands.iter().copied().filter_map(Entry::new).collect(),
            query: query.to_owned(),
            on_query: Box::new(on_query),
            on_escape: None,
            id: None,
            os: OperatingSystem::current(),
        }
    }

    /// A searchable list of keyboard shortcuts. See [`shortcuts_help`].
    pub struct ShortcutsHelp<'a, Message> {
        localizations: Localizations,
        entries: Vec<Entry>,
        query: String,
        on_query: Box<dyn Fn(String) -> Message + 'a>,
        on_escape: Option<Message>,
        id: Option<Id>,
        os: OperatingSystem,
    }

    impl<Message> ShortcutsHelp<'_, Message> {
        /// Sets the message published when Escape is pressed on an empty
        /// search field or on a row.
        #[must_use]
        pub fn on_escape(mut self, message: Message) -> Self {
            self.on_escape = Some(message);
            self
        }

        /// Sets the widget [`Id`] of the search field, used to focus it.
        #[must_use]
        pub fn id(mut self, id: impl Into<Id>) -> Self {
            self.id = Some(id.into());
            self
        }

        /// Sets the system whose notation the shortcuts use (the current
        /// one by default).
        #[must_use]
        pub fn os(mut self, os: OperatingSystem) -> Self {
            self.os = os;
            self
        }
    }

    /// The heading of the group named `name`.
    fn heading<'a, Message: 'a>(name: String) -> Element<'a, Message> {
        let spacing = appearance::spacing();

        container(styled_text(name, typography::TITLE_SMALL).class(TextClass::Variant))
            .padding(Padding {
                top: spacing.md,
                right: spacing.md,
                bottom: spacing.xs,
                left: spacing.md,
            })
            .into()
    }

    /// The row of `entry`, with the matches of `query` highlighted.
    fn entry_row<'a, Message: Clone + 'a>(
        entry: Entry,
        query: &str,
        os: OperatingSystem,
    ) -> Element<'a, Message> {
        let spacing = appearance::spacing();
        let opacity = if entry.enabled {
            1.0
        } else {
            DISABLED_CONTENT_OPACITY
        };
        let color = move |tone: fn(&Theme) -> iced::Color| {
            TextClass::Custom(Box::new(move |theme: &Theme| text::Style {
                color: Some(tone(theme).scale_alpha(opacity)),
            }))
        };
        let highlighted = |text: String, style, tone| {
            highlighted_text(text, query)
                .style(style)
                .class(color(tone))
                .highlight_class(color(|theme| theme.roles().semantic.primary_text))
        };

        let mut texts = Column::new().width(Length::Fill).push(highlighted(
            entry.label,
            typography::BODY_MEDIUM,
            |theme| theme.roles().on_surface,
        ));

        if let Some(description) = entry.description {
            texts = texts.push(highlighted(description, typography::BODY_SMALL, |theme| {
                theme.roles().on_surface_variant
            }));
        }

        let labels = Row::with_children(entry.shortcuts.iter().map(|shortcut| {
            shortcut_label(shortcut)
                .os(os)
                .enabled(entry.enabled)
                .into()
        }))
        .spacing(spacing.sm)
        .wrap()
        .vertical_spacing(spacing::XXS)
        .align_x(Alignment::End);

        let content = Row::new()
            .push(texts)
            .push(container(labels).max_width(SHORTCUTS_MAX_WIDTH))
            .spacing(spacing.md)
            .align_y(Alignment::Center)
            .width(Length::Fill);

        focusable(
            container(min_size(
                content,
                Minimum::None,
                Minimum::Fixed(size::MIN_TOUCH_TARGET - 2.0 * spacing.xs),
            ))
            .padding(Padding::from([spacing.xs, spacing.md])),
        )
        .id(ROW_ID)
        .into()
    }

    /// Places `items` in one column, or in two from [`WIDE_WIDTH`] on, the
    /// first with `first` of them. `margin` is the space around the columns
    /// that counts for the width of the view.
    fn columns<Message>(
        items: Vec<Element<'_, Message>>,
        first: usize,
        margin: f32,
    ) -> Arrange<'_, Message> {
        let gap = appearance::spacing().lg;
        let count = items.len();

        arrange(items, Length::Fill, move |slots, max| {
            let wide = max.width + margin >= WIDE_WIDTH;
            let (first, width) = if wide {
                (first, (max.width - gap) / 2.0)
            } else {
                (count, max.width)
            };
            let mut heights = [0.0_f32; 2];
            let nodes = (0..count)
                .map(|index| {
                    let column = usize::from(index >= first);
                    let node = slots.layout(index, Size::new(width, f32::INFINITY));
                    let position = Point::new((width + gap) * column as f32, heights[column]);

                    heights[column] += node.size().height;
                    node.move_to(position)
                })
                .collect();

            layout::Node::with_children(Size::new(max.width, heights[0].max(heights[1])), nodes)
        })
    }

    impl<'a, Message: Clone + 'a> From<ShortcutsHelp<'a, Message>> for Element<'a, Message> {
        fn from(help: ShortcutsHelp<'a, Message>) -> Self {
            let ShortcutsHelp {
                localizations,
                entries,
                query,
                on_query,
                on_escape,
                id,
                os,
            } = help;
            let spacing = appearance::spacing();

            let mut field = search_field(&localizations, &query)
                .placeholder(localizations.search_shortcuts_hint())
                .on_input(on_query);

            if let Some(message) = &on_escape {
                field = field.on_escape(message.clone());
            }
            if let Some(id) = id {
                field = field.id(id);
            }

            let groups = grouped(entries, &query, os);
            let body: Element<'a, Message> = if groups.is_empty() {
                container(
                    styled_text(localizations.no_shortcuts_found(), typography::BODY_MEDIUM)
                        .class(TextClass::Variant),
                )
                .padding(spacing.xl)
                .center_x(Length::Fill)
                .into()
            } else {
                let mut headings = Vec::new();
                let mut items = Vec::new();

                for (group, rows) in groups {
                    headings.push(true);
                    items.push(heading(
                        group.unwrap_or_else(|| localizations.general_shortcuts().to_owned()),
                    ));

                    for entry in rows {
                        headings.push(false);
                        items.push(entry_row(entry, &query, os));
                    }
                }

                let rows = columns(items, split(&headings), 2.0 * spacing.sm);

                scrollable(container(rows).padding(Padding {
                    top: 0.0,
                    right: spacing.sm,
                    bottom: spacing.md,
                    left: spacing.sm,
                }))
                .width(Length::Fill)
                .height(Length::Shrink)
                .into()
            };

            Element::new(HelpKeys {
                content: Column::new()
                    .push(container(field).padding(spacing.md))
                    .push(container(body).id(ROWS_ID))
                    .width(Length::Fill)
                    .into(),
                on_escape,
            })
        }
    }

    /// Finds the focus among the search field and the rows of the help, and
    /// the scroll position.
    #[derive(Default)]
    struct Scan {
        after_input: bool,
        in_rows: bool,
        input_focused: bool,
        rows: Vec<Rectangle>,
        focused: Option<usize>,
        scroll: Option<(Rectangle, Rectangle, Vector)>,
    }

    impl Operation for Scan {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn container(&mut self, id: Option<&Id>, _bounds: Rectangle) {
            self.in_rows |= id == Some(&Id::new(ROWS_ID));
        }

        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            bounds: Rectangle,
            content_bounds: Rectangle,
            translation: Vector,
            _state: &mut dyn operation::Scrollable,
        ) {
            if self.in_rows {
                self.scroll
                    .get_or_insert((bounds, content_bounds, translation));
            }
        }

        fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn TextInput) {
            self.after_input = true;
        }

        fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
            let is_input = std::mem::take(&mut self.after_input);

            if self.in_rows {
                if state.is_focused() {
                    self.focused = Some(self.rows.len());
                }
                self.rows.push(bounds);
            } else if is_input {
                self.input_focused = state.is_focused();
            }
        }
    }

    /// Focuses a row of the help, or its search field, and nothing else in
    /// it.
    struct FocusRow {
        /// The index of the row; `None` is the search field.
        target: Option<usize>,
        after_input: bool,
        in_rows: bool,
        row: usize,
    }

    impl FocusRow {
        fn new(target: Option<usize>) -> Self {
            Self {
                target,
                after_input: false,
                in_rows: false,
                row: 0,
            }
        }
    }

    impl Operation for FocusRow {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn container(&mut self, id: Option<&Id>, _bounds: Rectangle) {
            self.in_rows |= id == Some(&Id::new(ROWS_ID));
        }

        fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn TextInput) {
            self.after_input = true;
        }

        fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
            let is_input = std::mem::take(&mut self.after_input);
            let is_target = if self.in_rows {
                self.row += 1;
                self.target == Some(self.row - 1)
            } else {
                is_input && self.target.is_none()
            };

            if is_target {
                state.focus();
            } else {
                state.unfocus();
            }
        }
    }

    /// Moves the focus between the search field and the rows of `content`
    /// with the arrows, publishes `on_escape` on Escape on a row and scrolls
    /// to the row that gets the focus.
    struct HelpKeys<'a, Message> {
        content: Element<'a, Message>,
        on_escape: Option<Message>,
    }

    /// The row last scrolled to, while it has the focus.
    #[derive(Debug, Default)]
    struct KeysState {
        revealed: Option<usize>,
    }

    impl<Message> HelpKeys<'_, Message> {
        /// Runs `operation` on the content.
        fn run(
            &mut self,
            tree: &mut Tree,
            layout: Layout<'_>,
            renderer: &iced::Renderer,
            operation: &mut dyn Operation,
        ) {
            self.content
                .as_widget_mut()
                .operate(tree, layout, renderer, operation);
        }

        /// Returns what [`Scan`] finds in the content.
        fn scan(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) -> Scan {
            let mut scan = Scan::default();
            self.run(tree, layout, renderer, &mut scan);
            scan
        }
    }

    /// Whether `event` is a press of Escape without modifiers.
    fn is_escape(event: &Event) -> bool {
        matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key::Named::Escape),
                modifiers,
                ..
            }) if modifiers.is_empty()
        )
    }

    impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for HelpKeys<'_, Message> {
        fn tag(&self) -> tree::Tag {
            tree::Tag::of::<KeysState>()
        }

        fn state(&self) -> tree::State {
            tree::State::new(KeysState::default())
        }

        fn children(&self) -> Vec<Tree> {
            vec![Tree::new(&self.content)]
        }

        fn diff(&self, tree: &mut Tree) {
            tree.diff_children(std::slice::from_ref(&self.content));
        }

        fn size(&self) -> Size<Length> {
            self.content.as_widget().size()
        }

        fn layout(
            &mut self,
            tree: &mut Tree,
            renderer: &iced::Renderer,
            limits: &layout::Limits,
        ) -> layout::Node {
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, limits)
        }

        fn operate(
            &mut self,
            tree: &mut Tree,
            layout: Layout<'_>,
            renderer: &iced::Renderer,
            operation: &mut dyn Operation,
        ) {
            self.run(&mut tree.children[0], layout, renderer, operation);
        }

        fn update(
            &mut self,
            tree: &mut Tree,
            event: &Event,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            renderer: &iced::Renderer,
            clipboard: &mut dyn Clipboard,
            shell: &mut Shell<'_, Message>,
            viewport: &Rectangle,
        ) {
            let Tree {
                state, children, ..
            } = tree;
            let state = state.downcast_mut::<KeysState>();
            let Some(child) = children.first_mut() else {
                return;
            };

            if let Some(step) = arrow_step(event) {
                let scan = self.scan(child, layout, renderer);
                let target = match scan.focused {
                    Some(row) if step < 0 => Some(row.checked_sub(1)),
                    Some(row) => Some(Some((row + 1).min(scan.rows.len() - 1))),
                    None if scan.input_focused && step > 0 && !scan.rows.is_empty() => {
                        Some(Some(0))
                    }
                    None => None,
                };

                if let Some(target) = target {
                    self.run(child, layout, renderer, &mut FocusRow::new(target));
                    shell.capture_event();
                    shell.request_redraw();
                }
            } else if is_escape(event)
                && let Some(message) = self.on_escape.clone()
                && self.scan(child, layout, renderer).focused.is_some()
            {
                shell.publish(message);
                shell.capture_event();
            }

            if !shell.is_event_captured() {
                self.content.as_widget_mut().update(
                    child, event, layout, cursor, renderer, clipboard, shell, viewport,
                );
            }

            if matches!(
                event,
                Event::Window(window::Event::RedrawRequested(_)) | Event::Keyboard(_)
            ) {
                let scan = self.scan(child, layout, renderer);

                if scan.focused != state.revealed {
                    state.revealed = scan.focused;

                    if let Some(row) = scan.focused
                        && let Some((bounds, content, translation)) = scan.scroll
                    {
                        let offset = if row == 0 {
                            (translation.y > 0.0).then_some(0.0)
                        } else {
                            let row = scan.rows[row];

                            reveal_offset(
                                row.y - content.y,
                                row.height,
                                translation.y,
                                bounds.height,
                            )
                        };

                        if let Some(offset) = offset {
                            self.run(child, layout, renderer, &mut ScrollTo::new(offset));
                            shell.request_redraw();
                        }
                    }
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
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        }

        fn mouse_interaction(
            &self,
            tree: &Tree,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            viewport: &Rectangle,
            renderer: &iced::Renderer,
        ) -> mouse::Interaction {
            self.content.as_widget().mouse_interaction(
                &tree.children[0],
                layout,
                cursor,
                viewport,
                renderer,
            )
        }

        fn overlay<'b>(
            &'b mut self,
            tree: &'b mut Tree,
            layout: Layout<'b>,
            renderer: &iced::Renderer,
            viewport: &Rectangle,
            translation: Vector,
        ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
            self.content.as_widget_mut().overlay(
                &mut tree.children[0],
                layout,
                renderer,
                viewport,
                translation,
            )
        }
    }

    /// Wraps `content`, usually the whole view, with a dialog over it that
    /// shows the [`shortcuts_help`] of `commands` while `open` is true. The
    /// search field has the focus when the dialog opens. `on_close` is
    /// published by the close button, by a press outside the dialog and by
    /// Escape, except in a search field with text, which Escape clears. The
    /// wrapper fills the available space.
    pub fn shortcuts_help_dialog<'a, Message, C>(
        content: impl Into<Element<'a, Message>>,
        localizations: &Localizations,
        open: bool,
        commands: &[&Command<C>],
        query: &str,
        on_query: impl Fn(String) -> Message + 'a,
        on_close: Message,
    ) -> ShortcutsHelpDialog<'a, Message> {
        ShortcutsHelpDialog {
            content: content.into(),
            title: Cow::Borrowed(localizations.keyboard_shortcuts()),
            help: open.then(|| shortcuts_help(localizations, commands, query, on_query)),
            on_close,
        }
    }

    /// A dialog with the keyboard shortcuts over the view. See
    /// [`shortcuts_help_dialog`].
    pub struct ShortcutsHelpDialog<'a, Message> {
        content: Element<'a, Message>,
        title: Cow<'a, str>,
        /// The view of the dialog while it is open.
        help: Option<ShortcutsHelp<'a, Message>>,
        on_close: Message,
    }

    impl<'a, Message> ShortcutsHelpDialog<'a, Message> {
        /// Replaces the localized "Keyboard shortcuts" title.
        #[must_use]
        pub fn title(mut self, title: impl IntoFragment<'a>) -> Self {
            self.title = title.into_fragment();
            self
        }

        /// Sets the system whose notation the shortcuts use (the current
        /// one by default).
        #[must_use]
        pub fn os(mut self, os: OperatingSystem) -> Self {
            self.help = self.help.map(|help| help.os(os));
            self
        }
    }

    impl<'a, Message: Clone + 'a> From<ShortcutsHelpDialog<'a, Message>> for Element<'a, Message> {
        fn from(dialog: ShortcutsHelpDialog<'a, Message>) -> Self {
            let ShortcutsHelpDialog {
                content,
                title,
                help,
                on_close,
            } = dialog;
            let Some(help) = help else {
                return Layer::new(content, None).into();
            };
            let spacing = appearance::spacing();

            let header = Row::new()
                .push(container(styled_text(title, typography::TITLE_LARGE)).width(Length::Fill))
                .push(close_button(&help.localizations).on_press(on_close.clone()))
                .align_y(Alignment::Center)
                .padding(Padding {
                    top: spacing.sm,
                    right: spacing.sm,
                    bottom: 0.0,
                    left: spacing.lg,
                });
            let panel: Element<'a, Message> = container(
                Column::new()
                    .push(header)
                    .push(help.on_escape(on_close.clone()))
                    .width(Length::Fill),
            )
            .width(Length::Fill)
            .max_width(MAX_WIDTH)
            .max_height(MAX_HEIGHT)
            .class(crate::theme::container::Class::Dialog)
            .clip(true)
            .into();

            // Focuses the search field in the first layout.
            let host = Host::fixed(
                panel.map(Msg::<Message, ()>::App),
                |_: &mut bool, _: Signal<'_, ()>, _: &mut Effects<Message>| {},
            )
            .reconcile(|opened: &mut bool, _| Reconcile {
                rebuild: false,
                focus: (!std::mem::replace(opened, true)).then_some(Target::Input),
            });

            Layer::new(
                content,
                Some(Surface {
                    content: Element::new(host),
                    placement: Placement::Center {
                        inset: Inset::adaptive(dialog::INSET),
                        min_width: MAX_WIDTH,
                    },
                    modal: true,
                    scrim: dialog::SCRIM_OPACITY,
                    on_dismiss: Some(on_close),
                    dismissible: true,
                    draggable: false,
                    snaps: None,
                    entrance: Duration::ZERO,
                    settle: Duration::ZERO,
                }),
            )
            .into()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn command(label: &str, group: Option<&str>, shortcut: &str) -> Command<()> {
            let mut command = Command::new(label, label, ());
            command.group = group.map(str::to_owned);
            command.shortcut = Shortcut::parse(shortcut).ok();
            command
        }

        fn labels(commands: &[Command<()>], query: &str) -> Vec<(Option<String>, Vec<String>)> {
            let entries = commands.iter().filter_map(Entry::new).collect();

            grouped(entries, query, OperatingSystem::Linux)
                .into_iter()
                .map(|(group, rows)| (group, rows.into_iter().map(|row| row.label).collect()))
                .collect()
        }

        #[test]
        fn groups_follow_their_first_command_and_drop_those_without_shortcut() {
            let commands = [
                command("Save", Some("File"), "Mod+S"),
                command("Help", None, "F1"),
                command("Open", Some("File"), "Mod+O"),
                command("Print", Some("File"), "not a key"),
            ];

            assert_eq!(
                labels(&commands, ""),
                [
                    (Some("File".into()), vec!["Save".into(), "Open".into()]),
                    (None, vec!["Help".into()]),
                ]
            );
        }

        #[test]
        fn the_search_reads_key_names_and_needs_every_word() {
            let commands = [
                command("Salvar ação", Some("Arquivo"), "Mod+S"),
                command("Help", None, "F1"),
            ];

            assert_eq!(labels(&commands, "f1"), [(None, vec!["Help".into()])]);
            assert_eq!(labels(&commands, "ctrl ACAO").len(), 1);
            assert_eq!(labels(&commands, "ctrl+s").len(), 1);
            assert!(labels(&commands, "ctrl help").is_empty());
        }

        #[test]
        fn columns_split_at_the_heading_nearest_the_middle() {
            assert_eq!(split(&[true, false, false, false, true, false]), 4);
            assert_eq!(split(&[true, false, true, false, true, false]), 2);
            assert_eq!(split(&[true, false, false, false, false]), 3);
            assert_eq!(split(&[]), 0);
        }
    }
}
