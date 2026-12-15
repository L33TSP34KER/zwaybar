use crate::data::{Colors, Widget, WidgetMut, zwaybar_config};
use crate::widgets::battery::Battery;
use crate::widgets::brightness::Brightness;
use crate::widgets::clock::Clock;
use crate::widgets::label::Label;
use crate::widgets::volume::Volume;
use crate::widgets::weather::Weather;
use crate::data;

// Available but unused in this minimal config — uncomment + add the matching
// `use crate::widgets::...` line to enable:
// use crate::widgets::ai_usage::AiUsage;
// use crate::widgets::cpu::Cpu;
// use crate::widgets::disk::Disk;
// use crate::widgets::lunar::Lunar;
// use crate::widgets::memory::Memory;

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
    // Clock never carried a name prefix, so it needs no label.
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
