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

//! Runs the conformance vectors of the OITO2 UI specification in
//! `tests/vectors/` that belong to this crate, and checks that the crates of
//! the workspace run every suite of the specification.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use iced::keyboard::key::{Code, Named, NativeCode, Physical};
use iced::keyboard::{Key, Modifiers};
use iced::{Color, Rectangle, Size};
use oito2_ui_iced::Theme;
use oito2_ui_iced::adaptation::AdaptiveComponent;
use oito2_ui_iced::collections::{self, SortDescriptor, SortDirection, fold_text};
use oito2_ui_iced::date::{Date, Time};
use oito2_ui_iced::format::{ByteUnits, Format};
use oito2_ui_iced::icon::Freedesktop;
use oito2_ui_iced::l10n::{
    AccentColor, Localizations, Month, TimeUnit, Weekday, first_day_of_week,
};
use oito2_ui_iced::overlay::anchored::{Placement, Side};
use oito2_ui_iced::password::{PasswordHint, PasswordStrength};
use oito2_ui_iced::shortcuts::{
    Command, CommandRegistry, KeyChord, KeyMatch, OperatingSystem, ParseShortcutError,
    SequenceMatcher, Shortcut,
};
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::breadcrumb::{self, BreadcrumbMetrics};
use oito2_ui_iced::widget::data_table::{self, ColumnWidth};
use oito2_ui_iced::widget::helpers::{ReadingDirection, drag_divider};
use oito2_ui_iced::widget::info::InfoType;
use oito2_ui_iced::widget::navigation_page::{self, Arrangement};
use oito2_ui_iced::widget::navigation_rail::NavigationRailStyle;
use oito2_ui_iced::widget::sheet::{self, Side as SheetSide};
use oito2_ui_iced::widget::sparkline::{self, SparklineStats, Trend};
use oito2_ui_iced::widget::timer::format_duration;
use oito2_ui_iced::widget::usage_bar::{self, UsageTone};
use oito2_ui_iced::widget::{
    alert, avatar, color_picker, command_palette, highlighted_text, master_detail, pagination,
    paned_view, touch_target, tour, week_schedule,
};
use oito2_ui_iced_test_utils::conformance::{self, Suite, run};
use serde_json::{Value, json};

#[test]
fn the_suites_give_their_expected_results() {
    run(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors"),
        &[
            Suite::new("adaptation/component-form", component_form),
            Suite::new("adaptation/sheet-size", sheet_size).single_precision(),
            Suite::new("collections/group-order", group_order),
            Suite::new("collections/page-move", page_move),
            Suite::new("collections/reorder", reorder),
            Suite::new("color/format-hex", format_hex),
            Suite::new("color/parse-hex", parse_hex),
            Suite::new("dates/format-date", format_date),
            Suite::new("dates/format-time", format_time),
            Suite::new("dates/parse-date", parse_date),
            Suite::new("dates/parse-time", parse_time),
            Suite::new("dates/week-number", week_number),
            Suite::new("files/mime-icon", mime_icon),
            Suite::new("format/bytes", bytes),
            Suite::new("format/compact-number", compact_number),
            Suite::new("format/duration", duration),
            Suite::new("format/number", number),
            Suite::new("format/parse-number", parse_number),
            Suite::new("format/relative-time", relative_time),
            Suite::new("l10n/locale-fallback", locale_fallback),
            Suite::new("l10n/messages", message),
            Suite::new("layout/divider-drag", divider_drag),
            Suite::new("layout/master-detail", master_detail_layout),
            Suite::new("layout/navigation-style", navigation_style),
            Suite::new("layout/pane-size", pane_size),
            Suite::new("layout/tap-target", tap_target),
            Suite::new("password/strength", password_strength),
            Suite::new("schemes/base", base_scheme),
            Suite::new("search/fold", fold),
            Suite::new("search/highlight", highlight),
            Suite::new("search/rank-commands", rank_commands),
            Suite::new("search/rank-commands", search_commands),
            Suite::new("shortcuts/dispatch", dispatch),
            Suite::new("shortcuts/event-key", event_key),
            Suite::new("shortcuts/label", shortcut_label),
            Suite::new("shortcuts/match", shortcut_match),
            Suite::new("shortcuts/parse", parse_shortcut),
            Suite::new("widgets/alert-stack", alert_stack),
            Suite::new("widgets/avatar", avatar_initials).part("/initials"),
            Suite::new("widgets/avatar", avatar_color).part("/color"),
            Suite::new("widgets/breadcrumb", breadcrumb),
            Suite::new("widgets/column-move", column_move),
            Suite::new("widgets/column-widths", column_widths).single_precision(),
            Suite::new("widgets/info-severity", info_severity),
            Suite::new("widgets/pagination", page_items),
            Suite::new("widgets/sort-cycle", sort_cycle),
            Suite::new("widgets/sparkline", sparkline),
            Suite::new("widgets/tour-placement", tour_placement),
            Suite::new("widgets/usage-bar", usage_bar),
            Suite::new("widgets/visible-columns", visible_columns),
            Suite::new("widgets/week-schedule-day-order", week_schedule_days),
            Suite::new("widgets/week-schedule-index", week_schedule_index),
        ],
    );
}

/// The suites that the crates of `oito2_ui_platform` run.
const PLATFORM_SUITES: [&str; 12] = [
    "color/contrast-ensure",
    "color/contrast-ratio",
    "color/foreground-for",
    "platform/desktop-environment",
    "platform/platform-flags",
    "platform/system-settings",
    "platform/system-settings-fallback",
    "window/button-layout-default",
    "window/button-layout-gnome",
    "window/button-layout-kde",
    "window/button-layout-xfwm",
    "window/control-style",
];

