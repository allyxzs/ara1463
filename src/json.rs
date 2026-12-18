//! Minimal JSON helpers (no external crates): parse satellite objects.
use crate::nucleo::Satellite;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E') {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"satellites":[{...}, ...]} (also accepts a bare array).
/// Each satellite: {"name":"SV-01","x":-400,"y":300,"pseudorange":580.424}
/// ("id" works instead of "name"; a missing name becomes SV-NN.)
pub fn parse_satellites(input: &str) -> Result<Vec<Satellite>, String> {
    // Collect innermost {...} objects; satellite objects carry x + pseudorange.
    let mut stack: Vec<usize> = Vec::new();
    let mut objects: Vec<&str> = Vec::new();
    for (i, c) in input.char_indices() {
        match c {
            '{' => stack.push(i),
            '}' => {
                if let Some(s) = stack.pop() {
                    let obj = &input[s..=i];
                    if !obj[1..].contains('{') {
                        objects.push(obj);
                    }
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for obj in objects {
        if obj.contains("\"pseudorange\"") {
            let idx = out.len() + 1;
            out.push(Satellite {
                name: field_str(obj, "name")
                    .or_else(|| field_str(obj, "id"))
                    .unwrap_or_else(|| format!("SV-{:02}", idx)),
                x: field_num(obj, "x").ok_or("missing x")?,
                y: field_num(obj, "y").ok_or("missing y")?,
                pseudorange: field_num(obj, "pseudorange").ok_or("missing pseudorange")?,
            });
        }
    }
    if out.is_empty() {
        return Err("no satellites found".into());
    }
    Ok(out)
}
