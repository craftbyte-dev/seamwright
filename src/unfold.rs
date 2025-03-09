//! Development by triangulation.
//!
//! A surface that is not a cylinder or a right cone has no simple roll out, but
//! it can be split into thin triangles between two edges of the part, the
//! rails. Each triangle keeps its three true lengths when laid flat, and each
//! shares a side with the one before, so they can be laid down one after the
//! other, the way a sheet metal worker swings a trammel from two points.

use crate::error::{Error, Result};
use crate::geom::{P2, P3};

/// Which rail the next triangle moves along.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    A,
    B,
}

/// A line across the strip between a point on each rail, with its true length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rung {
    pub a: usize,
    pub b: usize,
    pub length: f64,
}

/// The strip laid flat: where every point of both rails falls on the sheet.
#[derive(Debug, Clone, PartialEq)]
pub struct Flat {
    pub a: Vec<P2>,
    pub b: Vec<P2>,
    /// Every line across the strip, the first and last included.
    pub rungs: Vec<Rung>,
}

impl Flat {
    /// The outline of the strip: rail A forwards, then rail B back.
    pub fn outline(&self) -> Vec<P2> {
        let mut o = self.a.clone();
        o.extend(self.b.iter().rev());
        o
    }
}

/// Choose the steps along two rails by always taking the shorter diagonal,
/// which keeps the triangles from going long and thin.
pub fn shortest_diagonals(a: &[P3], b: &[P3]) -> Vec<Step> {
    let (mut i, mut j) = (0, 0);
    let mut steps = Vec::with_capacity(a.len() + b.len());
    while i + 1 < a.len() || j + 1 < b.len() {
        let a_done = i + 1 == a.len();
        let b_done = j + 1 == b.len();
        let step = if !a_done && (b_done || a[i + 1].dist(b[j]) <= a[i].dist(b[j + 1])) {
            Step::A
        } else {
            Step::B
        };
        match step {
            Step::A => i += 1,
            Step::B => j += 1,
        }
        steps.push(step);
    }
    steps
}

/// Where a point falls that lies `dp` from `p` and `dq` from `q`, on the side
/// of the line from `p` to `q` given by the sign of `side`.
pub fn swing(p: P2, q: P2, dp: f64, dq: f64, side: f64) -> P2 {
    let d = p.dist(q);
    if d == 0.0 {
        return p;
    }
    let u = (q - p) * (1.0 / d);
    let along = (dp * dp - dq * dq + d * d) / (2.0 * d);
    let h = (dp * dp - along * along).max(0.0).sqrt();
    p + u * along + u.perp() * (h * side.signum())
}

/// Lay the strip between rails `a` and `b` flat, following `steps`.
///
/// The first rung runs from the origin straight up the sheet, and the strip
/// grows to the right of it.
pub fn unfold(a: &[P3], b: &[P3], steps: &[Step]) -> Result<Flat> {
    if a.is_empty() || b.is_empty() {
        return Err(Error::invalid("triangulation", "each rail needs a point"));
    }
    let na = steps.iter().filter(|s| **s == Step::A).count();
    if na + 1 != a.len() || steps.len() - na + 1 != b.len() {
        return Err(Error::invalid(
            "triangulation",
            "the steps do not walk both rails to their ends",
        ));
    }
    let mut fa = vec![P2::default(); a.len()];
    let mut fb = vec![P2::default(); b.len()];
    fb[0] = P2 {
        x: 0.0,
        y: a[0].dist(b[0]),
    };
    let mut rungs = vec![Rung {
        a: 0,
        b: 0,
        length: a[0].dist(b[0]),
    }];
    let (mut i, mut j) = (0usize, 0usize);
    let mut behind: Option<P2> = None;
    for step in steps {
        let (p, q) = (fa[i], fb[j]);
        // The new triangle goes on the far side of the rung from the last one;
        // the first goes to the right, which is clockwise from the rung.
        let side = match behind {
            Some(r) => -(q - p).cross(r - p),
            None => -1.0,
        };
        let side = if side == 0.0 { -1.0 } else { side };
        match step {
            Step::A => {
                let next = swing(p, q, a[i].dist(a[i + 1]), b[j].dist(a[i + 1]), side);
                behind = Some(p);
                i += 1;
                fa[i] = next;
            }
            Step::B => {
                let next = swing(p, q, a[i].dist(b[j + 1]), b[j].dist(b[j + 1]), side);
                behind = Some(q);
                j += 1;
                fb[j] = next;
            }
        }
        rungs.push(Rung {
            a: i,
            b: j,
            length: a[i].dist(b[j]),
        });
    }
    Ok(Flat {
        a: fa,
        b: fb,
        rungs,
    })
}
