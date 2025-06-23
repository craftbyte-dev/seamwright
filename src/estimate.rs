//! The figures a quote is built from: metal bought and used, cutting, bending.

use crate::job::Piece;
use crate::nest::{self, Stock};
use crate::pattern::LineKind;
use crate::report;
use crate::spec::Job;
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    /// Sheets the nest needs, when the job names a sheet.
    pub sheets: Option<usize>,
    /// Mass of the sheets bought, in kilograms, when they are known.
    pub bought: Option<f64>,
    /// Mass of the blanks themselves.
    pub used: f64,
    /// Length of cut over every blank, holes and open cuts included, in millimetres.
    pub cut: f64,
    /// Bends to make on the brake or folder, every copy counted.
    pub bends: usize,
    pub pieces: usize,
}

impl Estimate {
    pub fn new(job: &Job, pieces: &[Piece], stock: Option<Stock>) -> crate::Result<Estimate> {
        let rows = report::rows(job, pieces);
        let totals = report::totals(&rows);
        let bends = pieces
            .iter()
            .filter(|p| !p.template)
            .map(|p| {
                let each = p
                    .pattern
                    .lines
                    .iter()
                    .filter(|l| l.kind == LineKind::Bend)
                    .count();
                each * p.quantity
            })
            .sum();
        let (sheets, bought) = match stock {
            Some(s) => {
                let n = nest::nest(pieces, s)?;
                let each = job.material.mass(s.width * s.height, job.thickness);
                (Some(n.sheets.len()), Some(each * n.sheets.len() as f64))
            }
            None => (None, None),
        };
        Ok(Estimate {
            sheets,
            bought,
            used: totals.mass,
            cut: totals.cut,
            bends,
            pieces: totals.pieces,
        })
    }

    /// The share of the metal bought that goes into blanks.
    pub fn yield_ratio(&self) -> Option<f64> {
        self.bought.filter(|b| *b > 0.0).map(|b| self.used / b)
    }

    /// Minutes at the table cutting `speed` millimetres a minute.
    pub fn cutting_minutes(&self, speed: f64) -> f64 {
        self.cut / speed
    }

    /// The estimate as lines to print, with the cost of the metal at `price`
    /// a kilogram and the cutting time at `speed` when the job gives them.
    pub fn text(&self, job: &Job, price: Option<f64>, speed: Option<f64>) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "{}", job.name);
        let _ = writeln!(s, "{}", report::sheet_line(job));
        let _ = writeln!(s, "{:<16} {:>10}", "pieces", self.pieces);
        if let (Some(n), Some(b)) = (self.sheets, self.bought) {
            let _ = writeln!(s, "{:<16} {:>10}", "sheets", n);
            let _ = writeln!(s, "{:<16} {:>10.1} kg", "metal bought", b);
        }
        let _ = writeln!(s, "{:<16} {:>10.1} kg", "metal in blanks", self.used);
        if let Some(y) = self.yield_ratio() {
            let _ = writeln!(s, "{:<16} {:>9.1}%", "yield", 100.0 * y);
        }
        let _ = writeln!(s, "{:<16} {:>10.2} m", "cut", self.cut / 1000.0);
        let _ = writeln!(s, "{:<16} {:>10}", "bends", self.bends);
        if let Some(p) = price {
            let mass = self.bought.unwrap_or(self.used);
            let _ = writeln!(s, "{:<16} {:>10.2}", "metal cost", mass * p);
        }
        if let Some(v) = speed {
            let _ = writeln!(s, "{:<16} {:>10.1} min", "cutting", self.cutting_minutes(v));
        }
        s
    }
}
