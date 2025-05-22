//! A flat pattern: the outline to cut and the lines to mark on it.

use crate::geom::{p2, perimeter, signed_area, Bounds, P2};

/// What a line drawn inside the outline is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// Bend here on the brake or the folder.
    Bend,
    /// A layout line to scribe: a triangulation line or a station mark.
    Mark,
    /// The edge of a seam allowance, the true line of the part.
    Seam,
    /// A cut inside the blank that does not close, such as the joint
    /// between two gores cut from one strip.
    Cut,
}

impl LineKind {
    pub fn name(self) -> &'static str {
        match self {
            LineKind::Bend => "bend",
            LineKind::Mark => "mark",
            LineKind::Seam => "seam",
            LineKind::Cut => "cut",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub kind: LineKind,
    pub points: Vec<P2>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub at: P2,
    pub text: String,
}

/// A named stretch of the outline, such as the seam edge of a cylinder,
/// running anticlockwise from `start` to `end`.
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub name: String,
    pub start: P2,
    pub end: P2,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub name: String,
    /// The closed cut line, anticlockwise.
    pub outline: Vec<P2>,
    pub lines: Vec<Line>,
    pub labels: Vec<Label>,
    pub edges: Vec<Edge>,
    /// Closed cut lines inside the outline, such as the hole for a pipe.
    pub holes: Vec<Vec<P2>>,
}

impl Pattern {
    /// A pattern from a cut line, turned anticlockwise if it was given the other way.
    pub fn new(name: impl Into<String>, mut outline: Vec<P2>) -> Pattern {
        if signed_area(&outline) < 0.0 {
            outline.reverse();
        }
        Pattern {
            name: name.into(),
            outline,
            lines: Vec::new(),
            labels: Vec::new(),
            edges: Vec::new(),
            holes: Vec::new(),
        }
    }

    /// A plain rectangle with its corner at the origin.
    pub fn rectangle(name: impl Into<String>, width: f64, height: f64) -> Pattern {
        Pattern::new(
            name,
            vec![
                p2(0.0, 0.0),
                p2(width, 0.0),
                p2(width, height),
                p2(0.0, height),
            ],
        )
    }

    pub fn line(&mut self, kind: LineKind, points: Vec<P2>) {
        self.lines.push(Line { kind, points });
    }

    pub fn label(&mut self, at: P2, text: impl Into<String>) {
        self.labels.push(Label {
            at,
            text: text.into(),
        });
    }

    /// Name the stretch of outline from `start` to `end`, walking anticlockwise.
    pub fn name_edge(&mut self, name: impl Into<String>, start: P2, end: P2) {
        self.edges.push(Edge {
            name: name.into(),
            start,
            end,
        });
    }

    /// Name the four edges of a strip laid out between two rails, `a` from
    /// its first point to its last and `b` the same. `names` are the edges
    /// along rail a, across the far end, along rail b and across the near
    /// end. A rail of one point, the apex of a cone, has no edge of its own.
    pub fn name_strip(&mut self, a: (P2, P2), b: (P2, P2), names: [&str; 4]) {
        let [rail_a, far, rail_b, near] = names;
        // Laid out forwards, rail a runs ahead of rail b round the outline; if
        // the outline was turned round, rail b comes straight after a's start.
        let n = self.outline.len().max(1);
        let ahead = |from: P2, to: P2| (self.nearest(to) + n - self.nearest(from)) % n;
        let anticlockwise = ahead(a.0, a.1) < ahead(a.0, b.0);
        let (a0, a1, b0, b1) = if anticlockwise {
            (a.0, a.1, b.0, b.1)
        } else {
            (a.1, a.0, b.1, b.0)
        };
        let (far, near) = if anticlockwise {
            (far, near)
        } else {
            (near, far)
        };
        self.name_edge(rail_a, a0, a1);
        self.name_edge(far, a1, b1);
        if b0 != b1 {
            self.name_edge(rail_b, b1, b0);
        }
        self.name_edge(near, b0, a0);
    }

