//! GPU auto-voltage helper (Rust rewrite of the former gpu_auto_volt.sh).
//!
//! Usage: gpu_auto_volt <target_khz> [explain]
//! Derives the GPU voltage from the chip AVS table. Raw unit = 10 uV.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const REF_FREQ: i64 = 1_003_000;
const REF_SIGNED_VOLT: i64 = 85_625;
const ANCHOR_1100_VOLT: i64 = 90_000;
const BASE_KHZ: i64 = 1_100_000;

const STEP_VOLT: i64 = 5_000;
const MIN_VOLT: i64 = 80_000;
const MAX_VOLT: i64 = 115_000;
const MAX_TARGET_KHZ: i64 = 1_700_000;
const MAX_CHIP_STEP: i64 = 5_625;
const OFFSET_MIN: i64 = -2_500;
const OFFSET_MAX: i64 = 6_250;

const MOD_NAME: &str = "overclock_mt6789";

struct Paths {
    state_dir: PathBuf,
    params_dir: PathBuf,
    config: PathBuf,
    anchor: PathBuf,
    table: PathBuf,
    anchor_old: PathBuf,
    table_old: PathBuf,
}

fn moddir_from_exe(exe: &Path) -> Option<PathBuf> {
    let exe = if exe.is_absolute() {
        exe.to_path_buf()
    } else {
        env::current_dir().ok()?.join(exe)
    };
    let exe = exe.canonicalize().unwrap_or(exe);
    exe.parent()?.parent().map(Path::to_path_buf)
}

