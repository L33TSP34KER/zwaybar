use crate::data::{Colors, Widget, WidgetMut};
use std::fs;
use std::io::Error;
use std::process::{Command, Stdio};

const LEVELS: [u32; 4] = [25, 50, 75, 100];

const PREFERRED: [&str; 3] = ["intel", "amdgpu", "nvbacklight"];

#[derive(Clone)]
pub struct Brightness {
    color: Colors,
    hidden: bool,
    device: String,
    percent: Option<u32>,
    raw: String,
    step: usize,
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

    fn run_brightnessctl(arg: &str) {
        let _ = Command::new("brightnessctl")
            .arg("set")
            .arg(arg)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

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
                self.device = String::new();
                self.percent = None;
                self.raw = String::new();
            }
        }
    }

}

impl Widget for Brightness {
    fn get_name(&self) -> &'static str {
        "Brightness"
    }

    fn get_value(&self) -> String {
        match self.percent {
            Some(p) => format!("{}%", p),
            None => String::from("n/a"),
        }
    }

    fn get_color(&self) -> String {
        self.color.to_string()
    }

    fn get_tooltip(&self) -> Option<String> {
        Some(match self.percent {
            Some(p) => format!("{} {}% {}", self.device, p, self.raw),
            None => String::from("brightness n/a"),
        })
    }

    fn is_hidden(&self) -> bool {
        self.hidden
    }

    fn update(&mut self) {
        Brightness::update(self)
    }

    fn hide(&mut self) {
        self.hidden = true;
    }

    fn click(&mut self, button: u8, double: bool) {
        if double {
            return;
        }
        match button {
            4 => Self::run_brightnessctl("5%+"),
            5 => Self::run_brightnessctl("5%-"),
            1 => {
                let level = LEVELS[self.step % LEVELS.len()];
                self.step = (self.step + 1) % LEVELS.len();
                Self::run_brightnessctl(&format!("{}%", level));
            }
            _ => {}
        }
        self.update();
    }
}

impl WidgetMut for Brightness {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
