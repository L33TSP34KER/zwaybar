use crate::data::{Colors, Widget, WidgetMut};
use std::process::Command;

const FALLBACK_TEXT: &str = "n/a";

#[derive(Clone)]
pub struct Disk {
    color: Colors,
    text: String,
    tooltip: String,
    hidden: bool,
}

impl Disk {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            text: String::from(FALLBACK_TEXT),
            tooltip: String::from("no disk data"),
            hidden: false,
        }
    }
}

impl Widget for Disk {
    fn get_name(&self) -> &'static str {
        "Disk"
    }
    fn get_value(&self) -> String {
        self.text.clone()
    }

    fn get_color(&self) -> String {
        self.color.to_string()
    }

    fn get_tooltip(&self) -> Option<String> {
        Some(self.tooltip.clone())
    }

    fn is_hidden(&self) -> bool {
        self.hidden
    }

    fn update(&mut self) {
        let out = match Command::new("df").args(["-kP", "/"]).output() {
            Ok(o) if o.status.success() => o,
            _ => return,
        };
        let stdout = match String::from_utf8(out.stdout) {
            Ok(s) => s,
            Err(_) => return,
        };

        let Some(line) = stdout.lines().nth(1) else {
            return;
        };
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 {
            return;
        }

        let total = match cols[1].parse::<u64>() {
            Ok(t) if t > 0 => t,
            _ => return,
        };
        let used = cols[2].parse::<u64>().unwrap_or(0).min(total);
        let avail = cols[3].parse::<u64>().unwrap_or(0);

        let used_pct = (used as u128 * 100 / total as u128).min(100) as u64;

        self.text = format!("{}%", used_pct);
        self.tooltip = format!(
            "free {:.1} GB of {:.1} GB on /",
            avail as f64 * 1000.0 / 1_000_000_000.0,
            total as f64 * 1000.0 / 1_000_000_000.0
        );
    }

    fn hide(&mut self) {
        self.hidden = true;
    }
}

impl WidgetMut for Disk {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