impl Paths {
    fn new() -> Self {
        // /proc/self/exe is the reliable source on Android. Fall back to argv[0]
        // when /proc is unavailable (for example inside a minimal chroot).
        let moddir = env::current_exe()
            .ok()
            .and_then(|p| moddir_from_exe(&p))
            .or_else(|| {
                env::args_os()
                    .next()
                    .and_then(|a| moddir_from_exe(Path::new(&a)))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        let state_dir = moddir.join("state");
        Self {
            params_dir: PathBuf::from(format!("/sys/module/{}/parameters", MOD_NAME)),
            config: moddir.join("config/config.prop"),
            anchor: state_dir.join("gpu_stock_anchor"),
            table: state_dir.join("gpu_stock_table"),
            anchor_old: moddir.join("gpu_stock_anchor"),
            table_old: moddir.join("gpu_stock_table"),
            state_dir,
        }
    }
}

fn muldiv_ceil(a: i64, b: i64, c: i64) -> i64 {
    let q = a / c;
    let r = a % c;
    q * b + (r * b + c - 1) / c
}

fn fmt_mv(raw: i64) -> String {
    let sign = if raw < 0 { "-" } else { "" };
    let r = raw.abs();
    format!("{}{}.{:02}", sign, r / 100, r % 100)
}

/// Parses "<label>: <spaces><digits>" occurrences and returns the last valid one
/// that can be found at or after `from`.
fn last_labelled_number(line: &str, label: &str, from: usize) -> Option<(usize, i64)> {
    let mut found: Option<(usize, i64)> = None;
    let bytes = line.as_bytes();
    let mut search = from;
    while let Some(rel) = line[search..].find(label) {
        let start = search + rel;
        let mut i = start + label.len();
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        let digit_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i > digit_start {
            if let Ok(v) = line[digit_start..i].parse::<i64>() {
                found = Some((i, v));
            }
        }
        search = start + label.len();
        if search > bytes.len() {
            break;
        }
    }
    found
}

/// Mirrors sed: .*freq: *\([0-9][0-9]*\).*volt: *\([0-9][0-9]*\).*
fn parse_freq_volt(line: &str) -> Option<(i64, i64)> {
    let mut freq_candidates: Vec<(usize, i64)> = Vec::new();
    let bytes = line.as_bytes();
    let mut search = 0;
    while let Some(rel) = line[search..].find("freq:") {
        let start = search + rel;
        let mut i = start + 5;
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        let ds = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i > ds {
            if let Ok(v) = line[ds..i].parse::<i64>() {
                freq_candidates.push((i, v));
            }
        }
        search = start + 5;
        if search >= bytes.len() {
            break;
        }
    }
    // sed's greedy .* prefix prefers the right-most "freq:" that still leaves a
    // valid "volt:" later in the line.
    for (freq_end, freq) in freq_candidates.into_iter().rev() {
        if freq_end > line.len() {
            continue;
        }
        if let Some((_, volt)) = last_labelled_number(line, "volt:", freq_end) {
            return Some((freq, volt));
        }
    }
    None
}

/// Helper: parse "[id] ... <digits> KHz ... <digits> mV*100".
fn parse_bracket_khz_mv(line: &str) -> Option<(i64, i64)> {
    let rest = line.strip_prefix('[')?;
    let close = rest.find(']')?;
    let after = &rest[close + 1..];
    let bytes = after.as_bytes();
    let mut i = 0;
    while i < bytes.len() && !bytes[i].is_ascii_digit() {
        i += 1;
    }
    let ds = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == ds {
        return None;
    }
    let freq: i64 = after[ds..i].parse().ok()?;
    if !after[i..].starts_with(" KHz") {
        return None;
    }
    i += 4;
    while i < bytes.len() && !bytes[i].is_ascii_digit() {
        i += 1;
    }
    let ds2 = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == ds2 {
        return None;
    }
    let volt: i64 = after[ds2..i].parse().ok()?;
    if !after[i..].starts_with(" mV*100") {
        return None;
    }
    Some((freq, volt))
}

/// Mirrors parse_opp(): returns (freq, volt) for lines matching either format.
fn parse_opp_line(line: &str) -> Option<(i64, i64)> {
    if let Some(pair) = parse_freq_volt(line) {
        return Some(pair);
    }
    parse_bracket_khz_mv(line)
}

/// Mirrors parse_signed(): returns (index, freq, volt).
fn parse_signed_line(line: &str) -> Option<(i64, i64, i64)> {
    if let Some(rest) = line.strip_prefix('[') {
        // Pattern 1: ^\[ *([0-9]+)[* ]*\].*freq: *d.*volt: *d.*
        let bytes = rest.as_bytes();
        let mut i = 0;
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        let ds = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i > ds {
            if let Ok(idx) = rest[ds..i].parse::<i64>() {
                let mut j = i;
                while j < bytes.len() && (bytes[j] == b'*' || bytes[j] == b' ') {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b']' {
                    if let Some((freq, volt)) = parse_freq_volt(&rest[j + 1..]) {
                        return Some((idx, freq, volt));
                    }
                }
            }
        }
        // Pattern 2: ^\[ *([0-9]+)\][^0-9]*d KHz[^0-9]*d mV\*100.*
        let bytes = rest.as_bytes();
        let mut i = 0;
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        let ds = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i > ds && i < bytes.len() && bytes[i] == b']' {
            if let Ok(idx) = rest[ds..i].parse::<i64>() {
                let after = &rest[i + 1..];
                let ab = after.as_bytes();
                let mut k = 0;
                while k < ab.len() && !ab[k].is_ascii_digit() {
                    k += 1;
                }
                let fs = k;
                while k < ab.len() && ab[k].is_ascii_digit() {
                    k += 1;
                }
                if k > fs && after[k..].starts_with(" KHz") {
                    if let Ok(freq) = after[fs..k].parse::<i64>() {
                        k += 4;
                        while k < ab.len() && !ab[k].is_ascii_digit() {
                            k += 1;
                        }
                        let vs = k;
                        while k < ab.len() && ab[k].is_ascii_digit() {
                            k += 1;
                        }
                        if k > vs && after[k..].starts_with(" mV*100") {
                            if let Ok(volt) = after[vs..k].parse::<i64>() {
                                return Some((idx, freq, volt));
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn parse_opp(text: &str) -> Vec<(i64, i64)> {
    text.lines().filter_map(parse_opp_line).collect()
}

fn parse_signed(text: &str) -> Vec<(i64, i64, i64)> {
    text.lines().filter_map(parse_signed_line).collect()
}

fn capture_stock(paths: &Paths) {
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

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(suffix);
    PathBuf::from(s)
}

struct TopTwo {
    f1: i64,
    v1: i64,
    f2: i64,
    v2: i64,
}

impl TopTwo {
    fn new() -> Self {
        Self { f1: 0, v1: 0, f2: 0, v2: 0 }
    }

    fn update(&mut self, f: i64, v: i64) {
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

fn read_offset(config: &Path) -> i64 {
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

fn run() -> Result<(), i32> {
    let args: Vec<String> = env::args().collect();
    let target_arg = args.get(1).map(String::as_str).unwrap_or("");
    if target_arg.is_empty() || !target_arg.chars().all(|c| c.is_ascii_digit()) {
        println!("ERR: target kHz required");
        return Err(1);
    }
    let target: i64 = match target_arg.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("ERR: target kHz required");
            return Err(1);
        }
    };
    if target < 1_000_000 || target > MAX_TARGET_KHZ {
        println!(
            "ERR: target {} outside configured range [1000000, {}]",
            target, MAX_TARGET_KHZ
        );
        return Err(1);
    }

    let paths = Paths::new();
    let _ = fs::create_dir_all(&paths.state_dir);

    capture_stock(&paths);

    let mut base: i64 = 0;
    let mut base_src: &str = "";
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

    if base <= 0 {
        println!("ERR: no per-chip GPU voltage source; apply once at stock or set GPU_VOLT_AUTO=0");
        return Err(1);
    }

    let mut chip_step = STEP_VOLT;
    if top.f1 > top.f2 && top.v1 > top.v2 && top.f2 > 0 {
        let meas = muldiv_ceil(100_000, top.v1 - top.v2, top.f1 - top.f2);
        if meas > chip_step {
            chip_step = meas;
        }
        if chip_step > MAX_CHIP_STEP {
            chip_step = MAX_CHIP_STEP;
        }
    }

    let mut out = if target <= BASE_KHZ {
        base
    } else {
        let extra = muldiv_ceil(target - BASE_KHZ, chip_step, 100_000);
        base + extra
    };

    let mut offset = read_offset(&paths.config);
    if offset < OFFSET_MIN {
        offset = OFFSET_MIN;
    }
    if offset > OFFSET_MAX {
        offset = OFFSET_MAX;
    }
    out += offset;
    out = (out + 624) / 625 * 625;

    if out < MIN_VOLT {
        out = MIN_VOLT;
    }
    if out > MAX_VOLT {
        println!("ERR: {} kHz needs {} raw (> {} cap)", target, out, MAX_VOLT);
        return Err(1);
    }

    let avs_margin = ANCHOR_1100_VOLT - base;
    if args.get(2).map(String::as_str) == Some("explain") {
        eprintln!(
            "explain: avs_margin={} base_1.1GHz={} step_per_100MHz={} offset={} source={} avs_margin_mv={} base_1.1GHz_mv={} step_per_100MHz_mv={} offset_mv={}",
            avs_margin,
            base,
            chip_step,
            offset,
            base_src,
            fmt_mv(avs_margin),
            fmt_mv(base),
            fmt_mv(chip_step),
            fmt_mv(offset)
        );
    }

    println!("{}", out);
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code as u8),
    }
}
