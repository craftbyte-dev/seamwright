use seamwright::geom::{p2, signed_area};
use seamwright::hopper::Hopper;
use seamwright::pattern::LineKind;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn straight_sides_fold_square() {
    let h = Hopper::new((400.0, 300.0), (400.0, 300.0), 200.0).unwrap();
    for c in h.corners() {
        assert!(near(c.bend, 90.0, 1e-9), "{c:?}");
        assert!(near(c.length, 200.0, 1e-9));
    }
    assert!(h.slopes().iter().all(|s| near(*s, 0.0, 1e-9)));
    let flat = h.flat().unwrap();
    assert!(near(flat.a[4].x, 1400.0, 1e-9) && near(flat.a[4].y, 0.0, 1e-9));
}

#[test]
fn a_square_hopper_is_the_same_all_round() {
    let h = Hopper::new((1000.0, 1000.0), (300.0, 300.0), 600.0).unwrap();
    let c = h.corners();
    for k in 1..4 {
        assert!(near(c[k].bend, c[0].bend, 1e-9));
        assert!(near(c[k].length, c[0].length, 1e-9));
    }
    // Each side slopes atan(350 / 600) from upright.
    let s = h.slopes();
    assert!(near(s[0], (350f64 / 600.0).atan().to_degrees(), 1e-9));
    // The corners of a steep sided hopper fold nearly square, a flat one less.
    assert!(c[0].bend < 90.0 && c[0].bend > 60.0, "{}", c[0].bend);
    let flat = Hopper::new((1000.0, 1000.0), (300.0, 300.0), 50.0).unwrap();
    assert!(flat.corners()[0].bend < 20.0, "{}", flat.corners()[0].bend);
}

#[test]
fn the_pattern_holds_four_trapezoids() {
    let h = Hopper::new((800.0, 600.0), (300.0, 200.0), 400.0).unwrap();
    let p = h.pattern("bin").unwrap();
    let slant = |a: f64, b: f64| ((a - b) / 2.0).hypot(400.0);
    let area = 2.0 * (800.0 + 300.0) / 2.0 * slant(600.0, 200.0)
        + 2.0 * (600.0 + 200.0) / 2.0 * slant(800.0, 300.0);
    assert!(near(p.area(), area, 1e-6), "{} {area}", p.area());
    let bends: Vec<_> = p
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Bend)
        .collect();
    assert_eq!(bends.len(), 3);
    assert_eq!(p.labels.len(), 3);
    assert_eq!(p.edge_points("bottom").unwrap().1.len(), 5);
    let sides = h.sides("bin").unwrap();
    let sum: f64 = sides.iter().map(|s| s.area()).sum();
    assert!(near(sum, area, 1e-6));
    assert_eq!(sides[2].name, "bin side 3");
}

#[test]
fn an_offset_top() {
    let mut h = Hopper::new((600.0, 600.0), (200.0, 200.0), 300.0).unwrap();
    h.offset = p2(200.0, 0.0);
    let s = h.slopes();
    // The +x side stands upright; the -x side leans the furthest.
    assert!(near(s[0], 0.0, 1e-9), "{s:?}");
    assert!(s[2] > s[1]);
    let c = h.corners();
    assert!(near(c[0].length, c[1].length, 1e-9));
    assert!(c[2].length > c[0].length);
    let f = h.flat().unwrap();
    assert!(signed_area(&f.outline()) > 0.0);
}

#[test]
fn bad_hoppers() {
    assert!(Hopper::new((0.0, 1.0), (1.0, 1.0), 1.0).is_err());
    let e = Hopper::new((1.0, 1.0), (1.0, 1.0), 0.0).unwrap_err();
    assert_eq!(e.to_string(), "hopper: height must be above zero");
}
