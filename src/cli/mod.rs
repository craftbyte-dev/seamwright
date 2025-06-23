//! The command line: one module for the shop arithmetic that needs no job,
//! one for the commands that read a job file.

mod jobs;
mod shop;

use crate::error::{Error, Result};
use crate::pattern::Pattern;
use crate::spec::Job;
use crate::units::Unit;
use clap::{Parser, Subcommand};
use std::io::Write;
use std::path::Path;

pub const OK: i32 = 0;
pub const FAILED: i32 = 1;
pub const USAGE: i32 = 2;
/// The job reads but `check` has warnings to give.
pub const FINDINGS: i32 = 3;

#[derive(Parser, Debug)]
#[command(
    name = "seamwright",
    version,
    about = "Flat patterns for sheet metal work"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Work out the allowance, setbacks and deduction of one bend
    Bend(shop::BendArgs),
    /// List the thickness of every gauge in a gauge system
    Gauges(shop::GaugesArgs),
    /// Lay a brake profile out flat, such as "25 90 50 -90 25"
    Profile(shop::ProfileArgs),
    /// Check a job for parts that will crack, will not form or will not fit
    Check(jobs::CheckArgs),
    /// Print the cut list of a job: every piece, its blank, area, cut and weight
    List(jobs::ListArgs),
    /// Nest the blanks of a job on stock sheets
    Nest(jobs::NestArgs),
    /// Draw the pieces of a job as SVG, full size
    Draw(jobs::DrawArgs),
    /// Write every piece of a job, with its geometry, as JSON
    Export(jobs::ExportArgs),
    /// Print a reference job showing every kind of part and every field
    Format,
    /// Print the layout table of one part: true lengths, stations or folds
    Table(jobs::TableArgs),
    /// Add up a job for a quote: sheets, metal, cutting and bends
    Estimate(jobs::EstimateArgs),
}

/// Run the command line on `args`, the program name first, and give the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let cli = match Cli::try_parse_from(args) {
        Ok(c) => c,
        Err(e) => {
            use clap::error::ErrorKind;
            let text = e.render().to_string();
            return match e.kind() {
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                    let _ = write!(out, "{text}");
                    OK
                }
                _ => {
                    let _ = write!(err, "{text}");
                    USAGE
                }
            };
        }
    };
    let done = match cli.command {
        Command::Bend(a) => shop::bend(a, out).map(|()| OK),
        Command::Gauges(a) => shop::gauges(a, out).map(|()| OK),
        Command::Profile(a) => shop::profile(a, out).map(|()| OK),
        Command::Check(a) => jobs::check(a, out),
        Command::List(a) => jobs::list(a, out).map(|()| OK),
        Command::Nest(a) => jobs::nest(a, out).map(|()| OK),
        Command::Draw(a) => jobs::draw(a, out).map(|()| OK),
        Command::Export(a) => jobs::export(a, out).map(|()| OK),
        Command::Table(a) => jobs::table(a, out).map(|()| OK),
        Command::Estimate(a) => jobs::estimate(a, out).map(|()| OK),
        Command::Format => out
            .write_all(crate::reference::REFERENCE.as_bytes())
            .map_err(io)
            .map(|()| OK),
    };
    match done {
        Ok(code) => code,
        Err(e) => {
            let _ = writeln!(err, "seamwright: {e}");
            FAILED
        }
    }
}

/// Decimals to print a length to: thousandths of a millimetre, or ten
/// thousandths of an inch, which is how sheet is called up in each.
pub fn places(unit: Unit) -> usize {
    match unit {
        Unit::Mm => 3,
        Unit::Inch => 4,
    }
}

fn io(e: std::io::Error) -> Error {
    Error::invalid("output", e.to_string())
}

/// A file name made from a piece name: `Hood 1 of 2` becomes `hood-1-of-2`.
pub fn slug(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    while s.ends_with('-') {
        s.pop();
    }
    if s.is_empty() {
        s.push_str("piece");
    }
    s
}

fn read_job(path: &Path) -> Result<Job> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::invalid("spec", format!("{}: {e}", path.display())))?;
    // A mistake in the file itself is reported against the file.
    Job::parse(&text).map_err(|e| match e {
        Error::Invalid {
            what: "spec",
            reason,
        } => Error::invalid("spec", format!("{}: {reason}", path.display())),
        other => other,
    })
}

/// The two drawing formats: SVG to look at and print, DXF for a cutting table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Svg,
    Dxf,
}

impl Format {
    fn parse(name: &str) -> Result<Format> {
        match name {
            "svg" => Ok(Format::Svg),
            "dxf" => Ok(Format::Dxf),
            other => Err(Error::parse("drawing format", other)),
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Format::Svg => "svg",
            Format::Dxf => "dxf",
        }
    }

    /// A drawing of one pattern. SVG is always full size in millimetres; DXF
    /// is drawn in the job's own units.
    fn one(self, p: &Pattern, unit: Unit) -> String {
        match self {
            Format::Svg => crate::svg::pattern(p),
            Format::Dxf => crate::dxf::page_in(&[p], unit),
        }
    }

    fn page(self, patterns: &[&Pattern], area: crate::geom::Bounds, unit: Unit) -> String {
        match self {
            Format::Svg => crate::svg::page(patterns, area),
            Format::Dxf => crate::dxf::page_in(patterns, unit),
        }
    }
}
