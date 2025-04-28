//! Hoppers: a rectangle to a rectangle, the four sides flat.
//!
//! Each side joins a bottom edge to the top edge parallel to it, so it is a
//! flat trapezoid and the corners between sides are straight folds. Laid out
//! in one piece the hopper is a strip of four trapezoids with three bend lines
//! and a seam at the first corner; the brake has to know how far to fold each
//! corner, which is the angle between the two sides' outward normals.

use crate::error::{Error, Result};
use crate::geom::{angle_between, p2, p3, P2, P3};
use crate::pattern::{LineKind, Pattern};
use crate::unfold::{unfold, Flat, Step};

#[derive(Debug, Clone, PartialEq)]
pub struct Hopper {
    /// Bottom opening, along x and along y.
    pub bottom: (f64, f64),
    /// Top opening.
    pub top: (f64, f64),
    pub height: f64,
    /// How far the centre of the top stands off the centre of the bottom.
    pub offset: P2,
}

/// A corner of the hopper and how far the brake folds it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    /// Corner 1 is +x -y, counting anticlockwise from above.
    pub number: usize,
    /// The true length of the corner line.
    pub length: f64,
    /// The bend angle between the sides meeting there, in degrees.
    pub bend: f64,
}

impl Hopper {
    pub fn new(bottom: (f64, f64), top: (f64, f64), height: f64) -> Result<Hopper> {
        for (what, v) in [
            ("bottom width", bottom.0),
            ("bottom length", bottom.1),
            ("top width", top.0),
            ("top length", top.1),
            ("height", height),
        ] {
            if !(v > 0.0 && v.is_finite()) {
                return Err(Error::invalid(
                    "hopper",
                    format!("{what} must be above zero"),
                ));
            }
        }
        Ok(Hopper {
            bottom,
            top,
            height,
            offset: P2::default(),
        })
    }

    fn ring(&self, size: (f64, f64), centre: P2, z: f64) -> [P3; 4] {
        let (x, y) = (size.0 / 2.0, size.1 / 2.0);
        let c = |sx: f64, sy: f64| p3(centre.x + sx * x, centre.y + sy * y, z);
        [c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0), c(-1.0, -1.0)]
    }

    fn rings(&self) -> ([P3; 4], [P3; 4]) {
        (
            self.ring(self.bottom, P2::default(), 0.0),
            self.ring(self.top, self.offset, self.height),
        )
    }

    /// The outward normal of side k, the one from corner k+1 to corner k+2.
    fn normal(&self, k: usize) -> P3 {
        let (b, t) = self.rings();
        let (a, c) = (b[k], b[(k + 1) % 4]);
        let n = (c - a).cross(t[k] - a).unit();
        let middle = (a + c + t[k] + t[(k + 1) % 4]) * 0.25;
        let axis = p3(
            self.offset.x * middle.z / self.height,
            self.offset.y * middle.z / self.height,
            middle.z,
        );
        if n.dot(middle - axis) < 0.0 {
            -n
        } else {
            n
        }
    }

    /// Each corner's true length and fold.
    pub fn corners(&self) -> Vec<Corner> {
        let (b, t) = self.rings();
        (0..4)
            .map(|k| Corner {
                number: k + 1,
                length: b[k].dist(t[k]),
                bend: angle_between(self.normal((k + 3) % 4), self.normal(k)),
            })
            .collect()
    }

    /// The slope of each side from upright, in degrees, sides in the order
    /// +x, +y, -x, -y.
    pub fn slopes(&self) -> [f64; 4] {
        let mut s = [0.0; 4];
        for (k, v) in s.iter_mut().enumerate() {
            *v = angle_between(self.normal(k), p3(0.0, 0.0, 1.0)) - 90.0;
            *v = v.abs();
        }
        s
    }

    pub fn flat(&self) -> Result<Flat> {
        let (b, t) = self.rings();
        let bottom = vec![b[0], b[1], b[2], b[3], b[0]];
        let top = vec![t[0], t[1], t[2], t[3], t[0]];
        let steps: Vec<Step> = (0..4).flat_map(|_| [Step::A, Step::B]).collect();
        unfold(&bottom, &top, &steps)
    }

    /// The hopper in one piece, seamed at corner 1, with the other three
    /// corners as bend lines labelled with their folds.
    pub fn pattern(&self, name: &str) -> Result<Pattern> {
        let flat = self.flat()?;
        let mut p = Pattern::new(name, flat.outline());
        p.name_strip(
            (flat.a[0], flat.a[4]),
            (flat.b[0], flat.b[4]),
            ["bottom", "seam end", "top", "seam start"],
        );
        let corners = self.corners();
        for (k, corner) in corners.iter().enumerate().skip(1) {
            p.line(LineKind::Bend, vec![flat.a[k], flat.b[k]]);
            let mid = flat.a[k].lerp(flat.b[k], 0.5);
            p.label(p2(mid.x, mid.y), format!("{:.1}", corner.bend));
        }
        p.to_origin();
        Ok(p)
    }

    /// The four sides cut apart, for a hopper too big to fold in one piece.
    pub fn sides(&self, name: &str) -> Result<Vec<Pattern>> {
        let (b, t) = self.rings();
        let mut out = Vec::new();
        for k in 0..4 {
            let j = (k + 1) % 4;
            let f = unfold(&[b[k], b[j]], &[t[k], t[j]], &[Step::A, Step::B])?;
            let mut p = Pattern::new(format!("{name} side {}", k + 1), f.outline());
            p.name_strip(
                (f.a[0], f.a[1]),
                (f.b[0], f.b[1]),
                ["bottom", "seam end", "top", "seam start"],
            );
            p.to_origin();
            out.push(p);
        }
        Ok(out)
    }
}
