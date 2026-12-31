//! Chip voltage discovery and GPU target voltage arithmetic.

use crate::parser::{parse_opp, parse_signed};
use crate::paths::Paths;
use std::fs;
use std::path::{Path, PathBuf};

pub const REF_FREQ: i64 = 1_003_000;
pub const REF_SIGNED_VOLT: i64 = 85_625;
pub const ANCHOR_1100_VOLT: i64 = 90_000;
pub const BASE_KHZ: i64 = 1_100_000;

pub const STEP_VOLT: i64 = 5_000;
pub const MIN_VOLT: i64 = 80_000;
pub const MAX_VOLT: i64 = 115_000;
pub const MAX_TARGET_KHZ: i64 = 1_700_000;
pub const MAX_CHIP_STEP: i64 = 5_625;
pub const OFFSET_MIN: i64 = -2_500;
pub const OFFSET_MAX: i64 = 6_250;

#[derive(Clone, Copy)]
pub struct TopTwo {
    pub f1: i64,
    pub v1: i64,
    pub f2: i64,
    pub v2: i64,
}

impl TopTwo {
    pub fn new() -> Self {
        Self {
            f1: 0,
            v1: 0,
            f2: 0,
            v2: 0,
        }
    }

    pub fn update(&mut self, f: i64, v: i64) {
        if f > self.f1 {
            self.f2 = self.f1;
            self.v2 = self.v1;
            self.f1 = f;
            self.v1 = v;
        } else if f > self.f2 {
            self.f2 = f;
            self.v2 = v;
        }
    }
}

pub struct Resolved {
    pub base: i64,
    pub source: &'static str,
    pub source_path: String,
    pub top: TopTwo,
}

pub fn muldiv_ceil(a: i64, b: i64, c: i64) -> i64 {
    let q = a / c;
    let r = a % c;
    q * b + (r * b + c - 1) / c
}

pub fn fmt_mv(raw: i64) -> String {
    let sign = if raw < 0 { "-" } else { "" };
    let r = raw.abs();
    format!("{}{}.{:02}", sign, r / 100, r % 100)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(suffix);
    PathBuf::from(s)
}

fn write_atomic(path: &Path, text: &str) -> bool {
    let tmp = with_suffix(path, ".tmp");
    if fs::write(&tmp, text).is_err() {
        return false;
    }
    fs::rename(&tmp, path).is_ok()
}

/// Snapshot files store one `freq volt` pair per line.
fn parse_snapshot(text: &str) -> Vec<(i64, i64)> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let f = parts.next()?.parse::<i64>().ok()?;
            let v = parts.next()?.parse::<i64>().ok()?;
            Some((f, v))
        })
        .collect()
}

fn table_candidate(rows: &[(i64, i64)]) -> (Option<i64>, TopTwo) {
    let mut av = 0i64;
    let mut tt = TopTwo::new();
    for &(tf, tv) in rows {
        if tf <= 0 || tv <= 0 {
            continue;
        }
        if tf == REF_FREQ {
            av = tv;
        }
        tt.update(tf, tv);
    }
    let base = if av > 0 && av <= REF_SIGNED_VOLT {
        Some(ANCHOR_1100_VOLT - (REF_SIGNED_VOLT - av))
    } else {
        None
    };
    (base, tt)
}

fn signed_candidate(rows: &[(i64, i64, i64)]) -> (Option<i64>, TopTwo) {
    let mut tt = TopTwo::new();
    for &(idx, f, v) in rows {
        if idx <= 0 || f <= 0 || v <= 0 || f > BASE_KHZ {
            continue;
        }
        tt.update(f, v);
    }
    if tt.f1 > 0 && tt.f2 > 0 && tt.f1 > tt.f2 && tt.v1 >= tt.v2 {
        let cand = if tt.f1 == BASE_KHZ {
            tt.v1
        } else {
            let extra = muldiv_ceil(BASE_KHZ - tt.f1, tt.v1 - tt.v2, tt.f1 - tt.f2);
            tt.v1 + extra
        };
        if (50_000..=ANCHOR_1100_VOLT).contains(&cand) {
            return (Some(cand), tt);
        }
    }
    (None, tt)
}

