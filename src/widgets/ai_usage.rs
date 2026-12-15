//! AiUsage — "IA usage left" module.
//!
//! Estimates how much of the Claude (AI) plan usage window is *left*, based on the
//! token counters found in local Claude Code session transcripts
//! (`$HOME/.claude/projects/<project>/<session>.jsonl`).
//!
//! APPROXIMATION, NOT A QUOTA READING: there is no public usage/quota API, so this
//! module sums the `usage` token fields of the transcript lines that fall inside a
//! rolling 5 hour window of the single most recently modified session file, and
//! compares that against a hard-coded budget (100M tokens / 5 h by default).
//! Numbers are therefore a plausible lower/upper bound, not the provider's view:
//! sessions on other machines, sub-agent transcripts that were not flushed yet,
//! compaction and cache semantics all shift the total. Treat it as a rough gauge.
//!
//! Everything degrades to the `--` fallback: missing `HOME`, missing or
//! unreadable `~/.claude/projects`, no `.jsonl` file, oversized file, unreadable
//! tail, unparseable timestamps. Nothing here ever panics, and no transcript
//! *content* is ever surfaced — only aggregate counters plus a file basename.

use crate::data::{Colors, Widget, WidgetMut, json_escape};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How many trailing bytes of the transcript we parse. Transcripts can be huge;
/// only the tail is read so memory stays bounded no matter the file size.
const TAIL_BYTES: u64 = 1024 * 1024;
/// Absurdly large files are ignored rather than touched.
const MAX_FILE_BYTES: u64 = 1024 * 1024 * 1024;
/// Default token budget for the rolling window.
const DEFAULT_BUDGET: u64 = 100_000_000;
/// Default rolling window, in hours.
const DEFAULT_WINDOW_HOURS: u64 = 5;
/// Re-scan at most this often; between scans the cached values are reused.
const SCAN_EVERY: Duration = Duration::from_secs(60);
/// Tolerate clocks slightly ahead of us.
const FUTURE_SKEW: i64 = 120;

/// What one scan of the transcripts yields.
struct Sample {
    used:   u64,
    source: String,
}

#[derive(Clone)]
pub struct AiUsage {
    color:      Colors,
    hidden:     bool,
    budget:     u64,
    window:     u64,   // seconds
    scan_every: Duration,
    last_scan:  Option<Instant>,
    used:       u64,
    remaining:  Option<u64>, // Some(percent left), None when nothing could be read
    source:     Option<String>,
}

impl AiUsage {
    pub fn new() -> Self {
        Self {
            color: Colors::WHITE,
            hidden: false,
            budget: DEFAULT_BUDGET,
            window: DEFAULT_WINDOW_HOURS * 3600,
            scan_every: SCAN_EVERY,
            last_scan: None,
            used: 0,
            remaining: None,
            source: None,
        }
    }

    /// Builder: override the per-window token budget.
    pub fn with_budget(mut self, tokens: u64) -> Self {
        if tokens > 0 {
            self.budget = tokens;
        }
        self
    }

    /// Rescan immediately on the next `update()`.
    pub fn with_refresh_interval(mut self, every: Duration) -> Self {
        self.scan_every = every;
        self
    }

    fn rescan(&mut self) {
        match scan_usage(self.window) {
            Some(sample) => {
                self.used = sample.used;
                self.source = Some(sample.source);
                self.remaining = Some(remaining_pct(sample.used, self.budget));
            }
            None => {
                self.used = 0;
                self.source = None;
                self.remaining = None;
            }
        }
    }
}

