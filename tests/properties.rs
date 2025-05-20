//! Properties that hold for any input, checked over many seeded random cases.

use seamwright::bend::Bend;
use seamwright::cone::Cone;
use seamwright::geom::{p2, p3, signed_area, P2, P3};
use seamwright::hull::{convex_hull, min_rectangle};
use seamwright::job::Piece;
use seamwright::nest::{nest, Stock};
use seamwright::oblique::Oblique;
use seamwright::pattern::Pattern;
use seamwright::profile::{Dimensions, Profile};
use seamwright::seam::extend_edge;
use seamwright::unfold::{shortest_diagonals, unfold, Step};
use seamwright::units::{format_fraction, parse_length, parse_number, Unit, MM_PER_INCH};

/// A small, fixed generator so every run checks the same cases.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        let u = (self.next() >> 11) as f64 / (1u64 << 53) as f64;
        lo + (hi - lo) * u
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const CASES: usize = 200;

fn triangle_area(a: P3, b: P3, c: P3) -> f64 {
    (b - a).cross(c - a).len() / 2.0
}

#[test]
fn unfolding_keeps_every_length_and_the_area() {
    let mut rng = Rng(0x5EA3_0001);
    for case in 0..CASES {
        let na = 2 + rng.below(20);
        let nb = 1 + rng.below(20);
        let a: Vec<P3> = (0..na)
            .map(|i| {
                p3(
                    i as f64 * rng.range(5.0, 40.0),
                    rng.range(-20.0, 20.0),
                    rng.range(-5.0, 5.0),
                )
            })
            .collect();
        let lift = rng.range(30.0, 300.0);
        let b: Vec<P3> = (0..nb)
            .map(|i| {
                p3(
                    i as f64 * rng.range(5.0, 40.0),
                    rng.range(-20.0, 20.0),
                    lift + rng.range(-5.0, 5.0),
                )
            })
            .collect();
        let steps = shortest_diagonals(&a, &b);
        let f = unfold(&a, &b, &steps).unwrap();
        let (mut i, mut j) = (0, 0);
        let mut area3 = 0.0;
        let mut area2 = 0.0;
        let mut behind: Option<P2> = None;
        for s in &steps {
            let (pa, pb) = (a[i], b[j]);
            let (fa, fb) = (f.a[i], f.b[j]);
            match s {
                Step::A => i += 1,
                Step::B => j += 1,
            }
            let (pc, fc) = match s {
                Step::A => (a[i], f.a[i]),
                Step::B => (b[j], f.b[j]),
            };
            // Each triangle lies over the shared side from the one before, so
            // the strip lies flat without folding back on itself.
            let side = (fb - fa).cross(fc - fa);
            if let Some(r) = behind {
                let before = (fb - fa).cross(r - fa);
                assert!(side * before <= 1e-9, "case {case}: the strip folds back");
            }
            behind = Some(match s {
                Step::A => fa,
                Step::B => fb,
            });
            area3 += triangle_area(pa, pb, pc);
            area2 += signed_area(&[fa, fb, fc]).abs();
            for (x, y, fx, fy) in [(pa, pc, fa, fc), (pb, pc, fb, fc), (pa, pb, fa, fb)] {
                assert!(
                    (x.dist(y) - fx.dist(fy)).abs() < 1e-6,
                    "case {case}: a length changed"
                );
            }
        }
        assert!(
            (area3 - area2).abs() < 1e-6 * area3.max(1.0),
            "case {case}: {area3} {area2}"
        );
    }
}

