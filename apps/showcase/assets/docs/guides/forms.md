# Forms

oito2_ui_iced fields report a value and, when the text doesn't parse, an error. A form is plain app state: `FormState` keeps the values, shows the errors under the fields at the right time, and checks them when the form is submitted.

## Text fields

Use `text_field` for free text: it adds a label above the input, a helper or error text below it, a leading icon and a trailing element, with the OITO2 height, border and focus outline. For specific values, the OITO2 entries parse and validate the text for you:

| Field | Value |
|---|---|
| `number_entry` | A number within a range, with steps, arrow keys and the mouse wheel |
| `entries::date_entry`, `time_entry`, `date_time_entry` | Dates and times in the locale format, with a calendar or time popover |
| `password::password_field` | A password with a show button and a Caps Lock warning |
| `pin_entry` | A code of single characters, such as a verification code |
| `entries::segmented_entry` | Joined segments, such as an IP address |
| `tags_field` | A list of tags, with suggestions and validation |

## Values and errors

Entries publish `on_change` only with valid values, and `on_error_change` with the error message when the text stops parsing, or `None` when it parses again. Errors show under the field once it loses the focus or is submitted with Enter, so partial input isn't flagged while typing.

```rust
use oito2_ui_iced::date::Date;
use oito2_ui_iced::widget::entries;

let due = entries::date_entry(self.today, self.due)
    .label("Due date")
    .limits(Date::new(2020, 1, 1).expect("valid date"), Date::new(2030, 12, 31).expect("valid date"))
    .on_change(Message::Due)
    .on_error_change(Message::DueError)
    .open(self.calendar_open)
    .on_open_change(Message::CalendarOpen);
```

`today` comes from the app: oito2_ui_iced has no clock or time zone of its own.

## Validating a form

Implement `Form` for the values: it lists the fields in reading order and returns the error of each one. `FormState` keeps the values and decides when each error shows.

```rust
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::widget::form::{self, Form};

#[derive(Clone, Default, PartialEq)]
struct Trip {
    name: String,
    due: Option<Date>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Field {
    Name,
    Due,
}

impl Form for Trip {
    type Field = Field;

    fn fields(&self) -> Vec<Field> {
        vec![Field::Name, Field::Due]
    }

    fn validate(&self, field: Field, strings: &Localizations) -> Option<String> {
        match field {
            Field::Name => form::required(!self.name.trim().is_empty(), strings),
            Field::Due => form::required(self.due.is_some(), strings),
        }
    }
}
```

Give each field its `id`, its `error` and an `on_blur`:

```rust
text_field::text_field("", &self.form.values().name)
    .id(self.form.id(Field::Name))
    .label("Name")
    .error(self.form.error(Field::Name, &strings))
    .on_input(Message::Name)
    .on_blur(Message::Left(Field::Name))
```

And answer the messages in `update`:

```rust
Message::Name(name) => self.form.edit(|trip| trip.name = name),
Message::Left(field) => self.form.blur(field),
Message::DueError(error) => self.form.set_input_error(Field::Due, error),
Message::Save => match self.form.submit(&strings) {
    Ok(trip) => {
        self.save(trip);
        self.form.mark_clean();
    }
    Err(go_to_first) => return go_to_first,
},
```

- No error shows before the focus leaves the field or the form is submitted; then it follows the value.
- A submission with errors shows all of them, and its task focuses the first invalid field and scrolls it into view.
- `reset` puts back the values of the last `mark_clean`. Pass `form.revision()` to the date and time entries, so a reset also drops a text that makes no date.
- `is_dirty` tells whether there are unsaved changes.

Keep the submit button enabled, so that the errors can show. In a long form, put `form::error_summary` at the top: it lists the errors left, each with a link to its field. The Form page has a complete example.

## Labels and help

Give every field a visible label with `.label(…)`, and use `.helper(…)` for a hint that stays under the field. Iced 0.14 has no accessibility tree, so the label and the error text are what every user reads: keep them short and specific. `field_label` gives the same label and error text to a control that has none of its own, and nothing announces the number of errors to assistive technologies.
