use crate::data::{Colors, Widget, WidgetMut};
use std::fs;

const SYS_BASE: &str = "/sys/class/power_supply/";

#[derive(Clone)]
pub struct Battery {
    color: Colors,
    hidden: bool,
    full_text: String,
    tooltip: String,
    critical: bool,
}

impl Battery {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            hidden: false,
            full_text: String::from("n/a"),
            tooltip: String::from("No power information"),
            critical: false,
        }
    }

    pub fn update(&mut self) {
        let entries: Vec<String> = match fs::read_dir(SYS_BASE) {
            Ok(rd) => rd
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect(),
            Err(_) => Vec::new(),
        };

        let mut bat_name: Option<String> = None;
        let mut bat_cap: Option<u64> = None;
        let mut bat_status: Option<String> = None;
        let mut ac_online = false;

        let mut names = entries;
        names.sort();
        for name in names {
            let dir = format!("{}{}/", SYS_BASE, name);
            match read_trimmed(&format!("{}type", dir)).as_deref() {
                Some("Battery") => {
                    if bat_name.is_none() {
                        bat_name = Some(name);
                        bat_cap = read_int(&format!("{}capacity", dir));
                        bat_status = read_trimmed(&format!("{}status", dir));
                    }
                }
                Some("Mains") => {
                    if read_trimmed(&format!("{}online", dir)).as_deref() == Some("1") {
                        ac_online = true;
                    }
                }
                _ => {}
            }
        }

        let status = bat_status.as_deref().unwrap_or("Unknown");
        let charging = status.eq_ignore_ascii_case("Charging");
        let discharging = status.eq_ignore_ascii_case("Discharging");

        self.critical = discharging && bat_cap.map_or(false, |c| c < 20);

        match (bat_name.as_deref(), bat_cap, bat_status.as_deref()) {
            (Some(dir_name), Some(cap), _) => {
                let dir = format!("{}{}/", SYS_BASE, dir_name);
                self.full_text = if charging {
                    format!("{}%+", cap)
                } else if status == "Full" {
                    String::from("100%")
                } else {
                    format!("{}%", cap)
                };
                let mut tip = format!("{} · {}%", status, cap);
                if let Some(est) = time_estimate(&dir, charging) {
                    tip.push_str(" · ");
                    tip.push_str(&est);
                }
                self.tooltip = tip;
            }
            (Some(_), None, _) => {
                self.full_text = String::from("n/a");
                self.tooltip = status.to_string();
            }
            (None, _, _) if ac_online => {
                self.full_text = String::from("AC *");
                self.tooltip = String::from("AC online, no battery");
            }
            (None, _, _) => {
                self.full_text = String::from("n/a");
                self.tooltip = String::from("No power information");
            }
        }
    }

}

fn read_trimmed(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn read_int(path: &str) -> Option<u64> {
    read_trimmed(path)?.parse::<u64>().ok()
}

fn power_now(dir: &str) -> Option<u64> {
    if let Some(p) = read_int(&format!("{}power_now", dir)) {
        if p > 0 {
            return Some(p);
        }
    }
    let cur = read_int(&format!("{}current_now", dir))?;
    let volt = read_int(&format!("{}voltage_now", dir))?;
    if cur == 0 || volt == 0 {
        return None;
    }
    Some(cur.saturating_mul(volt) / 1_000_000)
}

fn energy_now(dir: &str) -> Option<u64> {
    if let Some(e) = read_int(&format!("{}energy_now", dir)) {
        return Some(e);
    }
    let charge = read_int(&format!("{}charge_now", dir))?;
    let volt = read_int(&format!("{}voltage_now", dir))?;
    Some(charge.saturating_mul(volt) / 1_000_000)
}

fn time_estimate(dir: &str, charging: bool) -> Option<String> {
    let power = power_now(dir)?;
    if power == 0 {
        return None;
    }
    let now = energy_now(dir)?;
    let remaining = if charging {
        let full = read_int(&format!("{}energy_full", dir)).or_else(|| {
            let c = read_int(&format!("{}charge_full", dir))?;
            let v = read_int(&format!("{}voltage_now", dir))?;
            Some(c.saturating_mul(v) / 1_000_000)
        })?;
        if full <= now {
            return None;
        }
        full - now
    } else {
        now
    };
    let total_min = (remaining as f64 / power as f64 * 60.0).round() as u64;
    let (h, m) = (total_min / 60, total_min % 60);
    let suffix = if charging { "to full" } else { "left" };
    let body = if h > 0 {
        format!("~{}h {}m {}", h, m, suffix)
    } else {
        format!("~{}m {}", m, suffix)
    };
    Some(body)
}

impl Widget for Battery {
    fn get_name(&self) -> &'static str {
        "Battery"
    }

    fn get_value(&self) -> String {
        self.full_text.clone()
    }

    fn get_color(&self) -> String {
        if self.critical {
            Colors::RED.to_string()
        } else {
            self.color.to_string()
        }
    }

    fn get_tooltip(&self) -> Option<String> {
        Some(self.tooltip.clone())
    }

    fn is_hidden(&self) -> bool {
        self.hidden
    }

    fn update(&mut self) {
        Battery::update(self)
    }

    fn hide(&mut self) {
        self.hidden = true;
    }
}

impl WidgetMut for Battery {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
