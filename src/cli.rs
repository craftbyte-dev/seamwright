//! The command line.

use crate::bend::Bend;
use crate::error::{Error, Result};
use crate::gauge::GaugeSystem;
use crate::material::Material;
use crate::nest::{self, Stock};
use crate::profile::{Dimensions, Profile};
use crate::report;
use crate::spec::Job;
use crate::svg;
use crate::units::{format_length, parse_angle, parse_length, Unit};
use clap::{Parser, Subcommand};
use std::io::Write;
use std::path::PathBuf;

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
    Bend {
        /// Bend angle, how far the sheet turns: 90 for a right angle
        #[arg(long)]
        angle: String,
        /// Inside radius
        #[arg(long)]
        radius: String,
        #[arg(long)]
        thickness: String,
        /// K factor; when left out, the material's rule of thumb
        #[arg(long)]
        k: Option<f64>,
        #[arg(long, default_value = "mild-steel")]
        material: String,
        #[arg(long, default_value = "mm")]
        units: String,
    },
    /// List the thickness of every gauge in a gauge system
    Gauges {
        /// msg, galvanized, us-standard or brown-sharpe
        system: String,
        #[arg(long, default_value = "mm")]
        units: String,
    },
    /// Lay a brake profile out flat, such as "25 90 50 -90 25"
    Profile {
        profile: String,
        #[arg(long)]
        radius: String,
        #[arg(long)]
        thickness: String,
        #[arg(long)]
        k: Option<f64>,
        #[arg(long, default_value = "mild-steel")]
        material: String,
        /// The legs are measured to the inside faces, not the outside
        #[arg(long)]
        inside: bool,
        #[arg(long, default_value = "mm")]
        units: String,
    },
    /// Check a job for parts that will crack, will not form or will not fit
    Check { spec: PathBuf },
    /// Print the cut list of a job: every piece, its blank, area, cut and weight
    List {
        spec: PathBuf,
        /// text to read, or csv for a spreadsheet
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Nest the blanks of a job on stock sheets
    Nest {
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
    },
    /// Draw the pieces of a job as SVG, full size
    Draw {
        spec: PathBuf,
        /// Write one SVG per piece into this folder
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Write only the piece of this name to standard output
        #[arg(long)]
        piece: Option<String>,
        /// svg to look at and print, or dxf for a cutting table
        #[arg(long, default_value = "svg")]
        format: String,
    },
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
    if let Command::Check { spec } = &cli.command {
        return match read_job(spec) {
            Ok(job) => {
                let found = crate::check::check(&job);
                for f in &found {
                    let _ = writeln!(out, "{f}");
                }
                if found.iter().any(|f| f.level == crate::check::Level::Error) {
                    FAILED
                } else if found.is_empty() {
                    let _ = writeln!(out, "{}: no problems found", job.name);
                    OK
                } else {
                    FINDINGS
                }
            }
            Err(e) => {
                let _ = writeln!(err, "seamwright: {e}");
                FAILED
            }
        };
    }
    match execute(cli.command, out) {
        Ok(()) => OK,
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

fn read_job(path: &std::path::Path) -> Result<Job> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::invalid("spec", format!("{}: {e}", path.display())))?;
    Job::parse(&text)
}