impl Widget for AiUsage {
    fn get_name(&self) -> &'static str {
        "AI"
    }

    fn render(&self) -> String {
        if self.hidden {
            return String::from("");
        }

        let text = match self.remaining {
            Some(pct) => format!("{}%", pct),
            None => String::from("--"),
        };

        // Low remaining usage quota wins over the configured colour.
        let warned = matches!(self.remaining, Some(pct) if pct < 10);
        let color = if warned {
            Colors::RED.to_string()
        } else {
            self.color.to_string()
        };

        let hours = self.window / 3600;
        let tooltip = match &self.source {
            Some(src) => format!(
                "used {} / {} tok · last {}h · src {}",
                fmt_tokens(self.used),
                fmt_tokens(self.budget),
                hours,
                json_escape(src)
            ),
            None => format!("no Claude session data · last {}h", hours),
        };

        let mut builded: String = String::default();
        builded.push_str("{\"name\": \"");
        builded.push_str(self.get_name());
        builded.push_str("\", \"full_text\":\"");
        builded.push_str(&json_escape(&text));
        builded.push_str("\", \"color\":\"");
        builded.push_str(&color);
        builded.push_str("\", \"tooltip\":\"");
        builded.push_str(&tooltip);
        builded.push_str("\"},");

        builded
    }

    fn update(&mut self) {
        if let Some(at) = self.last_scan {
            if at.elapsed() < self.scan_every {
                return; // reuse cached values, scanning is not free
            }
        }
        self.last_scan = Some(Instant::now());
        self.rescan();
    }

    fn hide(&mut self) {
        self.hidden = true;
    }

    fn click(&mut self, button: u8, _double: bool) {
        // Left click: drop the throttle so the next update() rescans.
        if button == 1 {
            self.last_scan = None;
        }
    }
}

impl WidgetMut for AiUsage {
    fn set_color(mut self, color: Colors) -> Self {
        self.color = color;
        self
    }
}

// ---------------------------------------------------------------------------
// scanning
// ---------------------------------------------------------------------------

/// Find the most recently modified `*.jsonl` under `$HOME/.claude/projects/*/`.
fn newest_transcript() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let root = home.join(".claude").join("projects");
    if !fs::metadata(&root).map(|m| m.is_dir()).unwrap_or(false) {
        return None;
    }

    let mut best: Option<(SystemTime, PathBuf)> = None;
    let projects = match fs::read_dir(&root) {
        Ok(rd) => rd,
        Err(_) => return None,
    };
    for project in projects.flatten() {
        let dir = project.path();
        if !fs::metadata(&dir).map(|m| m.is_dir()).unwrap_or(false) {
            continue;
        }
        let files = match fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(_) => continue, // unreadable project dir, keep going
        };
        for file in files.flatten() {
            let path = file.path();
            if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                continue;
            }
            let mtime = match fs::metadata(&path).and_then(|m| m.modified()) {
                Ok(t) => t,
                Err(_) => continue,
            };
            match &best {
                Some((t, _)) if *t >= mtime => {}
                _ => best = Some((mtime, path)),
            }
        }
    }
    best.map(|(_, p)| p)
}

/// Read the tail of `path` and sum the usage counters of the lines inside the window.
/// Returns None when the file cannot be read at all.
fn scan_file(path: &Path, window: u64) -> Option<u64> {
    let mut file = fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    if len == 0 || len > MAX_FILE_BYTES {
        return None;
    }

    let start = len.saturating_sub(TAIL_BYTES);
    if start > 0 && file.seek(SeekFrom::Start(start)).is_err() {
        return None;
    }
    // Hard-capped read: never more than ~1 MiB, whatever the file size.
    let mut buf: Vec<u8> = Vec::with_capacity(std::cmp::min(len, TAIL_BYTES + 1) as usize);
    if file.take(TAIL_BYTES + 1).read_to_end(&mut buf).is_err() {
        return None;
    }
    let tail = String::from_utf8_lossy(&buf);

    let now = system_now();
    let mut total: u64 = 0;
    for (index, line) in tail.split('\n').enumerate() {
        // When we seeked into the middle of the file the first line is truncated.
        if index == 0 && start > 0 {
            continue;
        }
        if line.is_empty() || !line.contains("\"usage\"") {
            continue;
        }
        let ts = match line_timestamp(line) {
            Some(ts) => ts,
            None => continue,
        };
        let age = now - ts;
        if age < -FUTURE_SKEW || age > window as i64 {
            continue;
        }
        let input = sum_field(line, "\"input_tokens\":");
        let cache_read = sum_field(line, "\"cache_read_input_tokens\":");
        let cache_create = sum_field(line, "\"cache_creation_input_tokens\":");
        let output = sum_field(line, "\"output_tokens\":");
        total = total
            .saturating_add(input)
            .saturating_add(cache_read)
            .saturating_add(cache_create)
            .saturating_add(output);
    }
    Some(total)
}

