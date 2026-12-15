use crate::data::{Colors, Widget, WidgetMut, json_escape};
use std::fs;

#[derive(Clone)]
pub struct Cpu {
    color:     Colors,
    prev:      Option<(u64, u64)>,   // (busy, total) ticks from previous cycle
    text:      String,               // full_text, e.g. "23%"
    tooltip:   String,               // load averages + core count
    hidden:    bool,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            prev: None,
            text: String::from("--%"),
            tooltip: String::new(),
            hidden: false,
        }
    }

    /// Parse the aggregate "cpu" line of /proc/stat into (busy, total) ticks.
    /// Fields: user nice system idle iowait irq softirq steal guest guest_nice.
    /// guest/guest_nice are already counted in user, so only the first 8 are summed.
    fn read_stat(&self) -> Option<((u64, u64), usize)> {
        let content = fs::read_to_string("/proc/stat").ok()?;
        let mut cores = 0usize;
        let mut agg: Option<(u64, u64)> = None;
        for line in content.lines() {
            if line.starts_with("cpu") {
                if line.starts_with("cpu ") {
                    let vals: Vec<u64> = line
                        .split_whitespace()
                        .skip(1)
                        .take(8)
                        .filter_map(|v| v.parse::<u64>().ok())
                        .collect();
                    if vals.len() >= 4 {
                        let total: u64 = vals.iter().sum();
                        let idle = vals[3] + vals.get(4).copied().unwrap_or(0);
                        agg = Some((total.saturating_sub(idle), total));
                    }
                } else {
                    cores += 1;
                }
            }
        }
        agg.map(|a| (a, cores))
    }

    fn read_loadavg(&self) -> Option<String> {
        let content = fs::read_to_string("/proc/loadavg").ok()?;
        let fields: Vec<&str> = content.split_whitespace().take(3).collect();
        if fields.len() == 3 {
            Some(fields.join(" "))
        } else {
            None
        }
    }
}

impl Widget for Cpu {
    fn get_name(&self) -> &'static str {
        "CPU"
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
        builded.push_str("\"");
        if !self.tooltip.is_empty() {
            builded.push_str(", \"tooltip\":\"");
            builded.push_str(&json_escape(&self.tooltip));
            builded.push_str("\"");
        }
        builded.push_str("},");

        builded
    }

    fn update(&mut self) {
        match self.read_stat() {
            Some(((busy, total), cores)) => {
                match self.prev {
                    Some((p_busy, p_total)) => {
                        let d_busy = busy.saturating_sub(p_busy);
                        let d_total = total.saturating_sub(p_total);
                        if d_total > 0 {
                            let pct = (d_busy * 100 + d_total / 2) / d_total;
                            self.text = format!("{}%", pct.min(100));
                        }
                        // d_total == 0 (counter wrap / no activity): keep last text
                    }
                    None => {
                        self.text = String::from("--%");
                    }
                }
                self.prev = Some((busy, total));

                let mut tip = String::new();
                if let Some(load) = self.read_loadavg() {
                    tip.push_str(&format!("load {}", load));
                }
                if cores > 0 {
                    if !tip.is_empty() {
                        tip.push_str(" · ");
                    }
                    tip.push_str(&format!("{} cores", cores));
                }
                if !tip.is_empty() {
                    self.tooltip = tip;
                }
            }
            None => {
                // /proc/stat unreadable: fall back to "n/a" if we never
                // had a real value, otherwise keep the previous text.
                if self.prev.is_none() && self.text == "--%" {
                    self.text = String::from("n/a");
                }
            }
        }
    }

    fn hide(&mut self) {
        self.hidden = true;
    }
}

impl WidgetMut for Cpu {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