#[test]
fn an_oblique_cone_with_no_offset_unrolls_like_a_right_one() {
    let mut rng = Rng(0x5EA3_0002);
    for case in 0..CASES / 4 {
        let base = rng.range(50.0, 2000.0);
        let top = if rng.below(3) == 0 {
            0.0
        } else {
            rng.range(10.0, base * 0.9)
        };
        let height = rng.range(20.0, 1500.0);
        let right = Cone::new(base, top, height).unwrap();
        let oblique = Oblique::new(base, top, height, P2::default()).unwrap();
        let st = oblique.stations();
        for s in &st {
            assert!((s.length - right.slant()).abs() < 1e-6, "case {case}");
        }
        let flat = oblique.flat().unwrap();
        let area = signed_area(&flat.outline()).abs();
        assert!(area <= right.surface_area() * (1.0 + 1e-9), "case {case}");
        assert!(
            area >= right.surface_area() * 0.995,
            "case {case}: {area} {}",
            right.surface_area()
        );
    }
}

#[test]
fn cone_patterns_hold_the_surface() {
    let mut rng = Rng(0x5EA3_0003);
    for case in 0..CASES {
        let base = rng.range(20.0, 3000.0);
        let top = if rng.below(4) == 0 {
            0.0
        } else {
            rng.range(1.0, base * 0.95)
        };
        let mut c = Cone::new(base, top, rng.range(5.0, 2000.0)).unwrap();
        c.pieces = 1 + rng.below(4);
        let area: f64 = c.patterns("c").iter().map(|p| p.area()).sum();
        let s = c.surface_area();
        assert!(area <= s * (1.0 + 1e-9), "case {case}");
        assert!(area >= s * 0.99, "case {case}: {area} {s}");
        assert!(c.sector_angle() > 0.0 && c.sector_angle() < 360.0);
        assert!(c.outer_chord() <= 2.0 * c.outer_radius() + 1e-9);
    }
}

#[test]
fn a_bend_balances() {
    let mut rng = Rng(0x5EA3_0004);
    for _ in 0..CASES {
        let b = Bend::new(
            rng.range(1.0, 179.0),
            rng.range(0.0, 20.0),
            rng.range(0.3, 12.0),
            rng.range(0.0, 1.0),
        )
        .unwrap();
        assert!((b.deduction() + b.allowance() - 2.0 * b.outside_setback()).abs() < 1e-9);
        assert!(b.inside_arc() <= b.allowance() + 1e-12);
        assert!(b.allowance() <= b.outside_arc() + 1e-12);
    }
}

#[test]
fn a_profile_blank_is_its_flats_and_bends() {
    let mut rng = Rng(0x5EA3_0005);
    for case in 0..CASES {
        let n = 1 + rng.below(6);
        let legs: Vec<f64> = (0..n + 1).map(|_| rng.range(40.0, 200.0)).collect();
        let angles: Vec<f64> = (0..n)
            .map(|_| rng.range(10.0, 135.0) * if rng.below(2) == 0 { 1.0 } else { -1.0 })
            .collect();
        let p = Profile::new(legs.clone(), angles).unwrap();
        let t = rng.range(0.5, 3.0);
        let r = rng.range(0.0, 4.0);
        let dims = if rng.below(2) == 0 {
            Dimensions::Outside
        } else {
            Dimensions::Inside
        };
        let blank = p.blank(r, t, dims, |_| 0.42).unwrap();
        let flats: f64 = blank.flats.iter().sum();
        let bends: f64 = blank.bends.iter().map(|b| b.allowance).sum();
        assert!((blank.length - flats - bends).abs() < 1e-9, "case {case}");
        let mut last = 0.0;
        for b in &blank.bends {
            assert!(b.start >= last - 1e-9 && b.start <= b.center && b.center <= b.end);
            last = b.end;
        }
        assert!(last <= blank.length + 1e-9);
    }
}

