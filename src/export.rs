//! A job's pieces as JSON, for a CAM program or a script to pick up.
//!
//! Every length is in millimetres to three decimals, whatever units the job
//! was written in, and every outline runs anticlockwise.

use crate::job::Piece;
use crate::pattern::Pattern;
use crate::report;
use crate::spec::Job;
use serde::Serialize;

#[derive(Serialize)]
struct Doc<'a> {
    generator: String,
    job: &'a str,
    material: &'a str,
    thickness_mm: f64,
    pieces: Vec<PieceOut<'a>>,
    totals: TotalsOut,
}

#[derive(Serialize)]
struct PieceOut<'a> {
    name: &'a str,
    part: &'a str,
    quantity: usize,
    template: bool,
    width_mm: f64,
    height_mm: f64,
    area_mm2: f64,
    cut_mm: f64,
    mass_kg: f64,
    outline: Vec<[f64; 2]>,
    holes: Vec<Vec<[f64; 2]>>,
    lines: Vec<LineOut<'a>>,
    labels: Vec<LabelOut<'a>>,
}

#[derive(Serialize)]
struct LineOut<'a> {
    kind: &'a str,
    points: Vec<[f64; 2]>,
}

#[derive(Serialize)]
struct LabelOut<'a> {
    at: [f64; 2],
    text: &'a str,
}

#[derive(Serialize)]
struct TotalsOut {
    pieces: usize,
    area_mm2: f64,
    cut_mm: f64,
    mass_kg: f64,
}

fn round(v: f64, places: i32) -> f64 {
    let k = 10f64.powi(places);
    let r = (v * k).round() / k;
    // An empty sum or a tiny negative rounds to -0, which JSON would print.
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

fn points(pts: &[crate::geom::P2]) -> Vec<[f64; 2]> {
    pts.iter().map(|p| [round(p.x, 3), round(p.y, 3)]).collect()
}

fn piece<'a>(p: &'a Piece, row: &report::Row) -> PieceOut<'a> {
    let pat: &'a Pattern = &p.pattern;
    PieceOut {
        name: &pat.name,
        part: &p.part,
        quantity: p.quantity,
        template: p.template,
        width_mm: round(row.width, 3),
        height_mm: round(row.height, 3),
        area_mm2: round(row.area, 1),
        cut_mm: round(row.cut, 1),
        mass_kg: round(row.mass, 4),
        outline: points(&pat.outline),
        holes: pat.holes.iter().map(|h| points(h)).collect(),
        lines: pat
            .lines
            .iter()
            .map(|l| LineOut {
                kind: l.kind.name(),
                points: points(&l.points),
            })
            .collect(),
        labels: pat
            .labels
            .iter()
            .map(|l| LabelOut {
                at: [round(l.at.x, 3), round(l.at.y, 3)],
                text: &l.text,
            })
            .collect(),
    }
}

/// The job and every piece of it as pretty printed JSON.
pub fn job_json(job: &Job, pieces: &[Piece]) -> String {
    let rows = report::rows(job, pieces);
    let t = report::totals(&rows);
    let doc = Doc {
        generator: format!("seamwright {}", env!("CARGO_PKG_VERSION")),
        job: &job.name,
        material: job.material.name,
        thickness_mm: round(job.thickness, 4),
        pieces: pieces.iter().zip(&rows).map(|(p, r)| piece(p, r)).collect(),
        totals: TotalsOut {
            pieces: t.pieces,
            area_mm2: round(t.area, 1),
            cut_mm: round(t.cut, 1),
            mass_kg: round(t.mass, 4),
        },
    };
    let mut s = serde_json::to_string_pretty(&doc).expect("plain data always serialises");
    s.push('\n');
    s
}
