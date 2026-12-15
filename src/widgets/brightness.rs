//! Screen brightness (luminosity) widget.
//!
//! Reads `/sys/class/backlight/` directly (no privileges needed) to display the
//! current brightness percentage. Clicking uses the external `brightnessctl`
//! command to change brightness: `brightnessctl` must be installed AND the user
//! must have udev permission to write the backlight device (typically via the
//! `video` group or a udev rule). If either is missing, clicks silently do
//! nothing; the read path keeps working.
//!
//! Button mapping (waybar/X numbering):
//! - 4 (scroll up):   brightnessctl set 5%+
//! - 5 (scroll down): brightnessctl set 5%-
//! - 1 (left click):  cycles through 25/50/75/100 percent
//! - 2 (middle) or any double click: no-op

use crate::data::{json_escape, Colors, Widget, WidgetMut};
use std::fs;
use std::io::Error;
use std::process::{Command, Stdio};

/// Levels cycled through on left click.
const LEVELS: [u32; 4] = [25, 50, 75, 100];

/// Preferred device-name substrings, in priority order.
const PREFERRED: [&str; 3] = ["intel", "amdgpu", "nvbacklight"];

#[derive(Clone)]
pub struct Brightness {
    color:    Colors,
    hidden:   bool,
    device:   String,
    percent:  Option<u32>,
    raw:      String, // "(1366/2480)" detail for the tooltip, empty when unknown
    step:     usize,  // index into LEVELS for left-click cycling
}

impl Brightness {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            hidden: false,
            device: String::new(),
            percent: None,
            raw: String::new(),
            step: 0,
        }
    }

    /// Read the sysfs backlight: returns (device name, brightness, max).
    fn read_backlight() -> Result<(String, u32, u32), Error> {
        let mut names: Vec<String> = Vec::new();
        if let Ok(entries) = fs::read_dir("/sys/class/backlight/") {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        names.push(name.to_string());
                    }
                }
            }
        }
        if names.is_empty() {
            return Err(Error::other("no backlight device"));
        }
        // Deterministic ordering, then prefer intel/amdgpu/nvbacklight if present.
        names.sort();
        let mut chosen = names[0].clone();
        'outer: for pref in PREFERRED.iter() {
            for name in names.iter() {
                if name.contains(pref) {
                    chosen = name.clone();
                    break 'outer;
                }
            }
        }

        let base = std::path::Path::new("/sys/class/backlight").join(&chosen);
        let read_u32 = |f: &str| -> Result<u32, Error> {
            let s = fs::read_to_string(base.join(f))?;
            s.trim()
                .parse::<u32>()
                .map_err(|e| Error::other(e.to_string()))
        };
        let brightness = read_u32("brightness")?;
        let max = read_u32("max_brightness")?;
        Ok((chosen, brightness, max))
    }

    /// Spawn brightnessctl with all output silenced; failures are ignored.
    fn run_brightnessctl(arg: &str) {
        let _ = Command::new("brightnessctl")
            .arg("set")
            .arg(arg)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    /// Re-read sysfs and refresh the displayed values (inherent method; the
    /// Widget trait impl delegates here so it works without the trait in
    /// scope).
    pub fn update(&mut self) {
        match Self::read_backlight() {
            Ok((device, brightness, max)) => {
                self.device = device;
                if max == 0 {
                    self.percent = None;
                    self.raw = String::new();
                } else {
                    self.percent = Some(brightness * 100 / max);
                    self.raw = format!("({}/{})", brightness, max);
                }
            }
            Err(_) => {
                // No backlight device (VMs, desktops without one) or unreadable:
                // this is a normal state, never an error.
                self.device = String::new();
                self.percent = None;
                self.raw = String::new();
            }
        }
    }

    /// Produce the waybar JSON line (inherent method; the Widget trait impl
    /// delegates here).
    pub fn render(&self) -> String {
        if self.hidden {
            return String::from("");
        }
        let full_text = match self.percent {
            Some(p) => format!("{}%", p),
            None => String::from("n/a"),
        };
        let tooltip = match self.percent {
            Some(p) => format!("{} {}% {}", self.device, p, self.raw),
            None => String::from("brightness n/a"),
        };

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
}

impl Widget for Brightness {
    fn get_name(&self) -> &'static str {
        "Brightness"
    }

    fn render(&self) -> String {
        Brightness::render(self)
    }

    fn update(&mut self) {
        Brightness::update(self)
    }

    fn hide(&mut self) {
        self.hidden = true;
    }

    fn click(&mut self, button: u8, double: bool) {
        if double {
            return; // double click: no-op
        }
        match button {
            4 => Self::run_brightnessctl("5%+"),
            5 => Self::run_brightnessctl("5%-"),
            1 => {
                let level = LEVELS[self.step % LEVELS.len()];
                self.step = (self.step + 1) % LEVELS.len();
                Self::run_brightnessctl(&format!("{}%", level));
            }
            _ => {} // button 2 (middle) and anything else: no-op
        }
        // Re-read sysfs so the display reflects the change immediately.
        self.update();
    }
}

impl WidgetMut for Brightness {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
