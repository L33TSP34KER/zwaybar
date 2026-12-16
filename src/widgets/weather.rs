use crate::data::{Colors, Widget, WidgetMut};
use std::process::Command;
use std::time::{Duration, Instant};

const REFETCH_EVERY: Duration = Duration::from_secs(30 * 60);
const MAX_LEN: usize = 40;

#[derive(Clone)]
pub struct Weather {
    color: Colors,
    hidden: bool,
    text: String,
    last_success: Option<Instant>,
    last_attempt: Option<Instant>,
}

impl Weather {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            hidden: false,
            text: String::from("--"),
            last_success: None,
            last_attempt: None,
        }
    }

    fn location() -> String {
        match std::env::var("ZWAYBAR_WX_LOC") {
            Ok(loc) if !loc.trim().is_empty() => loc.replace(' ', "%20"),
            _ => String::new(),
        }
    }

    fn fetch() -> Option<String> {
        let url = format!("https://wttr.in/{}?format=%c+%C+%t&m", Self::location());
        let out = Command::new("curl")
            .args(["-fsS", "--max-time", "4", &url])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if line.is_empty() {
            return None;
        }
        Some(Self::cap(&line))
    }

    fn cap(s: &str) -> String {
        if s.chars().count() <= MAX_LEN {
            return s.to_string();
        }
        let mut out: String = s.chars().take(MAX_LEN - 3).collect();
        out.push_str("...");
        out
    }
}

impl Widget for Weather {
    fn get_name(&self) -> &'static str {
        "Weather"
    }

    fn get_value(&self) -> String {
        self.text.clone()
    }

    fn get_color(&self) -> String {
        self.color.to_string()
    }

    fn get_tooltip(&self) -> Option<String> {
        Some(match self.last_success {
            Some(t) => format!("wttr.in · updated {} min ago", t.elapsed().as_secs() / 60),
            None => String::from("wttr.in · updated never"),
        })
    }

    fn is_hidden(&self) -> bool {
        self.hidden
    }

    fn update(&mut self) {
        let due = match self.last_attempt {
            None => true,
            Some(t) => t.elapsed() >= REFETCH_EVERY,
        };
        if !due {
            return;
        }
        self.last_attempt = Some(Instant::now());
        if let Some(line) = Self::fetch() {
            self.text = line;
            self.last_success = Some(Instant::now());
        }
    }

    fn hide(&mut self) {
        self.hidden = true;
    }
}

impl WidgetMut for Weather {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}