#[test]
fn the_workspace_runs_every_suite_of_the_specification() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the folder of the crates");
    let vectors = crates.join("oito2_ui_iced/tests/vectors");
    let index = conformance::read(&vectors.join("index.json"));
    let source = conformance::read(&vectors.join("source.json"));
    let expected: BTreeSet<String> = index["suites"]
        .as_array()
        .expect("suites")
        .iter()
        .map(|suite| text(suite).to_owned())
        .collect();
    let mut suites: Vec<String> = PLATFORM_SUITES.map(str::to_owned).to_vec();

    for folder in crates.read_dir().expect("the crates") {
        let folder = folder.expect("a crate").path();
        suites.extend(conformance::suites_in(&folder.join("tests/vectors")));
    }

    assert_eq!(suites.len(), expected.len(), "a suite runs twice");
    assert_eq!(suites.into_iter().collect::<BTreeSet<_>>(), expected);

    let spec = text(&index["spec"]);
    let minor = |version: &str| {
        let mut parts = version.split('.').map(str::to_owned);
        (parts.next(), parts.next())
    };

    assert_eq!(text(&source["tag"]), format!("v{spec}"));
    assert_eq!(minor(env!("CARGO_PKG_VERSION")), minor(spec));
}

fn text(value: &Value) -> &str {
    value.as_str().expect("a text")
}

fn flag(value: &Value) -> bool {
    value.as_bool().expect("a boolean")
}

/// A number; the ones JSON can't hold are texts, such as `"NaN"`.
fn real(value: &Value) -> f64 {
    value
        .as_f64()
        .or_else(|| value.as_str()?.parse().ok())
        .expect("a number")
}

fn count(value: &Value) -> usize {
    value
        .as_u64()
        .and_then(|count| usize::try_from(count).ok())
        .expect("a count")
}

fn single(value: &Value) -> f32 {
    real(value) as f32
}

fn whole(value: &Value) -> i64 {
    value.as_i64().expect("an integer")
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("a list")
}

fn texts(value: &Value) -> Vec<&str> {
    list(value).iter().map(text).collect()
}

fn localizations(input: &Value) -> Localizations {
    Localizations::for_locale(text(&input["locale"]))
}

fn format(input: &Value) -> Format {
    Format::new(text(&input["locale"]))
}

fn os(input: &Value) -> OperatingSystem {
    OperatingSystem::from_name(text(&input["os"])).expect("an operating system")
}

/// The numbers of a date `yyyy-mm-dd` or a time `hh:mm`.
fn parts(value: &Value) -> Vec<u32> {
    text(value)
        .split(['-', ':'])
        .map(|part| part.parse().expect("a number"))
        .collect()
}

fn date(value: &Value) -> Date {
    let parts = parts(value);
    let year = i32::try_from(parts[0]).expect("a year");

    Date::new(year, parts[1], parts[2]).expect("a date")
}

fn format_hex(input: &Value) -> Value {
    let color = Color::from_rgba(
        single(&input["red"]),
        single(&input["green"]),
        single(&input["blue"]),
        single(&input["alpha"]),
    );

    color_picker::to_hex(color, flag(&input["withAlpha"])).into()
}

fn parse_hex(input: &Value) -> Value {
    color_picker::from_hex(text(&input["text"]))
        .map(conformance::hex)
        .into()
}

fn format_date(input: &Value) -> Value {
    let localizations = localizations(input);
    let date = date(&input["date"]);

    match text(&input["format"]) {
        "compact" => localizations.compact_date(date).into(),
        "full" => localizations.full_date(date).into(),
        "monthYear" => localizations.month_year(date).into(),
        _ => Value::Null,
    }
}

fn format_time(input: &Value) -> Value {
    let parts = parts(&input["time"]);
    let time = Time::new(parts[0], parts[1]).expect("a time");

    localizations(input)
        .time_of_day(time, flag(&input["use24Hour"]))
        .into()
}

fn parse_date(input: &Value) -> Value {
    let year = i32::try_from(whole(&input["referenceYear"])).expect("a year");
    let reference = Date::new(year, 1, 1).expect("a date");

    localizations(input)
        .parse_date(text(&input["text"]), reference)
        .map(|date| format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day()))
        .into()
}

fn parse_time(input: &Value) -> Value {
    localizations(input)
        .parse_time(text(&input["text"]))
        .map(|time| format!("{:02}:{:02}", time.hour(), time.minute()))
        .into()
}

fn week_number(input: &Value) -> Value {
    date(&input["date"]).iso_week().into()
}

fn bytes(input: &Value) -> Value {
    let units = match text(&input["units"]) {
        "iec" => ByteUnits::Iec,
        _ => ByteUnits::Si,
    };
    let digits = usize::try_from(whole(&input["fractionDigits"])).expect("a digit count");

    format(input)
        .bytes(whole(&input["bytes"]), units, digits)
        .into()
}

fn compact_number(input: &Value) -> Value {
    format(input).compact_number(real(&input["value"])).into()
}

fn duration(input: &Value) -> Value {
    format_duration(
        whole(&input["milliseconds"]),
        flag(&input["tenths"]),
        flag(&input["countdown"]),
    )
    .into()
}

fn number(input: &Value) -> Value {
    let decimals = usize::try_from(whole(&input["decimals"])).expect("a digit count");

    format(input).number(real(&input["value"]), decimals).into()
}

fn parse_number(input: &Value) -> Value {
    format(input).parse_number(text(&input["text"])).into()
}

fn relative_time(input: &Value) -> Value {
    format(input)
        .relative_seconds(whole(&input["offsetSeconds"]))
        .into()
}

fn locale_fallback(input: &Value) -> Value {
    localizations(input).locale().tag().into()
}

