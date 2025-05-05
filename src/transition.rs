//! Rectangle to round transitions, the square to round of the duct shop.
//!
//! A transition from a rectangular opening to a round one is four flat
//! triangles, one standing on each side of the rectangle with its tip on the
//! circle, and four cone-like corners between them, each a fan from a corner of
//! the rectangle to a quarter of the circle. The flat triangle on a side
//! touches the circle where its tangent runs parallel to that side, which is
//! the point facing straight out from the side, whatever the offset.
//!
//! The seam runs from the middle of the first side, the one facing -y, up to
//! the circle, so the pattern is one piece with half a triangle at each end.
//! It can run up a corner line instead, and a big part can be cut in halves.

use crate::error::{Error, Result};
use crate::geom::{p2, p3, P2, P3};
use crate::pattern::{LineKind, Pattern};
use crate::sample;
use crate::unfold::{unfold, Flat, Step};
use std::f64::consts::FRAC_PI_2;

#[derive(Debug, Clone, PartialEq)]
pub struct RectToRound {
    /// Rectangle size along x, measured to the mean line of the sheet.
    pub width: f64,
    /// Rectangle size along y.
    pub length: f64,
    /// Mean diameter of the round end.
    pub diameter: f64,
    /// Upright height from the rectangle to the round.
    pub height: f64,
    /// How far the centre of the round stands off the centre of the rectangle.
    pub offset: P2,
    /// Points along each quarter of the circle; 0 works it out from the
    /// chord tolerance.
    pub quarter: usize,
    pub seam: Seam,
    /// Cut the part in two, with a second seam opposite the first.
    pub halves: bool,
}

/// Where the seam of the pattern runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seam {
    /// Up the middle of the first side, the -y side.
    Side,
    /// Up the line from the first corner, +x -y, to the circle.
    Corner,
}

/// A line from a corner of the rectangle to a point on the circle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Element {
    /// Corner 1 is +x -y, counting anticlockwise.
    pub corner: usize,
    /// The point on the circle, counting from 0 at the seam.
    pub point: usize,
    pub length: f64,
}

impl RectToRound {
    pub fn new(width: f64, length: f64, diameter: f64, height: f64) -> Result<RectToRound> {
        for (what, v) in [
            ("width", width),
            ("length", length),
            ("diameter", diameter),
            ("height", height),
        ] {
            if !(v > 0.0 && v.is_finite()) {
                return Err(Error::invalid(
                    "transition",
                    format!("{what} must be above zero"),
                ));
            }
        }
        Ok(RectToRound {
            width,
            length,
            diameter,
            height,
            offset: P2::default(),
            quarter: 0,
            seam: Seam::Side,
            halves: false,
        })
    }

    fn quarters(&self) -> usize {
        if self.quarter > 0 {
            self.quarter
        } else {
            sample::divisions(self.diameter / 2.0, 90.0, sample::TOLERANCE, 12)
        }
    }

    fn corners(&self) -> [P3; 4] {
        let (x, y) = (self.width / 2.0, self.length / 2.0);
        [
            p3(x, -y, 0.0),
            p3(x, y, 0.0),
            p3(-x, y, 0.0),
            p3(-x, -y, 0.0),
        ]
    }

    fn circle(&self) -> Vec<P3> {
        let q = self.quarters();
        let r = self.diameter / 2.0;
        (0..=4 * q)
            .map(|i| {
                let a = -FRAC_PI_2 + FRAC_PI_2 * i as f64 / q as f64;
                p3(
                    self.offset.x + r * a.cos(),
                    self.offset.y + r * a.sin(),
                    self.height,
                )
            })
            .collect()
    }

    fn side_middle(&self, before: usize) -> P3 {
        let c = self.corners();
        c[(before + 3) % 4].lerp(c[before % 4], 0.5)
    }

    /// The rails and steps for the quarters `from..to` of the part, where
    /// quarter k is the fan of corner k+1 and the flat side after it.
    fn piece(&self, from: usize, to: usize) -> (Vec<P3>, Vec<P3>, Vec<Step>) {
        let c = self.corners();
        let q = self.quarters();
        let circle = self.circle()[from * q..=to * q].to_vec();
        let mut rect = Vec::new();
        let mut steps = Vec::new();
        match self.seam {
            Seam::Side => {
                rect.push(self.side_middle(from));
                rect.extend((from..to).map(|k| c[k % 4]));
                rect.push(self.side_middle(to));
                steps.push(Step::A);
            }
            Seam::Corner => rect.extend((from..=to).map(|k| c[k % 4])),
        }
        for _ in from..to {
            steps.extend(std::iter::repeat(Step::B).take(q));
            steps.push(Step::A);
        }
        (rect, circle, steps)
    }

