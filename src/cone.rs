//! Right cones and frustums, developed by radial lines.
//!
//! Every line from the apex down the surface of a right cone has the same true
//! length, the slant height, so the cone unrolls into a sector of a circle of
//! that radius. A frustum, a cone with its top cut off square, unrolls into
//! the ring between two such arcs.

use crate::error::{at_least_zero, positive, Error, Result};
use crate::geom::{p2, P2};
use crate::pattern::{LineKind, Pattern};
use crate::sample;

#[derive(Debug, Clone, PartialEq)]
pub struct Cone {
    /// Mean diameter at the base.
    pub base: f64,
    /// Mean diameter at the top, zero for a cone to a point.
    pub top: f64,
    /// Upright height between base and top.
    pub height: f64,
    /// Into how many equal pieces the pattern is split, for cones too big for one sheet.
    pub pieces: usize,
    /// Points along each arc of a piece; 0 works it out from the chord tolerance.
    pub divisions: usize,
    /// The top cut tilted this many degrees from square, rising toward +x;
    /// `top` is then the diameter where the cut crosses the axis.
    pub top_tilt: f64,
}

impl Cone {
    pub fn new(base: f64, top: f64, height: f64) -> Result<Cone> {
        positive("cone", "base diameter", base)?;
        at_least_zero("cone", "top diameter", top)?;
        positive("cone", "height", height)?;
        if (base - top).abs() < 1e-9 {
            return Err(Error::invalid(
                "cone",
                "top and base are the same size: that is a cylinder",
            ));
        }
        Ok(Cone {
            base,
            top,
            height,
            pieces: 1,
            divisions: 0,
            top_tilt: 0.0,
        })
    }

    fn big(&self) -> f64 {
        self.base.max(self.top) / 2.0
    }

    fn small(&self) -> f64 {
        self.base.min(self.top) / 2.0
    }

    /// The height of the whole cone, up to its apex.
    pub fn apex_height(&self) -> f64 {
        self.height * self.big() / (self.big() - self.small())
    }

    /// Slant height from the apex to the large end: the outer radius of the pattern.
    pub fn outer_radius(&self) -> f64 {
        self.big().hypot(self.apex_height())
    }

    /// Slant height from the apex to the small end: the inner radius of the pattern.
    pub fn inner_radius(&self) -> f64 {
        self.outer_radius() * self.small() / self.big()
    }

    /// The true length of a line down the surface between the two ends.
    pub fn slant(&self) -> f64 {
        self.outer_radius() - self.inner_radius()
    }

    /// The angle of the whole developed sector, in degrees.
    pub fn sector_angle(&self) -> f64 {
        360.0 * self.big() / self.outer_radius()
    }

    /// The angle the side makes with the base, in degrees.
    pub fn side_angle(&self) -> f64 {
        self.apex_height().atan2(self.big()).to_degrees()
    }

    /// The area of the curved surface, as a frustum: pi (R + r) times the slant.
    pub fn surface_area(&self) -> f64 {
        std::f64::consts::PI * (self.big() + self.small()) * self.slant()
    }

    /// The straight distance across the ends of the outer arc, for checking
    /// the layout with a tape.
    pub fn outer_chord(&self) -> f64 {
        let half = (self.sector_angle() / self.pieces as f64 / 2.0).to_radians();
        2.0 * self.outer_radius() * half.sin()
    }

    /// How far from the apex, along the line down the surface at `phi`
    /// radians round from +x, the tilted top cut falls.
    pub fn top_reach(&self, phi: f64) -> f64 {
        let (r, ha) = (self.big(), self.apex_height());
        let k = self.top_tilt.to_radians().tan() * r * phi.cos();
        let s = (self.height + k) / (ha + k);
        (1.0 - s) * self.outer_radius()
    }