fn message(input: &Value) -> Value {
    let l = *localizations(input);
    let args = &input["args"];
    let string = |name: &str| text(&args[name]);
    let strings = |name: &str| texts(&args[name]);
    let count = |name: &str| whole(&args[name]);

    let message: String = match text(&input["message"]) {
        "minimizeWindow" => l.minimize_window().into(),
        "maximizeWindow" => l.maximize_window().into(),
        "restoreWindow" => l.restore_window().into(),
        "closeWindow" => l.close_window().into(),
        "resizePane" => l.resize_pane().into(),
        "moreOptions" => l.more_options().into(),
        "scrollBack" => l.scroll_back().into(),
        "scrollForward" => l.scroll_forward().into(),
        "pageOf" => l.page_of(count("page"), count("count")),
        "partOf" => l.part_of(count("part"), count("count")),
        "justNow" => l.just_now().into(),
        "timeAgo" => l.time_ago(
            count("count"),
            TimeUnit::from_name(string("unit")).expect("a value"),
        ),
        "timeFromNow" => l.time_from_now(
            count("count"),
            TimeUnit::from_name(string("unit")).expect("a value"),
        ),
        "commandPaletteHint" => l.command_palette_hint().into(),
        "noCommandsFound" => l.no_commands_found().into(),
        "pressShortcut" => l.press_shortcut().into(),
        "noShortcut" => l.no_shortcut().into(),
        "clearShortcut" => l.clear_shortcut().into(),
        "keyboardShortcuts" => l.keyboard_shortcuts().into(),
        "searchShortcutsHint" => l.search_shortcuts_hint().into(),
        "noShortcutsFound" => l.no_shortcuts_found().into(),
        "generalShortcuts" => l.general_shortcuts().into(),
        "shortcutEntry" => l.shortcut_entry(string("label"), &strings("shortcuts")),
        "shortcutListSeparator" => l.shortcut_list_separator().into(),
        "noResults" => l.no_results().into(),
        "resultCount" => l.result_count(count("count")),
        "close" => l.close().into(),
        "dismiss" => l.dismiss().into(),
        "notifications" => l.notifications().into(),
        "resizeSheet" => l.resize_sheet().into(),
        "tourBack" => l.tour_back().into(),
        "tourNext" => l.tour_next().into(),
        "tourDone" => l.tour_done().into(),
        "tourSkip" => l.tour_skip().into(),
        "tourProgress" => l.tour_progress(count("step"), count("total")),
        "showPassword" => l.show_password().into(),
        "hidePassword" => l.hide_password().into(),
        "capsLockOn" => l.caps_lock_on().into(),
        "increase" => l.increase().into(),
        "decrease" => l.decrease().into(),
        "codeEntry" => l.code_entry(count("length")),
        "ratingValue" => l.rating_value(string("value"), count("max")),
        "removeItem" => l.remove_item(string("label")),
        "editText" => l.edit_text().into(),
        "hue" => l.hue().into(),
        "saturation" => l.saturation().into(),
        "brightness" => l.brightness().into(),
        "lightness" => l.lightness().into(),
        "opacity" => l.opacity().into(),
        "red" => l.red().into(),
        "green" => l.green().into(),
        "blue" => l.blue().into(),
        "saturationAndBrightness" => l.saturation_and_brightness().into(),
        "weekNumberHeading" => l.week_number_heading().into(),
        "weekNumber" => l.week_number(count("week")),
        "copied" => l.copied().into(),
        "copyFailed" => l.copy_failed().into(),
        "moveWithArrowKeys" => l.move_with_arrow_keys().into(),
        "mainMenu" => l.main_menu().into(),
        "searchOrRunCommand" => l.search_or_run_command().into(),
        "showSidebar" => l.show_sidebar().into(),
        "hideSidebar" => l.hide_sidebar().into(),
        "addTo" => l.add_to(string("section")),
        "appearanceStyle" => l.appearance_style().into(),
        "appearanceMode" => l.appearance_mode().into(),
        "appearanceSystem" => l.appearance_system().into(),
        "appearanceLight" => l.appearance_light().into(),
        "appearanceDark" => l.appearance_dark().into(),
        "appearanceHighContrast" => l.appearance_high_contrast().into(),
        "appearanceAccentColor" => l.appearance_accent_color().into(),
        "appearanceSystemAccent" => l.appearance_system_accent().into(),
        "appearanceShapes" => l.appearance_shapes().into(),
        "appearanceCorners" => l.appearance_corners().into(),
        "appearanceRound" => l.appearance_round().into(),
        "appearanceSlightlyRound" => l.appearance_slightly_round().into(),
        "appearanceSquare" => l.appearance_square().into(),
        "appearanceSpacing" => l.appearance_spacing().into(),
        "appearanceCompact" => l.appearance_compact().into(),
        "appearanceStandard" => l.appearance_standard().into(),
        "appearanceSpacious" => l.appearance_spacious().into(),
        "appearanceWindow" => l.appearance_window().into(),
        "appearanceDecoration" => l.appearance_decoration().into(),
        "appearanceAutomatic" => l.appearance_automatic().into(),
        "appearanceDecorationApp" => l.appearance_decoration_app().into(),
        "appearanceDecorationSystem" => l.appearance_decoration_system().into(),
        "accentName" => l.accent_name(AccentColor::from_name(string("accent")).expect("a value")),
        "moveUp" => l.move_up().into(),
        "moveDown" => l.move_down().into(),
        "moveLeft" => l.move_left().into(),
        "moveRight" => l.move_right().into(),
        "activateItem" => l.activate_item().into(),
        "pageNumber" => l.page_number(count("page")),
        "itemsPerPage" => l.items_per_page().into(),
        "stepOf" => l.step_of(count("step"), count("count")),
        "stepCompleted" => l.step_completed().into(),
        "stepCurrent" => l.step_current().into(),
        "stepError" => l.step_error().into(),
        "removeTagHint" => l.remove_tag_hint().into(),
        "hexColor" => l.hex_color().into(),
        "dateRange" => l.date_range(string("start"), string("end")),
        "infoInformation" => l.info_information().into(),
        "infoSuccess" => l.info_success().into(),
        "infoWarning" => l.info_warning().into(),
        "infoDanger" => l.info_danger().into(),
        "infoImportant" => l.info_important().into(),
        "loading" => l.loading().into(),
        "pendingChange" => l.pending_change().into(),
        "resizeColumn" => l.resize_column(string("column")),
        "notSorted" => l.not_sorted().into(),
        "sortedAscending" => l.sorted_ascending().into(),
        "sortedDescending" => l.sorted_descending().into(),
        "loadingMore" => l.loading_more().into(),
        "loadFailed" => l.load_failed().into(),
        "retry" => l.retry().into(),
        "noItems" => l.no_items().into(),
        "showMore" => l.show_more(count("count")),
        "showFewer" => l.show_fewer().into(),
        "statusOnline" => l.status_online().into(),
        "statusAway" => l.status_away().into(),
        "statusBusy" => l.status_busy().into(),
        "statusOffline" => l.status_offline().into(),
        "moreCount" => l.more_count(count("count")),
        "qrCode" => l.qr_code().into(),
        "qrTooLong" => l.qr_too_long().into(),
        "signature" => l.signature().into(),
        "signHere" => l.sign_here().into(),
        "signed" => l.signed().into(),
        "empty" => l.empty().into(),
        "undo" => l.undo().into(),
        "clear" => l.clear().into(),
        "imageCropper" => l.image_cropper().into(),
        "rotateLeft" => l.rotate_left().into(),
        "rotateRight" => l.rotate_right().into(),
        "flipHorizontally" => l.flip_horizontally().into(),
        "zoomIn" => l.zoom_in().into(),
        "zoomOut" => l.zoom_out().into(),
        "reset" => l.reset().into(),
        "dropFilesHere" => l.drop_files_here().into(),
        "chooseFiles" => l.choose_files().into(),
        "chooseFile" => l.choose_file().into(),
        "acceptedFileTypes" => l.accepted_file_types(string("types")),
        "maxFileSizeHint" => l.max_file_size_hint(string("size")),
        "fileTypeNotAccepted" => l.file_type_not_accepted(string("name")),
        "fileTooLarge" => l.file_too_large(string("name"), string("size")),
        "tooManyFiles" => l.too_many_files(string("name"), count("max")),
        "folderNotAccepted" => l.folder_not_accepted(string("name")),
        "fileUnreadable" => l.file_unreadable(string("name")),
        "download" => l.download().into(),
        "downloadUnavailable" => l.download_unavailable().into(),
        "passwordStrength" => l.password_strength().into(),
        "passwordVeryWeak" => l.password_very_weak().into(),
        "passwordWeak" => l.password_weak().into(),
        "passwordFair" => l.password_fair().into(),
        "passwordGood" => l.password_good().into(),
        "passwordStrong" => l.password_strong().into(),
        "passwordAvoidCommon" => l.password_avoid_common().into(),
        "passwordAvoidPersonalInfo" => l.password_avoid_personal_info().into(),
        "passwordAvoidWords" => l.password_avoid_words().into(),
        "passwordAvoidDates" => l.password_avoid_dates().into(),
        "passwordAvoidSequences" => l.password_avoid_sequences().into(),
        "passwordAvoidRepeats" => l.password_avoid_repeats().into(),
        "passwordAddLength" => l.password_add_length().into(),
        "passwordMixCharacters" => l.password_mix_characters().into(),
        "weekSchedule" => l.week_schedule().into(),
        "scheduleSlot" => l.schedule_slot(
            string("day"),
            string("start"),
            string("end"),
            string("value"),
        ),
        "usageOf" => l.usage_of(string("used"), string("total")),
        "noData" => l.no_data().into(),
        "trendRising" => l.trend_rising().into(),
        "trendSteady" => l.trend_steady().into(),
        "trendFalling" => l.trend_falling().into(),
        "sparklineValue" => l.sparkline_value(string("value")),
        "sparklineSummary" => l.sparkline_summary(
            string("min"),
            string("max"),
            string("last"),
            string("trend"),
        ),
        "codeEditor" => l.code_editor().into(),
        "applyingSyntaxHighlighting" => l.applying_syntax_highlighting().into(),
        "lineMessage" => l.line_message(count("line"), string("kind"), string("message")),
        "dropFilesOrFoldersHere" => l.drop_files_or_folders_here().into(),
        "folderItem" => l.folder_item().into(),
        "accounts" => l.accounts().into(),
        "addAccount" => l.add_account().into(),
        "switchAccount" => l.switch_account(string("current")),
        "pendingCount" => l.pending_count(count("count")),
        "pathBar" => l.path_bar().into(),
        "showPathSegments" => l.show_path_segments().into(),
        "editPath" => l.edit_path().into(),
        "currentLocation" => l.current_location().into(),
        "dragToReorder" => l.drag_to_reorder().into(),
        "cantDropHere" => l.cant_drop_here().into(),
        "dragItemCount" => l.drag_item_count(count("count")),
        "movedToPosition" => l.moved_to_position(string("item"), count("position"), count("count")),
        "movedInto" => l.moved_into(string("item"), string("parent"), count("position")),
        "movedToTopLevel" => l.moved_to_top_level(string("item"), count("position")),
        "indentItem" => l.indent_item().into(),
        "outdentItem" => l.outdent_item().into(),
        "moveColumnLeft" => l.move_column_left().into(),
        "moveColumnRight" => l.move_column_right().into(),
        "movedColumn" => l.moved_column(string("column"), count("position"), count("count")),
        "resetColumns" => l.reset_columns().into(),
        "fieldRequired" => l.field_required().into(),
        "invalidValue" => l.invalid_value().into(),
        "formErrorSummary" => l.form_error_summary(count("count")),
        "formErrorCount" => l.form_error_count(count("count")),
        "goToField" => l.go_to_field().into(),
        "unsavedChangesTitle" => l.unsaved_changes_title().into(),
        "unsavedChangesMessage" => l.unsaved_changes_message().into(),
        "keepEditing" => l.keep_editing().into(),
        "discardChanges" => l.discard_changes().into(),
        "saveChanges" => l.save_changes().into(),
        "jsonRoot" => l.json_root().into(),
        "pageCounter" => l.page_counter(count("page"), count("count")),
        "moreCountShort" => l.more_count_short(count("count")),
        "labelledError" => l.labelled_error(string("label"), string("message")),
        "commandSearchLabel" => l.command_search_label(string("hint"), string("shortcut")),
        "colorFormatHex" => l.color_format_hex().into(),
        "colorFormatRgb" => l.color_format_rgb().into(),
        "colorFormatHsl" => l.color_format_hsl().into(),
        "redShort" => l.red_short().into(),
        "greenShort" => l.green_short().into(),
        "blueShort" => l.blue_short().into(),
        "hueShort" => l.hue_short().into(),
        "saturationShort" => l.saturation_short().into(),
        "lightnessShort" => l.lightness_short().into(),
        "labelledValue" => l.labelled_value(string("label"), string("value")),
        "valueRange" => l.value_range(string("start"), string("end")),
        "zoom" => l.zoom().into(),
        "back" => l.back().into(),
        "search" => l.search().into(),
        "clearText" => l.clear_text().into(),
        "copy" => l.copy().into(),
        "ok" => l.ok().into(),
        "cancel" => l.cancel().into(),
        "previousPage" => l.previous_page().into(),
        "nextPage" => l.next_page().into(),
        "previousMonth" => l.previous_month().into(),
        "nextMonth" => l.next_month().into(),
        "today" => l.today().into(),
        "enterDate" => l.enter_date().into(),
        "dateHint" => l.date_hint().into(),
        "invalidDate" => l.invalid_date().into(),
        "dateOutOfRange" => l.date_out_of_range().into(),
        "selectDate" => l.select_date().into(),
        "enterTime" => l.enter_time().into(),
        "invalidTime" => l.invalid_time().into(),
        "selectTime" => l.select_time().into(),
        "timeAm" => l.time_am().into(),
        "timePm" => l.time_pm().into(),
        "monthName" => l.month_name(Month::from_name(string("month")).expect("a value")),
        "weekdayName" => l.weekday_name(Weekday::from_name(string("weekday")).expect("a value")),
        "weekdayShort" => l.weekday_short(Weekday::from_name(string("weekday")).expect("a value")),
        "weekdayNarrow" => {
            l.weekday_narrow(Weekday::from_name(string("weekday")).expect("a value"))
        }
        "monthYear" => l.month_year(string("month"), count("year")),
        "paste" => l.paste().into(),
        "fullDate" => l.full_date(
            string("weekday"),
            count("day"),
            string("month"),
            count("year"),
        ),
        _ => return Value::Null,
    };

    message.into()
}