    fn pieces(&self) -> Vec<(usize, usize)> {
        if self.halves {
            vec![(0, 2), (2, 4)]
        } else {
            vec![(0, 4)]
        }
    }

    /// The true length of every line from a corner across its fan.
    pub fn elements(&self) -> Vec<Element> {
        let c = self.corners();
        let circle = self.circle();
        let q = self.quarters();
        let mut out = Vec::new();
        for (k, corner) in c.iter().enumerate() {
            let fan = circle.iter().enumerate().skip(k * q).take(q + 1);
            out.extend(fan.map(|(point, c)| Element {
                corner: k + 1,
                point,
                length: corner.dist(*c),
            }));
        }
        out
    }

    /// How far each flat side leans from the axis, in degrees, sides facing
    /// -y, +x, +y and -x: the run from the side to where its triangle meets
    /// the circle, over the height.
    pub fn side_slopes(&self) -> [f64; 4] {
        let r = self.diameter / 2.0;
        let (hw, hl) = (self.width / 2.0, self.length / 2.0);
        let sides = [
            (-self.offset.y, hl),
            (self.offset.x, hw),
            (self.offset.y, hl),
            (-self.offset.x, hw),
        ];
        sides.map(|(centre, half)| (half - centre - r).abs().atan2(self.height).to_degrees())
    }

    /// How far each corner leans from the axis, along the line from the
    /// corner to the point of the circle facing it.
    pub fn corner_slopes(&self) -> [f64; 4] {
        let r = self.diameter / 2.0;
        let c = self.corners();
        let mut out = [0.0; 4];
        for (k, v) in out.iter_mut().enumerate() {
            let a = (-45.0 + 90.0 * k as f64).to_radians();
            let to = p2(self.offset.x + r * a.cos(), self.offset.y + r * a.sin());
            let run = p2(c[k].x, c[k].y).dist(to);
            *v = run.atan2(self.height).to_degrees();
        }
        out
    }

    /// The true length of the seam, from the middle of the first side, or from
    /// its first corner, up to the circle.
    pub fn seam_length(&self) -> f64 {
        let foot = match self.seam {
            Seam::Side => self.side_middle(0),
            Seam::Corner => self.corners()[0],
        };
        foot.dist(self.circle()[0])
    }

    /// The whole part laid flat in one piece, whatever `halves` says.
    pub fn flat(&self) -> Result<Flat> {
        let (rect, circle, steps) = self.piece(0, 4);
        unfold(&rect, &circle, &steps)
    }

    /// The first pattern; the only one unless the part is cut in halves.
    pub fn pattern(&self, name: &str) -> Result<Pattern> {
        Ok(self.patterns(name)?.remove(0))
    }

    pub fn patterns(&self, name: &str) -> Result<Vec<Pattern>> {
        let q = self.quarters();
        let pieces = self.pieces();
        let mut out = Vec::new();
        for (n, &(from, to)) in pieces.iter().enumerate() {
            let (rect, circle, steps) = self.piece(from, to);
            let flat = unfold(&rect, &circle, &steps)?;
            let title = if pieces.len() > 1 {
                format!("{name} {} of {}", n + 1, pieces.len())
            } else {
                name.to_string()
            };
            let mut p = Pattern::new(title.clone(), flat.outline());
            let (na, nb) = (flat.a.len() - 1, flat.b.len() - 1);
            p.name_strip(
                (flat.a[0], flat.a[na]),
                (flat.b[0], flat.b[nb]),
                ["rectangle", "seam end", "round", "seam start"],
            );
            let lead = usize::from(self.seam == Seam::Side);
            for k in 0..to - from {
                let corner = flat.a[k + lead];
                for point in k * q..=(k + 1) * q {
                    p.line(LineKind::Mark, vec![corner, flat.b[point]]);
                }
            }
            let middle = flat.b.len() / 2;
            let mid = flat.a[flat.a.len() / 2].lerp(flat.b[middle], 0.5);
            p.label(p2(mid.x, mid.y), title);
            p.to_origin();
            out.push(p);
        }
        Ok(out)
    }

    /// The true lengths as the shop lays them out: one row per line of each fan.
    pub fn table(&self) -> String {
        let mut s = String::from("corner  point  true length\n");
        for e in self.elements() {
            s.push_str(&format!(
                "{:>6}  {:>5}  {:>11.1}\n",
                e.corner, e.point, e.length
            ));
        }
        s.push_str(&format!("seam          {:>11.1}\n", self.seam_length()));
        s
    }
}
