//! Commands that read a job file: check it, list it, nest it and draw it.

use super::{io, read_job, slug, Format, FAILED, FINDINGS, OK};
use crate::check::{self, Level};
use crate::error::{Error, Result};
use crate::nest::{self, Stock};
use crate::pattern::Pattern;
use crate::report;
use crate::spec::{parse_sheet, Job};
use crate::units::{format_length, parse_length};
use clap::Args;
use std::io::Write;
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct CheckArgs {
    spec: PathBuf,
}

#[derive(Args, Debug)]
pub struct ListArgs {
    spec: PathBuf,
    /// text to read, or csv for a spreadsheet
    #[arg(long, default_value = "text")]
    format: String,
}

#[derive(Args, Debug)]
pub struct NestArgs {
    spec: PathBuf,
    /// Sheet size, such as 2440x1220 or 96x48in; the job's own if left out
    #[arg(long)]
    sheet: Option<String>,
    /// Space between blanks
    #[arg(long)]
    gap: Option<String>,
    /// Space clear round the sheet edge
    #[arg(long)]
    margin: Option<String>,
    /// Draw each sheet into this folder
    #[arg(short, long)]
    out: Option<PathBuf>,
    #[arg(long, default_value = "svg")]
    format: String,
    /// text to read, or csv: one row for every blank placed
    #[arg(long, default_value = "text")]
    list: String,
}

#[derive(Args, Debug)]
pub struct DrawArgs {
    spec: PathBuf,
    /// Write one drawing per piece into this folder
    #[arg(short, long)]
    out: Option<PathBuf>,
    /// Write only the piece of this name to standard output
    #[arg(long)]
    piece: Option<String>,
    /// svg to look at and print, or dxf for a cutting table
    #[arg(long, default_value = "svg")]
    format: String,
    /// Write the overall width and height on each SVG drawing
    #[arg(long)]
    dimensions: bool,
    /// Width of the cut: outlines move out and holes in by half of it
    #[arg(long)]
    kerf: Option<String>,
    /// Put a title block on each SVG drawing: job, piece, quantity and sheet
    #[arg(long)]
    title: bool,
}

#[derive(Args, Debug)]
pub struct EstimateArgs {
    spec: PathBuf,
    /// Price of the metal a kilogram
    #[arg(long)]
    price: Option<f64>,
    /// Cutting speed in millimetres a minute
    #[arg(long)]
    speed: Option<f64>,
}

pub fn estimate(a: EstimateArgs, out: &mut dyn Write) -> Result<()> {
    let job = read_job(&a.spec)?;
    if let Some(p) = a.price {
        crate::error::at_least_zero("estimate", "the price", p)?;
    }
    if let Some(v) = a.speed {
        crate::error::positive("estimate", "the cutting speed", v)?;
    }
    let pieces = job.pieces()?;
    let e = crate::estimate::Estimate::new(&job, &pieces, job.sheet)?;
    out.write_all(e.text(&job, a.price, a.speed).as_bytes())
        .map_err(io)
}

#[derive(Args, Debug)]
pub struct TableArgs {
    spec: PathBuf,
    /// The part to print the table of
    #[arg(long)]
    part: String,
}

pub fn table(a: TableArgs, out: &mut dyn Write) -> Result<()> {
    let job = read_job(&a.spec)?;
    let part = job
        .parts
        .iter()
        .find(|p| p.name == a.part)
        .ok_or_else(|| Error::invalid("table", format!("no part named {:?}", a.part)))?;
    out.write_all(crate::table::table(&job, part)?.as_bytes())
        .map_err(io)
}

#[derive(Args, Debug)]
pub struct ExportArgs {
    spec: PathBuf,
    /// Write the JSON to this file rather than standard output
    #[arg(short, long)]
    out: Option<PathBuf>,
}

pub fn export(a: ExportArgs, out: &mut dyn Write) -> Result<()> {
    let job = read_job(&a.spec)?;
    let text = crate::export::job_json(&job, &job.pieces()?);
    match &a.out {
        Some(path) => {
            std::fs::write(path, text).map_err(io)?;
            writeln!(out, "wrote {}", path.display()).map_err(io)
        }
        None => out.write_all(text.as_bytes()).map_err(io),
    }
}

/// Print every finding and give the exit code: findings with an error fail,
/// warnings alone give FINDINGS.
pub fn check(a: CheckArgs, out: &mut dyn Write) -> Result<i32> {
    let job = read_job(&a.spec)?;
    let found = check::check(&job);
    for f in &found {
        writeln!(out, "{f}").map_err(io)?;
    }
    if found.iter().any(|f| f.level == Level::Error) {
        Ok(FAILED)
    } else if found.is_empty() {
        writeln!(out, "{}: no problems found", job.name).map_err(io)?;
        Ok(OK)
    } else {
        Ok(FINDINGS)
    }
}

pub fn list(a: ListArgs, out: &mut dyn Write) -> Result<()> {
    let job = read_job(&a.spec)?;
    let rows = report::rows(&job, &job.pieces()?);
    let text = match a.format.as_str() {
        "text" => report::text(&job, &rows),
        "csv" => report::csv(&rows),
        other => return Err(Error::parse("list format", other)),
    };
    out.write_all(text.as_bytes()).map_err(io)
}

fn stock(a: &NestArgs, job: &Job) -> Result<Stock> {
    let mut stock = match (&a.sheet, job.sheet) {
        (Some(text), _) => {
            let (w, h) = parse_sheet(text, job.unit)?;
            Stock::new(w, h)?
        }
        (None, Some(s)) => s,
        (None, None) => {
            return Err(Error::invalid(
                "nest",
                "give a --sheet size, or a sheet in the job",
            ))
        }
    };
    if let Some(g) = &a.gap {
        stock.gap = parse_length(g, job.unit)?;
    }
    if let Some(m) = &a.margin {
        stock.margin = parse_length(m, job.unit)?;
    }
    Ok(stock)
}