fn master_detail_layout(input: &Value) -> Value {
    let breakpoint = input["breakpoint"]
        .as_f64()
        .map_or(master_detail::DEFAULT_BREAKPOINT, |width| width as f32);

    if master_detail::is_wide(single(&input["width"]), breakpoint) {
        "wide".into()
    } else {
        "narrow".into()
    }
}

fn navigation_style(input: &Value) -> Value {
    let forced = input["style"].as_str().map(|name| match name {
        "compact" => NavigationRailStyle::Compact,
        "labelled" => NavigationRailStyle::Labelled,
        _ => NavigationRailStyle::LabelledExtended,
    });
    let breakpoint = |name: &str| input[name].as_f64().map(|width| width as f32);
    let arrangement = navigation_page::arrangement(
        single(&input["width"]),
        flag(&input["usesTouchInput"]),
        count(&input["destinations"]),
        breakpoint("compactBreakpoint").unwrap_or(navigation_page::COMPACT_BREAKPOINT),
        breakpoint("extendedBreakpoint"),
        forced,
    );

    match arrangement {
        Arrangement::Bar => "bottomBar",
        Arrangement::Rail(NavigationRailStyle::Compact) => "compact",
        Arrangement::Rail(NavigationRailStyle::Labelled) => "labelled",
        Arrangement::Rail(NavigationRailStyle::LabelledExtended) => "labelledExtended",
    }
    .into()
}

