//! Branches: a round pipe meeting another, square or at an angle, on the
//! centre or off it.
//!
//! The main pipe lies along the x axis. The branch leans over toward +x at
//! `angle` from the main's axis, 90 for a square tee and 45 for a lateral, and
//! may stand `offset` off the centre along y. A line round the branch at angle
//! theta crosses the y axis at y = offset + r cos(theta), and meets the main
//! where its z reaches the main's surface, which fixes how far up the branch
//! the cut falls. The branch develops by its own circumference and the hole
//! by the main's.

use crate::cylinder::{Cut, Cylinder};
use crate::error::{positive, Error, Result};
use crate::geom::{p2, p3, P2, P3};
use crate::pattern::{LineKind, Pattern};
use crate::sample;
use std::f64::consts::TAU;

#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    /// Mean diameter of the main.
    pub main: f64,
    /// Mean diameter of the branch.
    pub branch: f64,
    /// Angle between the axes, in degrees.
    pub angle: f64,
    /// How far the branch axis stands off the main axis, along y.
    pub offset: f64,
    /// From the main axis to the free end of the branch, along the branch axis.
    pub length: f64,
    /// Points round the part; 0 works it out from the chord tolerance.
    pub divisions: usize,
}

impl Branch {
    pub fn new(main: f64, branch: f64, angle: f64, length: f64) -> Result<Branch> {
        let b = Branch {
            main,
            branch,
            angle,
            offset: 0.0,
            length,
            divisions: 0,
        };
        b.validate()?;
        Ok(b)
    }

    pub fn validate(&self) -> Result<()> {
        positive("branch", "main diameter", self.main)?;
        positive("branch", "branch diameter", self.branch)?;
        if !(self.angle > 0.0 && self.angle < 180.0) {
            return Err(Error::invalid(
                "branch",
                format!("an angle of {} degrees does not meet the main", self.angle),
            ));
        }
        if self.branch / 2.0 + self.offset.abs() > self.main / 2.0 + 1e-9 {
            return Err(Error::invalid(
                "branch",
                "the branch runs off the side of the main: it must fit inside its diameter",
            ));
        }
        if self.length <= self.reach() {
            return Err(Error::invalid(
                "branch",
                format!(
                    "a length of {} does not clear the main, which reaches {:.1} up the branch",
                    self.length,
                    self.reach()
                ),
            ));
        }
        Ok(())
    }

    fn axis(&self) -> P3 {
        let a = self.angle.to_radians();
        p3(a.cos(), 0.0, a.sin())
    }

    fn across(&self) -> P3 {
        let a = self.angle.to_radians();
        p3(-a.sin(), 0.0, a.cos())
    }

    /// For each station round the branch: its angle in radians, and how far up
    /// the branch axis the cut falls there.
    fn stations(&self) -> Vec<(f64, f64)> {
        let n = self.points();
        let (rm, rb) = (self.main / 2.0, self.branch / 2.0);
        let a = self.angle.to_radians();
        (0..=n)
            .map(|i| {
                let t = TAU * i as f64 / n as f64;
                let y = (self.offset + rb * t.cos()).clamp(-rm, rm);
                let z = (rm * rm - y * y).max(0.0).sqrt();
                (t, (z - rb * t.sin() * a.cos()) / a.sin())
            })
            .collect()
    }

    fn points(&self) -> usize {
        sample::or_auto(self.divisions, self.main.max(self.branch) / 2.0)
    }

    /// The furthest up the branch axis the main reaches.
    pub fn reach(&self) -> f64 {
        self.stations().iter().map(|s| s.1).fold(f64::MIN, f64::max)
    }

    /// The point where each station line meets the main.
    pub fn intersection(&self) -> Vec<P3> {
        let rb = self.branch / 2.0;
        let (d, e2) = (self.axis(), self.across());
        let e1 = p3(0.0, 1.0, 0.0);
        self.stations()
            .into_iter()
            .map(|(t, s)| {
                p3(0.0, self.offset, 0.0) + e1 * (rb * t.cos()) + e2 * (rb * t.sin()) + d * s
            })
            .collect()
    }

    /// The branch, cut to fit the main at its foot and square at its free end.
    /// The seam is at station 0, on the side toward +y.
    pub fn branch_pattern(&self, name: &str) -> Pattern {
        let rb = self.branch / 2.0;
        let st = self.stations();
        let foot: Vec<P2> = st.iter().map(|&(t, s)| p2(rb * t, s)).collect();
        let end: Vec<P2> = st
            .iter()
            .rev()
            .map(|&(t, _)| p2(rb * t, self.length))
            .collect();
        let ends = (
            (foot[0], foot[foot.len() - 1]),
            (end[end.len() - 1], end[0]),
        );
        let mut outline = foot;
        outline.extend(end);
        let mut p = Pattern::new(name, outline);
        p.name_strip(ends.0, ends.1, ["foot", "seam end", "end", "seam start"]);
        for q in 1..4 {
            let (t, s) = st[st.len() * q / 4];
            p.line(LineKind::Mark, vec![p2(rb * t, s), p2(rb * t, self.length)]);
        }
        p.to_origin();
        p
    }

    /// A length `run` of the main with the hole cut in its middle, seamed
    /// along the bottom so the hole sits in the middle of the blank.
    pub fn main_pattern(&self, name: &str, run: f64) -> Result<Pattern> {
        let hole = self.hole("hole");
        let hb = hole.bounds();
        if run < hb.width() + 20.0 {
            return Err(Error::invalid(
                "branch",
                format!(
                    "a run of {run:.0} is too short for a hole {:.0} long with 10 each side",
                    hb.width()
                ),
            ));
        }
        let mut main = Cylinder::new(self.main, Cut::square(0.0), Cut::square(run))?;
        main.seam = 180.0;
        let mut p = main.pattern(name);
        let around = std::f64::consts::PI * self.main;
        // The pattern runs round the main along x and along it up y; the hole
        // runs along the main in x and round it in y, so they swap over.
        let pts = hole
            .outline
            .iter()
            .map(|q| p2(around / 2.0 + q.y, run / 2.0 + q.x))
            .collect();
        p.hole(pts);
        p.line(
            LineKind::Mark,
            vec![p2(around / 2.0, 0.0), p2(around / 2.0, run)],
        );
        Ok(p)
    }

    /// The hole to cut in the main, laid out on the main's own development:
    /// x along the main, and round its circumference from the top.
    pub fn hole(&self, name: &str) -> Pattern {
        let rm = self.main / 2.0;
        let pts: Vec<P2> = self
            .intersection()
            .iter()
            .take(self.points())
            .map(|q| p2(q.x, rm * q.y.atan2(q.z)))
            .collect();
        let mut p = Pattern::new(name, pts);
        let b = p.bounds();
        p.line(
            LineKind::Mark,
            vec![p2(b.min.x - 10.0, 0.0), p2(b.max.x + 10.0, 0.0)],
        );
        p
    }
}