    pub fn edge(&self, name: &str) -> Option<&Edge> {
        self.edges.iter().find(|e| e.name == name)
    }

    fn nearest(&self, p: P2) -> usize {
        let mut best = (0, f64::INFINITY);
        for (i, q) in self.outline.iter().enumerate() {
            let d = q.dist(p);
            if d < best.1 {
                best = (i, d);
            }
        }
        best.0
    }

    /// The outline points of a named edge, in order, and the index of the first.
    pub fn edge_points(&self, name: &str) -> Option<(usize, Vec<P2>)> {
        let e = self.edge(name)?;
        let n = self.outline.len();
        if n == 0 {
            return None;
        }
        let (i, j) = (self.nearest(e.start), self.nearest(e.end));
        let count = (j + n - i) % n + 1;
        Some((i, (0..count).map(|k| self.outline[(i + k) % n]).collect()))
    }

    /// Replace the points of a named edge, its first and last included, with
    /// `points`, and move the edge to run along them.
    pub fn replace_edge(&mut self, name: &str, points: Vec<P2>) -> bool {
        let Some((i, old)) = self.edge_points(name) else {
            return false;
        };
        if points.len() < 2 {
            return false;
        }
        let n = self.outline.len();
        let mut rest: Vec<P2> = (old.len()..n).map(|k| self.outline[(i + k) % n]).collect();
        let (start, end) = (points[0], points[points.len() - 1]);
        let mut outline = points;
        outline.append(&mut rest);
        self.outline = outline;
        if let Some(e) = self.edges.iter_mut().find(|e| e.name == name) {
            e.start = start;
            e.end = end;
        }
        true
    }

    /// The area of sheet the pattern takes, in square millimetres.
    /// Cut a hole inside the outline.
    pub fn hole(&mut self, points: Vec<P2>) {
        self.holes.push(points);
    }

    /// The area of metal in the blank: the outline less its holes.
    pub fn area(&self) -> f64 {
        let holes: f64 = self.holes.iter().map(|h| signed_area(h).abs()).sum();
        signed_area(&self.outline).abs() - holes
    }

    /// The length of cut around the outline.
    pub fn cut_length(&self) -> f64 {
        let open: f64 = self
            .lines
            .iter()
            .filter(|l| l.kind == LineKind::Cut)
            .map(|l| crate::geom::path_length(&l.points))
            .sum();
        perimeter(&self.outline) + self.holes.iter().map(|h| perimeter(h)).sum::<f64>() + open
    }

    pub fn bounds(&self) -> Bounds {
        Bounds::of(&self.outline).unwrap_or(Bounds {
            min: P2::default(),
            max: P2::default(),
        })
    }

    /// Apply a change to every point of the pattern.
    pub fn map(&mut self, f: impl Fn(P2) -> P2) {
        for p in &mut self.outline {
            *p = f(*p);
        }
        for l in &mut self.lines {
            for p in &mut l.points {
                *p = f(*p);
            }
        }
        for l in &mut self.labels {
            l.at = f(l.at);
        }
        for h in &mut self.holes {
            for p in h {
                *p = f(*p);
            }
        }
        for e in &mut self.edges {
            e.start = f(e.start);
            e.end = f(e.end);
        }
    }

    pub fn translate(&mut self, by: P2) {
        self.map(|p| p + by);
    }

    /// Turn the pattern anticlockwise about the origin.
    pub fn rotate(&mut self, deg: f64) {
        self.map(|p| p.rotate(deg));
    }

    /// Move the pattern so the corner of its bounds sits at the origin.
    pub fn to_origin(&mut self) {
        let b = self.bounds();
        self.translate(-b.min);
    }

    /// Mirror the pattern left to right, for the other hand of a part.
    pub fn mirror(&mut self) {
        self.map(|p| p2(-p.x, p.y));
        self.outline.reverse();
        for e in &mut self.edges {
            std::mem::swap(&mut e.start, &mut e.end);
        }
        self.to_origin();
    }
}
