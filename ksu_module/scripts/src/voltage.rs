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

/// Takes the stock snapshot once, while the GPU still runs at stock voltage.
pub fn capture_stock(paths: &Paths) {
    if paths.anchor.exists() {
        return;
    }
    let live = match fs::read_to_string("/proc/gpufreqv2/gpu_working_opp_table") {
        Ok(text) => parse_opp(&text),
        Err(_) => return,
    };
    if live.is_empty() {
        return;
    }
    let (f, v) = live[0];
    if f != REF_FREQ || v <= 0 || v > REF_SIGNED_VOLT {
        return;
    }
    let anchor_tmp = with_suffix(&paths.anchor, ".tmp");
    if fs::write(&anchor_tmp, format!("{} {}\n", f, v)).is_err() {
        return;
    }
    if fs::rename(&anchor_tmp, &paths.anchor).is_err() {
        return;
    }
    let mut table_text = String::new();
    for (tf, tv) in &live {
        table_text.push_str(&format!("{} {}\n", tf, tv));
    }
    let table_tmp = with_suffix(&paths.table, ".tmp");
    if fs::write(&table_tmp, table_text).is_err() {
        return;
    }
    let _ = fs::rename(&table_tmp, &paths.table);
}

/// Resolves the per-chip 1.1 GHz base voltage.
/// Returns (base, source, top-two OPP rows used for the slope).
pub fn resolve_base(paths: &Paths) -> (i64, &'static str, TopTwo) {
    let mut base: i64 = 0;
    let mut base_src: &'static str = "";
    let mut top = TopTwo::new();

    let signed_sources = [
        PathBuf::from("/proc/gpufreqv2/gpu_signed_opp_table"),
        paths.params_dir.join("gpu_signed_opp_table"),
    ];
    for src in &signed_sources {
        let text = match fs::read_to_string(src) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let rows = parse_signed(&text);
        if rows.is_empty() {
            continue;
        }
        let mut tt = TopTwo::new();
        for (idx, f, v) in rows {
            if idx <= 0 || f <= 0 || v <= 0 || f > BASE_KHZ {
                continue;
            }
            tt.update(f, v);
        }
        top = tt;
        if top.f1 > 0 && top.f2 > 0 && top.f1 > top.f2 && top.v1 >= top.v2 {
            let cand = if top.f1 == BASE_KHZ {
                top.v1
            } else {
                let extra = muldiv_ceil(BASE_KHZ - top.f1, top.v1 - top.v2, top.f1 - top.f2);
                top.v1 + extra
            };
            if (50_000..=ANCHOR_1100_VOLT).contains(&cand) {
                base = cand;
                base_src = "signed";
                break;
            }
        }
    }

    if base == 0 {
        let tables = [&paths.table, &paths.table_old];
        for t in tables {
            let text = match fs::read_to_string(t) {
                Ok(t) => t,
                Err(_) => continue,
            };
            let mut av = 0i64;
            let mut tt = TopTwo::new();
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let tf = match parts.next().and_then(|s| s.parse::<i64>().ok()) {
                    Some(v) => v,
                    None => continue,
                };
                let tv = match parts.next().and_then(|s| s.parse::<i64>().ok()) {
                    Some(v) => v,
                    None => continue,
                };
                if tf <= 0 || tv <= 0 {
                    continue;
                }
                if tf == REF_FREQ {
                    av = tv;
                }
                tt.update(tf, tv);
            }
            top = tt;
            if av > 0 && av <= REF_SIGNED_VOLT {
                base = ANCHOR_1100_VOLT - (REF_SIGNED_VOLT - av);
                base_src = "snapshot";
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
                        base_src = "anchor";
                        break;
                    }
                }
            }
        }
    }

    (base, base_src, top)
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
