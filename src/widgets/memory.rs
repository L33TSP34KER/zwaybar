use crate::data::{json_escape, Colors, Widget, WidgetMut};
use std::fs;

const UNAVAILABLE: &str = "n/a";

#[derive(Clone)]
pub struct Memory {
    color:    Colors,
    text:     String,
    tooltip:  String,
    hidden:   bool,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            text: String::from(UNAVAILABLE),
            tooltip: String::from("memory info unavailable"),
            hidden: false,
        }
    }
}

/// Extract the kB value from a /proc/meminfo line like "MemTotal: 16333056 kB".
fn parse_kb(line: &str) -> Option<u64> {
    let (_, rest) = line.split_once(':')?;
    let token = rest.split_whitespace().next()?;
    token.parse::<u64>().ok()
}

/// Look up a field in the raw meminfo text; returns None when absent.
fn field(meminfo: &str, name: &str) -> Option<u64> {
    let prefix = format!("{}:", name);
    for line in meminfo.lines() {
        if line.starts_with(&prefix) {
            return parse_kb(line);
        }
    }
    None
}

/// Format a kB value as GiB with one decimal (e.g. 4.2).
fn gib(kb: u64) -> String {
    format!("{:.1}", kb as f64 / 1048576.0)
}

impl Widget for Memory {
    fn get_name(&self) -> &'static str {
        "Memory"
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
        builded.push_str("\", \"tooltip\":\"");
        builded.push_str(&json_escape(&self.tooltip));
        builded.push_str("\", \"color\":\"");
        builded.push_str(&self.color.to_string());
        builded.push_str("\"},");

        builded
    }

    fn update(&mut self) {
        let meminfo = match fs::read_to_string("/proc/meminfo") {
            Ok(m) => m,
            Err(_) => return, // unreadable: keep the previous text (or "n/a")
        };

        let total = match field(&meminfo, "MemTotal") {
            Some(t) if t > 0 => t,
            _ => return, // missing field: keep the previous text
        };

        // MemAvailable may be absent on very old kernels; fall back to MemFree.
        let available = match field(&meminfo, "MemAvailable").or_else(|| field(&meminfo, "MemFree")) {
            Some(a) => a.min(total),
            None => return, // neither present: keep the previous text
        };

        let used = total - available;
        let percent = ((used as f64 / total as f64) * 100.0).round() as u64;
        let percent = percent.min(100);

        let mut tooltip = format!("{} / {} GB used", gib(used), gib(total));
        match (field(&meminfo, "SwapTotal"), field(&meminfo, "SwapFree")) {
            (Some(st), Some(sf)) if st > 0 => {
                tooltip.push_str(&format!(" · swap {} / {} GB", gib(st - sf.min(st)), gib(st)));
            }
            _ => {}
        }

        self.text = format!("{}%", percent);
        self.tooltip = tooltip;
    }

    fn hide(&mut self) {
        self.hidden = true;
    }
}

impl WidgetMut for Memory {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