fn pane_size(input: &Value) -> Value {
    paned_view::clamp_pane_size(
        single(&input["size"]),
        single(&input["minPaneSize"]),
        single(&input["minPageSize"]),
        single(&input["available"]),
    )
    .into()
}

fn base_scheme(input: &Value) -> Value {
    let brightness = match text(&input["brightness"]) {
        "dark" => Brightness::Dark,
        _ => Brightness::Light,
    };
    let contrast = if flag(&input["highContrast"]) {
        Contrast::High
    } else {
        Contrast::Standard
    };
    let accent = Accent::ALL
        .into_iter()
        .find(|accent| accent.name() == text(&input["accent"]));

    accent
        .map(|accent| {
            conformance::scheme(Theme::base(brightness, accent.color(), contrast).roles())
        })
        .into()
}

fn fold(input: &Value) -> Value {
    fold_text(text(&input["text"])).into()
}

/// The matches as pairs of code point positions.
fn highlight(input: &Value) -> Value {
    let content = text(&input["text"]);
    let options = highlighted_text::Options {
        split_words: flag(&input["splitWords"]),
        ignore_case: flag(&input["ignoreCase"]),
        whole_words: flag(&input["wholeWords"]),
        match_all: flag(&input["matchAll"]),
    };
    let position = |byte: usize| content[..byte].chars().count();

    highlighted_text::matches(
        content,
        text(&input["query"]),
        &texts(&input["queries"]),
        options,
    )
    .into_iter()
    .map(|range| json!([position(range.start), position(range.end)]))
    .collect()
}

