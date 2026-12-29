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

//! The tap targets of the touch density: a tap beside a control reaches it,
//! and the control keeps its size.

use oito2_ui_iced_test_utils as support;

use iced::widget::container;
use iced::{Point, Rectangle};
use iced_test::simulator::Simulator;
use oito2_ui_iced::density::{self, InputDensity};
use oito2_ui_iced::widget::{button, touch_target};
use oito2_ui_iced::{Element, Theme};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Press,
}

const SIZE: (f32, f32) = (300.0, 200.0);

fn simulate(view: Element<'static, Message>) -> Simulator<'static, Message, Theme> {
    Simulator::with_size(support::settings(), SIZE, container(view).padding(20))
}

fn bounds(ui: &mut Simulator<'_, Message, Theme>, id: &'static str) -> Rectangle {
    ui.find(iced_test::selector::id(id))
        .expect("the control")
        .bounds()
}

/// Presses and releases the mouse button at `position`.
fn click_at(ui: &mut Simulator<'_, Message, Theme>, position: Point) {
    ui.point_at(position);
    let _ = ui.simulate(iced_test::simulator::click());
}

#[test]
fn a_tap_beside_a_button_presses_it_only_with_touch() {
    for (input, messages) in [
        (InputDensity::Pointer, vec![]),
        (InputDensity::Touch, vec![Message::Press]),
    ] {
        density::set(input);

        let mut ui = simulate(
            button::filled("Save")
                .on_press(Message::Press)
                .id("save")
                .into(),
        );
        let save = bounds(&mut ui, "save");

        assert_eq!(save.height, 40.0, "{input:?}");
        click_at(
            &mut ui,
            Point::new(save.center_x(), save.y + save.height + 3.0),
        );
        assert_eq!(
            ui.into_messages().collect::<Vec<_>>(),
            messages,
            "{input:?}"
        );
    }

    density::set(InputDensity::Pointer);
}

#[test]
fn a_wrapped_control_answers_in_its_margin() {
    density::set(InputDensity::Touch);

    let small =
        || iced::widget::mouse_area(container("x").width(20).height(20)).on_press(Message::Press);
    let mut ui = simulate(touch_target::touch_target(small()).into());

    // The target is 48 pixels square from (20, 20); the control is centered.
    click_at(&mut ui, Point::new(22.0, 66.0));
    click_at(&mut ui, Point::new(70.0, 44.0));
    assert_eq!(ui.into_messages().collect::<Vec<_>>(), [Message::Press]);

    density::set(InputDensity::Pointer);
}
