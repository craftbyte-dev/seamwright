//! Turning a job into patterns: every part brought to the mean line of the
//! sheet and laid out flat.

use crate::bend::Springback;
use crate::branch::Branch;
use crate::cone::Cone;
use crate::cylinder::{Cut, Cylinder};
use crate::elbow::Elbow;
use crate::error::{Error, PartContext, Result};
use crate::flashing::Flashing;
use crate::geom::p2;
use crate::hopper::Hopper;
use crate::oblique::Oblique;
use crate::pattern::{LineKind, Pattern};
use crate::profile::{Dimensions, Profile};
use crate::rect::RectElbow;
use crate::seam;
use crate::spec::{Hand, Job, Kind, Part};
use crate::transition::{RectToRound, Seam};

/// The other hand of a piece: its pattern mirrored, labels kept readable.
fn mirrored(mut p: Piece) -> Piece {
    p.pattern.mirror();
    p
}

/// A pattern to cut, and how many of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// The part the piece belongs to.
    pub part: String,
    pub pattern: Pattern,
    pub quantity: usize,
    /// A marking template, such as the hole for a branch, laid on the work
    /// rather than cut from stock.
    pub template: bool,
}

impl Job {
    /// The K factor the job bends to at an inside radius.
    pub fn k_at(&self, radius: f64) -> f64 {
        self.k
            .unwrap_or_else(|| self.material.k_factor(radius, self.thickness))
    }

    /// The angle to bend to so a bend at inside radius `radius` springs back
    /// to `angle`, when the material's springback is worth a tenth of a degree.
    pub fn bend_to(&self, angle: f64, radius: f64) -> Option<f64> {
        let m = self.material;
        let s = Springback::new(radius, self.thickness, m.yield_strength, m.modulus).ok()?;
        let to = s.bend_to(angle);
        (to - angle >= 0.05).then_some(to)
    }

    /// The inside radius of a brake bend when a part names none: the
    /// smallest the material takes without cracking.
    pub fn default_radius(&self) -> f64 {
        self.material.min_radius * self.thickness
    }

    fn mean(&self, size: f64) -> f64 {
        self.faces.to_mean(size, self.thickness)
    }

