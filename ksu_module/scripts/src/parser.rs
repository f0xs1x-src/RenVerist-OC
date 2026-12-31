//! Parsers for the gpu_working_opp_table and gpu_signed_opp_table formats.
//!
//! These mirror the two sed expressions used by the former shell helper so
//! both the `freq: N, volt: N` and `[N] F KHz V mV*100` shapes are accepted.

/// Returns the last `<label> <spaces><digits>` occurrence at or after `from`.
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

/// Mirrors sed: `.*freq: *\([0-9][0-9]*\).*volt: *\([0-9][0-9]*\).*`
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

/// Helper: parse `[id] ... <digits> KHz ... <digits> mV*100`.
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

/// Mirrors the shell parse_opp(): returns (freq, volt) for matching lines.
fn parse_opp_line(line: &str) -> Option<(i64, i64)> {
    if let Some(pair) = parse_freq_volt(line) {
        return Some(pair);
    }
    parse_bracket_khz_mv(line)
}

/// Mirrors the shell parse_signed(): returns (index, freq, volt).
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

pub fn parse_opp(text: &str) -> Vec<(i64, i64)> {
    text.lines().filter_map(parse_opp_line).collect()
}

pub fn parse_signed(text: &str) -> Vec<(i64, i64, i64)> {
    text.lines().filter_map(parse_signed_line).collect()
}
