//! The convex hull of a pattern, and the smallest rectangle it fits in.
//!
//! A cone pattern laid out with its apex up wastes the corners of its bounding
//! box; turned so its chord lies flat it may need a much smaller sheet. The
//! smallest rectangle round any outline has one side along an edge of the
//! outline's convex hull, so only those angles need trying.

use crate::geom::{Bounds, P2};
use crate::pattern::Pattern;

/// The convex hull, anticlockwise, by Andrew's monotone chain. Points on a
/// straight side are left out.
pub fn convex_hull(points: &[P2]) -> Vec<P2> {
    let mut pts: Vec<P2> = points.to_vec();
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let turn = |o: P2, a: P2, b: P2| (a - o).cross(b - o);
    let mut lower: Vec<P2> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && turn(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<P2> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && turn(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// A rectangle round some points, turned by `angle` degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// Turn the points by this much, anticlockwise, to square them up.
    pub angle: f64,
    pub width: f64,
    pub height: f64,
}

impl Fit {
    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// The smallest rectangle round the points, laid with its long side along x.
pub fn min_rectangle(points: &[P2]) -> Option<Fit> {
    let hull = convex_hull(points);
    if hull.is_empty() {
        return None;
    }
    let mut best: Option<Fit> = None;
    let n = hull.len();
    for i in 0..n.max(1) {
        let edge = hull[(i + 1) % n] - hull[i];
        let angle = if edge.len() == 0.0 {
            0.0
        } else {
            -edge.angle()
        };
        let turned: Vec<P2> = hull.iter().map(|p| p.rotate(angle)).collect();
        let b = Bounds::of(&turned)?;
        let (mut fit_angle, mut w, mut h) = (angle, b.width(), b.height());
        if h > w {
            fit_angle += 90.0;
            std::mem::swap(&mut w, &mut h);
        }
        let fit = Fit {
            angle: normalise(fit_angle),
            width: w,
            height: h,
        };
        if best.is_none_or(|b| fit.area() < b.area() - 1e-9) {
            best = Some(fit);
        }
    }
    best
}

fn normalise(deg: f64) -> f64 {
    let d = deg.rem_euclid(360.0);
    if d > 180.0 {
        d - 360.0
    } else {
        d
    }
}

impl Pattern {
    /// Turn the pattern into its smallest rectangle, long side along x, and
    /// give back the angle it was turned by.
    pub fn turn_to_fit(&mut self) -> f64 {
        match min_rectangle(&self.outline) {
            Some(fit) => {
                self.rotate(fit.angle);
                self.to_origin();
                fit.angle
            }
            None => 0.0,
        }
    }
}
