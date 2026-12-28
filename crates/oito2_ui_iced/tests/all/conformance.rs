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
use std::time::{Duration, Instant};

use iced::Color;
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use oito2_ui_iced::Theme;
use oito2_ui_iced::collections::fold_text;
use oito2_ui_iced::date::{Date, Time};
use oito2_ui_iced::format::{ByteUnits, Format};
use oito2_ui_iced::l10n::{Localizations, TimeUnit};
use oito2_ui_iced::shortcuts::{
    Command, CommandRegistry, KeyChord, KeyMatch, OperatingSystem, ParseShortcutError,
    SequenceMatcher, Shortcut,
};
use oito2_ui_iced::theme::{Brightness, Contrast};
use oito2_ui_iced::tokens::Accent;
use oito2_ui_iced::widget::navigation_page::{self, Arrangement};
use oito2_ui_iced::widget::navigation_rail::NavigationRailStyle;
use oito2_ui_iced::widget::timer::{Timer, format_duration, timer_label};
use oito2_ui_iced::widget::{
    avatar, color_picker, command_palette, highlighted_text, master_detail, pagination, paned_view,
};
use oito2_ui_iced_test_utils::conformance::{self, Suite, run};
use serde_json::{Value, json};

#[test]
fn the_suites_give_their_expected_results() {
    run(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors"),
        &[
            Suite::new("color/format-hex", format_hex),
            Suite::new("color/parse-hex", parse_hex),
            Suite::new("dates/format-date", format_date)
                .pending(4, "1,4,7,10,13,16,19,22,25,28,31,34,37"),
            Suite::new("dates/format-time", format_time),
            Suite::new("dates/parse-date", parse_date),
            Suite::new("dates/parse-time", parse_time).pending(4, "18-19,27,30,53-54,62,65"),
            Suite::new("dates/week-number", week_number),
            Suite::missing("files/mime-icon", 5),
            Suite::new("format/bytes", bytes).pending(5, "357-359"),
            Suite::new("format/compact-number", compact_number)
                .pending(5, "30-39,48-49,58-59,62-63"),
            Suite::new("format/duration", duration).pending(5, "68-77"),
            Suite::new("format/number", number).pending(5, "14-15,43-44"),
            Suite::new("format/parse-number", parse_number),
            Suite::new("format/relative-time", relative_time),
            Suite::new("l10n/locale-fallback", locale_fallback),
            Suite::new("l10n/messages", message).pending(
                4,
                "14-17,19-22,51-75,80,93-101,126-165,167-173,214,216,224-245,260-263, \
265-268,297-321,326,339-347,350,372-411,413-419,460,462,470-525, \
528-529,548-555,557-559,563-637",
            ),
            Suite::new("layout/master-detail", master_detail_layout),
            Suite::new("layout/navigation-style", navigation_style)
                .pending(5, "135,137,153-154,162-165,171-174"),
            Suite::new("layout/pane-size", pane_size),
            Suite::missing("layout/tap-target", 5),
            Suite::missing("password/strength", 5),
            Suite::new("schemes/base", base_scheme).pending(2, "0-23"),
            Suite::missing("schemes/selection", 2),
            Suite::new("search/fold", fold).pending(5, "21-23"),
            Suite::new("search/highlight", highlight).pending(5, "11,19"),
            Suite::new("search/rank-commands", rank_commands),
            Suite::new("search/rank-commands", search_commands).pending(5, "4-5,25"),
            Suite::new("shortcuts/dispatch", dispatch).pending(5, "12-13,15,17-19,24"),
            Suite::new("shortcuts/event-key", event_key)
                .pending(5, "0-1,4,6-7,9-10,12-13,23,25-27"),
            Suite::new("shortcuts/label", shortcut_label).pending(5, "13,31"),
            Suite::new("shortcuts/match", shortcut_match),
            Suite::new("shortcuts/parse", parse_shortcut),
            Suite::missing("widgets/alert-stack", 5),
            Suite::new("widgets/avatar", avatar_initials)
                .part("/initials")
                .pending(5, "17"),
            Suite::new("widgets/avatar", avatar_color)
                .part("/color")
                .pending(2, "0-5,7-12,15,17-19,21-25,27"),
            Suite::missing("widgets/breadcrumb", 5),
            Suite::missing("widgets/column-widths", 5),
            Suite::missing("widgets/info-severity", 5),
            Suite::new("widgets/pagination", page_items),
            Suite::missing("widgets/sort-cycle", 5),
            Suite::missing("widgets/sparkline", 5),
            Suite::missing("widgets/usage-bar", 5),
            Suite::new("widgets/week-schedule-day-order", first_day_of_week)
                .part("/firstDayOfWeekIndex")
                .pending(5, "1,4-6"),
            Suite::missing("widgets/week-schedule-day-order", 5).part("/days"),
            Suite::missing("widgets/week-schedule-index", 5),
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

/// The text of a time. The formatter takes a `Duration`, so a negative time
/// has no answer.
fn duration(input: &Value) -> Value {
    let Ok(milliseconds) = u64::try_from(whole(&input["milliseconds"])) else {
        return Value::Null;
    };
    let time = Duration::from_millis(milliseconds);
    let tenths = flag(&input["tenths"]);

    if flag(&input["countdown"]) {
        timer_label(&Timer::countdown(time), Instant::now(), tenths).into()
    } else {
        format_duration(time, tenths).into()
    }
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
    localizations(input).locale_name.replace('_', "-").into()
}

/// The name of a string: `closeWindow` is `close_window`.
fn snake_case(key: &str) -> String {
    let mut name = String::new();

    for c in key.chars() {
        if c.is_ascii_uppercase() {
            name.push('_');
        }

        name.push(c.to_ascii_lowercase());
    }

    name
}

fn message(input: &Value) -> Value {
    let l = localizations(input);
    let args = &input["args"];
    let string = |name: &str| text(&args[name]);
    let count = |name: &str| whole(&args[name]);
    let unit = || TimeUnit::from_name(string("unit")).expect("a time unit");

    let message = match text(&input["message"]) {
        "pageOf" => l.page_of(count("page"), count("count")),
        "partOf" => l.part_of(count("part"), count("count")),
        "timeAgo" => l.time_ago(count("count"), unit()),
        "timeFromNow" => l.time_from_now(count("count"), unit()),
        "resultCount" => l.result_count(count("count")),
        "tourProgress" => l.tour_progress(count("step"), count("total")),
        "codeEntry" => l.code_entry(count("length")),
        "ratingValue" => l.rating_value(string("value"), count("max")),
        "removeItem" => l.remove_item(string("label")),
        "weekNumber" => l.week_number(count("week")),
        "pageNumber" => l.page_number(count("page")),
        "stepOf" => l.step_of(count("step"), count("count")),
        "dateRange" => l.date_range(string("start"), string("end")),
        "moreCount" => l.more_count(count("count")),
        "acceptedFileTypes" => l.accepted_file_types(string("types")),
        "maxFileSizeHint" => l.max_file_size_hint(string("size")),
        "fileTypeNotAccepted" => l.file_type_not_accepted(string("name")),
        "fileTooLarge" => l.file_too_large(string("name"), string("size")),
        "tooManyFiles" => l.too_many_files(string("name"), count("max")),
        "folderNotAccepted" => l.folder_not_accepted(string("name")),
        name => {
            let name = snake_case(name);

            return l.get(&name).or_else(|| l.material.get(&name)).into();
        }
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

/// The commands that run. A command holds one shortcut, so scopes with a
/// command of several have no answer, and neither do repeated presses,
/// which the matcher can't tell apart.
fn dispatch(input: &Value) -> Value {
    let mut scopes = Vec::new();

    for scope in list(&input["scopes"]) {
        let mut registry = CommandRegistry::new();

        for command in list(scope) {
            let id = text(&command["command"]);
            let mut entry = Command::new(id, id, id.to_owned())
                .with_enabled(command["enabled"].as_bool().unwrap_or(true));

            match texts(&command["shortcuts"])[..] {
                [] => {}
                [shortcut] => {
                    entry = entry.with_shortcut(Shortcut::parse(shortcut).expect("a shortcut"));
                }
                _ => return Value::Null,
            }

            registry.register(entry);
        }

        scopes.push(registry);
    }

    let scopes: Vec<&CommandRegistry<String>> = scopes.iter().collect();
    let mut matcher = SequenceMatcher::default();
    let now = Instant::now();
    let mut ran = Vec::new();

    for press in list(&input["presses"]) {
        if press["repeat"].as_bool() == Some(true) {
            return Value::Null;
        }

        let shortcut = Shortcut::parse(text(&press["chord"])).expect("a chord");
        let chord = &shortcut.chords()[0];

        if let KeyMatch::Run(command) =
            matcher.press(&scopes, chord, os(input), flag(&input["textField"]), now)
        {
            ran.push(command.id.clone());
        }
    }

    ran.into()
}

/// The key of a press. The chord is made from the key value alone, so the
/// physical key of the input is not used.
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

    KeyChord::from_event(&key, modifiers)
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
        .find(|accent| accent.color() == color)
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

fn first_day_of_week(input: &Value) -> Value {
    localizations(input).first_day_of_week().into()
}
