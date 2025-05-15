//! Lengths and angles as the shop writes them.
//!
//! Every length is held in millimetres. A drawing may give `38`, `38mm`, `1.5in`,
//! `1-1/2"`, `3/16in` or `2' 6"`; all of them read to the same number.

use crate::error::{Error, Result};

pub const MM_PER_INCH: f64 = 25.4;

/// The unit a job is written and printed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Inch,
}

impl Unit {
    pub fn name(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Inch => "in",
        }
    }

    pub fn from_name(name: &str) -> Result<Unit> {
        match name.trim().to_ascii_lowercase().as_str() {
            "mm" | "millimetre" | "millimetres" | "millimeter" | "millimeters" => Ok(Unit::Mm),
            "in" | "inch" | "inches" | "\"" => Ok(Unit::Inch),
            _ => Err(Error::parse("unit", name)),
        }
    }

    /// Millimetres in one of this unit.
    pub fn scale(self) -> f64 {
        match self {
            Unit::Mm => 1.0,
            Unit::Inch => MM_PER_INCH,
        }
    }
}

/// Read a plain number, a decimal or a fraction such as `3/16`, or a mixed
/// number written `1-1/2` or `1 1/2`.
pub fn parse_number(text: &str) -> Result<f64> {
    let t = text.trim();
    if t.is_empty() {
        return Err(Error::parse("number", text));
    }
    let (whole, frac) = match t.rfind([' ', '-']) {
        Some(i) if i > 0 && t[i + 1..].contains('/') => (&t[..i], &t[i + 1..]),
        _ => ("", t),
    };
    let mut value = 0.0;
    if !whole.is_empty() {
        value = plain(whole.trim(), text)?;
    }
    let part = match frac.split_once('/') {
        Some((n, d)) => {
            let n = plain(n, text)?;
            let d = plain(d, text)?;
            if d == 0.0 {
                return Err(Error::parse("number", text));
            }
            n / d
        }
        None => plain(frac, text)?,
    };
    if value < 0.0 {
        Ok(value - part)
    } else {
        Ok(value + part)
    }
}

fn plain(t: &str, original: &str) -> Result<f64> {
    let ok = !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '+');
    match t.parse::<f64>() {
        Ok(v) if ok && v.is_finite() => Ok(v),
        _ => Err(Error::parse("number", original)),
    }
}

/// Read a length in millimetres. A bare number is taken in `default` units.
pub fn parse_length(text: &str, default: Unit) -> Result<f64> {
    let t = text.trim();
    if let Some((feet, rest)) = t.split_once('\'') {
        let ft = parse_number(feet).map_err(|_| Error::parse("length", text))?;
        let rest = rest.trim();
        let inches = if rest.is_empty() {
            0.0
        } else {
            let r = rest.strip_suffix('"').unwrap_or(rest);
            parse_number(r).map_err(|_| Error::parse("length", text))?
        };
        return Ok((ft * 12.0 + inches) * MM_PER_INCH);
    }
    let lower = t.to_ascii_lowercase();
    let (number, unit) = if let Some(n) = lower.strip_suffix("mm") {
        (n, Unit::Mm)
    } else if let Some(n) = lower.strip_suffix("cm") {
        return Ok(parse_number(n).map_err(|_| Error::parse("length", text))? * 10.0);
    } else if let Some(n) = lower.strip_suffix("ft") {
        return Ok(parse_number(n).map_err(|_| Error::parse("length", text))? * 12.0 * MM_PER_INCH);
    } else if let Some(n) = lower.strip_suffix("in") {
        (n, Unit::Inch)
    } else if let Some(n) = lower.strip_suffix('"') {
        (n, Unit::Inch)
    } else {
        (lower.as_str(), default)
    };
    let v = parse_number(number).map_err(|_| Error::parse("length", text))?;
    Ok(v * unit.scale())
}

/// Read an angle in degrees: `90`, `90deg`, `22.5°` or `1.5708rad`.
pub fn parse_angle(text: &str) -> Result<f64> {
    let t = text.trim().to_ascii_lowercase();
    let bad = || Error::parse("angle", text);
    if let Some(r) = t.strip_suffix("rad") {
        return Ok(parse_number(r).map_err(|_| bad())?.to_degrees());
    }
    let d = t
        .strip_suffix("deg")
        .or_else(|| t.strip_suffix('°'))
        .unwrap_or(&t);
    parse_number(d).map_err(|_| bad())
}

/// Print a length in a unit, to `places` decimals, trailing zeros removed.
pub fn format_length(mm: f64, unit: Unit, places: usize) -> String {
    let v = mm / unit.scale();
    let mut s = format!("{v:.places$}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        s = "0".into();
    }
    s
}

/// The denominators a fraction may be printed to.
pub const DENOMINATORS: [u32; 5] = [2, 4, 8, 16, 32];

/// Check a denominator for printing fractions of an inch.
pub fn check_denominator(d: u32) -> Result<u32> {
    if DENOMINATORS.contains(&d) {
        Ok(d)
    } else {
        Err(Error::invalid(
            "fractions",
            format!("{d} is not one of 2, 4, 8, 16 or 32"),
        ))
    }
}

/// Print a length for the shop: a fraction of an inch when the job works in
/// inches and asks for fractions, otherwise a decimal to `places`.
pub fn shop_length(mm: f64, unit: Unit, places: usize, fractions: Option<u32>) -> String {
    match (unit, fractions) {
        (Unit::Inch, Some(d)) => format_fraction(mm, d),
        _ => format_length(mm, unit, places),
    }
}

/// Print inches to the nearest `1/denominator`, as `1-3/8` or `15/16`.
pub fn format_fraction(mm: f64, denominator: u32) -> String {
    let inches = mm / MM_PER_INCH;
    let sign = if inches < 0.0 { "-" } else { "" };
    let units = (inches.abs() * denominator as f64).round() as u64;
    let whole = units / denominator as u64;
    let mut num = units % denominator as u64;
    let mut den = denominator as u64;
    while num > 0 && num % 2 == 0 && den % 2 == 0 {
        num /= 2;
        den /= 2;
    }
    match (whole, num) {
        (0, 0) => "0".into(),
        (w, 0) => format!("{sign}{w}"),
        (0, n) => format!("{sign}{n}/{den}"),
        (w, n) => format!("{sign}{w}-{n}/{den}"),
    }
}
