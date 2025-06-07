//! Rolled cylinders, square cut or cut on a slant.
//!
//! A cylinder rolls from a blank as wide as the circumference of its mean
//! diameter, the middle of the sheet. A slant cut, as on each piece of a
//! mitred elbow, develops into a wave: the plane z = h + x tan(tilt) meets the
//! surface at x = r cos(phi), and phi unrolls to r phi along the blank.

use crate::error::{positive, Error, Result};
use crate::geom::{p2, P2};
use crate::pattern::{LineKind, Pattern};
use crate::sample;
use std::f64::consts::TAU;

/// Which face of the sheet a diameter was measured to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Diameter {
    Inside(f64),
    Outside(f64),
    Mean(f64),
}

impl Diameter {
    /// The diameter of the middle of the sheet, which keeps its length when rolled.
    pub fn mean(self, thickness: f64) -> f64 {
        match self {
            Diameter::Inside(d) => d + thickness,
            Diameter::Outside(d) => d - thickness,
            Diameter::Mean(d) => d,
        }
    }
}

/// A plane across the cylinder: its height on the axis, and how far it tilts
/// from square, rising toward the reference side at phi = 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    pub height: f64,
    pub tilt: f64,
}

impl Cut {
    pub fn square(height: f64) -> Cut {
        Cut { height, tilt: 0.0 }
    }

    /// The height of the cut on the surface at angle `phi` radians round from
    /// the reference side.
    pub fn at(&self, radius: f64, phi: f64) -> f64 {
        self.height + radius * phi.cos() * self.tilt.to_radians().tan()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cylinder {
    /// Mean diameter.
    pub diameter: f64,
    pub bottom: Cut,
    pub top: Cut,
    /// Where the seam falls, in degrees round from the reference side.
    pub seam: f64,
    /// Points along each cut edge; 0 works it out from the chord tolerance.
    pub divisions: usize,
    /// Panels round the circumference, for a pipe too big for one sheet.
    pub pieces: usize,
}

impl Cylinder {
    pub fn new(diameter: f64, bottom: Cut, top: Cut) -> Result<Cylinder> {
        let c = Cylinder {
            diameter,
            bottom,
            top,
            seam: 180.0,
            divisions: 0,
            pieces: 1,
        };
        c.validate()?;
        Ok(c)
    }

    fn validate(&self) -> Result<()> {
        positive("cylinder", "diameter", self.diameter)?;
        for cut in [self.bottom, self.top] {
            if cut.tilt.is_nan() || cut.tilt.abs() >= 90.0 {
                return Err(Error::invalid(
                    "cylinder",
                    format!("a cut tilted {} degrees never crosses the axis", cut.tilt),
                ));
            }
        }
        let shortest = self.shortest();
        if shortest <= 0.0 {
            return Err(Error::invalid(
                "cylinder",
                format!("the cuts cross: the shortest side is {shortest:.2} long"),
            ));
        }
        Ok(())
    }

    pub fn radius(&self) -> f64 {
        self.diameter / 2.0
    }

    pub fn circumference(&self) -> f64 {
        std::f64::consts::PI * self.diameter
    }

    fn length_at(&self, phi: f64) -> f64 {
        self.top.at(self.radius(), phi) - self.bottom.at(self.radius(), phi)
    }

    /// The shortest line along the surface between the cuts.
    pub fn shortest(&self) -> f64 {
        self.length_at(0.0)
            .min(self.length_at(std::f64::consts::PI))
    }

    /// The longest line along the surface between the cuts.
    pub fn longest(&self) -> f64 {
        self.length_at(0.0)
            .max(self.length_at(std::f64::consts::PI))
    }

    /// The blank, seam at both ends, bottom cut along the lower edge.
    /// The blank, seam at both ends, bottom cut along the lower edge.
    pub fn pattern(&self, name: &str) -> Pattern {
        self.panel(name, 0, 1)
    }

    /// The blank cut into `pieces` equal panels round the circumference, for
    /// a pipe too big for one sheet; each panel seams to the next.
    pub fn patterns(&self, name: &str) -> Vec<Pattern> {
        let pieces = self.pieces.max(1);
        if pieces == 1 {
            return vec![self.pattern(name)];
        }
        (0..pieces)
            .map(|k| self.panel(&format!("{name} {} of {pieces}", k + 1), k, pieces))
            .collect()
    }

    /// Panel `k` of `pieces` round the circumference.
    fn panel(&self, name: &str, k: usize, pieces: usize) -> Pattern {
        let r = self.radius();
        let n = sample::or_auto(self.divisions, r).div_ceil(pieces).max(4);
        let start = self.seam.to_radians() + TAU * k as f64 / pieces as f64;
        let span = TAU / pieces as f64;
        let along = |i: usize| (i as f64) / (n as f64) * span;
        let lower: Vec<P2> = (0..=n)
            .map(|i| p2(r * along(i), self.bottom.at(r, start + along(i))))
            .collect();
        let upper: Vec<P2> = (0..=n)
            .rev()
            .map(|i| p2(r * along(i), self.top.at(r, start + along(i))))
            .collect();
        let ends = ((lower[0], lower[n]), (upper[n], upper[0]));
        let mut outline = lower;
        outline.extend(upper);
        let mut p = Pattern::new(name, outline);
        p.name_strip(ends.0, ends.1, ["bottom", "seam end", "top", "seam start"]);
        if pieces == 1 {
            for quarter in 1..4 {
                let i = n * quarter / 4;
                let u = r * along(i);
                p.line(
                    LineKind::Mark,
                    vec![
                        p2(u, self.bottom.at(r, start + along(i))),
                        p2(u, self.top.at(r, start + along(i))),
                    ],
                );
            }
        }
        p.to_origin();
        p
    }
}
