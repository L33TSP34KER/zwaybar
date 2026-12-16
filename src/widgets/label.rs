use crate::data::{Colors, Widget, WidgetMut};
use std::fs;

#[derive(Clone)]
pub struct Label {
    color: Colors,
    text: String,
    uptime: String,
    show_uptime: bool,
    hidden: bool,
}

impl Label {
    pub fn new(text: &str) -> Self {
        let clean = text.trim();
        let text = if clean.is_empty() {
            String::from("zwaybar")
        } else {
            clean.to_string()
        };
        Self {
            color: Colors::WHITE,
            text,
            uptime: String::new(),
            show_uptime: false,
            hidden: false,
        }
    }

    pub fn with_uptime(mut self) -> Self {
        self.show_uptime = true;
        self
    }

    fn read_uptime() -> String {
        let raw = match fs::read_to_string("/proc/uptime") {
            Ok(r) => r,
            Err(_) => return String::new(),
        };
        let secs = match raw
            .split_whitespace()
            .next()
            .and_then(|f| f.parse::<f64>().ok())
        {
            Some(s) if s.is_finite() && s >= 0.0 => s as u64,
            _ => return String::new(),
        };

        let days = secs / 86400;
        let hours = (secs % 86400) / 3600;
        let mins = (secs % 3600) / 60;
        let secs = secs % 60;

        let body = if days > 0 {
            format!("{}d {}h", days, hours)
        } else if hours > 0 {
            format!("{}h {}m", hours, mins)
        } else if mins > 0 {
            format!("{}m {}s", mins, secs)
        } else {
            format!("{}s", secs)
        };

        format!("up {}", body)
    }
}

impl Widget for Label {
    fn get_name(&self) -> &'static str {
        "Label"
    }

    fn get_value(&self) -> String {
        if self.uptime.is_empty() {
            self.text.clone()
        } else {
            format!("{} \u{b7} {}", self.text, self.uptime)
        }
    }

    fn get_color(&self) -> String {
        self.color.to_string()
    }

    fn get_tooltip(&self) -> Option<String> {
        Some(self.text.clone())
    }

    fn is_hidden(&self) -> bool {
        self.hidden
    }

    fn update(&mut self) {
        self.uptime = if self.show_uptime {
            Label::read_uptime()
        } else {
            String::new()
        };
    }

    fn hide(&mut self) {
        self.hidden = true;
    }
}

impl WidgetMut for Label {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
