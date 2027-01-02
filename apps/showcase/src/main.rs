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

//! Showcase of the OITO2 design system for Iced, in the frame and islands
//! layout: a bar with the sidebar toggle, the Pages, View and Help menus,
//! the command search and the appearance actions; the sidebar with every
//! page of the catalog by group, filtered by a search field; and the chosen
//! page on an island. Each page documents a component with examples, their
//! source and the API reference.
//!
//! The theme follows the desktop settings while the app runs, and the
//! settings dialog changes the appearance, the input, the motion, the text
//! size, the language and the desktop whose window chrome is drawn. In a
//! narrow window and with touch sizes the sidebar opens as a drawer.
//!
//! Set `ICED_BACKEND=tiny-skia` to force the software renderer.

mod api;
mod appearance;
mod catalog;
mod doc;
mod pages;

use iced::advanced::widget::operate;
use iced::advanced::widget::operation::focusable;
use iced::widget::{column, container, pick_list, responsive, row, scrollable, space, text};
use iced::{Element, Length, Padding, Size, Subscription, Task, keyboard, window};

use appearance::{Appearance, Choice, Desktop, Family, InputChoice, Language};
use catalog::{Action, Group, PageId, Pages, Shell};
use oito2_ui_iced::appearance::InputDensity;
use oito2_ui_iced::icon::{Icon, lucide};
use oito2_ui_iced::preferences::{AppearancePreferences, ThemeMode};
use oito2_ui_iced::shortcuts::{Command, CommandRegistry, KeyChord, OperatingSystem, Shortcut};
use oito2_ui_iced::theme::container::Class as ContainerClass;
use oito2_ui_iced::theme::text::Class as TextClass;
use oito2_ui_iced::tokens::{layout, spacing};
use oito2_ui_iced::widget::button::icon_button;
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::menu_bar::{MenuBar, menu, menu_bar};
use oito2_ui_iced::widget::sidebar::{self, Sidebar};
use oito2_ui_iced::widget::{
    command_palette, command_search, dialog, island, menu, preferences, search, sheet, toast,
};
use oito2_ui_iced::window::{DecorationMode, Labels, Placement, WindowState};
use oito2_ui_iced::{Theme, focus, font};
use oito2_ui_iced_settings::SystemSettings;

/// The window width from which the sidebar sits beside the page; narrower
/// windows open it as a drawer.
const DRAWER_BREAKPOINT: f32 = layout::DRAWER_BREAKPOINT;

/// The width of the sidebar in the drawer.
const DRAWER_WIDTH: f32 = layout::DRAWER_WIDTH;

/// The largest height of the content of the settings and source dialogs.
const DIALOG_HEIGHT: f32 = 480.0;

/// The id of the page search of the sidebar.
const SEARCH: &str = "page-search";

/// An entry of the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entry {
    /// A page of the catalog.
    Page(PageId),
    /// The settings dialog.
    Settings,
}

/// The icon of the pages of `group`.
fn group_icon(group: Group) -> Icon {
    match group {
        Group::Overview => lucide::HOUSE,
        Group::Guides => lucide::BOOK_OPEN,
        Group::Components => lucide::COMPONENT,
        Group::Extras => lucide::PUZZLE,
        Group::Files => lucide::FILE,
        Group::Utilities => lucide::WRENCH,
        Group::Theme => lucide::PALETTE,
    }
}

fn main() -> iced::Result {
    let application = iced::application(Showcase::new, Showcase::update, Showcase::view)
        .title("OITO2 UI for Iced")
        .theme(Showcase::theme)
        .subscription(Showcase::subscription);

    font::INTER_FONTS
        .into_iter()
        .chain(oito2_ui_iced_syntax::font::JETBRAINS_MONO_FONTS)
        .fold(application, |application, bytes| application.font(bytes))
        .default_font(font::INTER)
        .window(window::Settings {
            size: Size::new(1100.0, 760.0),
            min_size: Some(Size::new(720.0, 480.0)),
            decorations: WindowState::new(DecorationMode::Auto).system_decorated,
            platform_specific: platform_specific(),
            ..window::Settings::default()
        })
        .run()
}

/// Platform window settings; on Linux they set the application id that
/// Wayland compositors and X11 window managers use to group the window.
#[cfg(target_os = "linux")]
fn platform_specific() -> window::settings::PlatformSpecific {
    window::settings::PlatformSpecific {
        application_id: "io.github.oito2.oito2_ui_iced.showcase".into(),
        ..Default::default()
    }
}

/// Platform window settings; the defaults on platforms other than Linux.
#[cfg(not(target_os = "linux"))]
fn platform_specific() -> window::settings::PlatformSpecific {
    window::settings::PlatformSpecific::default()
}

struct Showcase {
    settings: SystemSettings,
    appearance: Appearance,
    window: WindowState,
    window_id: Option<window::Id>,
    settings_open: bool,
    source_open: bool,
    schemes_open: bool,
    menu: Option<usize>,
    collapsed: bool,
    drawer: bool,
    page: PageId,
    pages: Pages,
    search: String,
    dialog_open: bool,
    sheet: Option<bool>,
    sheet_snap: usize,
    toasts: toast::Toasts<Message>,
    palette_open: bool,
    palette_query: String,
    commands: CommandRegistry<Message>,
}

