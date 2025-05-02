//! Rectangular duct elbows: two cheeks and two wrappers.
//!
//! A radius elbow in rectangular duct is made of two flat cheeks, each a ring
//! sector between the throat and heel radii, and two curved wrappers that are
//! plain strips: the throat as long as the inner arc, the heel as long as the
//! outer. Straight tangents at each end lengthen all four. The cheeks are
//! drawn to the duct's width in the plane of the bend, the wrappers to its depth.

use crate::error::{Error, Result};
use crate::geom::{p2, P2};
use crate::pattern::{LineKind, Pattern};
use crate::sample;

#[derive(Debug, Clone, PartialEq)]
pub struct RectElbow {
    /// Duct size in the plane of the bend: the width of the cheeks.
    pub width: f64,
    /// Duct size across the bend: the width of the wrappers.
    pub depth: f64,
    /// Inside radius, at the throat.
    pub throat: f64,
    /// Turn in degrees.
    pub angle: f64,
    /// Straight length at each end.
    pub tangent: f64,
    /// Points along each arc; 0 works it out from the chord tolerance.
    pub divisions: usize,
}

impl RectElbow {
    pub fn new(width: f64, depth: f64, throat: f64, angle: f64) -> Result<RectElbow> {
        if !(width > 0.0 && depth > 0.0) {
            return Err(Error::invalid(
                "rectangular elbow",
                "width and depth must be above zero",
            ));
        }
        if !(throat >= 0.0 && throat.is_finite()) {
            return Err(Error::invalid(
                "rectangular elbow",
                "throat radius must be zero or more",
            ));
        }
        if !(angle > 0.0 && angle <= 180.0) {
            return Err(Error::invalid(
                "rectangular elbow",
                format!("a turn of {angle} degrees is not between 0 and 180"),
            ));
        }
        Ok(RectElbow {
            width,
            depth,
            throat,
            angle,
            tangent: 0.0,
            divisions: 0,
        })
    }

    pub fn heel(&self) -> f64 {
        self.throat + self.width
    }

    /// The centreline radius over the duct width, the figure duct design
    /// tables use: 1.0 and over flows well, under 0.5 does not.
    pub fn radius_ratio(&self) -> f64 {
        (self.throat + self.width / 2.0) / self.width
    }

    fn arc(&self, r: f64) -> f64 {
        r * self.angle.to_radians()
    }

    pub fn throat_length(&self) -> f64 {
        self.arc(self.throat) + 2.0 * self.tangent
    }

    pub fn heel_length(&self) -> f64 {
        self.arc(self.heel()) + 2.0 * self.tangent
    }

    /// One cheek, with the bend centre at the origin before it is moved, the
    /// first tangent running down from the start of the arc.
    pub fn cheek(&self, name: &str) -> Pattern {
        let n = if self.divisions > 0 {
            self.divisions.max(2)
        } else {
            sample::divisions(self.heel(), self.angle, sample::TOLERANCE, 48)
        };
        let a = self.angle.to_radians();
        let (rt, rh, t) = (self.throat, self.heel(), self.tangent);
        // The arc runs anticlockwise from the +x axis; the first tangent hangs
        // below it, the last runs on along the direction the arc ends in.
        let at = |r: f64, k: f64| p2(r * k.cos(), r * k.sin());
        let along_end = p2(-a.sin(), a.cos());
        let mut heel: Vec<P2> = vec![p2(rh, -t)];
        heel.extend((0..=n).map(|i| at(rh, a * i as f64 / n as f64)));
        heel.push(at(rh, a) + along_end * t);
        let mut throat: Vec<P2> = vec![p2(rt, -t)];
        throat.extend((0..=n).map(|i| at(rt, a * i as f64 / n as f64)));
        throat.push(at(rt, a) + along_end * t);
        // With no tangent, or no throat radius, neighbouring points meet.
        heel.dedup_by(|a, b| a.dist(*b) < 1e-9);
        throat.dedup_by(|a, b| a.dist(*b) < 1e-9);
        let ends = (
            (heel[0], heel[heel.len() - 1]),
            (throat[0], throat[throat.len() - 1]),
        );
        let mut outline = heel.clone();
        outline.extend(throat.iter().rev());
        let mut p = Pattern::new(name, outline);
        p.name_strip(ends.0, ends.1, ["heel", "end", "throat", "start"]);
        if t > 0.0 {
            p.line(LineKind::Mark, vec![p2(rt, 0.0), p2(rh, 0.0)]);
            p.line(LineKind::Mark, vec![at(rt, a), at(rh, a)]);
        }
        p.label(at((rt + rh) / 2.0, a / 2.0), name);
        p.to_origin();
        p
    }

    fn wrapper(&self, name: &str, length: f64) -> Pattern {
        let mut p = Pattern::rectangle(name, length, self.depth);
        let (l, d) = (length, self.depth);
        p.name_edge("side a", p2(0.0, 0.0), p2(l, 0.0));
        p.name_edge("end", p2(l, 0.0), p2(l, d));
        p.name_edge("side b", p2(l, d), p2(0.0, d));
        p.name_edge("start", p2(0.0, d), p2(0.0, 0.0));
        if self.tangent > 0.0 {
            for x in [self.tangent, length - self.tangent] {
                p.line(LineKind::Mark, vec![p2(x, 0.0), p2(x, d)]);
            }
        }
        p.label(p2(l / 2.0, d / 2.0), name);
        p
    }

    /// The four pieces: the cheek, to cut twice, then the throat and the heel.
    pub fn pieces(&self, name: &str) -> Vec<(Pattern, usize)> {
        let mut out = vec![(self.cheek(&format!("{name} cheek")), 2)];
        if self.throat_length() > 0.0 {
            out.push((
                self.wrapper(&format!("{name} throat"), self.throat_length()),
                1,
            ));
        }
        out.push((self.wrapper(&format!("{name} heel"), self.heel_length()), 1));
        out
    }
}
