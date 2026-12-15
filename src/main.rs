use std::io::{BufRead, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub mod data;
pub mod widgets;
#[path = "../config.rs"]
pub mod config;

/// Substring following `"key"` and its colon, tolerant of JSON spacing.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.split_once(key)?.1.trim_start();
    Some(rest.strip_prefix(':')?.trim_start())
}

/// Parse a swaybar/waybar click-event line; returns (block name, button, double).
/// Waybar emits a bare "{" line before each event object, which is simply ignored.
fn parse_click(line: &str) -> Option<(String, u8, bool)> {
    let name_rest = field(line, r#""name""#)?;
    if !name_rest.starts_with('"') {
        return None;
    }
    let name: String = name_rest[1..].chars().take_while(|c| *c != '"').collect();
    let rest = field(line, r#""button""#)?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let button: u8 = digits.parse().ok()?;
    let double = line.contains(r#""click_count":2"#) || line.contains(r#""double_click":true"#);
    Some((name, button, double))
}

fn kill_sibling() {
    let mut list_pid: Vec<String> = Vec::new();

    for f in std::fs::read_dir("/proc").expect("no /proc???? who is bro") {
        println!("{}", f.unwrap().path().to_string_lossy());
    }
}

fn main() {
    println!(r#"{{"version": 1, "click_events": true}}"#);
    let mut cfg = config::get_config();

    if (cfg.kill_sibling) {
        let my_pid = std::fs::read_to_string("/proc/self/stat").unwrap().split(" ").nth(4).unwrap().parse::<u32>().unwrap();
        let a: Vec<u32> = std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e|e.file_name().to_str()?.parse().ok().filter(|p:&u32|std::fs
           ::read(format!("/proc/{p}/comm")).ok().map_or(0>1,|c|c[..c.len().saturating_sub(1)]==*"zwaybar".as_bytes()))).collect();
        for pid in a {
            if pid == my_pid {
                continue;
            }
            std::process::Command::new("kill")
               .arg(format!("{}", pid))
               .spawn();

        }
    }

    // Read waybar click events on stdin, dispatch them to the widgets.
    let (tx, rx) = mpsc::channel::<(String, u8, bool)>();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            if let Some(ev) = parse_click(&line) {
                if tx.send(ev).is_err() {
                    break;
                }
            }
        }
    });

    let refresh = Duration::from_secs(5);
    let mut last = Instant::now();
    let mut dirty = true;
    println!("[");
    loop {
        while let Ok((name, button, double)) = rx.try_recv() {
            for w in cfg.widgets.iter_mut() {
                if w.get_name() == name {
                    w.click(button, double);
                }
            }
            dirty = true;
        }
        if dirty || last.elapsed() >= refresh {
            for w in cfg.widgets.iter_mut() {
                w.update();
            }
            println!("[");
            for w in cfg.widgets.iter() {
                println!("{}", w.render());
            }
            println!("],");
            let _ = std::io::stdout().flush();
            last = Instant::now();
            dirty = false;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}
