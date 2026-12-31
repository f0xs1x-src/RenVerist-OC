//! GPU auto-voltage helper (Rust rewrite of the former gpu_auto_volt.sh).
//!
//! Usage: gpu_auto_volt <target_khz> [explain]
//! Derives the GPU voltage from the chip AVS table. Raw unit = 10 uV.

mod parser;
mod paths;
mod voltage;

use paths::Paths;
use std::env;
use std::fs;
use std::process::ExitCode;
use voltage::{
    capture_stock, chip_step, fmt_mv, muldiv_ceil, read_offset, resolve_base, ANCHOR_1100_VOLT,
    BASE_KHZ, MAX_TARGET_KHZ, MAX_VOLT, MIN_VOLT, OFFSET_MAX, OFFSET_MIN,
};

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

    let resolved = resolve_base(&paths);
    let base = resolved.base;
    if base <= 0 {
        println!("ERR: no per-chip GPU voltage source; apply once at stock or set GPU_VOLT_AUTO=0");
        return Err(1);
    }

    let step = chip_step(&resolved.top);
    let mut out = if target <= BASE_KHZ {
        base
    } else {
        let extra = muldiv_ceil(target - BASE_KHZ, step, 100_000);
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
            "explain: avs_margin={} base_1.1GHz={} step_per_100MHz={} offset={} source={} avs_margin_mv={} base_1.1GHz_mv={} step_per_100MHz_mv={} offset_mv={} source_path={}",
            avs_margin,
            base,
            step,
            offset,
            resolved.source,
            fmt_mv(avs_margin),
            fmt_mv(base),
            fmt_mv(step),
            fmt_mv(offset),
            resolved.source_path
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
