use crate::data::{Colors, Widget, WidgetMut};
use std::fs;

#[derive(Clone)]
pub struct Cpu {
    color: Colors,
    prev: Option<(u64, u64)>,
    text: String,
    tooltip: String,
    hidden: bool,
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

    fn get_value(&self) -> String {
        self.text.clone()
    }

    fn get_color(&self) -> String {
        self.color.to_string()
    }

    fn get_tooltip(&self) -> Option<String> {
        if self.tooltip.is_empty() {
            None
        } else {
            Some(self.tooltip.clone())
        }
    }

    fn is_hidden(&self) -> bool {
        self.hidden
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
