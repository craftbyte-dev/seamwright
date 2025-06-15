//! The cut list: what to cut, how big, how much of it and what it weighs.

use crate::job::Piece;
use crate::spec::Job;
use crate::units::{format_length, shop_length, Unit};
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub piece: String,
    pub part: String,
    pub quantity: usize,
    /// Size of the rectangle the blank fits in, in millimetres.
    pub width: f64,
    pub height: f64,
    /// Area of one blank, in square millimetres.
    pub area: f64,
    /// Length of cut round one blank, in millimetres.
    pub cut: f64,
    /// Mass of one blank, in kilograms.
    pub mass: f64,
    pub template: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Totals {
    pub pieces: usize,
    pub area: f64,
    pub cut: f64,
    pub mass: f64,
}

pub fn rows(job: &Job, pieces: &[Piece]) -> Vec<Row> {
    pieces
        .iter()
        .map(|p| {
            let b = p.pattern.bounds();
            let area = p.pattern.area();
            Row {
                piece: p.pattern.name.clone(),
                part: p.part.clone(),
                quantity: p.quantity,
                width: b.width(),
                height: b.height(),
                area,
                cut: p.pattern.cut_length(),
                mass: job.material.mass(area, job.thickness),
                template: p.template,
            }
        })
        .collect()
}

/// The totals of every piece cut from stock; templates are left out.
pub fn totals(rows: &[Row]) -> Totals {
    rows.iter()
        .filter(|r| !r.template)
        .fold(Totals::default(), |t, r| {
            let q = r.quantity as f64;
            Totals {
                pieces: t.pieces + r.quantity,
                area: t.area + r.area * q,
                cut: t.cut + r.cut * q,
                mass: t.mass + r.mass * q,
            }
        })
}

/// Square metres, or square feet for a job in inches.
pub fn area_in(area: f64, unit: Unit) -> (f64, &'static str) {
    match unit {
        Unit::Mm => (area / 1e6, "m2"),
        Unit::Inch => (area / (304.8 * 304.8), "ft2"),
    }
}

/// Kilograms, or pounds for a job in inches.
pub fn mass_in(kg: f64, unit: Unit) -> (f64, &'static str) {
    match unit {
        Unit::Mm => (kg, "kg"),
        Unit::Inch => (kg / 0.453_592_37, "lb"),
    }
}

/// The sheet a job is cut from, as a line for a list or a drawing.
pub fn sheet_line(job: &Job) -> String {
    thickness_line(job)
}

fn thickness_line(job: &Job) -> String {
    let t = format_length(job.thickness, job.unit, crate::cli::places(job.unit));
    // Sheet is called up in decimals, even in a shop that works in fractions.
    match job.gauge {
        Some(g) => format!("{} {g} gauge ({t} {})", job.material.name, job.unit.name()),
        None => format!("{} {t} {}", job.material.name, job.unit.name()),
    }
}

/// The cut list as a table to print.
pub fn text(job: &Job, rows: &[Row]) -> String {
    let u = job.unit;
    let len = |v: f64| shop_length(v, u, 1, job.fractions);
    let mut s = String::new();
    let _ = writeln!(s, "{}", job.name);
    let _ = writeln!(s, "{}", thickness_line(job));
    let _ = writeln!(s);
    let wide = rows.iter().map(|r| r.piece.len()).max().unwrap_or(5).max(5);
    let (_, area_unit) = area_in(0.0, u);
    let (_, mass_unit) = mass_in(0.0, u);
    let _ = writeln!(
        s,
        "{:<wide$}  qty  {:>17}  {:>8}  {:>8}  {:>7}",
        "piece",
        format!("blank {}", u.name()),
        area_unit,
        format!("cut {}", if u == Unit::Mm { "m" } else { "ft" }),
        mass_unit
    );
    for r in rows {
        let (a, _) = area_in(r.area, u);
        let (m, _) = mass_in(r.mass, u);
        let cut = if u == Unit::Mm {
            r.cut / 1000.0
        } else {
            r.cut / 304.8
        };
        let size = format!("{} x {}", len(r.width), len(r.height));
        let note = if r.template { "  template" } else { "" };
        let _ = writeln!(
            s,
            "{:<wide$}  {:>3}  {size:>17}  {a:>8.3}  {cut:>8.2}  {m:>7.2}{note}",
            r.piece, r.quantity
        );
    }
    let t = totals(rows);
    let (a, _) = area_in(t.area, u);
    let (m, _) = mass_in(t.mass, u);
    let cut = if u == Unit::Mm {
        t.cut / 1000.0
    } else {
        t.cut / 304.8
    };
    let _ = writeln!(
        s,
        "{:<wide$}  {:>3}  {:>17}  {a:>8.3}  {cut:>8.2}  {m:>7.2}",
        "total", t.pieces, ""
    );
    s
}

/// A field for CSV, quoted if it holds a comma, a quote or a line break.
pub fn csv_field(v: &str) -> String {
    if v.contains([',', '"', '\n']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

/// The cut list as CSV, every size in millimetres and kilograms whatever the job's units.
pub fn csv(rows: &[Row]) -> String {
    let mut s =
        String::from("piece,part,quantity,width_mm,height_mm,area_mm2,cut_mm,mass_kg,template\n");
    for r in rows {
        let _ = writeln!(
            s,
            "{},{},{},{:.1},{:.1},{:.0},{:.1},{:.3},{}",
            csv_field(&r.piece),
            csv_field(&r.part),
            r.quantity,
            r.width,
            r.height,
            r.area,
            r.cut,
            r.mass,
            r.template
        );
    }
    s
}
