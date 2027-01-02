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

const MIN_TARGET_KHZ: i64 = 1_000_000;

const USAGE: &str = "\
Usage: gpuvolt [OPTIONS] --freq <KHZ>

Print the GPU voltage for a target clock, in raw units of 10 uV.

Options:
  -f, --freq <KHZ>  target clock, 1000000 to 1700000
  -e, --explain     also print how the value was derived (stderr)
  -h, --help        show this help
  -V, --version     show the version

Example: gpuvolt --freq 1300000 --explain";

enum Command {
    Help,
    Version,
    Derive { target: i64, explain: bool },
}

fn parse_khz(value: &str) -> Result<i64, String> {
    value
        .parse::<i64>()
        .map_err(|_| format!("invalid frequency '{}'", value))
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut target = None;
    let mut explain = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "-e" | "--explain" => explain = true,
            "-f" | "--freq" => {
                let value = iter.next().ok_or("--freq needs a value in kHz")?;
                target = Some(parse_khz(value)?);
            }
            other if other.starts_with('-') => return Err(format!("unknown option '{}'", other)),
            other => target = Some(parse_khz(other)?),
        }
    }
    match target {
        Some(target) => Ok(Command::Derive { target, explain }),
        None => Err("target kHz required, see --help".to_string()),
    }
}

fn derive(target: i64, explain: bool) -> Result<(), String> {
    if !(MIN_TARGET_KHZ..=MAX_TARGET_KHZ).contains(&target) {
        return Err(format!(
            "target {} outside configured range [{}, {}]",
            target, MIN_TARGET_KHZ, MAX_TARGET_KHZ
        ));
    }

    let paths = Paths::new();
    let _ = fs::create_dir_all(&paths.state_dir);

    capture_stock(&paths);

    let resolved = resolve_base(&paths);
    let base = resolved.base;
    if base <= 0 {
        return Err("no per-chip GPU voltage source; apply once at stock".to_string());
    }

    let step = chip_step(&resolved.top);
    let mut out = if target <= BASE_KHZ {
        base
    } else {
        let extra = muldiv_ceil(target - BASE_KHZ, step, 100_000);
        base + extra
    };

    let offset = read_offset(&paths.config).clamp(OFFSET_MIN, OFFSET_MAX);
    out += offset;
    out = (out + 624) / 625 * 625;
    out = out.max(MIN_VOLT);
    if out > MAX_VOLT {
        return Err(format!("{} kHz needs {} raw (> {} cap)", target, out, MAX_VOLT));
    }

    let avs_margin = ANCHOR_1100_VOLT - base;
    if explain {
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
    let args: Vec<String> = env::args().skip(1).collect();
    let result = parse_args(&args).and_then(|command| match command {
        Command::Help => {
            println!("{}", USAGE);
            Ok(())
        }
        Command::Version => {
            println!("gpuvolt {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::Derive { target, explain } => derive(target, explain),
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            println!("ERR: {}", message);
            ExitCode::FAILURE
        }
    }
}
