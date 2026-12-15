use crate::data::{Colors, Widget, WidgetMut, json_escape};
use std::process::Command;

#[derive(Clone, PartialEq)]
enum Backend {
    Unknown,
    Wpctl,
    Amixer,
    None,
}

#[derive(Clone)]
pub struct Volume {
    color:     Colors,
    hidden:    bool,
    backend:   Backend,
    available: bool,
    percent:   u32,
    muted:     bool,
}

/// Collect runs of ASCII digits from a string, e.g. " 0.45 " -> ["0", "45"].
fn digit_groups(s: &str) -> Vec<String> {
    let mut groups: Vec<String> = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            cur.push(c);
        } else if !cur.is_empty() {
            groups.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        groups.push(cur);
    }
    groups
}

/// Turn digit groups into a 0..=100 percent.
/// Two groups ("0.45", "0%45" locale-formatted decimals) mean a fraction of 1.
/// One group ("45", "100") is read as a plain percent.
fn groups_to_percent(groups: &[String]) -> Option<u32> {
    let clamp = |v: f64| -> u32 {
        let r = v.round();
        if r < 0.0 { 0 } else if r > 100.0 { 100 } else { r as u32 }
    };
    match groups.len() {
        0 => None,
        1 => groups[0].parse::<u32>().ok().map(|p| clamp(p as f64)),
        _ => {
            let whole: f64 = groups[0].parse().unwrap_or(0.0);
            let frac: f64 = groups[1].parse().unwrap_or(0.0);
            let scale = 10f64.powi(groups[1].len() as i32);
            Some(clamp((whole + frac / scale) * 100.0))
        }
    }
}

impl Volume {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            hidden: false,
            backend: Backend::Unknown,
            available: false,
            percent: 0,
            muted: false,
        }
    }

    /// Read the current state from wpctl. Returns false if unusable.
    fn read_wpctl(&mut self) -> bool {
        let out = match Command::new("wpctl")
            .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
            .output()
        {
            Ok(o) if o.status.success() => o,
            _ => return false,
        };
        let text = String::from_utf8_lossy(&out.stdout);
        let line = match text.lines().find(|l| l.contains("Volume:")) {
            Some(l) => l,
            None => return false,
        };
        let num_part = match line.find("Volume:") {
            Some(i) => &line[i + "Volume:".len()..],
            None => return false,
        };
        let num_part = num_part.split('[').next().unwrap_or("");
        match groups_to_percent(&digit_groups(num_part)) {
            Some(p) => {
                self.percent = p;
            }
            None => return false,
        }
        self.muted = line.contains("[MUTED]");
        self.available = true;
        true
    }

    /// Read the current state from amixer. Returns false if unusable.
    fn read_amixer(&mut self) -> bool {
        let out = match Command::new("amixer")
            .args(["-M", "sget", "Master"])
            .output()
        {
            Ok(o) if o.status.success() => o,
            _ => return false,
        };
        let text = String::from_utf8_lossy(&out.stdout);
        // First bracketed field ending in '%', e.g. "[ 45%]".
        let mut found: Option<u32> = None;
        for chunk in text.split('[') {
            if let Some(end) = chunk.find(']') {
                let inner = chunk[..end].trim();
                if inner.ends_with('%') {
                    if let Some(p) = groups_to_percent(&digit_groups(inner)) {
                        found = Some(p);
                        break;
                    }
                }
            }
        }
        match found {
            Some(p) => self.percent = p,
            None => return false,
        }
        self.muted = text.contains("[off]");
        self.available = true;
        true
    }

    /// Re-run the read path for the currently detected backend.
    fn refresh(&mut self) {
        match self.backend {
            Backend::Wpctl => {
                self.available = self.read_wpctl();
            }
            Backend::Amixer => {
                self.available = self.read_amixer();
            }
            _ => {}
        }
    }

    /// Best-effort: spawn a state-changing command, ignoring every failure.
    fn run_quiet(program: &str, args: &[&str]) {
        let _ = Command::new(program).args(args).output();
    }
}

impl Widget for Volume {
    fn get_name(&self) -> &'static str {
        "Volume"
    }

    fn render(&self) -> String {
        if self.hidden {
            return String::from("");
        }
        let full_text = if !self.available {
            String::from("n/a")
        } else if self.muted {
            String::from("MUTE")
        } else {
            format!("{}%", self.percent)
        };
        let tooltip = if !self.available {
            String::from("Volume: no backend")
        } else {
            let src = match self.backend {
                Backend::Wpctl => "PipeWire sink",
                Backend::Amixer => "ALSA Master",
                _ => "Volume",
            };
            format!(
                "{} · {}% · muted: {}",
                src,
                self.percent,
                if self.muted { "yes" } else { "no" }
            )
        };
        // Muted is always worth a warning color; otherwise honor the configured one.
        let color = if self.available && self.muted {
            Colors::RED
        } else {
            self.color.clone()
        };

        let mut builded: String = String::default();
        builded.push_str("{\"name\": \"");
        builded.push_str(self.get_name());
        builded.push_str("\", \"full_text\":\"");
        builded.push_str(&json_escape(&full_text));
        builded.push_str("\", \"color\":\"");
        builded.push_str(&color.to_string());
        builded.push_str("\", \"tooltip\":\"");
        builded.push_str(&json_escape(&tooltip));
        builded.push_str("\"},");

        builded
    }

    fn update(&mut self) {
        if self.backend == Backend::Unknown {
            if self.read_wpctl() {
                self.backend = Backend::Wpctl;
            } else if self.read_amixer() {
                self.backend = Backend::Amixer;
            } else {
                self.backend = Backend::None;
                self.available = false;
            }
            return;
        }
        self.refresh();
    }

    fn hide(&mut self) {
        self.hidden = true;
    }

    fn click(&mut self, button: u8, _double: bool) {
        if self.backend == Backend::None || self.backend == Backend::Unknown {
            return;
        }
        match button {
            1 => match self.backend {
                Backend::Wpctl => {
                    Self::run_quiet("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]);
                }
                Backend::Amixer => {
                    Self::run_quiet("amixer", &["-M", "sset", "Master", "toggle"]);
                }
                _ => {}
            },
            4 => match self.backend {
                Backend::Wpctl => {
                    Self::run_quiet("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", "5%+"]);
                }
                Backend::Amixer => {
                    Self::run_quiet("amixer", &["-M", "sset", "Master", "5%+"]);
                }
                _ => {}
            },
            5 => match self.backend {
                Backend::Wpctl => {
                    Self::run_quiet("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"]);
                }
                Backend::Amixer => {
                    Self::run_quiet("amixer", &["-M", "sset", "Master", "5%-"]);
                }
                _ => {}
            },
            _ => return,
        }
        self.refresh();
    }
}

impl WidgetMut for Volume {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