    /// Lay out one part.
    pub fn part_pieces(&self, part: &Part) -> Result<Vec<Piece>> {
        let name = part.name.as_str();
        let piece = |pattern: Pattern, each: usize| Piece {
            part: part.name.clone(),
            pattern,
            quantity: each * part.quantity,
            template: false,
        };
        let pieces = match &part.kind {
            Kind::Cylinder {
                diameter,
                height,
                tilt,
                pieces,
            } => {
                let mut c = Cylinder::new(
                    self.mean(*diameter),
                    Cut::square(0.0),
                    Cut {
                        height: *height,
                        tilt: *tilt,
                    },
                )?;
                c.pieces = *pieces;
                c.patterns(name).into_iter().map(|p| piece(p, 1)).collect()
            }
            Kind::Cone {
                base,
                top,
                height,
                pieces,
                tilt,
            } => {
                let top = if *top > 0.0 { self.mean(*top) } else { 0.0 };
                let mut c = Cone::new(self.mean(*base), top, *height)?;
                c.pieces = *pieces;
                c.top_tilt = *tilt;
                if *tilt != 0.0 {
                    if *pieces > 1 {
                        return Err(Error::invalid(
                            "cone",
                            "a cone with a tilted top is laid out in one piece",
                        ));
                    }
                    vec![piece(c.tilted_pattern(name)?, 1)]
                } else {
                    c.patterns(name).into_iter().map(|p| piece(p, 1)).collect()
                }
            }
            Kind::Oblique {
                base,
                top,
                height,
                offset,
            } => {
                let top = if *top > 0.0 { self.mean(*top) } else { 0.0 };
                let o = Oblique::new(self.mean(*base), top, *height, *offset)?;
                vec![piece(o.pattern(name)?, 1)]
            }
            Kind::Transition {
                width,
                length,
                diameter,
                height,
                offset,
                corner_seam,
                halves,
            } => {
                let mut t = RectToRound::new(
                    self.mean(*width),
                    self.mean(*length),
                    self.mean(*diameter),
                    *height,
                )?;
                t.offset = *offset;
                t.halves = *halves;
                if *corner_seam {
                    t.seam = Seam::Corner;
                }
                t.patterns(name)?.into_iter().map(|p| piece(p, 1)).collect()
            }
            Kind::Elbow {
                diameter,
                radius,
                angle,
                pieces,
                tangent,
                strip,
            } => {
                let mut e = Elbow::new(self.mean(*diameter), *radius, *angle, *pieces)?;
                e.tangent = *tangent;
                if *strip {
                    vec![piece(e.strip(name)?, 1)]
                } else {
                    e.gores(name)?
                        .into_iter()
                        .map(|g| piece(g.pattern, g.quantity))
                        .collect()
                }
            }
            Kind::Flashing {
                diameter,
                pitch,
                collar,
                plate,
            } => {
                let f = Flashing::new(self.mean(*diameter), *pitch, *collar, *plate)?;
                let mut c = f.collar_pattern(&format!("{name} collar"))?;
                if let Some(j) = part.joint {
                    seam::join(&mut c, j, "seam start", "seam end")?;
                }
                for (edge, finish) in &part.edges {
                    seam::extend_edge(&mut c, edge, finish.allowances().0)?;
                }
                vec![
                    piece(c, 1),
                    piece(f.plate_pattern(&format!("{name} plate")), 1),
                ]
            }
            Kind::Hopper {
                width,
                length,
                outlet,
                height,
                offset,
                separate,
            } => {
                let mut h = Hopper::new(
                    (self.mean(*width), self.mean(*length)),
                    (self.mean(outlet.0), self.mean(outlet.1)),
                    *height,
                )?;
                h.offset = *offset;
                if *separate {
                    h.sides(name)?.into_iter().map(|p| piece(p, 1)).collect()
                } else {
                    vec![piece(h.pattern(name)?, 1)]
                }
            }
            Kind::RectElbow {
                width,
                depth,
                radius,
                angle,
                tangent,
            } => {
                let mut e = RectElbow::new(self.mean(*width), self.mean(*depth), *radius, *angle)?;
                e.tangent = *tangent;
                let mut out = Vec::new();
                for (mut pattern, each) in e.pieces(name) {
                    // A Pittsburgh corner: the pocket on the cheeks, the flange on the wrappers.
                    if let Some(j) = part.joint {
                        let (pocket, flange) = j.allowances();
                        let (edges, d) = if pattern.edge("heel").is_some() {
                            (["heel", "throat"], pocket)
                        } else {
                            (["side a", "side b"], flange)
                        };
                        for edge in edges {
                            seam::extend_edge(&mut pattern, edge, d)?;
                        }
                    }
                    out.push(piece(pattern, each));
                }
                out
            }
            Kind::Branch {
                main,
                diameter,
                angle,
                eccentric,
                length,
                run,
            } => {
                let mut b = Branch::new(self.mean(*main), self.mean(*diameter), *angle, *length)?;
                b.offset = *eccentric;
                b.validate()?;
                let mut branch = b.branch_pattern(name);
                for (edge, finish) in &part.edges {
                    seam::extend_edge(&mut branch, edge, finish.allowances().0)?;
                }
                let mut other = match run {
                    Some(run) => piece(b.main_pattern(&format!("{name} main"), *run)?, 1),
                    None => {
                        let mut hole = piece(b.hole(&format!("{name} hole")), 1);
                        hole.template = true;
                        hole
                    }
                };
                if let Some(j) = part.joint {
                    seam::join(&mut branch, j, "seam start", "seam end")?;
                    if !other.template {
                        seam::join(&mut other.pattern, j, "seam start", "seam end")?;
                    }
                }
                vec![piece(branch, 1), other]
            }
            Kind::Profile {
                profile,
                length,
                radius,
                inside,
            } => {
                let prof = Profile::parse(profile)?;
                let r = radius.unwrap_or_else(|| self.default_radius());
                let dims = if *inside {
                    Dimensions::Inside
                } else {
                    Dimensions::Outside
                };
                let blank = prof.blank(r, self.thickness, dims, |r| self.k_at(r))?;
                let mut p = Pattern::rectangle(name, blank.length, *length);
                for b in &blank.bends {
                    p.line(
                        LineKind::Bend,
                        vec![p2(b.center, 0.0), p2(b.center, *length)],
                    );
                    let way = if b.up { "UP" } else { "DN" };
                    let to = self
                        .bend_to(b.angle, r)
                        .map(|a| format!(" to {:.1}", a))
                        .unwrap_or_default();
                    p.label(
                        p2(b.center, *length / 2.0),
                        format!("{way} {}{to}", crate::svg::num(b.angle)),
                    );
                }
                vec![piece(p, 1)]
            }
        };
        let mut pieces = pieces;
        let handled = matches!(part.kind, Kind::Flashing { .. } | Kind::Branch { .. });
        let own_joint = matches!(part.kind, Kind::RectElbow { .. });
        for piece in pieces.iter_mut().filter(|p| !p.template && !handled) {
            if let (Some(j), false) = (part.joint, own_joint) {
                seam::join(&mut piece.pattern, j, "seam start", "seam end")?;
            }
            for (edge, finish) in &part.edges {
                seam::extend_edge(&mut piece.pattern, edge, finish.allowances().0)?;
            }
        }
        Ok(match part.hand {
            Hand::Right => pieces,
            Hand::Left => pieces.into_iter().map(mirrored).collect(),
            Hand::Both => pieces
                .into_iter()
                .flat_map(|p| {
                    let mut right = p.clone();
                    right.pattern.name = format!("{} right", p.pattern.name);
                    let mut left = mirrored(p);
                    left.pattern.name =
                        format!("{} left", right.pattern.name.trim_end_matches(" right"));
                    [right, left]
                })
                .collect(),
        })
    }

    /// Lay out every part of the job.
    pub fn pieces(&self) -> Result<Vec<Piece>> {
        let mut out = Vec::new();
        for part in &self.parts {
            out.extend(self.part_pieces(part).part(&part.name)?);
        }
        Ok(out)
    }
}
