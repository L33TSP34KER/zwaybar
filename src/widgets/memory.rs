use crate::data::{Colors, Widget, WidgetMut};
use std::fs;

const UNAVAILABLE: &str = "n/a";

#[derive(Clone)]
pub struct Memory {
    color: Colors,
    text: String,
    tooltip: String,
    hidden: bool,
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

fn parse_kb(line: &str) -> Option<u64> {
    let (_, rest) = line.split_once(':')?;
    let token = rest.split_whitespace().next()?;
    token.parse::<u64>().ok()
}

fn field(meminfo: &str, name: &str) -> Option<u64> {
    let prefix = format!("{}:", name);
    for line in meminfo.lines() {
        if line.starts_with(&prefix) {
            return parse_kb(line);
        }
    }
    None
}

fn gib(kb: u64) -> String {
    format!("{:.1}", kb as f64 / 1048576.0)
}

impl Widget for Memory {
    fn get_name(&self) -> &'static str {
        "Memory"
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
        let meminfo = match fs::read_to_string("/proc/meminfo") {
            Ok(m) => m,
            Err(_) => return,
        };

        let total = match field(&meminfo, "MemTotal") {
            Some(t) if t > 0 => t,
            _ => return,
        };

        let available = match field(&meminfo, "MemAvailable").or_else(|| field(&meminfo, "MemFree"))
        {
            Some(a) => a.min(total),
            None => return,
        };

        let used = total - available;
        let percent = ((used as f64 / total as f64) * 100.0).round() as u64;
        let percent = percent.min(100);

        let mut tooltip = format!("{} / {} GB used", gib(used), gib(total));
        match (field(&meminfo, "SwapTotal"), field(&meminfo, "SwapFree")) {
            (Some(st), Some(sf)) if st > 0 => {
                tooltip.push_str(&format!(
                    " · swap {} / {} GB",
                    gib(st - sf.min(st)),
                    gib(st)
                ));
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
