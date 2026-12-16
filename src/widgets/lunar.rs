use crate::data::{Colors, Widget, WidgetMut};
use std::time::{SystemTime, UNIX_EPOCH};

const REF_NEW_MOON: f64 = 947_182_440.0;
const SYNODIC_SEC: f64 = 2_551_442.9;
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
    color: Colors,
    hidden: bool,
    phase: usize,
    illum: u32,
    to_full: f64,
    to_new: f64,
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
        lunar.update();
        lunar
    }
}

impl Widget for Lunar {
    fn get_name(&self) -> &'static str {
        "Lunar"
    }

    fn get_value(&self) -> String {
        format!("{} {}%", PHASE_ICONS[self.phase & 7], self.illum)
    }

    fn get_color(&self) -> String {
        self.color.to_string()
    }

    fn get_tooltip(&self) -> Option<String> {
        Some(format!(
            "{} · {}% lit · full moon in {:.1} d · new moon in {:.1} d",
            PHASE_NAMES[self.phase & 7],
            self.illum,
            self.to_full,
            self.to_new
        ))
    }

    fn is_hidden(&self) -> bool {
        self.hidden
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
