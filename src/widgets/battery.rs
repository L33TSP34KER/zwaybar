use crate::data::{json_escape, Colors, Widget, WidgetMut};
use std::fs;

const SYS_BASE: &str = "/sys/class/power_supply/";

/// Battery widget: polls `/sys/class/power_supply/` on every `update()`.
///
/// Battery selection: entries are iterated in sorted order for determinism and
/// the FIRST entry whose `type` file reads "Battery" is used. Multiple
/// batteries are NOT summed: first-found is simpler, predictable across
/// re-enumerations, and matches the common single-battery laptop case.
///
/// AC state: any entry whose `type` is "Mains" with `online` == "1".
///
/// Time remaining for the tooltip is estimated from `energy_now`/`power_now`
/// (falling back to `charge_now`/`current_now` x `voltage_now`); the estimate
/// is skipped when the needed files are missing or unreadable. All sysfs reads
/// are optional by design: desktops have no battery at all and a missing
/// directory is the normal case, never an error.
#[derive(Clone)]
pub struct Battery {
    color:     Colors,
    hidden:    bool,
    full_text: String,
    tooltip:   String,
    critical:  bool,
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

    /// Poll sysfs and refresh full_text/tooltip/critical.
    /// Inherent so it can be called on the concrete type; `Widget::update`
    /// delegates here (single source of truth).
    pub fn update(&mut self) {
        let entries: Vec<String> = match fs::read_dir(SYS_BASE) {
            Ok(rd) => rd
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect(),
            Err(_) => Vec::new(), // no power_supply dir at all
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
                // full_text per spec; "Not charging"/unknown states show plain %.
                self.full_text = if charging {
                    format!("{}%+", cap)
                } else if status == "Full" {
                    String::from("100%")
                } else {
                    format!("{}%", cap)
                };
                // tooltip: state · % · optional time estimate
                let mut tip = format!("{} · {}%", status, cap);
                if let Some(est) = time_estimate(&dir, charging) {
                    tip.push_str(" · ");
                    tip.push_str(&est);
                }
                self.tooltip = tip;
            }
            (Some(_), None, _) => {
                // Battery device exists but reports no usable capacity.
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

    /// Inherent render; `Widget::render` delegates here.
    pub fn render(&self) -> String {
        if self.hidden {
            return String::from("");
        }
        // Safety override: critical discharge shows red no matter what
        // set_color() asked for.
        let color = if self.critical {
            Colors::RED.to_string()
        } else {
            self.color.to_string()
        };
        format!(
            "{{\"name\": \"{}\", \"full_text\":\"{}\", \"color\":\"{}\", \"tooltip\":\"{}\"}},",
            self.get_name(),
            json_escape(&self.full_text),
            color,
            json_escape(&self.tooltip)
        )
    }
}

/// Read a sysfs file, trimmed; None if missing/unreadable.
fn read_trimmed(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

/// Read a sysfs integer (u64); None if missing/unparseable.
fn read_int(path: &str) -> Option<u64> {
    read_trimmed(path)?.parse::<u64>().ok()
}

/// Instantaneous power draw/charge in µW: prefer `power_now`, fall back to
/// `current_now` (µA) x `voltage_now` (µV) / 1e6.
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

/// Stored energy in µWh: prefer `energy_now`, fall back to `charge_now` (µAh)
/// x `voltage_now` (µV) / 1e6.
fn energy_now(dir: &str) -> Option<u64> {
    if let Some(e) = read_int(&format!("{}energy_now", dir)) {
        return Some(e);
    }
    let charge = read_int(&format!("{}charge_now", dir))?;
    let volt = read_int(&format!("{}voltage_now", dir))?;
    Some(charge.saturating_mul(volt) / 1_000_000)
}

/// "~1h 12m left" (discharging) / "~1h 12m to full" (charging); None when the
/// estimate is not computable.
fn time_estimate(dir: &str, charging: bool) -> Option<String> {
    let power = power_now(dir)?;
    if power == 0 {
        return None;
    }
    let now = energy_now(dir)?;
    let remaining = if charging {
        let full = read_int(&format!("{}energy_full", dir))
            .or_else(|| {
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
    // µWh / µW = hours; convert to whole minutes.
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

    fn render(&self) -> String {
        Battery::render(self)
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
