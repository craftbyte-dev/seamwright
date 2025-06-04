//! Layout tables: the figures a sheet metal worker sets out a part from by
//! hand, with a rule, a trammel and a set of dividers.

use crate::branch::Branch;
use crate::cone::Cone;
use crate::elbow::Elbow;
use crate::error::{Error, Result};
use crate::hopper::Hopper;
use crate::oblique::Oblique;
use crate::spec::{Job, Kind, Part};
use crate::transition::RectToRound;
use crate::units::shop_length;
use std::fmt::Write;

struct Table<'a> {
    job: &'a Job,
    s: String,
}

impl Table<'_> {
    fn len(&self, mm: f64) -> String {
        shop_length(mm, self.job.unit, 1, self.job.fractions)
    }

    fn row(&mut self, what: &str, mm: f64) {
        let v = self.len(mm);
        let _ = writeln!(self.s, "{what:<20} {v:>10} {}", self.job.unit.name());
    }

    fn angle(&mut self, what: &str, deg: f64) {
        let _ = writeln!(self.s, "{what:<20} {deg:>10.2} deg");
    }
}

/// The layout table of one part of a job.
pub fn table(job: &Job, part: &Part) -> Result<String> {
    let mut t = Table {
        job,
        s: String::new(),
    };
    let mean = |v: f64| job.faces.to_mean(v, job.thickness);
    let _ = writeln!(t.s, "{}", part.name);
    match &part.kind {
        Kind::Cone {
            base, top, height, ..
        } => {
            let top = if *top > 0.0 { mean(*top) } else { 0.0 };
            let c = Cone::new(mean(*base), top, *height)?;
            t.row("outer radius", c.outer_radius());
            t.row("inner radius", c.inner_radius());
            t.row("slant", c.slant());
            t.angle("sector", c.sector_angle());
            t.row("chord", c.outer_chord());
            t.angle("side to base", c.side_angle());
        }
        Kind::Oblique {
            base,
            top,
            height,
            offset,
        } => {
            let top = if *top > 0.0 { mean(*top) } else { 0.0 };
            let mut o = Oblique::new(mean(*base), top, *height, *offset)?;
            o.divisions = 12;
            let _ = writeln!(t.s, "station  angle  true length");
            for st in o.stations() {
                let v = t.len(st.length);
                let _ = writeln!(t.s, "{:>7}  {:>5.1}  {v:>11}", st.number, st.angle);
            }
        }
        Kind::Transition {
            width,
            length,
            diameter,
            height,
            offset,
            ..
        } => {
            let mut r = RectToRound::new(mean(*width), mean(*length), mean(*diameter), *height)?;
            r.offset = *offset;
            r.quarter = 3;
            let _ = writeln!(t.s, "corner  point  true length");
            for e in r.elements() {
                let v = t.len(e.length);
                let _ = writeln!(t.s, "{:>6}  {:>5}  {v:>11}", e.corner, e.point);
            }
            let v = t.len(r.seam_length());
            let _ = writeln!(t.s, "seam           {v:>11}");
        }
        Kind::Hopper {
            width,
            length,
            outlet,
            height,
            offset,
            ..
        } => {
            let mut h = Hopper::new(
                (mean(*width), mean(*length)),
                (mean(outlet.0), mean(outlet.1)),
                *height,
            )?;
            h.offset = *offset;
            let _ = writeln!(t.s, "corner  true length  fold");
            for c in h.corners() {
                let v = t.len(c.length);
                let _ = writeln!(t.s, "{:>6}  {v:>11}  {:>5.1}", c.number, c.bend);
            }
        }
        Kind::Elbow {
            diameter,
            radius,
            angle,
            pieces,
            tangent,
            ..
        } => {
            let mut e = Elbow::new(mean(*diameter), *radius, *angle, *pieces)?;
            e.tangent = *tangent;
            t.angle("joint", e.joint_angle());
            t.angle("cut", e.cut_angle());
            for g in e.gores(&part.name)? {
                let what = format!("{} x{}", g.pattern.name, g.quantity);
                let _ = writeln!(t.s, "{what}");
                t.row("  heel", g.heel);
                t.row("  throat", g.throat);
            }
        }
        Kind::Branch {
            main,
            diameter,
            angle,
            eccentric,
            length,
            ..
        } => {
            let mut b = Branch::new(mean(*main), mean(*diameter), *angle, *length)?;
            b.offset = *eccentric;
            b.divisions = 12;
            b.validate()?;
            let _ = writeln!(t.s, "station  from the end");
            let p = b.branch_pattern("table");
            let top = p.bounds().max.y;
            let (_, foot) = p.edge_points("foot").expect("a branch has a foot");
            for (i, q) in foot.iter().enumerate() {
                let v = t.len(top - q.y);
                let _ = writeln!(t.s, "{i:>7}  {v:>12}");
            }
        }
        _ => {
            return Err(Error::invalid(
                "table",
                format!(
                    "{} is laid out by its drawing; tables are for cones, obliques, transitions, hoppers, elbows and branches",
                    part.name
                ),
            ))
        }
    }
    Ok(t.s)
}
