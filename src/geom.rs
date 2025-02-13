//! Points in the plane of the sheet and in the space of the finished part.

use std::ops::{Add, Mul, Neg, Sub};

/// A point or a vector on the flat sheet, in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct P2 {
    pub x: f64,
    pub y: f64,
}

/// A point or a vector on the formed part, in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct P3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn p2(x: f64, y: f64) -> P2 {
    P2 { x, y }
}

pub const fn p3(x: f64, y: f64, z: f64) -> P3 {
    P3 { x, y, z }
}

impl P2 {
    pub fn dot(self, o: P2) -> f64 {
        self.x * o.x + self.y * o.y
    }

    /// The z part of the cross product: positive when `o` lies anticlockwise of `self`.
    pub fn cross(self, o: P2) -> f64 {
        self.x * o.y - self.y * o.x
    }

    pub fn len(self) -> f64 {
        self.x.hypot(self.y)
    }

    pub fn dist(self, o: P2) -> f64 {
        (self - o).len()
    }

    /// The vector scaled to length one; the zero vector stays zero.
    pub fn unit(self) -> P2 {
        let l = self.len();
        if l == 0.0 {
            self
        } else {
            p2(self.x / l, self.y / l)
        }
    }

    /// Turned a quarter turn anticlockwise.
    pub fn perp(self) -> P2 {
        p2(-self.y, self.x)
    }

    /// Turned anticlockwise about the origin by `deg` degrees.
    pub fn rotate(self, deg: f64) -> P2 {
        let (s, c) = deg.to_radians().sin_cos();
        p2(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    pub fn lerp(self, o: P2, t: f64) -> P2 {
        self + (o - self) * t
    }

    /// The angle of the vector from the x axis, in degrees, from -180 to 180.
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x).to_degrees()
    }
}

impl P3 {
    pub fn dot(self, o: P3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: P3) -> P3 {
        p3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn dist(self, o: P3) -> f64 {
        (self - o).len()
    }

    pub fn unit(self) -> P3 {
        let l = self.len();
        if l == 0.0 {
            self
        } else {
            self * (1.0 / l)
        }
    }

    pub fn lerp(self, o: P3, t: f64) -> P3 {
        self + (o - self) * t
    }
}

macro_rules! vector_ops {
    ($t:ident { $($f:ident),+ }) => {
        impl Add for $t {
            type Output = $t;
            fn add(self, o: $t) -> $t {
                $t { $($f: self.$f + o.$f),+ }
            }
        }
        impl Sub for $t {
            type Output = $t;
            fn sub(self, o: $t) -> $t {
                $t { $($f: self.$f - o.$f),+ }
            }
        }
        impl Mul<f64> for $t {
            type Output = $t;
            fn mul(self, k: f64) -> $t {
                $t { $($f: self.$f * k),+ }
            }
        }
        impl Neg for $t {
            type Output = $t;
            fn neg(self) -> $t {
                $t { $($f: -self.$f),+ }
            }
        }
    };
}

vector_ops!(P2 { x, y });
vector_ops!(P3 { x, y, z });

/// An axis aligned box around some points on the sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: P2,
    pub max: P2,
}

impl Bounds {
    /// The box around `points`, or `None` when there are none.
    pub fn of<'a>(points: impl IntoIterator<Item = &'a P2>) -> Option<Bounds> {
        let mut it = points.into_iter();
        let first = *it.next()?;
        let mut b = Bounds {
            min: first,
            max: first,
        };
        for p in it {
            b.include(*p);
        }
        Some(b)
    }

    pub fn include(&mut self, p: P2) {
        self.min.x = self.min.x.min(p.x);
        self.min.y = self.min.y.min(p.y);
        self.max.x = self.max.x.max(p.x);
        self.max.y = self.max.y.max(p.y);
    }

    pub fn union(self, o: Bounds) -> Bounds {
        let mut b = self;
        b.include(o.min);
        b.include(o.max);
        b
    }

    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }

    pub fn height(&self) -> f64 {
        self.max.y - self.min.y
    }

    pub fn center(&self) -> P2 {
        self.min.lerp(self.max, 0.5)
    }
}

/// The length along a run of points.
pub fn path_length(points: &[P2]) -> f64 {
    points.windows(2).map(|w| w[0].dist(w[1])).sum()
}

/// The signed area of a closed outline: positive when it runs anticlockwise.
pub fn signed_area(outline: &[P2]) -> f64 {
    let n = outline.len();
    if n < 3 {
        return 0.0;
    }
    let mut twice = 0.0;
    for i in 0..n {
        twice += outline[i].cross(outline[(i + 1) % n]);
    }
    twice / 2.0
}

/// The perimeter of a closed outline.
pub fn perimeter(outline: &[P2]) -> f64 {
    match outline {
        [] | [_] => 0.0,
        [first, .., last] => path_length(outline) + last.dist(*first),
    }
}

/// The centre of area of a closed outline.
pub fn centroid(outline: &[P2]) -> Option<P2> {
    let a = signed_area(outline);
    if a.abs() < 1e-12 {
        return None;
    }
    let n = outline.len();
    let (mut cx, mut cy) = (0.0, 0.0);
    for i in 0..n {
        let p = outline[i];
        let q = outline[(i + 1) % n];
        let k = p.cross(q);
        cx += (p.x + q.x) * k;
        cy += (p.y + q.y) * k;
    }
    Some(p2(cx / (6.0 * a), cy / (6.0 * a)))
}

/// The angle in degrees between two vectors in space, from 0 to 180.
pub fn angle_between(a: P3, b: P3) -> f64 {
    let c = a.dot(b) / (a.len() * b.len());
    c.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Where the point lies along the segment from `a` to `b`, and how far off it.
pub fn project_on_segment(p: P2, a: P2, b: P2) -> (f64, f64) {
    let ab = b - a;
    let l2 = ab.dot(ab);
    if l2 == 0.0 {
        return (0.0, p.dist(a));
    }
    let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
    (t, p.dist(a.lerp(b, t)))
}
