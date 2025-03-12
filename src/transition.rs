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

use crate::error::{Error, Result};
use crate::geom::{p2, p3, P2, P3};
use crate::pattern::{LineKind, Pattern};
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
    /// Points along each quarter of the circle.
    pub quarter: usize,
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
            quarter: 12,
        })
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
        let q = self.quarter.max(1);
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

    fn rails(&self) -> (Vec<P3>, Vec<P3>, Vec<Step>) {
        let c = self.corners();
        let mid = p3(0.0, -self.length / 2.0, 0.0);
        let rect = vec![mid, c[0], c[1], c[2], c[3], mid];
        let q = self.quarter.max(1);
        let mut steps = vec![Step::A];
        for _ in 0..4 {
            steps.extend(std::iter::repeat(Step::B).take(q));
            steps.push(Step::A);
        }
        (rect, self.circle(), steps)
    }

    /// The true length of every line from a corner across its fan.
    pub fn elements(&self) -> Vec<Element> {
        let c = self.corners();
        let circle = self.circle();
        let q = self.quarter.max(1);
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

    /// The true length of the seam, from the middle of the first side to the circle.
    pub fn seam_length(&self) -> f64 {
        p3(0.0, -self.length / 2.0, 0.0).dist(self.circle()[0])
    }

    pub fn flat(&self) -> Result<Flat> {
        let (rect, circle, steps) = self.rails();
        unfold(&rect, &circle, &steps)
    }

    pub fn pattern(&self, name: &str) -> Result<Pattern> {
        let flat = self.flat()?;
        let mut p = Pattern::new(name, flat.outline());
        let q = self.quarter.max(1);
        for k in 0..4 {
            let corner = flat.a[k + 1];
            for point in k * q..=(k + 1) * q {
                p.line(LineKind::Mark, vec![corner, flat.b[point]]);
            }
        }
        let mid = flat.a[2].lerp(flat.b[2 * q], 0.5);
        p.label(p2(mid.x, mid.y), name);
        p.to_origin();
        Ok(p)
    }
}