/// The commands of an input, in order.
fn commands(input: &Value) -> Vec<Command<()>> {
    list(&input["commands"])
        .iter()
        .map(|command| {
            let mut entry = Command::new(text(&command["id"]), text(&command["label"]), ())
                .with_keywords(texts(&command["keywords"]))
                .with_enabled(command["enabled"].as_bool().unwrap_or(true));
            entry.description = command["description"].as_str().map(str::to_owned);
            entry.group = command["group"].as_str().map(str::to_owned);
            entry
        })
        .collect()
}

/// The commands the palette finds.
fn rank_commands(input: &Value) -> Value {
    let commands = commands(input);
    let commands: Vec<&Command<()>> = commands.iter().collect();

    command_palette::matching_commands(&commands, text(&input["query"]))
        .into_iter()
        .map(|command| command.id.as_str())
        .collect()
}

/// The commands the registry finds.
fn search_commands(input: &Value) -> Value {
    let mut registry = CommandRegistry::new();

    for command in commands(input) {
        registry.register(command);
    }

    registry
        .search(text(&input["query"]))
        .into_iter()
        .map(|command| command.id.as_str())
        .collect()
}

/// The commands that run.
fn dispatch(input: &Value) -> Value {
    let mut scopes = Vec::new();

    for scope in list(&input["scopes"]) {
        let mut registry = CommandRegistry::new();

        for command in list(scope) {
            let id = text(&command["command"]);
            let mut entry = Command::new(id, id, id.to_owned())
                .with_enabled(command["enabled"].as_bool().unwrap_or(true));

            let mut shortcuts = texts(&command["shortcuts"])
                .into_iter()
                .map(|shortcut| Shortcut::parse(shortcut).expect("a shortcut"));

            if let Some(shortcut) = shortcuts.next() {
                entry = entry.with_shortcut(shortcut);
            }

            entry = entry.with_alternate_shortcuts(shortcuts);
            registry.register(entry);
        }

        scopes.push(registry);
    }

    let scopes: Vec<&CommandRegistry<String>> = scopes.iter().collect();
    let mut matcher = SequenceMatcher::default();
    let now = Instant::now();
    let mut ran = Vec::new();

    for press in list(&input["presses"]) {
        let shortcut = Shortcut::parse(text(&press["chord"])).expect("a chord");
        let chord = &shortcut.chords()[0];

        if let KeyMatch::Run(command) = matcher.press(
            &scopes,
            chord,
            os(input),
            flag(&input["textField"]),
            press["repeat"].as_bool().unwrap_or(false),
            now,
        ) {
            ran.push(command.id.clone());
        }
    }

    ran.into()
}

/// The position of a key by its name in the vectors.
fn physical(code: &str) -> Physical {
    let code = match code {
        "Slash" => Code::Slash,
        "IntlRo" => Code::IntlRo,
        "Minus" => Code::Minus,
        "Comma" => Code::Comma,
        "IntlBackslash" => Code::IntlBackslash,
        "Period" => Code::Period,
        "Semicolon" => Code::Semicolon,
        "Equal" => Code::Equal,
        "NumpadAdd" => Code::NumpadAdd,
        "BracketLeft" => Code::BracketLeft,
        "BracketRight" => Code::BracketRight,
        "NumpadEnter" => Code::NumpadEnter,
        "Enter" => Code::Enter,
        "KeyK" => Code::KeyK,
        "KeyY" => Code::KeyY,
        "KeyQ" => Code::KeyQ,
        "Digit0" => Code::Digit0,
        "Digit1" => Code::Digit1,
        "Digit2" => Code::Digit2,
        "Digit6" => Code::Digit6,
        "Numpad1" => Code::Numpad1,
        _ => return Physical::Unidentified(NativeCode::Unidentified),
    };

    Physical::Code(code)
}

/// The key of a press.
fn event_key(input: &Value) -> Value {
    let key = match text(&input["key"]) {
        "Enter" | "NumpadEnter" => Key::Named(Named::Enter),
        character => Key::Character(character.into()),
    };
    let modifiers = if flag(&input["shift"]) {
        Modifiers::SHIFT
    } else {
        Modifiers::empty()
    };

    KeyChord::from_event(&key, physical(text(&input["code"])), modifiers)
        .map(|chord| key_name(&chord.key))
        .into()
}

/// The name of `key` in the vectors.
fn key_name(key: &Key) -> String {
    match key {
        Key::Named(Named::Escape) => "Esc".to_owned(),
        Key::Named(named) => format!("{named:?}").replace("Arrow", ""),
        Key::Character(character) => character.to_uppercase(),
        Key::Unidentified => String::new(),
    }
}

fn shortcut_label(input: &Value) -> Value {
    Shortcut::parse(text(&input["shortcut"]))
        .ok()
        .map(|shortcut| shortcut.label(os(input)))
        .into()
}

fn shortcut_match(input: &Value) -> Value {
    let parse = |name: &str| Shortcut::parse(text(&input[name])).expect("a shortcut");
    let (shortcut, other) = (parse("shortcut"), parse("other"));

    json!({
        "matches": shortcut.matches(&other, os(input)),
        "startsWith": shortcut.starts_with(&other, os(input)),
    })
}

fn parse_shortcut(input: &Value) -> Value {
    match Shortcut::parse(text(&input["text"])) {
        Ok(shortcut) => shortcut
            .chords()
            .iter()
            .map(|chord| {
                json!({
                    "key": key_name(&chord.key),
                    "primary": chord.primary,
                    "control": chord.control,
                    "shift": chord.shift,
                    "alt": chord.alt,
                    "meta": chord.meta,
                })
            })
            .collect(),
        Err(ParseShortcutError::UnknownKey(name)) => json!({ "error": "unknownKey", "name": name }),
        Err(ParseShortcutError::UnknownModifier(name)) => {
            json!({ "error": "unknownModifier", "name": name })
        }
    }
}