#[derive(Debug, Clone)]
enum Message {
    Window(oito2_ui_iced::window::Action),
    WindowEvent(window::Id, window::Event),
    Placement(Placement),
    System(SystemSettings),
    OpenSettings,
    CloseSettings,
    Preferences(AppearancePreferences),
    CycleMode,
    ToggleContrast,
    ToggleSidebar,
    Drawer(bool),
    FocusSearch(bool),
    Menu(Option<usize>),
    Schemes(bool),
    Source(bool),
    Family(Family),
    Input(InputChoice),
    ReduceMotion(Choice<bool>),
    TextScale(Choice<f32>),
    Language(Language),
    Desktop(Desktop),
    Navigate(PageId),
    Select(Entry),
    Search(String),
    Page(catalog::Message),
    Key(keyboard::Event),
    CloseDialog,
    CloseSheet,
    Snap(usize),
    Toast(toast::Event),
    Undo,
    OpenPalette,
    PaletteQuery(String),
    ClosePalette,
}

/// The commands of the showcase: the command palette, the page search, the
/// settings, the appearance, the source of the page and a command per page.
fn commands() -> CommandRegistry<Message> {
    let mut registry = CommandRegistry::new();
    let mut add = |id: &str, label: &str, group: &str, keys: &str, message: Message| {
        let command = Command::new(id, label, message).with_group(group);
        registry.register(match Shortcut::parse(keys) {
            Ok(keys) => command.with_shortcut(keys),
            Err(_) => command,
        });
    };

    add(
        "palette",
        "Show all commands",
        "Window",
        "Mod+K",
        Message::OpenPalette,
    );
    add(
        "search",
        "Search pages",
        "Window",
        "Mod+F",
        Message::FocusSearch(false),
    );
    add(
        "settings",
        "Open settings",
        "Window",
        "Mod+,",
        Message::OpenSettings,
    );
    add(
        "theme",
        "Switch light, dark or system style",
        "Appearance",
        "Mod+Shift+L",
        Message::CycleMode,
    );
    add(
        "contrast",
        "Toggle high contrast",
        "Appearance",
        "",
        Message::ToggleContrast,
    );
    add(
        "compact",
        "Toggle compact mode",
        "Appearance",
        "",
        Message::ToggleSidebar,
    );
    add(
        "source",
        "View the source of this page",
        "Window",
        "",
        Message::Source(true),
    );
    add(
        "home",
        "Go to the first page",
        "Pages",
        "",
        Message::Navigate(PageId::default()),
    );
    for page in PageId::ALL {
        add(
            &format!("page-{}", page.slug()),
            &format!("Go to {page}"),
            page.group().title(),
            "",
            Message::Navigate(*page),
        );
    }

    registry
}

impl Showcase {
    fn new() -> Self {
        let settings = oito2_ui_iced_settings::read();
        let mut pages = Pages::default();
        pages::foundation::show(&mut pages.foundation, &settings);

        Self {
            settings,
            appearance: Appearance::default(),
            window: WindowState::new(DecorationMode::Auto),
            window_id: None,
            settings_open: false,
            source_open: false,
            schemes_open: false,
            menu: None,
            collapsed: false,
            drawer: false,
            page: PageId::default(),
            pages,
            search: String::new(),
            dialog_open: false,
            sheet: None,
            sheet_snap: 0,
            toasts: toast::Toasts::new(),
            palette_open: false,
            palette_query: String::new(),
            commands: commands(),
        }
    }

    fn theme(&self) -> Theme {
        self.appearance.theme(&self.settings)
    }

    /// What the pages receive from the application.
    fn context(&self) -> doc::Context {
        doc::Context {
            l10n: self.appearance.language.localizations(),
            direction: ReadingDirection::LeftToRight,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Window(action) => return oito2_ui_iced::window::perform_latest(action),
            Message::WindowEvent(id, event) => {
                self.window_id = Some(id);
                if self.window.update(&event) {
                    return WindowState::query(id).map(Message::Placement);
                }
            }
            Message::Placement(placement) => self.window.apply(placement),
            Message::System(settings) => {
                pages::foundation::show(&mut self.pages.foundation, &settings);
                self.settings = settings;
            }
            Message::OpenSettings => self.settings_open = true,
            Message::CloseSettings => self.settings_open = false,
            Message::Preferences(chosen) => {
                self.appearance.chosen = chosen;
                if chosen.decoration != self.window.decoration_mode
                    && let Some(id) = self.window_id
                {
                    return self.window.set_decoration_mode(id, chosen.decoration);
                }
            }
            Message::CycleMode => {
                let mode = &mut self.appearance.chosen.theme_mode;
                *mode = match mode {
                    ThemeMode::System => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                    ThemeMode::Dark => ThemeMode::System,
                };
            }
            Message::ToggleContrast => self.appearance.chosen.high_contrast ^= true,
            Message::ToggleSidebar => self.collapsed ^= true,
            Message::Drawer(open) => self.drawer = open,
            Message::FocusSearch(drawer) => {
                self.collapsed = false;
                self.drawer = drawer;
                return operate(focusable::focus(iced::widget::Id::new(SEARCH)));
            }
            Message::Menu(open) => self.menu = open,
            Message::Schemes(open) => self.schemes_open = open,
            Message::Source(open) => self.source_open = open,
            Message::Family(family) => self.appearance.family = family,
            Message::Input(input) => self.appearance.input = input,
            Message::ReduceMotion(reduce) => self.appearance.reduce_motion = reduce,
            Message::TextScale(scale) => self.appearance.text_scale = scale,
            Message::Language(language) => self.appearance.language = language,
            Message::Desktop(desktop) => self.appearance.desktop = desktop,
            Message::Navigate(page) => {
                self.page = page;
                self.drawer = false;
            }
            Message::Select(Entry::Page(page)) => {
                return self.update(Message::Navigate(page));
            }
            Message::Select(Entry::Settings) => {
                self.drawer = false;
                self.settings_open = true;
            }
            Message::Search(search) => self.search = search,
            Message::Page(message) => {
                let mut shell = Shell::default();
                let task = self.pages.update(message, &mut shell).map(Message::Page);
                for action in shell.into_actions() {
                    self.apply(action);
                }
                return task;
            }
            Message::Key(event) => {
                if !matches!(event, keyboard::Event::KeyPressed { repeat: true, .. })
                    && let Some(chord) = KeyChord::from_keyboard_event(&event)
                    && let Some(command) = self
                        .commands
                        .find_by_chord(&chord, OperatingSystem::current())
                {
                    let action = command.action.clone();
                    return self.update(action);
                }
            }
            Message::CloseDialog => self.dialog_open = false,
            Message::CloseSheet => self.sheet = None,
            Message::Snap(snap) => self.sheet_snap = snap,
            Message::Toast(event) => {
                if let Some(action) = self.toasts.update(event) {
                    return self.update(action);
                }
            }
            Message::Undo => {
                self.toasts
                    .push(toast::Toast::new("Restored").with_kind(InfoType::Success));
            }
            Message::OpenPalette => {
                self.palette_open = true;
                self.palette_query.clear();
            }
            Message::PaletteQuery(query) => self.palette_query = query,
            Message::ClosePalette => self.palette_open = false,
        }

        Task::none()
    }

