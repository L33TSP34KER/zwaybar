use crate::data::{Colors, Widget, WidgetMut};
use std::process::Command;

#[derive(Clone)]
pub struct Clock {
    color: Colors,
    date: String,
    hidden: bool,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            date: String::from("--:--:--"),
            hidden: false,
        }
    }
}

impl Widget for Clock {
    fn get_name(&self) -> &'static str {
        "Clock"
    }
    fn get_value(&self) -> String {
        self.date.clone()
    }

    fn get_color(&self) -> String {
        self.color.to_string()
    }

    fn is_hidden(&self) -> bool {
        self.hidden
    }

    fn update(&mut self) {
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
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
