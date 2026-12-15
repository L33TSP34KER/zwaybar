use crate::data::{Colors, Widget, WidgetMut};
use std::process::Command;

#[derive(Clone)]
pub struct Clock {
    color:      Colors,
    date:       String,
    separator:  String,
    hidden:     bool,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            date: String::from("--:--:--"),
            separator: String::from(" : "),
            hidden:  false,
        }
    }
}

impl Widget for Clock {
    fn get_name(&self) -> &'static str {
        "Clock"
    }
    fn render(&self) -> String {
        if (self.hidden) {
            return String::from("");
        }
        let mut builded: String = String::default();
        builded.push_str("{\"name\": \"");
        builded.push_str(self.get_name());
        builded.push_str("\", \"full_text\":\"");
        builded.push_str(&self.date);
        builded.push_str("\", \"color\":\"");
        builded.push_str(&self.color.to_string());
        builded.push_str("\"},");

        builded
    }

    fn update(&mut self) {
        // NOT /sys/class/rtc/rtc0/time: the hardware clock is raw and, by
        // Linux convention, UTC — displaying it verbatim lags the wall clock
        // by the whole timezone offset (Europe/Paris: exactly 1 h in winter,
        // 2 h in summer). `date` formats the system clock (chrony-synced)
        // with TZ applied. On failure keep the last value: never blank the bar.
        match Command::new("date").args(["+%H:%M:%S"]).output() {
            Ok(out) if out.status.success() => {
                let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !text.is_empty() {
                    self.date = text;
                }
            }
            _ => {}
        }
    }
    fn hide(&mut self) {
        self.hidden = true;
    }
}

impl WidgetMut for Clock {
    fn set_color(mut self, color: Colors) -> Self{
        self.color = color;
        self
    }
}
