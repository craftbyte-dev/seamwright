use seamwright::cylinder::{Cut, Cylinder, Diameter};
use seamwright::geom::p2;
use seamwright::pattern::{LineKind, Pattern};
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn mean_diameter() {
    assert_eq!(Diameter::Inside(200.0).mean(2.0), 202.0);
    assert_eq!(Diameter::Outside(200.0).mean(2.0), 198.0);
    assert_eq!(Diameter::Mean(200.0).mean(2.0), 200.0);
}

#[test]
fn square_cut_cylinder_is_a_rectangle() {
    let c = Cylinder::new(100.0, Cut::square(0.0), Cut::square(300.0)).unwrap();
    let p = c.pattern("duct");
    let b = p.bounds();
    assert!(near(b.width(), 100.0 * PI, 1e-9));
    assert!(near(b.height(), 300.0, 1e-9));
    assert!(near(p.area(), 100.0 * PI * 300.0, 1e-6));
    assert_eq!(c.shortest(), 300.0);
    assert_eq!(c.longest(), 300.0);
    assert_eq!(p.name, "duct");
    assert_eq!(p.lines.len(), 3);
    assert!(p.lines.iter().all(|l| l.kind == LineKind::Mark));
}

#[test]
fn mitred_end_for_a_two_piece_elbow() {
    // Each half of a 90 degree two piece elbow is cut at 45 degrees.
    let c = Cylinder::new(
        200.0,
        Cut::square(0.0),
        Cut {
            height: 150.0,
            tilt: 45.0,
        },
    )
    .unwrap();
    assert!(near(c.longest(), 250.0, 1e-9));
    assert!(near(c.shortest(), 50.0, 1e-9));
    let p = c.pattern("half");
    assert!(near(p.bounds().height(), 250.0, 1e-9));
    // The wave averages out: the area is that of the square cut at mid height.
    assert!(near(
        p.area(),
        200.0 * PI * 150.0,
        200.0 * PI * 150.0 * 1e-3
    ));
}

#[test]
fn seam_on_the_short_side() {
    let mut c = Cylinder::new(
        200.0,
        Cut::square(0.0),
        Cut {
            height: 150.0,
            tilt: 45.0,
        },
    )
    .unwrap();
    c.seam = 180.0;
    let p = c.pattern("half");
    // With the seam at the short side both ends of the blank are 50 tall.
    let left: Vec<_> = p.outline.iter().filter(|q| q.x.abs() < 1e-9).collect();
    assert!(left.iter().any(|q| near(q.y, 50.0, 1e-9)), "{left:?}");
    c.seam = 0.0;
    let p = c.pattern("half");
    let left: Vec<_> = p.outline.iter().filter(|q| q.x.abs() < 1e-9).collect();
    assert!(left.iter().any(|q| near(q.y, 250.0, 1e-9)), "{left:?}");
}

#[test]
fn both_ends_cut() {
    let c = Cylinder::new(
        100.0,
        Cut {
            height: 0.0,
            tilt: -22.5,
        },
        Cut {
            height: 120.0,
            tilt: 22.5,
        },
    )
    .unwrap();
    let rise = 50.0 * 22.5f64.to_radians().tan();
    assert!(near(c.longest(), 120.0 + 2.0 * rise, 1e-9));
    assert!(near(c.shortest(), 120.0 - 2.0 * rise, 1e-9));
}

#[test]
fn bad_cylinders() {
    assert!(Cylinder::new(0.0, Cut::square(0.0), Cut::square(10.0)).is_err());
    assert!(Cylinder::new(
        100.0,
        Cut::square(0.0),
        Cut {
            height: 10.0,
            tilt: 90.0
        }
    )
    .is_err());
    let e = Cylinder::new(
        100.0,
        Cut::square(0.0),
        Cut {
            height: 40.0,
            tilt: 45.0,
        },
    )
    .unwrap_err();
    assert_eq!(
        e.to_string(),
        "cylinder: the cuts cross: the shortest side is -10.00 long"
    );
}

#[test]
fn pattern_handling() {
    let mut p = Pattern::new(
        "r",
        vec![p2(0.0, 0.0), p2(0.0, 5.0), p2(10.0, 5.0), p2(10.0, 0.0)],
    );
    // Given clockwise, stored anticlockwise.
    assert_eq!(p.outline[0], p2(10.0, 0.0));
    assert_eq!(p.outline[1], p2(10.0, 5.0));
    assert_eq!(p.area(), 50.0);
    assert_eq!(p.cut_length(), 30.0);
    p.label(p2(5.0, 2.5), "A");
    p.line(LineKind::Bend, vec![p2(5.0, 0.0), p2(5.0, 5.0)]);
    p.rotate(90.0);
    assert!(near(p.bounds().width(), 5.0, 1e-9));
    p.to_origin();
    assert!(near(p.bounds().min.x, 0.0, 1e-9) && near(p.bounds().min.y, 0.0, 1e-9));
    assert!(near(p.labels[0].at.x, 2.5, 1e-9));
    let before = p.area();
    p.mirror();
    assert!(near(p.area(), before, 1e-9));
    assert!(near(p.labels[0].at.x, 2.5, 1e-9));
    let r = Pattern::rectangle("blank", 30.0, 20.0);
    assert_eq!(r.area(), 600.0);
    assert_eq!(r.bounds().max, p2(30.0, 20.0));
    assert_eq!(Pattern::new("empty", vec![]).bounds().width(), 0.0);
    assert_eq!(LineKind::Seam.name(), "seam");
}

#[test]
fn a_big_pipe_in_panels() {
    let mut c = Cylinder::new(
        1000.0,
        Cut::square(0.0),
        Cut {
            height: 800.0,
            tilt: 20.0,
        },
    )
    .unwrap();
    let whole = c.pattern("stack").area();
    c.pieces = 3;
    let panels = c.patterns("stack");
    assert_eq!(panels.len(), 3);
    assert_eq!(panels[2].name, "stack 3 of 3");
    let sum: f64 = panels.iter().map(|p| p.area()).sum();
    assert!(near(sum, whole, whole * 1e-9), "{sum} {whole}");
    for p in &panels {
        assert!(near(p.bounds().width(), 1000.0 * PI / 3.0, 1e-9));
        assert!(p.edge_points("seam start").is_some() && p.edge_points("seam end").is_some());
        assert!(p.lines.is_empty());
    }
    // The panels follow the wave round: the first and last differ on a slant cut.
    assert!((panels[0].bounds().height() - panels[1].bounds().height()).abs() > 1.0);
    c.pieces = 1;
    assert_eq!(c.patterns("stack").len(), 1);
}
