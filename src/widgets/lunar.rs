use crate::data::{Colors, Widget, WidgetMut, json_escape};
use std::time::{SystemTime, UNIX_EPOCH};

/// Reference new moon: 2000-01-06 18:14 UTC, as Unix epoch seconds.
const REF_NEW_MOON: f64 = 947_182_440.0;
/// Synodic month (29.530588853 days) in seconds.
const SYNODIC_SEC: f64 = 2_551_442.9;
/// Synodic month in days.
const SYNODIC_DAYS: f64 = SYNODIC_SEC / 86_400.0;

const PHASE_NAMES: [&str; 8] = [
    "New",
    "Waxing crescent",
    "First quarter",
    "Waxing gibbous",
    "Full",
    "Waning gibbous",
    "Last quarter",
    "Waning crescent",
];

const PHASE_ICONS: [&str; 8] = ["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"];

/// Position in the lunation cycle, 0.0 = new moon, 0.5 = full moon.
fn cycle_position(epoch: f64) -> f64 {
    let mut d = epoch - REF_NEW_MOON;
    d %= SYNODIC_SEC;
    if d < 0.0 {
        d += SYNODIC_SEC;
    }
    let p = d / SYNODIC_SEC;
    if p.is_finite() && (0.0..1.0).contains(&p) {
        p
    } else {
        0.0
    }
}

/// Days until the cycle next reaches `target` (0.0 = new, 0.5 = full).
fn days_until(p: f64, target: f64) -> f64 {
    let mut dp = target - p;
    dp -= dp.floor();
    if !dp.is_finite() {
        return 0.0;
    }
    dp * SYNODIC_DAYS
}

fn now_epoch() -> f64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs_f64(),
        Err(_) => REF_NEW_MOON,
    }
}

#[derive(Clone)]
pub struct Lunar {
    color:  Colors,
    hidden: bool,
    phase:  usize,
    illum:  u32,
    to_full: f64,
    to_new:  f64,
}

impl Lunar {
    pub fn new() -> Self {
        let mut lunar = Self {
            color: Colors::WHITE,
            hidden: false,
            phase: 0,
            illum: 0,
            to_full: 0.0,
            to_new: 0.0,
        };
        // so a render() before the first update() is still meaningful
        lunar.update();
        lunar
    }
}

impl Widget for Lunar {
    fn get_name(&self) -> &'static str {
        "Lunar"
    }

    fn render(&self) -> String {
        if self.hidden {
            return String::from("");
        }

        let name = PHASE_NAMES[self.phase & 7];
        let icon = PHASE_ICONS[self.phase & 7];

        let full_text = format!("{} {}%", icon, self.illum);
        let tooltip = format!(
            "{} · {}% lit · full moon in {:.1} d · new moon in {:.1} d",
            name, self.illum, self.to_full, self.to_new
        );

        let mut builded: String = String::default();
        builded.push_str("{\"name\": \"");
        builded.push_str(self.get_name());
        builded.push_str("\", \"full_text\":\"");
        builded.push_str(&json_escape(&full_text));
        builded.push_str("\", \"color\":\"");
        builded.push_str(&self.color.to_string());
        builded.push_str("\", \"tooltip\":\"");
        builded.push_str(&json_escape(&tooltip));
        builded.push_str("\"},");

        builded
    }

    fn update(&mut self) {
        let p = cycle_position(now_epoch());

        self.phase = ((p * 8.0) + 0.5) as u32 as usize % 8;

        let illum = (1.0 - (2.0 * std::f64::consts::PI * p).cos()) / 2.0 * 100.0;
        self.illum = if illum.is_finite() {
            illum.round().clamp(0.0, 100.0) as u32
        } else {
            0
        };

        self.to_full = days_until(p, 0.5);
        self.to_new = days_until(p, 0.0);
    }

    fn hide(&mut self) {
        self.hidden = true;
    }
}

impl WidgetMut for Lunar {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