    /// Check a tilted top: it needs a frustum wider at the base, and must cut
    /// every line down the surface between the base and the apex.
    pub fn check_tilt(&self) -> Result<()> {
        if self.top_tilt == 0.0 {
            return Ok(());
        }
        if !(self.top > 0.0 && self.top < self.base) {
            return Err(Error::invalid(
                "cone",
                "a tilted top needs a top narrower than the base",
            ));
        }
        if self.top_tilt.is_nan() || self.top_tilt.abs() >= 90.0 {
            return Err(Error::invalid(
                "cone",
                "a top tilted that far never meets the axis",
            ));
        }
        for phi in [0.0, std::f64::consts::PI] {
            let reach = self.top_reach(phi);
            if !(reach > 0.0 && reach < self.outer_radius()) {
                return Err(Error::invalid(
                    "cone",
                    format!(
                        "a top tilted {} degrees runs out of the cone",
                        self.top_tilt
                    ),
                ));
            }
        }
        Ok(())
    }

    /// A frustum with its top cut on a slant, in one piece, seamed on the
    /// short side.
    pub fn tilted_pattern(&self, name: &str) -> Result<Pattern> {
        self.check_tilt()?;
        let ro = self.outer_radius();
        let span = self.sector_angle();
        let n = if self.divisions > 0 {
            self.divisions.max(4)
        } else {
            sample::divisions(ro, span, sample::TOLERANCE, 48)
        };
        let at = |i: usize| {
            let psi = (90.0 - span / 2.0 + span * i as f64 / n as f64).to_radians();
            let phi = std::f64::consts::PI + std::f64::consts::TAU * i as f64 / n as f64;
            (p2(psi.cos(), psi.sin()), self.top_reach(phi))
        };
        let outer: Vec<P2> = (0..=n).map(|i| at(i).0 * ro).collect();
        let inner: Vec<P2> = (0..=n).map(|i| at(i).0 * at(i).1).collect();
        let ends = ((outer[0], outer[n]), (inner[0], inner[n]));
        let mut outline = outer;
        outline.extend(inner.iter().rev());
        let mut p = Pattern::new(name, outline);
        p.name_strip(ends.0, ends.1, ["base", "seam end", "top", "seam start"]);
        let mid = at(n / 2);
        p.label(mid.0 * ((ro + mid.1) / 2.0), name);
        p.to_origin();
        Ok(p)
    }

    /// The patterns, one per piece, each a sector with its apex at the origin
    /// before being moved to its own corner.
    pub fn patterns(&self, name: &str) -> Vec<Pattern> {
        let pieces = self.pieces.max(1);
        let span = self.sector_angle() / pieces as f64;
        let n = if self.divisions > 0 {
            self.divisions.max(2)
        } else {
            sample::divisions(self.outer_radius(), span, sample::TOLERANCE, 48)
        };
        let (ro, ri) = (self.outer_radius(), self.inner_radius());
        let arc = |r: f64| -> Vec<P2> {
            (0..=n)
                .map(|i| {
                    let a = (90.0 - span / 2.0 + span * i as f64 / n as f64).to_radians();
                    p2(r * a.cos(), r * a.sin())
                })
                .collect()
        };
        (0..pieces)
            .map(|k| {
                let mut outline = arc(ro);
                let outer = (outline[0], outline[n]);
                let inner_ends = if ri > 0.0 {
                    let mut inner = arc(ri);
                    let ends = (inner[0], inner[n]);
                    inner.reverse();
                    outline.extend(inner);
                    ends
                } else {
                    outline.push(p2(0.0, 0.0));
                    (p2(0.0, 0.0), p2(0.0, 0.0))
                };
                let piece = if pieces > 1 {
                    format!("{name} {} of {pieces}", k + 1)
                } else {
                    name.to_string()
                };
                let mut p = Pattern::new(piece, outline);
                p.name_strip(outer, inner_ends, ["base", "seam end", "top", "seam start"]);
                for j in 1..4 {
                    let a = (90.0 - span / 2.0 + span * j as f64 / 4.0).to_radians();
                    let dir = p2(a.cos(), a.sin());
                    p.line(LineKind::Mark, vec![dir * ri, dir * ro]);
                }
                p.label(p2(0.0, (ro + ri) / 2.0), p.name.clone());
                p.to_origin();
                p
            })
            .collect()
    }
}