#[test]
fn nesting_never_overlaps_and_keeps_every_blank() {
    let mut rng = Rng(0x5EA3_0006);
    for case in 0..CASES / 4 {
        let mut stock = Stock::new(rng.range(1200.0, 3000.0), rng.range(800.0, 1500.0)).unwrap();
        stock.gap = rng.range(0.0, 8.0);
        stock.margin = rng.range(0.0, 20.0);
        let kinds = 1 + rng.below(8);
        let pieces: Vec<Piece> = (0..kinds)
            .map(|k| {
                let mut pattern = Pattern::rectangle(
                    format!("p{k}"),
                    rng.range(50.0, 700.0),
                    rng.range(50.0, 700.0),
                );
                pattern.rotate(rng.range(0.0, 90.0));
                Piece {
                    part: format!("p{k}"),
                    pattern,
                    quantity: 1 + rng.below(5),
                    template: false,
                }
            })
            .collect();
        let n = nest(&pieces, stock).unwrap();
        let wanted: usize = pieces.iter().map(|p| p.quantity).sum();
        assert_eq!(n.placed(), wanted, "case {case}");
        for s in &n.sheets {
            for (i, a) in s.placements.iter().enumerate() {
                let ab = a.pattern.bounds();
                assert!(
                    ab.min.x >= stock.margin - 1e-6
                        && ab.max.x <= stock.width - stock.margin + 1e-6,
                    "case {case}"
                );
                assert!(
                    ab.min.y >= stock.margin - 1e-6
                        && ab.max.y <= stock.height - stock.margin + 1e-6,
                    "case {case}"
                );
                for b in &s.placements[i + 1..] {
                    let bb = b.pattern.bounds();
                    let apart = ab.max.x + stock.gap <= bb.min.x + 1e-6
                        || bb.max.x + stock.gap <= ab.min.x + 1e-6
                        || ab.max.y + stock.gap <= bb.min.y + 1e-6
                        || bb.max.y + stock.gap <= ab.min.y + 1e-6;
                    assert!(
                        apart,
                        "case {case}: {} and {} touch",
                        a.pattern.name, b.pattern.name
                    );
                }
            }
        }
        assert!(n.utilisation() > 0.0 && n.utilisation() <= 1.0);
    }
}

#[test]
fn the_hull_holds_every_point() {
    let mut rng = Rng(0x5EA3_0007);
    for case in 0..CASES {
        let pts: Vec<P2> = (0..3 + rng.below(40))
            .map(|_| p2(rng.range(-100.0, 100.0), rng.range(-100.0, 100.0)))
            .collect();
        let h = convex_hull(&pts);
        let n = h.len();
        for i in 0..n {
            let (a, b) = (h[i], h[(i + 1) % n]);
            for p in &pts {
                assert!(
                    (b - a).cross(*p - a) >= -1e-9,
                    "case {case}: a point lies outside"
                );
            }
        }
        let fit = min_rectangle(&pts).unwrap();
        assert!(fit.width >= fit.height);
        assert!(fit.area() >= signed_area(&h) - 1e-6, "case {case}");
    }
}

#[test]
fn fractions_read_back_within_half_a_step() {
    let mut rng = Rng(0x5EA3_0008);
    for _ in 0..CASES {
        let inches = rng.range(-50.0, 50.0);
        for d in [2u32, 4, 8, 16, 32] {
            let text = format_fraction(inches * MM_PER_INCH, d);
            let back = parse_number(&text).unwrap();
            assert!(
                (back - inches).abs() <= 0.5 / d as f64 + 1e-12,
                "{inches} {text}"
            );
            let mm = parse_length(&format!("{text}in"), Unit::Mm).unwrap();
            assert!((mm / MM_PER_INCH - back).abs() < 1e-9);
        }
    }
}

#[test]
fn an_allowance_adds_a_strip() {
    let mut rng = Rng(0x5EA3_0009);
    for case in 0..CASES {
        let (w, h) = (rng.range(10.0, 1000.0), rng.range(10.0, 1000.0));
        let mut p = Pattern::rectangle("r", w, h);
        p.name_edge("top", p2(w, h), p2(0.0, h));
        p.rotate(rng.range(-180.0, 180.0));
        p.translate(p2(rng.range(-50.0, 50.0), rng.range(-50.0, 50.0)));
        let d = rng.range(1.0, 40.0);
        let before = p.area();
        extend_edge(&mut p, "top", d).unwrap();
        assert!(
            (p.area() - before - d * w).abs() < 1e-6 * before.max(1.0),
            "case {case}"
        );
    }
}