pub fn nest(a: NestArgs, out: &mut dyn Write) -> Result<()> {
    let job = read_job(&a.spec)?;
    let format = Format::parse(&a.format)?;
    let stock = stock(&a, &job)?;
    let n = nest::nest(&job.pieces()?, stock)?;
    let f = |v: f64| format_length(v, job.unit, 1);
    match a.list.as_str() {
        "text" => {}
        "csv" => {
            writeln!(out, "sheet,piece,copy,x_mm,y_mm,width_mm,height_mm,turned").map_err(io)?;
            for (i, sheet) in n.sheets.iter().enumerate() {
                for p in &sheet.placements {
                    let b = p.pattern.bounds();
                    writeln!(
                        out,
                        "{},{},{},{:.1},{:.1},{:.1},{:.1},{}",
                        i + 1,
                        report::csv_field(&p.pattern.name),
                        p.copy + 1,
                        b.min.x,
                        b.min.y,
                        b.width(),
                        b.height(),
                        p.turned
                    )
                    .map_err(io)?;
                }
            }
            return Ok(());
        }
        other => return Err(Error::parse("nest list", other)),
    }
    let sheets = if n.sheets.len() == 1 {
        "sheet"
    } else {
        "sheets"
    };
    writeln!(
        out,
        "{} {sheets} of {} x {} {}, {:.1}% used",
        n.sheets.len(),
        f(stock.width),
        f(stock.height),
        job.unit.name(),
        100.0 * n.utilisation()
    )
    .map_err(io)?;
    let area = stock.width * stock.height;
    for (i, sheet) in n.sheets.iter().enumerate() {
        let offcut = match sheet.offcut {
            Some((w, h)) => format!(", offcut {} x {}", f(w), f(h)),
            None => String::new(),
        };
        writeln!(
            out,
            "sheet {}: {} blanks, {:.1}% used{offcut}",
            i + 1,
            sheet.placements.len(),
            100.0 * sheet.used() / area
        )
        .map_err(io)?;
        for p in &sheet.placements {
            let at = p.pattern.bounds().min;
            let turned = if p.turned { " turned" } else { "" };
            writeln!(
                out,
                "  {} at {}, {}{turned}",
                p.pattern.name,
                f(at.x),
                f(at.y)
            )
            .map_err(io)?;
        }
    }
    if let Some(dir) = &a.out {
        std::fs::create_dir_all(dir).map_err(io)?;
        let outline = nest::sheet_outline(stock);
        for (i, sheet) in n.sheets.iter().enumerate() {
            let mut all: Vec<&Pattern> = vec![&outline];
            all.extend(sheet.placements.iter().map(|p| &p.pattern));
            let path = dir.join(format!("sheet-{}.{}", i + 1, format.extension()));
            let text = format.page(&all, nest::sheet_bounds(stock), job.unit);
            std::fs::write(&path, text).map_err(io)?;
            writeln!(out, "wrote {}", path.display()).map_err(io)?;
        }
    }
    Ok(())
}

pub fn draw(a: DrawArgs, out: &mut dyn Write) -> Result<()> {
    let format = Format::parse(&a.format)?;
    let job = read_job(&a.spec)?;
    let pieces = job.pieces()?;
    let dims = crate::svg::Dimensions {
        unit: job.unit,
        fractions: job.fractions,
    };
    let kerf = match &a.kerf {
        Some(k) => {
            let k = parse_length(k, job.unit)?;
            crate::error::at_least_zero("kerf", "the kerf", k)?;
            k
        }
        None => 0.0,
    };
    let sheet = report::sheet_line(&job);
    let render = |piece: &crate::job::Piece| {
        let cut = crate::seam::kerf_compensated(&piece.pattern, kerf);
        match format {
            Format::Svg if a.dimensions || a.title => {
                let title = if a.title {
                    vec![
                        job.name.clone(),
                        format!("{}, {} off", piece.pattern.name, piece.quantity),
                        sheet.clone(),
                    ]
                } else {
                    Vec::new()
                };
                crate::svg::shop_drawing(&cut, a.dimensions.then_some(dims), &title)
            }
            _ => format.one(&cut, job.unit),
        }
    };
    match (&a.out, &a.piece) {
        (_, Some(name)) => {
            let p = pieces
                .iter()
                .find(|p| &p.pattern.name == name)
                .ok_or_else(|| Error::invalid("draw", format!("no piece named {name:?}")))?;
            out.write_all(render(p).as_bytes()).map_err(io)
        }
        (Some(dir), None) => {
            // Two piece names can make one file name; the second drawing would
            // silently replace the first.
            let mut seen: std::collections::HashMap<String, &str> = Default::default();
            for p in &pieces {
                let file = slug(&p.pattern.name);
                if let Some(other) = seen.insert(file.clone(), &p.pattern.name) {
                    return Err(Error::invalid(
                        "draw",
                        format!(
                            "{other:?} and {:?} would both be written to {file}.{}",
                            p.pattern.name,
                            format.extension()
                        ),
                    ));
                }
            }
            std::fs::create_dir_all(dir).map_err(io)?;
            for p in &pieces {
                let path = dir.join(format!("{}.{}", slug(&p.pattern.name), format.extension()));
                std::fs::write(&path, render(p)).map_err(io)?;
                writeln!(out, "wrote {} ({} off)", path.display(), p.quantity).map_err(io)?;
            }
            Ok(())
        }
        (None, None) => Err(Error::invalid(
            "draw",
            "give --out FOLDER for every piece, or --piece NAME for one",
        )),
    }
}
