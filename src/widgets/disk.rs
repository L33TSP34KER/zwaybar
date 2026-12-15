use crate::data::{Colors, Widget, WidgetMut, json_escape};
use std::process::Command;

const FALLBACK_TEXT: &str = "n/a";

#[derive(Clone)]
pub struct Disk {
    color:      Colors,
    text:       String,
    tooltip:    String,
    hidden:     bool,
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
    fn render(&self) -> String {
        if self.hidden {
            return String::from("");
        }
        let mut builded: String = String::default();
        builded.push_str("{\"name\": \"");
        builded.push_str(self.get_name());
        builded.push_str("\", \"full_text\":\"");
        builded.push_str(&json_escape(&self.text));
        builded.push_str("\", \"color\":\"");
        builded.push_str(&self.color.to_string());
        builded.push_str("\", \"tooltip\":\"");
        builded.push_str(&json_escape(&self.tooltip));
        builded.push_str("\"},");

        builded
    }

    fn update(&mut self) {
        // std::fs::total_space/available_space do not exist in this toolchain's
        // std (E0425, rustc 1.100.1 musl), so read `df -kP /` instead.
        // -P = POSIX output: exactly one line and six columns per filesystem.
        let out = match Command::new("df").args(["-kP", "/"]).output() {
            Ok(o) if o.status.success() => o,
            _ => return, // df missing/failed: keep previous text (or "n/a")
        };
        let stdout = match String::from_utf8(out.stdout) {
            Ok(s) => s,
            Err(_) => return,
        };

        let Some(line) = stdout.lines().nth(1) else {
            return; // no data line: keep previous text
        };
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 {
            return; // unexpected format: keep previous text
        }

        let total = match cols[1].parse::<u64>() {
            Ok(t) if t > 0 => t,
            _ => return,
        };
        let used = cols[2].parse::<u64>().unwrap_or(0).min(total);
        let avail = cols[3].parse::<u64>().unwrap_or(0);

        // Block convention per spec: 1K block * 1000 = bytes, then /1e9 for decimal GB.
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