fn scan_usage(window: u64) -> Option<Sample> {
    let path = newest_transcript()?;
    let used = scan_file(&path, window)?;
    let source = path.file_name().and_then(|n| n.to_str()).unwrap_or("session.jsonl").to_string();
    Some(Sample { used, source })
}

// ---------------------------------------------------------------------------
// substring JSON poking (no JSON parser on purpose)
// ---------------------------------------------------------------------------

/// Sum every `"key":<digits>` occurrence in `line`. The keys carry their leading
/// quote, which keeps `"input_tokens":` from matching inside
/// `"cache_read_input_tokens":`.
fn sum_field(line: &str, key: &str) -> u64 {
    let mut sum: u64 = 0;
    let mut at = 0usize;
    while let Some(rel) = line[at..].find(key) {
        let head = at + rel + key.len();
        let rest = &line[head..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        if end > 0 {
            if let Ok(value) = rest[..end].parse::<u64>() {
                sum = sum.saturating_add(value);
            }
        }
        at = head + end;
    }
    sum
}

/// Epoch seconds of the first `"timestamp":"YYYY-MM-DDTHH:MM:SS..."` in `line`.
/// Fractional seconds and the zone suffix are ignored: everything is UTC anyway.
fn line_timestamp(line: &str) -> Option<i64> {
    let head = line.find("\"timestamp\":\"")? + "\"timestamp\":\"".len();
    parse_timestamp(&line[head..])
}

/// `2026-12-12T21:03:00.123Z` -> epoch seconds (UTC assumption).
pub(crate) fn parse_timestamp(value: &str) -> Option<i64> {
    let b = value.as_bytes();
    if b.len() < 19 {
        return None;
    }
    if b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let year = digits(b, 0, 4)?;
    let month = digits(b, 5, 2)?;
    let day = digits(b, 8, 2)?;
    let hour = digits(b, 11, 2)?;
    let min = digits(b, 14, 2)?;
    let sec = digits(b, 17, 2)?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    if hour > 23 || min > 59 || sec > 60 {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3_600 + min * 60 + sec)
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64; // [0, 399]
    let mp = ((month + 9) % 12) as u64;
    let doy = (153 * mp + 2) / 5 + day as u64 - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe as i64 - 719_468
}

fn digits(b: &[u8], at: usize, len: usize) -> Option<i64> {
    let slice = &b[at..at + len];
    if !slice.iter().all(|c| c.is_ascii_digit()) {
        return None;
    }
    std::str::from_utf8(slice).ok()?.parse::<i64>().ok()
}

fn system_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// formatting
// ---------------------------------------------------------------------------

fn remaining_pct(used: u64, budget: u64) -> u64 {
    if budget == 0 {
        return 100;
    }
    let pct_used = (used as u128 * 100 / budget as u128).min(100) as u64;
    100u64.saturating_sub(pct_used)
}

/// 22_100_000 -> "22.1M", 100_000_000 -> "100M", 940_000 -> "940k", 812 -> "812".
fn fmt_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        let deci = (n as u128 * 10 / 1_000_000) as u64;
        if deci % 10 == 0 {
            format!("{}M", deci / 10)
        } else {
            format!("{}.{}M", deci / 10, deci % 10)
        }
    } else if n >= 1_000 {
        format!("{}k", n / 1_000)
    } else {
        format!("{}", n)
    }
}