fn avatar_initials(input: &Value) -> Value {
    avatar::initials(text(&input["name"])).into()
}

fn avatar_color(input: &Value) -> Value {
    let color = avatar::color_for(text(&input["name"]));

    Accent::ALL
        .into_iter()
        .find(|accent| Some(accent.color()) == color)
        .map(Accent::name)
        .into()
}

fn page_items(input: &Value) -> Value {
    let count = |name: &str| u32::try_from(whole(&input[name])).expect("a count");

    pagination::items(
        count("page"),
        count("count"),
        count("siblingCount"),
        count("boundaryCount"),
    )
    .into()
}

/// The first day of the week of the locale and the day of each row.
fn week_schedule_days(input: &Value) -> Value {
    let first = first_day_of_week(text(&input["locale"]));
    let days: Vec<usize> = (0..7)
        .map(|row| week_schedule::day_of_row(row, first))
        .collect();

    json!({ "firstDayOfWeekIndex": first, "days": days })
}

fn week_schedule_index(input: &Value) -> Value {
    week_schedule::index_of(
        count(&input["day"]),
        count(&input["slot"]),
        count(&input["slotsPerDay"]),
    )
    .into()
}

fn mime_icon(input: &Value) -> Value {
    Freedesktop::for_mime_type(text(&input["mimeType"]))
        .name()
        .into()
}

fn tap_target(input: &Value) -> Value {
    let control = Size::new(single(&input["width"]), single(&input["height"]));
    let target = touch_target::tap_target(control, flag(&input["usesTouchInput"]));

    json!({ "width": target.width, "height": target.height })
}

fn password_strength(input: &Value) -> Value {
    let strength =
        PasswordStrength::estimate(text(&input["password"]), &texts(&input["userInputs"]));
    let hints: Vec<&str> = strength
        .hints
        .iter()
        .map(|hint| match hint {
            PasswordHint::AvoidCommon => "avoidCommon",
            PasswordHint::AvoidPersonalInfo => "avoidPersonalInfo",
            PasswordHint::AvoidWords => "avoidWords",
            PasswordHint::AvoidDates => "avoidDates",
            PasswordHint::AvoidSequences => "avoidSequences",
            PasswordHint::AvoidRepeats => "avoidRepeats",
            PasswordHint::AddLength => "addLength",
            PasswordHint::MixCharacters => "mixCharacters",
        })
        .collect();

    json!({ "level": strength.level, "hints": hints })
}

fn info_type(value: &Value) -> InfoType {
    match text(value) {
        "success" => InfoType::Success,
        "warning" => InfoType::Warning,
        "danger" => InfoType::Danger,
        "important" => InfoType::Important,
        _ => InfoType::Information,
    }
}

fn info_severity(input: &Value) -> Value {
    info_type(&input["type"]).severity().into()
}

fn alert_stack(input: &Value) -> Value {
    let types: Vec<InfoType> = list(&input["types"]).iter().map(info_type).collect();
    let leaving: Vec<usize> = list(&input["leaving"]).iter().map(count).collect();
    let arrangement = alert::arrange(
        &types,
        count(&input["maxVisible"]),
        flag(&input["expanded"]),
        &leaving,
    );

    json!({ "visible": arrangement.visible, "hidden": arrangement.hidden })
}

fn breadcrumb(input: &Value) -> Value {
    let widths: Vec<f32> = list(&input["widths"]).iter().map(single).collect();
    let fitted = breadcrumb::collapse(
        &widths,
        single(&input["maxWidth"]),
        BreadcrumbMetrics {
            button_width: single(&input["buttonWidth"]),
            min_segment_width: single(&input["minSegmentWidth"]),
            edit_width: single(&input["editWidth"]),
        },
    );
    let (collapsed, visible): (Vec<usize>, Vec<usize>) =
        (0..widths.len()).partition(|index| fitted.collapsed.contains(index));

    json!({
        "visible": visible,
        "collapsed": collapsed,
        "lastTruncated": fitted.last_truncated,
    })
}

fn column_widths(input: &Value) -> Value {
    let columns: Vec<(&str, ColumnWidth)> = list(&input["columns"])
        .iter()
        .map(|column| {
            let width = &column["width"];
            let width = match width["fixed"].as_f64() {
                Some(fixed) => ColumnWidth::Fixed(fixed as f32),
                None => ColumnWidth::Flex {
                    flex: single(&width["flex"]),
                    min: single(&width["min"]),
                },
            };

            (text(&column["id"]), width)
        })
        .collect();
    let overrides = input["overrides"]
        .as_object()
        .expect("overrides")
        .iter()
        .map(|(id, width)| (id.clone(), single(width)))
        .collect();

    data_table::column_widths(&columns, single(&input["available"]), &overrides).into()
}

fn sort_cycle(input: &Value) -> Value {
    let current = input["current"].as_object().map(|sort| {
        SortDescriptor::new(text(&sort["column"])).with_direction(match text(&sort["direction"]) {
            "descending" => SortDirection::Descending,
            _ => SortDirection::Ascending,
        })
    });

    data_table::next_sort(current.as_ref(), text(&input["activated"]))
        .map(|sort| {
            let direction = match sort.direction {
                SortDirection::Ascending => "ascending",
                SortDirection::Descending => "descending",
            };

            json!({ "column": sort.column, "direction": direction })
        })
        .into()
}

