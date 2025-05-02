//! Oblique cones and frustums: a round top set off to one side of a round base.
//!
//! The two circles are parallel, so the surface is still a cone, but with its
//! apex leaning over; the lines down its surface all have different lengths
//! and no single radius will swing the pattern. Points at the same angle round
//! both circles lie on one line through the apex, so the strip between two
//! such lines is flat and triangulation lays it out exactly.

use crate::error::{Error, Result};
use crate::geom::{p2, p3, P2, P3};
use crate::pattern::{LineKind, Pattern};
use crate::sample;
use crate::unfold::{shortest_diagonals, unfold, Flat, Step};
use std::f64::consts::TAU;

#[derive(Debug, Clone, PartialEq)]
pub struct Oblique {
    /// Mean diameter of the base, centred on the origin.
    pub base: f64,
    /// Mean diameter of the top, zero for an oblique cone to a point.
    pub top: f64,
    pub height: f64,
    /// How far the centre of the top stands off the centre of the base.
    pub offset: P2,
    /// Where the seam runs, in degrees round the base; `None` puts it on the
    /// shortest line, the usual place.
    pub seam: Option<f64>,
    /// Points round the part; 0 works it out from the chord tolerance.
    pub divisions: usize,
}

/// One station round the part: a line down the surface and its true length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
    pub number: usize,
    /// Degrees round the base from the x axis.
    pub angle: f64,
    pub length: f64,
}

impl Oblique {
    pub fn new(base: f64, top: f64, height: f64, offset: P2) -> Result<Oblique> {
        if !(base > 0.0 && base.is_finite()) {
            return Err(Error::invalid(
                "oblique cone",
                "base diameter must be above zero",
            ));
        }
        if !(top >= 0.0 && top.is_finite()) {
            return Err(Error::invalid(
                "oblique cone",
                "top diameter must be zero or more",
            ));
        }
        if !(height > 0.0 && height.is_finite()) {
            return Err(Error::invalid("oblique cone", "height must be above zero"));
        }
        if !(offset.x.is_finite() && offset.y.is_finite()) {
            return Err(Error::invalid("oblique cone", "offset must be a number"));
        }
        Ok(Oblique {
            base,
            top,
            height,
            offset,
            seam: None,
            divisions: 0,
        })
    }

    /// The angle of the shortest line down the surface, in degrees.
    pub fn shortest_angle(&self) -> f64 {
        let lean = if self.top < self.base {
            self.offset
        } else {
            -self.offset
        };
        if lean.len() == 0.0 {
            0.0
        } else {
            lean.angle()
        }
    }

    fn seam_angle(&self) -> f64 {
        self.seam.unwrap_or_else(|| self.shortest_angle())
    }

    fn rails(&self) -> (Vec<P3>, Vec<P3>) {
        let n = sample::or_auto(self.divisions, self.base.max(self.top) / 2.0);
        let start = self.seam_angle().to_radians();
        let at = |i: usize| start + TAU * i as f64 / n as f64;
        let (rb, rt) = (self.base / 2.0, self.top / 2.0);
        let base = (0..=n)
            .map(|i| p3(rb * at(i).cos(), rb * at(i).sin(), 0.0))
            .collect();
        let top = if self.top == 0.0 {
            vec![p3(self.offset.x, self.offset.y, self.height)]
        } else {
            (0..=n)
                .map(|i| {
                    p3(
                        self.offset.x + rt * at(i).cos(),
                        self.offset.y + rt * at(i).sin(),
                        self.height,
                    )
                })
                .collect()
        };
        (base, top)
    }

    /// The true length of every station line, from the seam round.
    pub fn stations(&self) -> Vec<Station> {
        let (base, top) = self.rails();
        let n = base.len() - 1;
        (0..=n)
            .map(|i| Station {
                number: i,
                angle: (self.seam_angle() + 360.0 * i as f64 / n as f64).rem_euclid(360.0),
                length: base[i].dist(top[i.min(top.len() - 1)]),
            })
            .collect()
    }

    /// The surface laid flat.
    pub fn flat(&self) -> Result<Flat> {
        let (base, top) = self.rails();
        let steps = if top.len() == 1 {
            vec![Step::A; base.len() - 1]
        } else {
            shortest_diagonals(&base, &top)
        };
        unfold(&base, &top, &steps)
    }

    pub fn pattern(&self, name: &str) -> Result<Pattern> {
        let flat = self.flat()?;
        let mut outline = flat.a.clone();
        if flat.b.len() == 1 {
            outline.push(flat.b[0]);
        } else {
            outline.extend(flat.b.iter().rev());
        }
        let mut p = Pattern::new(name, outline);
        let (na, nb) = (flat.a.len() - 1, flat.b.len() - 1);
        p.name_strip(
            (flat.a[0], flat.a[na]),
            (flat.b[0], flat.b[nb]),
            ["base", "seam end", "top", "seam start"],
        );
        let n = flat.a.len() - 1;
        let every = (n / 12).max(1);
        for i in (every..n).step_by(every) {
            let top = flat.b[i.min(flat.b.len() - 1)];
            p.line(LineKind::Mark, vec![flat.a[i], top]);
        }
        let mid = flat.a[n / 2].lerp(flat.b[(n / 2).min(flat.b.len() - 1)], 0.5);
        p.label(p2(mid.x, mid.y), name);
        p.to_origin();
        Ok(p)
    }
}
