use crate::data;
use crate::data::{zwaybar_config, Colors, Widget, WidgetMut};
use crate::widgets::battery::Battery;
use crate::widgets::brightness::Brightness;
use crate::widgets::clock::Clock;
use crate::widgets::label::Label;
use crate::widgets::volume::Volume;
use crate::widgets::weather::Weather;

pub fn get_config() -> zwaybar_config {
    zwaybar_config::init().add_widget(Box::new(
            Label::new("BAT")
            .set_color(Colors::PASTEL_GREEN))
        ).
    add_widget(Box::new(
            Battery::new()
            .set_color(Colors::PASTEL_GREEN))
        ).
    add_widget(Box::new(
            Label::new("VOL")
            .set_color(Colors::PASTEL_BLUE))
        ).
    add_widget(Box::new(
            Volume::new()
            .set_color(Colors::PASTEL_BLUE))
        ).
    add_widget(Box::new(
            Label::new("LUM")
            .set_color(Colors::PASTEL_YELLOW))
        ).
    add_widget(Box::new(
            Brightness::new()
            .set_color(Colors::PASTEL_YELLOW))
        ).
    add_widget(Box::new(
            Clock::new()
            .set_color(Colors::PASTEL_PURPLE))
        ).
    add_widget(Box::new(
            Label::new("WX")
            .set_color(Colors::PASTEL_CYAN))
        ).
    add_widget(Box::new(
            Weather::new()
            .set_color(Colors::PASTEL_CYAN))
        )
    .kill_sibling(true)
    .build()
}