fn usage_bar(input: &Value) -> Value {
    let fraction = usage_bar::fraction(real(&input["value"]), real(&input["total"]));
    let tone = match usage_bar::tone(
        fraction,
        real(&input["warningAt"]),
        real(&input["dangerAt"]),
    ) {
        UsageTone::Neutral => None,
        UsageTone::Warning => Some("warning"),
        UsageTone::Danger => Some("danger"),
    };

    json!({ "fraction": fraction, "tone": tone })
}

fn sparkline(input: &Value) -> Value {
    let values: Vec<f64> = list(&input["values"]).iter().map(real).collect();
    let threshold = real(&input["trendThreshold"]);
    let stats = SparklineStats::of(&values);
    let summary = |l10n: Localizations| sparkline::describe(stats.as_ref(), threshold, &l10n);

    json!({
        "stats": stats.map(|stats| json!({
            "count": stats.count,
            "min": stats.min,
            "max": stats.max,
            "first": stats.first,
            "last": stats.last,
            "minIndex": stats.min_index,
            "maxIndex": stats.max_index,
            "lastIndex": stats.last_index,
            "trend": match stats.trend(threshold) {
                Trend::Rising => "rising",
                Trend::Steady => "steady",
                Trend::Falling => "falling",
            },
        })),
        "summary": {
            "en": summary(Localizations::en()),
            "pt-BR": summary(Localizations::pt_br()),
        },
    })
}

/// The form of a component, by its name in the vectors.
fn component_form(input: &Value) -> Value {
    let (component, little, otherwise) = match text(&input["component"]) {
        "menuBar" => (AdaptiveComponent::MenuBar, "button", "bar"),
        "headerBar" => (AdaptiveComponent::HeaderBar, "split", "single"),
        "sidebar" => (AdaptiveComponent::Sidebar, "drawer", "inline"),
        "shortcutsHelp" => (AdaptiveComponent::ShortcutsHelp, "oneColumn", "twoColumns"),
        "pagination" => (AdaptiveComponent::Pagination, "counter", "pages"),
        "propertyList" => (AdaptiveComponent::PropertyList, "stacked", "columns"),
        "commandSearch" => (AdaptiveComponent::CommandSearch, "icon", "field"),
        "accountSwitcher" => (AdaptiveComponent::AccountSwitcher, "avatar", "full"),
        _ => return Value::Null,
    };

    if component.has_little_room(single(&input["width"]), flag(&input["usesTouchInput"])) {
        little.into()
    } else {
        otherwise.into()
    }
}

fn sheet_size(input: &Value) -> Value {
    let window = Size::new(
        single(&input["windowWidth"]),
        single(&input["windowHeight"]),
    );
    let side = match text(&input["side"]) {
        "bottom" => SheetSide::Bottom,
        _ => SheetSide::End,
    };
    let size = sheet::sheet_size(window, side, input["size"].as_f64().map(|size| size as f32));

    json!({ "width": size.width, "maxHeight": size.height })
}

fn group_order(input: &Value) -> Value {
    let groups: Vec<Option<&str>> = list(&input["groups"]).iter().map(Value::as_str).collect();

    collections::group_order(&groups).into()
}

fn page_move(input: &Value) -> Value {
    let disabled: Vec<usize> = list(&input["disabled"]).iter().map(count).collect();
    let rows = collections::page_rows(single(&input["viewport"]), single(&input["rowHeight"]));
    let active = (!input["active"].is_null()).then(|| count(&input["active"]));

    collections::page_move(
        active,
        rows,
        count(&input["count"]),
        text(&input["direction"]) == "down",
        |row| !disabled.contains(&row),
    )
    .into()
}

fn reorder(input: &Value) -> Value {
    collections::reordered_index(count(&input["from"]), count(&input["gap"])).into()
}

/// The size after each movement of one drag.
fn divider_drag(input: &Value) -> Value {
    let mut dragged = single(&input["size"]);
    let min = single(&input["min"]);
    let max = input["max"].as_f64().map(|max| max as f32);

    list(&input["moves"])
        .iter()
        .map(|delta| drag_divider(&mut dragged, single(delta), min, max))
        .collect()
}

/// The order the user chose; none is the declared one.
fn column_order(input: &Value) -> Vec<&str> {
    input["order"]
        .as_array()
        .map_or_else(Vec::new, |order| order.iter().map(text).collect())
}

fn visible_columns(input: &Value) -> Value {
    data_table::visible_columns(
        &texts(&input["columns"]),
        &column_order(input),
        &texts(&input["hidden"]),
        flag(&input["firstColumnFixed"]),
    )
    .into()
}

fn column_move(input: &Value) -> Value {
    data_table::move_column(
        &texts(&input["columns"]),
        &column_order(input),
        &texts(&input["hidden"]),
        count(&input["pinned"]),
        flag(&input["firstColumnFixed"]),
        text(&input["column"]),
        count(&input["gap"]),
    )
    .into()
}

fn tour_placement(input: &Value) -> Value {
    let size = |value: &Value| Size::new(single(&value["width"]), single(&value["height"]));
    let target = &input["target"];
    let placement = match text(&input["placement"]) {
        "top" => Placement::Top,
        "bottom" => Placement::Bottom,
        "start" => Placement::Start,
        _ => Placement::End,
    };
    let direction = if flag(&input["rightToLeft"]) {
        ReadingDirection::RightToLeft
    } else {
        ReadingDirection::LeftToRight
    };
    let card = tour::place_card(
        size(&input["available"]),
        Rectangle {
            x: single(&target["left"]),
            y: single(&target["top"]),
            width: single(&target["width"]),
            height: single(&target["height"]),
        },
        size(&input["card"]),
        placement,
        direction,
    );
    let side = card.side.map(|side| match side {
        Side::Top => "top",
        Side::Bottom => "bottom",
        Side::Left => "left",
        Side::Right => "right",
    });

    json!({ "side": side, "left": card.position.x, "top": card.position.y })
}
