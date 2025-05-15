//! Commands for one bend, one profile or a gauge table, with no job file.

use super::{io, places};
use crate::bend::{Bend, Springback};
use crate::error::Result;
use crate::gauge::GaugeSystem;
use crate::material::Material;
use crate::profile::{Dimensions, Profile};
use crate::svg::num;
use crate::units::{
    check_denominator, format_length, parse_angle, parse_length, shop_length, Unit,
};
use clap::Args;
use std::io::Write;

/// The sheet a bend or profile is made in.
#[derive(Args, Debug)]
pub struct Sheet {
    #[arg(long)]
    thickness: String,
    /// K factor; when left out, the material's rule of thumb
    #[arg(long)]
    k: Option<f64>,
    #[arg(long, default_value = "mild-steel")]
    material: String,
    #[arg(long, default_value = "mm")]
    units: String,
    /// In inches, print lengths to this fraction: 2, 4, 8, 16 or 32
    #[arg(long)]
    fractions: Option<u32>,
}

#[derive(Args, Debug)]
pub struct BendArgs {
    /// Bend angle, how far the sheet turns: 90 for a right angle
    #[arg(long)]
    angle: String,
    /// Inside radius
    #[arg(long)]
    radius: String,
    #[command(flatten)]
    sheet: Sheet,
}

#[derive(Args, Debug)]
pub struct GaugesArgs {
    /// msg, galvanized, us-standard or brown-sharpe
    system: String,
    #[arg(long, default_value = "mm")]
    units: String,
}

#[derive(Args, Debug)]
pub struct ProfileArgs {
    profile: String,
    #[arg(long)]
    radius: String,
    /// The legs are measured to the inside faces, not the outside
    #[arg(long)]
    inside: bool,
    #[command(flatten)]
    sheet: Sheet,
}

struct Read {
    unit: Unit,
    fractions: Option<u32>,
    material: &'static Material,
    thickness: f64,
    k: Option<f64>,
}

impl Sheet {
    fn read(&self) -> Result<Read> {
        let unit = Unit::from_name(&self.units)?;
        let fractions = self.fractions.map(check_denominator).transpose()?;
        if fractions.is_some() && unit != Unit::Inch {
            return Err(crate::error::Error::invalid(
                "fractions",
                "fractions are for lengths in inches",
            ));
        }
        Ok(Read {
            unit,
            fractions,
            material: Material::by_name(&self.material)?,
            thickness: parse_length(&self.thickness, unit)?,
            k: self.k,
        })
    }
}

impl Read {
    fn k_at(&self, r: f64) -> f64 {
        self.k
            .unwrap_or_else(|| self.material.k_factor(r, self.thickness))
    }

    fn len(&self, v: f64) -> String {
        shop_length(v, self.unit, places(self.unit), self.fractions)
    }
}

pub fn bend(a: BendArgs, out: &mut dyn Write) -> Result<()> {
    let s = a.sheet.read()?;
    let r = parse_length(&a.radius, s.unit)?;
    let k = s.k_at(r);
    let b = Bend::new(parse_angle(&a.angle)?, r, s.thickness, k)?;
    writeln!(
        out,
        "bend {} deg, inside radius {}, thickness {}, K {}",
        num(b.angle),
        s.len(r),
        s.len(s.thickness),
        num(k)
    )
    .map_err(io)?;
    for (what, v) in [
        ("allowance", b.allowance()),
        ("outside setback", b.outside_setback()),
        ("inside setback", b.inside_setback()),
        ("deduction", b.deduction()),
    ] {
        writeln!(out, "{what:<16} {} {}", s.len(v), s.unit.name()).map_err(io)?;
    }
    let m = s.material;
    match Springback::new(r, s.thickness, m.yield_strength, m.modulus) {
        Ok(sb) => writeln!(
            out,
            "{:<16} bend to {} deg at radius {} {}",
            "springback",
            num((sb.bend_to(b.angle) * 100.0).round() / 100.0),
            s.len(sb.formed_radius),
            s.unit.name()
        ),
        Err(e) => writeln!(out, "{:<16} {}", "springback", e.root()),
    }
    .map_err(io)
}

pub fn gauges(a: GaugesArgs, out: &mut dyn Write) -> Result<()> {
    let unit = Unit::from_name(&a.units)?;
    let sys = GaugeSystem::from_name(&a.system)?;
    writeln!(out, "gauge  {}", unit.name()).map_err(io)?;
    for g in sys.gauges() {
        let t = sys.thickness(g)?;
        writeln!(out, "{g:>5}  {}", format_length(t, unit, 4)).map_err(io)?;
    }
    Ok(())
}

/// The legs of a profile written in the sheet's units, brought to millimetres;
/// the angles between are left as they are.
fn legs_in_mm(profile: &str, unit: Unit) -> Result<String> {
    let words: Vec<String> = profile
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
    Ok(words.join(" "))
}

pub fn profile(a: ProfileArgs, out: &mut dyn Write) -> Result<()> {
    let s = a.sheet.read()?;
    let r = parse_length(&a.radius, s.unit)?;
    let p = Profile::parse(&legs_in_mm(&a.profile, s.unit)?)?;
    let dims = if a.inside {
        Dimensions::Inside
    } else {
        Dimensions::Outside
    };
    let blank = p.blank(r, s.thickness, dims, |r| s.k_at(r))?;
    writeln!(out, "blank {} {} long", s.len(blank.length), s.unit.name()).map_err(io)?;
    for (i, b) in blank.bends.iter().enumerate() {
        writeln!(
            out,
            "bend {}  {} {}  at {}  from {} to {}",
            i + 1,
            if b.up { "UP" } else { "DN" },
            num(b.angle),
            s.len(b.center),
            s.len(b.start),
            s.len(b.end)
        )
        .map_err(io)?;
    }
    Ok(())
}
