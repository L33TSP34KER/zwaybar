use crate::data::{json_escape, Colors, Widget, WidgetMut};
use std::process::Command;
use std::time::{Duration, Instant};

/// Fetch wttr.in at most once per 30 minutes (main loop calls update every ~5s).
const REFETCH_EVERY: Duration = Duration::from_secs(30 * 60);
/// Hard cap for the displayed line, in characters (ellipsis included when cut).
const MAX_LEN: usize = 40;

#[derive(Clone)]
pub struct Weather {
    color: Colors,
    hidden: bool,
    /// Last known good text, or the placeholder before the first success.
    text: String,
    /// When the last successful fetch happened (for the tooltip).
    last_success: Option<Instant>,
    /// When the last fetch attempt happened (for throttling).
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

    /// Location from ZWAYBAR_WX_LOC; only spaces are percent-encoded (no over-engineering).
    fn location() -> String {
        match std::env::var("ZWAYBAR_WX_LOC") {
            Ok(loc) if !loc.trim().is_empty() => loc.replace(' ', "%20"),
            _ => String::new(),
        }
    }

    /// Fetch the wttr.in one-liner. Returns None on ANY failure (missing curl,
    /// timeout, non-zero exit, empty output) so callers can keep the last value.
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

    /// Cap to MAX_LEN chars on a char boundary, appending "..." when cut.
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

    fn render(&self) -> String {
        if self.hidden {
            return String::from("");
        }
        let tooltip = match self.last_success {
            Some(t) => format!("wttr.in · updated {} min ago", t.elapsed().as_secs() / 60),
            None => String::from("wttr.in · updated never"),
        };
        let mut builded: String = String::default();
        builded.push_str("{\"name\": \"");
        builded.push_str(self.get_name());
        builded.push_str("\", \"full_text\":\"");
        builded.push_str(&json_escape(&self.text));
        builded.push_str("\", \"color\":\"");
        builded.push_str(&self.color.to_string());
        builded.push_str("\", \"tooltip\":\"");
        builded.push_str(&json_escape(&tooltip));
        builded.push_str("\"},");

        builded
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
        // On failure keep the last good value — never blank the bar.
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