fn execute(command: Command, out: &mut dyn Write) -> Result<()> {
    match command {
        Command::Check { .. } => unreachable!("check is run before execute"),
        Command::Bend {
            angle,
            radius,
            thickness,
            k,
            material,
            units,
        } => {
            let unit = Unit::from_name(&units)?;
            let m = Material::by_name(&material)?;
            let r = parse_length(&radius, unit)?;
            let t = parse_length(&thickness, unit)?;
            let k = k.unwrap_or_else(|| m.k_factor(r, t));
            let b = Bend::new(parse_angle(&angle)?, r, t, k)?;
            let f = |v: f64| format_length(v, unit, places(unit));
            writeln!(
                out,
                "bend {} deg, inside radius {}, thickness {}, K {}",
                svg::num(b.angle),
                f(r),
                f(t),
                svg::num(k)
            )
            .map_err(io)?;
            for (what, v) in [
                ("allowance", b.allowance()),
                ("outside setback", b.outside_setback()),
                ("inside setback", b.inside_setback()),
                ("deduction", b.deduction()),
            ] {
                writeln!(out, "{what:<16} {} {}", f(v), unit.name()).map_err(io)?;
            }
        }
        Command::Gauges { system, units } => {
            let unit = Unit::from_name(&units)?;
            let sys = GaugeSystem::from_name(&system)?;
            writeln!(out, "gauge  {}", unit.name()).map_err(io)?;
            for g in sys.gauges() {
                let t = sys.thickness(g)?;
                writeln!(out, "{g:>5}  {}", format_length(t, unit, 4)).map_err(io)?;
            }
        }
        Command::Profile {
            profile,
            radius,
            thickness,
            k,
            material,
            inside,
            units,
        } => {
            let unit = Unit::from_name(&units)?;
            let m = Material::by_name(&material)?;
            let r = parse_length(&radius, unit)?;
            let t = parse_length(&thickness, unit)?;
            let scaled: Vec<String> = profile
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|w| !w.is_empty())
                .enumerate()
                .map(|(i, w)| {
                    if i % 2 == 0 {
                        parse_length(w, unit).map(|v| v.to_string())
                    } else {
                        Ok(w.to_string())
                    }
                })
                .collect::<Result<_>>()?;
            let p = Profile::parse(&scaled.join(" "))?;
            let dims = if inside {
                Dimensions::Inside
            } else {
                Dimensions::Outside
            };
            let blank = p.blank(r, t, dims, |r| k.unwrap_or_else(|| m.k_factor(r, t)))?;
            let f = |v: f64| format_length(v, unit, places(unit));
            writeln!(out, "blank {} {} long", f(blank.length), unit.name()).map_err(io)?;
            for (i, b) in blank.bends.iter().enumerate() {
                writeln!(
                    out,
                    "bend {}  {} {}  at {}  from {} to {}",
                    i + 1,
                    if b.up { "UP" } else { "DN" },
                    svg::num(b.angle),
                    f(b.center),
                    f(b.start),
                    f(b.end)
                )
                .map_err(io)?;
            }
        }
        Command::List { spec, format } => {
            let job = read_job(&spec)?;
            let rows = report::rows(&job, &job.pieces()?);
            let text = match format.as_str() {
                "text" => report::text(&job, &rows),
                "csv" => report::csv(&rows),
                other => return Err(Error::parse("list format", other)),
            };
            out.write_all(text.as_bytes()).map_err(io)?;
        }
        Command::Nest {
            spec,
            sheet,
            gap,
            margin,
            out: dir,
            format,
        } => {
            let job = read_job(&spec)?;
            let mut stock = match (&sheet, job.sheet) {
                (Some(text), _) => {
                    let (w, h) = crate::spec::parse_sheet(text, job.unit)?;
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
            if let Some(g) = gap {
                stock.gap = parse_length(&g, job.unit)?;
            }
            if let Some(m) = margin {
                stock.margin = parse_length(&m, job.unit)?;
            }
            let pieces = job.pieces()?;
            let n = nest::nest(&pieces, stock)?;
            let f = |v: f64| format_length(v, job.unit, 1);
            writeln!(
                out,
                "{} {} of {} x {} {}, {:.1}% used",
                n.sheets.len(),
                if n.sheets.len() == 1 {
                    "sheet"
                } else {
                    "sheets"
                },
                f(stock.width),
                f(stock.height),
                job.unit.name(),
                100.0 * n.utilisation()
            )
            .map_err(io)?;
            let area = stock.width * stock.height;
            for (i, sheet) in n.sheets.iter().enumerate() {
                writeln!(
                    out,
                    "sheet {}: {} blanks, {:.1}% used",
                    i + 1,
                    sheet.placements.len(),
                    100.0 * sheet.used() / area
                )
                .map_err(io)?;
                for p in &sheet.placements {
                    let at = p.pattern.bounds().min;
                    writeln!(
                        out,
                        "  {} at {}, {}{}",
                        p.pattern.name,
                        f(at.x),
                        f(at.y),
                        if p.turned { " turned" } else { "" }
                    )
                    .map_err(io)?;
                }
            }
            if let Some(dir) = dir {
                std::fs::create_dir_all(&dir).map_err(io)?;
                let outline = nest::sheet_outline(stock);
                for (i, sheet) in n.sheets.iter().enumerate() {
                    let mut all: Vec<&crate::pattern::Pattern> = vec![&outline];
                    all.extend(sheet.placements.iter().map(|p| &p.pattern));
                    let text = match format.as_str() {
                        "svg" => svg::page(&all, nest::sheet_bounds(stock)),
                        "dxf" => crate::dxf::page(&all),
                        other => return Err(Error::parse("drawing format", other)),
                    };
                    let path = dir.join(format!("sheet-{}.{}", i + 1, format));
                    std::fs::write(&path, text).map_err(io)?;
                    writeln!(out, "wrote {}", path.display()).map_err(io)?;
                }
            }
        }
        Command::Draw {
            spec,
            out: dir,
            piece,
            format,
        } => {
            let draw: fn(&crate::pattern::Pattern) -> String = match format.as_str() {
                "svg" => svg::pattern,
                "dxf" => crate::dxf::pattern,
                other => return Err(Error::parse("drawing format", other)),
            };
            let job = read_job(&spec)?;
            let pieces = job.pieces()?;
            match (dir, piece) {
                (_, Some(name)) => {
                    let p = pieces
                        .iter()
                        .find(|p| p.pattern.name == name)
                        .ok_or_else(|| {
                            Error::invalid("draw", format!("no piece named {name:?}"))
                        })?;
                    out.write_all(draw(&p.pattern).as_bytes()).map_err(io)?;
                }
                (Some(dir), None) => {
                    std::fs::create_dir_all(&dir).map_err(io)?;
                    for p in &pieces {
                        let path = dir.join(format!("{}.{}", slug(&p.pattern.name), format));
                        std::fs::write(&path, draw(&p.pattern)).map_err(io)?;
                        writeln!(out, "wrote {} ({} off)", path.display(), p.quantity)
                            .map_err(io)?;
                    }
                }
                (None, None) => {
                    return Err(Error::invalid(
                        "draw",
                        "give --out FOLDER for every piece, or --piece NAME for one",
                    ))
                }
            }
        }
    }
    Ok(())
}