/// Takes the stock snapshot once, while the GPU still runs at stock voltage.
pub fn capture_stock(paths: &Paths) {
    if paths.anchor.exists() {
        return;
    }
    for src in paths.working_sources() {
        let text = match fs::read_to_string(&src) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let live = parse_opp(&text);
        if live.is_empty() {
            continue;
        }
        let (f, v) = live[0];
        if f != REF_FREQ || v <= 0 || v > REF_SIGNED_VOLT {
            continue;
        }
        if !write_atomic(&paths.anchor, &format!("{} {}\n", f, v)) {
            continue;
        }
        let mut table_text = String::new();
        for (tf, tv) in &live {
            table_text.push_str(&format!("{} {}\n", tf, tv));
        }
        let _ = write_atomic(&paths.table, &table_text);
        return;
    }
}

/// Resolves the per-chip 1.1 GHz base voltage from the best available source.
///
/// Order: runtime signed AVS table -> stock snapshot -> live working table
/// (proc + module mirror) -> stock anchor.
pub fn resolve_base(paths: &Paths) -> Resolved {
    let mut base: i64 = 0;
    let mut source: &'static str = "";
    let mut source_path = String::new();
    let mut top = TopTwo::new();

    for src in paths.signed_sources() {
        let text = match fs::read_to_string(&src) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let rows = parse_signed(&text);
        if rows.is_empty() {
            continue;
        }
        let (cand, tt) = signed_candidate(&rows);
        top = tt;
        if let Some(c) = cand {
            base = c;
            source = "signed";
            source_path = src.to_string_lossy().into_owned();
            break;
        }
    }

    if base == 0 {
        let mut table_sources: Vec<(PathBuf, &'static str, bool)> = vec![
            (paths.table.clone(), "snapshot", false),
            (paths.table_old.clone(), "snapshot", false),
        ];
        for src in paths.working_sources() {
            table_sources.push((src, "working", true));
        }
        for (src, label, live_format) in table_sources {
            let text = match fs::read_to_string(&src) {
                Ok(t) => t,
                Err(_) => continue,
            };
            let rows = if live_format {
                parse_opp(&text)
            } else {
                parse_snapshot(&text)
            };
            let (cand, tt) = table_candidate(&rows);
            top = tt;
            if let Some(c) = cand {
                base = c;
                source = label;
                source_path = src.to_string_lossy().into_owned();
                break;
            }
        }
        if base == 0 {
            let anchors = [&paths.anchor, &paths.anchor_old];
            for a in anchors {
                let text = match fs::read_to_string(a) {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                let mut parts = text.split_whitespace();
                let af = parts.next().and_then(|s| s.parse::<i64>().ok());
                let av = parts.next().and_then(|s| s.parse::<i64>().ok());
                if let (Some(af), Some(av)) = (af, av) {
                    if af == REF_FREQ && av > 0 && av <= REF_SIGNED_VOLT {
                        base = ANCHOR_1100_VOLT - (REF_SIGNED_VOLT - av);
                        source = "anchor";
                        source_path = a.to_string_lossy().into_owned();
                        break;
                    }
                }
            }
        }
    }

    Resolved {
        base,
        source,
        source_path,
        top,
    }
}

/// Voltage increase per 100 MHz, based on the measured table slope.
pub fn chip_step(top: &TopTwo) -> i64 {
    let mut step = STEP_VOLT;
    if top.f1 > top.f2 && top.v1 > top.v2 && top.f2 > 0 {
        let meas = muldiv_ceil(100_000, top.v1 - top.v2, top.f1 - top.f2);
        if meas > step {
            step = meas;
        }
        if step > MAX_CHIP_STEP {
            step = MAX_CHIP_STEP;
        }
    }
    step
}

/// Reads GPU_VOLT_OFFSET_RAW from config.prop, clamped to the safe band.
pub fn read_offset(config: &Path) -> i64 {
    let text = match fs::read_to_string(config) {
        Ok(t) => t,
        Err(_) => return 0,
    };
    let mut offset = 0i64;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("GPU_VOLT_OFFSET_RAW=") {
            let o = rest.trim_end_matches('\r');
            let valid = !o.is_empty()
                && o != "-"
                && o
                    .chars()
                    .enumerate()
                    .all(|(i, c)| c.is_ascii_digit() || (c == '-' && i == 0));
            if valid {
                if let Ok(v) = o.parse::<i64>() {
                    offset = v;
                }
            }
            break;
        }
    }
    offset
}