    /// Applies an action a page asked for.
    fn apply(&mut self, action: Action) {
        match action {
            Action::Toast {
                title,
                description,
                kind,
                undo,
            } => {
                let mut toast = toast::Toast::new(title).with_kind(kind);
                if let Some(description) = description {
                    toast = toast.with_description(description);
                }
                if undo {
                    toast = toast.with_action("Undo", Message::Undo);
                }
                self.toasts.push(toast);
            }
            Action::OpenDialog => self.dialog_open = true,
            Action::OpenSheet(bottom) => {
                self.sheet = Some(bottom);
                self.sheet_snap = 0;
            }
            Action::OpenPalette => {
                self.palette_open = true;
                self.palette_query.clear();
            }
            Action::OpenSettings => self.settings_open = true,
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            oito2_ui_iced_settings::subscription().map(Message::System),
            window::events().map(|(id, event)| Message::WindowEvent(id, event)),
            keyboard::listen().map(Message::Key),
        ])
    }

    /// The pages whose title contains the search, case-insensitively.
    fn matching_pages(&self) -> impl Iterator<Item = PageId> + '_ {
        let query = self.search.trim().to_lowercase();

        PageId::ALL
            .iter()
            .copied()
            .filter(move |page| query.is_empty() || page.title().to_lowercase().contains(&query))
    }

    /// The sidebar: the page search, the matching pages by group and the
    /// settings at the foot.
    fn sidebar(&self, ctx: &doc::Context) -> Sidebar<'_, Entry, Message> {
        let mut sidebar =
            sidebar::sidebar(&ctx.l10n, Some(Entry::Page(self.page)), Message::Select)
                .header(
                    search::search_field(&ctx.l10n, &self.search)
                        .id(SEARCH)
                        .on_input(Message::Search),
                )
                .collapsed_header(
                    container(
                        icon_button(lucide::SEARCH)
                            .tooltip("Search pages")
                            .on_press(Message::FocusSearch(false)),
                    )
                    .center_x(Length::Fill),
                )
                .footer(sidebar::section([sidebar::item(
                    Entry::Settings,
                    lucide::SETTINGS,
                    "Settings",
                )]));

        for group in Group::ALL {
            let mut pages = self
                .matching_pages()
                .filter(|page| page.group() == group)
                .peekable();

            if pages.peek().is_some() {
                sidebar = sidebar.section(
                    sidebar::section(pages.map(|page| {
                        sidebar::item(Entry::Page(page), group_icon(group), page.title())
                    }))
                    .title(group.title()),
                );
            }
        }

        sidebar
    }

    /// The menus of the bar, whose items run commands of the showcase.
    fn menus(&self, ctx: &doc::Context) -> MenuBar<'_, Message> {
        let item = |id: &str, icon: Icon| {
            let command = self.commands.get(id);
            let label = command.map(|command| command.label.clone());
            let keys = command
                .and_then(|command| command.shortcut.as_ref())
                .map(|keys| keys.label(OperatingSystem::current()));
            let mut item = menu::item(label.unwrap_or_default()).icon(icon);

            if let Some(keys) = keys {
                item = item.shortcut(keys);
            }
            if let Some(command) = command {
                item = item.on_press(command.action.clone());
            }
            item
        };

        menu_bar(&ctx.l10n, self.menu, Message::Menu)
            .menu(menu(
                "Pages",
                [
                    item("search", lucide::SEARCH),
                    item("home", lucide::HOUSE),
                    menu::separator(),
                    item("settings", lucide::SETTINGS),
                ],
            ))
            .menu(menu(
                "View",
                [
                    item("theme", lucide::SUN_MOON),
                    item("contrast", lucide::CONTRAST),
                    item("compact", lucide::PANEL_LEFT),
                    menu::separator(),
                    item("source", lucide::FILE_CODE),
                ],
            ))
            .menu(menu(
                "Help",
                [
                    item("palette", lucide::COMMAND),
                    item("page-about", lucide::INFO),
                ],
            ))
    }

    /// The bar of the window: the sidebar toggle, which opens the drawer
    /// when `narrow`, the menus, the command search and the appearance
    /// actions.
    fn bar(&self, ctx: &doc::Context, narrow: bool) -> Element<'_, Message, Theme> {
        let (style, layout) = self.appearance.chrome(&self.settings);
        let chosen = self.appearance.chosen;
        let (glyph, mode) = match chosen.theme_mode {
            ThemeMode::System => (lucide::SUN_MOON, "System style"),
            ThemeMode::Light => (lucide::SUN, "Light style"),
            ThemeMode::Dark => (lucide::MOON, "Dark style"),
        };
        let toggle = if narrow {
            Message::Drawer(true)
        } else {
            Message::ToggleSidebar
        };
        let schemes = Family::all().into_iter().map(|family| {
            menu::checked_item(self.appearance.family == family, family.to_string())
                .on_press(Message::Family(family))
        });

        let mut bar = oito2_ui_iced::window::header_bar(Message::Window)
            .frame()
            .start(sidebar::sidebar_toggle(&ctx.l10n, narrow || self.collapsed).on_press(toggle))
            .start(self.menus(ctx))
            .title_element(
                command_search::command_search(&ctx.l10n).on_press(Message::OpenPalette),
            );

        // The presets have a brightness of their own.
        if self.appearance.family.0.is_none() {
            bar = bar.end(
                icon_button(glyph)
                    .in_title_bar()
                    .tooltip(mode)
                    .on_press(Message::CycleMode),
            );
        }

        bar.end(
            menu::anchor(
                icon_button(lucide::PALETTE)
                    .in_title_bar()
                    .tooltip("Color scheme")
                    .on_press(Message::Schemes(!self.schemes_open)),
                schemes,
            )
            .open(self.schemes_open)
            .on_close(Message::Schemes(false)),
        )
        .end(
            icon_button(lucide::CONTRAST)
                .in_title_bar()
                .selected(chosen.high_contrast)
                .tooltip("High contrast")
                .on_press(Message::ToggleContrast),
        )
        .control_style(style)
        .button_layout(layout)
        .state(self.window)
        .labels(Labels::new(&ctx.l10n))
        .into()
    }

    /// The island with the current page under its header.
    fn page(&self, ctx: &doc::Context) -> Element<'_, Message, Theme> {
        let header = island::page_header(self.page.title())
            .subtitle(self.page.group().title())
            .action(
                icon_button(lucide::FILE_CODE)
                    .tooltip("View source")
                    .on_press(Message::Source(true)),
            );
        let page = self.pages.view(self.page, ctx).map(Message::Page);

        island::island(column![
            container(header).padding(Padding {
                top: spacing::MD,
                right: spacing::MD,
                bottom: 0.0,
                left: spacing::LG,
            }),
            scrollable(container(page).padding(spacing::PAGE).width(Length::Fill))
                .height(Length::Fill)
                .width(Length::Fill),
        ])
        .into()
    }

    /// The frame of a window of `size`: the bar, and the sidebar beside the
    /// page or in a drawer.
    fn frame(&self, size: Size) -> Element<'_, Message, Theme> {
        let ctx = self.context();
        let input = self.appearance.preferences(&self.settings).input_density;
        let narrow = input == InputDensity::Touch || size.width < DRAWER_BREAKPOINT;

        let sidebar = (!narrow).then(|| self.sidebar(&ctx).collapsed(self.collapsed));
        let body = row![
            sidebar.map(Element::from),
            container(self.page(&ctx)).padding(Padding {
                top: 0.0,
                right: spacing::SM,
                bottom: spacing::SM,
                left: if narrow { spacing::SM } else { 0.0 },
            }),
        ];
        let frame = container(column![self.bar(&ctx, narrow), body])
            .class(ContainerClass::Frame)
            .width(Length::Fill)
            .height(Length::Fill);

        let drawer = (narrow && self.drawer).then(|| {
            sheet::sheet(self.sidebar(&ctx).width(DRAWER_WIDTH))
                .side(sheet::Side::Start)
                .size(DRAWER_WIDTH)
                .on_dismiss(Message::Drawer(false))
        });

        sheet::host(frame, drawer)
    }

    fn view(&self) -> Element<'_, Message, Theme> {
        oito2_ui_iced::appearance::set(self.appearance.preferences(&self.settings));

        let localizations = self.context().l10n;
        let window = oito2_ui_iced::widget::tour::host(
            responsive(|size| self.frame(size)),
            &self.pages.tour.tour,
        )
        .on_event(|event| Message::Page(catalog::Message::Tour(pages::tour::Message::Event(event))))
        .localizations(&localizations);

        let sheet = self
            .sheet
            .map(|bottom| self.example_sheet(bottom, &localizations));
        let dialog = if self.settings_open {
            Some(self.settings_dialog())
        } else if self.source_open {
            Some(self.source_dialog())
        } else {
            self.dialog_open.then(|| {
                dialog::dialog(
                    text("Discard the changes made to this document?").width(Length::Fixed(320.0)),
                )
                .title("Discard changes?")
                .action(
                    oito2_ui_iced::widget::button::text("Cancel").on_press(Message::CloseDialog),
                )
                .action(
                    oito2_ui_iced::widget::button::danger("Discard").on_press(Message::CloseDialog),
                )
                .on_dismiss(Message::CloseDialog)
            })
        };
        let commands = self.commands.enabled();

        let content = toast::toaster(
            command_palette::command_palette(
                dialog::host(sheet::host(window, sheet), dialog),
                &localizations,
                self.palette_open,
                &commands,
                &self.palette_query,
                Message::PaletteQuery,
                Message::ClosePalette,
            ),
            &self.toasts,
            &localizations,
            Message::Toast,
        );

        oito2_ui_iced::window::resize_handles(
            focus::navigation(content),
            self.window,
            Message::Window,
        )
    }

    /// The dialog with the source of the current page.
    fn source_dialog(&self) -> dialog::Dialog<'_, Message> {
        let code = doc::code(&self.context(), self.page.source());

        dialog::dialog(container(scrollable(code).width(Length::Fill)).max_height(DIALOG_HEIGHT))
            .title(self.page.title())
            .max_width(860.0)
            .action(oito2_ui_iced::widget::button::filled("Close").on_press(Message::Source(false)))
            .on_dismiss(Message::Source(false))
    }

    /// The example sheet: at the bottom with two snap points when `bottom`,
    /// at the end otherwise.
    fn example_sheet(
        &self,
        bottom: bool,
        localizations: &oito2_ui_iced::l10n::Localizations,
    ) -> sheet::Sheet<'_, Message> {
        let body = column![
            text("Drag the edge toward the window edge, press Escape or click outside to close.")
                .class(TextClass::Variant),
            oito2_ui_iced::widget::button::filled("Done").on_press(Message::CloseSheet),
        ]
        .spacing(spacing::MD);
        let content = sheet::content(body)
            .title(if bottom { "Bottom sheet" } else { "Details" })
            .on_close(Message::CloseSheet)
            .localizations(localizations);
        let sheet = sheet::sheet(content).on_dismiss(Message::CloseSheet);

        if bottom {
            sheet
                .side(sheet::Side::Bottom)
                .snap_points([0.35, 0.8], self.sheet_snap, Message::Snap)
        } else {
            sheet
        }
    }

    /// The settings dialog: the appearance panel, and the choices of the
    /// showcase that simulate another system.
    fn settings_dialog(&self) -> dialog::Dialog<'_, Message> {
        let appearance = &self.appearance;
        let system = preferences::preferences_group()
            .title("System")
            .row(preferences::preferences_row(
                "Color theme",
                pick_list(Family::all(), Some(appearance.family), Message::Family),
            ))
            .row(preferences::preferences_row(
                "Input",
                pick_list(InputChoice::ALL, Some(appearance.input), Message::Input),
            ))
            .row(preferences::preferences_row(
                "Motion",
                pick_list(
                    Choice::all([false, true]),
                    Some(appearance.reduce_motion),
                    Message::ReduceMotion,
                ),
            ))
            .row(preferences::preferences_row(
                "Text size",
                pick_list(
                    Choice::all([1.0, 1.25, 1.5, 2.0]),
                    Some(appearance.text_scale),
                    Message::TextScale,
                ),
            ))
            .row(preferences::preferences_row(
                "Language",
                pick_list(Language::ALL, Some(appearance.language), Message::Language),
            ))
            .row(preferences::preferences_row(
                "Desktop",
                pick_list(Desktop::all(), Some(appearance.desktop), Message::Desktop),
            ));
        let panel = preferences::appearance_panel(
            &self.context().l10n,
            appearance.chosen,
            Message::Preferences,
        )
        .decoration(true)
        .section(system);

        // The content keeps clear of the scroll bar.
        dialog::dialog(
            container(scrollable(row![panel, space().width(spacing::LG)]))
                .max_height(DIALOG_HEIGHT)
                .width(Length::Fixed(520.0)),
        )
        .title("Settings")
        .action(oito2_ui_iced::widget::button::filled("Close").on_press(Message::CloseSettings))
        .on_dismiss(Message::CloseSettings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_test::simulator::Simulator;
    use oito2_ui_iced::foundation::{DesktopEnvironment, OperatingSystem, WindowControlStyle};
    use oito2_ui_iced::tokens::Accent;
    use oito2_ui_iced_settings::Platform;
    use oito2_ui_iced_themes::Preset;

    /// Simulator settings with the embedded Inter and the JetBrains Mono of
    /// the code blocks, so no text falls back to a system font.
    fn settings() -> iced::Settings {
        let mut settings = oito2_ui_iced_test_utils::settings();
        settings.fonts.extend(
            oito2_ui_iced_syntax::font::JETBRAINS_MONO_FONTS
                .into_iter()
                .map(Into::into),
        );
        settings
    }

    /// The showcase on GNOME with no system preferences, in a window that
    /// draws its own title bar on any machine.
    fn showcase() -> Showcase {
        let mut app = Showcase::new();
        app.window = WindowState::new(DecorationMode::ClientSide);
        let _ = app.update(Message::System(SystemSettings::fallback(
            Platform::new(OperatingSystem::Linux, false),
            Some(DesktopEnvironment::Gnome),
        )));
        app
    }

    /// Runs the messages the simulated interactions published.
    fn run(app: &mut Showcase, messages: impl IntoIterator<Item = Message>) {
        for message in messages {
            let _ = app.update(message);
        }
    }

    #[test]
    fn the_settings_button_opens_the_dialog() {
        let mut app = showcase();
        let messages: Vec<Message> = {
            let mut ui = Simulator::with_settings(settings(), app.view());
            ui.click("Settings").expect("settings button");
            ui.into_messages().collect()
        };

        run(&mut app, messages);

        let mut ui = Simulator::with_settings(settings(), app.view());
        assert!(ui.find("Accent color").is_ok());
        assert!(ui.find("Desktop").is_ok());
    }

    #[test]
    fn the_decoration_setting_changes_the_window_state() {
        let mut app = showcase();
        app.window_id = Some(window::Id::unique());

        for (mode, system) in [
            (DecorationMode::ServerSide, true),
            (DecorationMode::ClientSide, false),
        ] {
            let _ = app.update(Message::Preferences(AppearancePreferences {
                decoration: mode,
                ..app.appearance.chosen
            }));

            assert_eq!(app.window.decoration_mode, mode);
            assert_eq!(app.window.system_decorated, system);
        }
    }

    #[test]
    fn the_appearance_drives_the_theme_and_the_chrome() {
        let mut app = showcase();

        assert_eq!(
            app.theme().brightness(),
            oito2_ui_iced::theme::Brightness::Light
        );

        run(
            &mut app,
            [
                Message::Family(Family(Some(Preset::CatppuccinMocha))),
                Message::ToggleContrast,
                Message::Desktop(Desktop(Some(WindowControlStyle::Macos))),
                Message::Language(Language::Portuguese),
            ],
        );

        let theme = app.theme();
        assert_eq!(
            theme.roles(),
            Preset::CatppuccinMocha
                .theme(oito2_ui_iced::theme::Contrast::High)
                .roles()
        );

        let (style, layout) = app.appearance.chrome(&app.settings);
        assert_eq!(style, WindowControlStyle::Macos);
        assert!(layout.trailing.is_empty());

        let mut ui = Simulator::with_settings(settings(), app.view());
        assert!(ui.find("Fechar").is_ok(), "Portuguese window labels");
    }

    #[test]
    fn the_appearance_choices_reach_the_widgets() {
        use oito2_ui_iced::appearance::{self, Density, Roundness};

        let mut app = showcase();
        run(
            &mut app,
            [
                Message::Preferences(AppearancePreferences {
                    roundness: Some(Roundness::Square),
                    density: Some(Density::Compact),
                    ..AppearancePreferences::default()
                }),
                Message::ReduceMotion(Choice(Some(true))),
                Message::TextScale(Choice(Some(1.5))),
            ],
        );
        drop(app.view());

        let chosen = appearance::get();
        assert_eq!(chosen, app.theme().appearance());
        assert_eq!(chosen.roundness, Roundness::Square);
        assert_eq!(chosen.density, Density::Compact);
        assert!(chosen.reduce_motion);
        assert_eq!(chosen.text_scale, 1.5);

        appearance::set(appearance::Appearance::DEFAULT);
    }

    #[test]
    fn system_changes_reach_the_theme() {
        let mut app = showcase();
        let mut dark = app.settings.clone();
        dark.color_scheme = Some(oito2_ui_iced_settings::ColorScheme::Dark);
        dark.accent_color = Some("#0FA358".to_owned());

        run(
            &mut app,
            [
                Message::System(dark),
                Message::Preferences(AppearancePreferences {
                    follow_system_accent: true,
                    ..AppearancePreferences::default()
                }),
            ],
        );

        assert_eq!(
            app.theme().roles(),
            Theme::base(
                oito2_ui_iced::theme::Brightness::Dark,
                Accent::Green.color(),
                oito2_ui_iced::theme::Contrast::Standard
            )
            .roles()
        );
    }

    /// The value of the row `name` of the settings table of the Foundation
    /// page.
    fn foundation_value(app: &Showcase, name: &str) -> String {
        app.pages
            .foundation
            .rows
            .iter()
            .find(|[row, _]| row == name)
            .map(|[_, value]| value.clone())
            .unwrap_or_default()
    }

    #[test]
    fn the_foundation_page_follows_the_system_settings() {
        let mut app = on_page(PageId::Foundation);
        assert_eq!(foundation_value(&app, "Desktop environment"), "gnome");

        let mut kde = SystemSettings::fallback(
            Platform::new(OperatingSystem::Linux, false),
            Some(DesktopEnvironment::Kde),
        );
        kde.accent_color = Some("#0FA358".to_owned());
        kde.high_contrast = true;
        run(&mut app, [Message::System(kde)]);

        assert_eq!(foundation_value(&app, "Desktop environment"), "kde");
        assert_eq!(foundation_value(&app, "Window control style"), "breeze");
        assert_eq!(foundation_value(&app, "Accent color"), "#0FA358");
        assert_eq!(foundation_value(&app, "High contrast"), "true");
    }

    /// A press of `key` with the primary modifier of the platform.
    fn primary_press(key: &str) -> keyboard::Event {
        let modifiers = if oito2_ui_iced::shortcuts::uses_command_key(OperatingSystem::current()) {
            keyboard::Modifiers::LOGO
        } else {
            keyboard::Modifiers::CTRL
        };

        keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(key.into()),
            modified_key: keyboard::Key::Character(key.into()),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        }
    }

    #[test]
    fn the_primary_k_shortcut_opens_the_palette_and_enter_runs_a_command() {
        let mut app = showcase();
        run(&mut app, [Message::Key(primary_press("k"))]);
        assert!(app.palette_open);

        run(&mut app, [Message::PaletteQuery("qrcode".to_owned())]);
        let messages: Vec<Message> = {
            let mut ui = Simulator::with_settings(settings(), app.view());
            ui.tap_key(keyboard::key::Named::Enter);
            ui.into_messages().collect()
        };
        run(&mut app, messages);

        assert!(!app.palette_open);
        assert_eq!(app.page, PageId::QrCode);
    }

    #[test]
    fn page_actions_open_the_window_surfaces() {
        let mut app = showcase();

        app.apply(Action::OpenDialog);
        app.apply(Action::OpenSheet(false));
        app.apply(Action::Toast {
            title: "Saved".to_owned(),
            description: None,
            kind: InfoType::Success,
            undo: true,
        });

        assert!(app.dialog_open);
        assert_eq!(app.sheet, Some(false));
        assert_eq!(app.toasts.active_count(), 1);

        let mut ui = Simulator::with_size(settings(), TALL, app.view());
        ui.tap_key(keyboard::key::Named::Escape);
        let messages: Vec<Message> = ui.into_messages().collect();
        run(&mut app, messages);

        assert!(!app.dialog_open);
    }

    #[test]
    fn the_search_filters_the_sidebar() {
        let mut app = showcase();
        run(&mut app, [Message::Search("qr".to_owned())]);

        assert_eq!(app.matching_pages().collect::<Vec<_>>(), [PageId::QrCode]);

        let mut ui = Simulator::with_size(settings(), TALL, app.view());
        assert!(ui.find("QrCode").is_ok());
        assert!(ui.find("Changelog").is_err());
    }

    /// A window tall enough to show every card of a page without scrolling.
    const TALL: (f32, f32) = (1280.0, 3200.0);

    /// The showcase on `page`.
    fn on_page(page: PageId) -> Showcase {
        let mut app = showcase();
        run(&mut app, [Message::Navigate(page)]);
        app
    }

    /// The bounds of every focusable element of the view, whether each one is
    /// a text input, and whether it is fully visible (not clipped by a
    /// scrollable).
    fn focusables(ui: &mut Simulator<'_, Message, Theme>) -> Vec<(iced::Rectangle, bool, bool)> {
        use iced_test::selector::Candidate;

        let mut found = Vec::new();
        let mut text_inputs = Vec::new();
        let _ = ui.find(|candidate: Candidate<'_>| -> Option<()> {
            match candidate {
                Candidate::Focusable {
                    bounds,
                    visible_bounds,
                    ..
                } => found.push((bounds, visible_bounds == Some(bounds))),
                Candidate::TextInput { bounds, .. } => text_inputs.push(bounds),
                _ => {}
            }
            None
        });

        found
            .into_iter()
            .map(|(bounds, visible)| (bounds, text_inputs.contains(&bounds), visible))
            .collect()
    }

    #[test]
    fn every_page_renders_wide_light_and_compact_dark_portuguese() {
        for &page in PageId::ALL {
            let mut app = on_page(page);

            for (mode, language, size) in [
                (ThemeMode::Light, Language::English, (1280.0, 800.0)),
                (ThemeMode::Dark, Language::Portuguese, (560.0, 720.0)),
            ] {
                run(&mut app, [with_mode(mode), Message::Language(language)]);

                let theme = app.theme();
                let mut ui = Simulator::with_size(settings(), size, app.view());

                assert!(ui.snapshot(&theme).is_ok(), "{page} {mode:?}");
            }
        }
    }

    /// The content of the current page alone, with the focus traversal of
    /// the application, so the audits cover the page and not the sidebar.
    fn content(app: &Showcase) -> Element<'_, Message, Theme> {
        let page = app.pages.view(app.page, &app.context()).map(Message::Page);

        focus::navigation(container(page).padding(spacing::PAGE).width(Length::Fill)).into()
    }

    #[test]
    fn tab_reaches_every_control_of_every_page() {
        for &page in PageId::ALL {
            let app = on_page(page);
            let mut ui = Simulator::with_size(settings(), TALL, content(&app));
            let expected = focusables(&mut ui);

            let mut reached = Vec::new();
            for _ in 0..expected.len() {
                ui.tap_key(iced::keyboard::key::Named::Tab);

                if let Ok(target) = ui.find(iced_test::selector::is_focused()) {
                    reached.push(target.bounds());
                }
            }

            // A scrolled chip bar moves its chips, so the stops are counted
            // rather than matched by position.
            let mut distinct = reached.clone();
            distinct.dedup();

            assert_eq!(reached.len(), expected.len(), "{page}: a Tab left no focus");
            assert_eq!(
                distinct.len(),
                expected.len(),
                "{page}: Tab visited {reached:?}, expected {expected:?}"
            );
        }
    }

    #[test]
    fn every_clickable_control_shows_the_hand_cursor() {
        for &page in PageId::ALL {
            let app = on_page(page);
            let mut ui = Simulator::with_size(settings(), TALL, content(&app));

            // A carousel takes the focus as a whole for its keys; only its
            // buttons and dots are clickable, and they are checked apart.
            // A floating panel title bar drags the panel and shows the arrow,
            // as a window title bar does. The rows of the shortcuts help take
            // the focus to be read, not clicked.
            let carousel = iced::widget::Id::new(pages::carousel::CAROUSEL);
            let panel_bar = iced::widget::Id::new(pages::floating_panel::PANEL_BAR);
            let help_row = iced::widget::Id::new("oito2-shortcuts-help-row");
            let mut not_clickable = Vec::new();
            let _ = ui.find(
                |candidate: iced_test::selector::Candidate<'_>| -> Option<()> {
                    if let iced_test::selector::Candidate::Focusable {
                        id: Some(id),
                        bounds,
                        ..
                    } = candidate
                        && [&carousel, &panel_bar, &help_row].contains(&id)
                    {
                        not_clickable.push(bounds);
                    }
                    None
                },
            );

            for (bounds, text_input, _) in focusables(&mut ui)
                .into_iter()
                .filter(|(bounds, _, visible)| *visible && !not_clickable.contains(bounds))
            {
                let interaction = oito2_ui_iced_test_utils::mouse_interaction(
                    content(&app),
                    TALL,
                    bounds.center(),
                );

                if text_input {
                    assert_eq!(interaction, iced::mouse::Interaction::Text, "{page}");
                } else {
                    assert!(
                        matches!(
                            interaction,
                            // An editable label shows the text cursor, as text
                            // it can be edited in place; a divider handle shows
                            // the resize cursor of its axis; the crop area of an
                            // image cropper shows the move cursor of its drag; a
                            // busy button shows progress.
                            iced::mouse::Interaction::Pointer
                                | iced::mouse::Interaction::Grab
                                | iced::mouse::Interaction::Move
                                | iced::mouse::Interaction::Progress
                                | iced::mouse::Interaction::Text
                                | iced::mouse::Interaction::ResizingHorizontally
                                | iced::mouse::Interaction::ResizingVertically
                        ),
                        "{page}: {bounds:?} shows {interaction:?}"
                    );
                }
            }
        }
    }

    /// The bounds and the hand cursor of the controls of the frame around
    /// the page.
    #[test]
    fn the_frame_is_reached_with_tab_and_shows_the_hand_cursor() {
        for (size, collapsed) in [((1100.0, 3200.0), false), ((720.0, 3200.0), true)] {
            let mut app = showcase();
            if collapsed {
                run(&mut app, [Message::ToggleSidebar]);
            }
            let mut ui = Simulator::with_size(settings(), size, app.view());
            let expected = focusables(&mut ui);

            let mut reached = Vec::new();
            for _ in 0..expected.len() {
                ui.tap_key(keyboard::key::Named::Tab);
                if let Ok(target) = ui.find(iced_test::selector::is_focused()) {
                    reached.push(target.bounds());
                }
            }
            reached.dedup();
            assert_eq!(reached.len(), expected.len(), "{size:?}");

            for (bounds, text_input, visible) in expected {
                if text_input || !visible {
                    continue;
                }
                let interaction =
                    oito2_ui_iced_test_utils::mouse_interaction(app.view(), size, bounds.center());
                assert_eq!(
                    interaction,
                    iced::mouse::Interaction::Pointer,
                    "{size:?} {bounds:?}"
                );
            }
        }
    }

    #[test]
    fn the_sidebar_collapses_and_becomes_a_drawer() {
        let mut app = showcase();
        run(&mut app, [Message::ToggleSidebar]);
        let mut ui = Simulator::with_size(settings(), (1100.0, 700.0), app.view());
        assert!(ui.find("Settings").is_err());
        drop(ui);

        let mut app = showcase();
        let narrow = (560.0, 700.0);
        let mut ui = Simulator::with_size(settings(), narrow, app.view());
        assert!(ui.find("Settings").is_err());
        drop(ui);

        run(&mut app, [Message::Drawer(true)]);
        let messages: Vec<Message> = {
            let mut ui = Simulator::with_size(settings(), narrow, app.view());
            ui.click("Settings").expect("the drawer is open");
            ui.into_messages().collect()
        };
        run(&mut app, messages);
        assert!(app.settings_open);
        assert!(!app.drawer);
    }

    #[test]
    fn the_menus_run_the_commands() {
        let mut app = showcase();
        run(&mut app, [Message::Menu(Some(1))]);
        let messages: Vec<Message> = {
            let mut ui = Simulator::with_size(settings(), (1100.0, 700.0), app.view());
            ui.click("Toggle high contrast").expect("item");
            ui.into_messages().collect()
        };
        run(&mut app, messages);

        assert!(app.appearance.chosen.high_contrast);
        assert_eq!(app.menu, None);
    }

    #[test]
    fn the_source_of_a_page_opens_in_a_dialog() {
        let mut app = on_page(PageId::Island);
        assert!(app.page.source().contains("The Island page"));
        run(&mut app, [Message::Source(true)]);

        let mut ui = Simulator::with_size(settings(), (1100.0, 700.0), app.view());
        assert!(ui.find("Close").is_ok());
        ui.tap_key(keyboard::key::Named::Escape);
        let messages: Vec<Message> = ui.into_messages().collect();
        run(&mut app, messages);
        assert!(!app.source_open);
    }

    /// The message that chooses `mode` and nothing else.
    fn with_mode(mode: ThemeMode) -> Message {
        Message::Preferences(AppearancePreferences {
            theme_mode: mode,
            ..AppearancePreferences::default()
        })
    }

    /// Compares the application at `size` with the golden `name`.
    fn golden(app: &Showcase, size: (f32, f32), name: &str) {
        let theme = app.theme();
        let mut ui = Simulator::with_size(settings(), size, app.view());
        let snapshot = ui.snapshot(&theme).expect("snapshot");

        oito2_ui_iced_test_utils::golden!(&snapshot, name);
    }

    #[test]
    fn showcase_golden() {
        let mut app = showcase();
        run(&mut app, [Message::OpenSettings]);

        for (mode, name) in [
            (ThemeMode::Light, "showcase_settings_light"),
            (ThemeMode::Dark, "showcase_settings_dark"),
        ] {
            run(&mut app, [with_mode(mode)]);
            golden(&app, (960.0, 680.0), name);
        }
    }

    #[test]
    fn frame_goldens() {
        let mut app = showcase();
        let wide = (1280.0, 760.0);

        for (mode, name) in [
            (ThemeMode::Light, "showcase_light"),
            (ThemeMode::Dark, "showcase_dark"),
        ] {
            run(&mut app, [with_mode(mode)]);
            golden(&app, wide, name);
        }

        run(
            &mut app,
            [with_mode(ThemeMode::Light), Message::ToggleContrast],
        );
        golden(&app, wide, "showcase_high_contrast");

        run(&mut app, [with_mode(ThemeMode::Light)]);
        golden(&app, (720.0, 480.0), "showcase_720");

        run(&mut app, [Message::Drawer(true)]);
        golden(&app, (560.0, 480.0), "showcase_drawer");

        run(&mut app, [Message::Navigate(PageId::AppSkeleton)]);
        golden(&app, (1100.0, 760.0), "showcase_app_skeleton");
    }
}
