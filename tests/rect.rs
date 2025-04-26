use seamwright::rect::RectElbow;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn a_radius_elbow_in_four_pieces() {
    let e = RectElbow::new(400.0, 300.0, 200.0, 90.0).unwrap();
    assert_eq!(e.heel(), 600.0);
    assert!(near(e.radius_ratio(), 1.0, 1e-12));
    let p = e.pieces("elbow");
    let names: Vec<_> = p.iter().map(|(x, q)| (x.name.as_str(), *q)).collect();
    assert_eq!(
        names,
        [("elbow cheek", 2), ("elbow throat", 1), ("elbow heel", 1)]
    );
    assert!(near(e.throat_length(), 200.0 * PI / 2.0, 1e-9));
    assert!(near(e.heel_length(), 600.0 * PI / 2.0, 1e-9));
    let heel = &p[2].0;
    assert!(near(heel.bounds().width(), 300.0 * PI, 1e-9));
    assert!(near(heel.bounds().height(), 300.0, 1e-9));
}

#[test]
fn the_cheek_is_a_quarter_ring() {
    let e = RectElbow::new(400.0, 300.0, 200.0, 90.0).unwrap();
    let c = e.cheek("cheek");
    let ring = PI / 4.0 * (600.0 * 600.0 - 200.0 * 200.0);
    assert!(near(c.area(), ring, ring * 1e-3), "{} {ring}", c.area());
    assert!(near(c.bounds().width(), 600.0, 1e-9));
    assert!(near(c.bounds().height(), 600.0, 1e-9));
    let names: Vec<_> = c.edges.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["heel", "end", "throat", "start"]);
    assert_eq!(c.edge_points("heel").unwrap().1.len(), 49);
    assert_eq!(c.edge_points("start").unwrap().1.len(), 2);
}

#[test]
fn tangents_lengthen_every_piece() {
    let mut e = RectElbow::new(300.0, 250.0, 150.0, 45.0).unwrap();
    let plain = e.cheek("c").area();
    e.tangent = 50.0;
    let c = e.cheek("c");
    assert!(near(c.area(), plain + 2.0 * 50.0 * 300.0, plain * 1e-3));
    assert_eq!(c.lines.len(), 2);
    assert_eq!(c.edge_points("heel").unwrap().1.len(), 51);
    assert!(near(e.throat_length(), 150.0 * PI / 4.0 + 100.0, 1e-9));
    let p = e.pieces("e");
    assert_eq!(p[1].0.lines.len(), 2);
    let start = p[1].0.edge_points("start").unwrap().1;
    assert_eq!(start.len(), 2);
}

#[test]
fn a_sharp_throat() {
    // No throat radius: the cheek is a quarter circle and there is no throat strip.
    let e = RectElbow::new(300.0, 200.0, 0.0, 90.0).unwrap();
    let p = e.pieces("square");
    assert_eq!(p.len(), 2);
    assert!(near(p[0].0.area(), PI / 4.0 * 300.0 * 300.0, 100.0));
    assert!(near(e.radius_ratio(), 0.5, 1e-12));
    let mut e = e;
    e.tangent = 40.0;
    assert_eq!(e.pieces("square").len(), 3);
}

#[test]
fn bad_rectangular_elbows() {
    assert!(RectElbow::new(0.0, 100.0, 100.0, 90.0).is_err());
    assert!(RectElbow::new(100.0, 100.0, -1.0, 90.0).is_err());
    let e = RectElbow::new(100.0, 100.0, 100.0, 200.0).unwrap_err();
    assert_eq!(
        e.to_string(),
        "rectangular elbow: a turn of 200 degrees is not between 0 and 180"
    );
}
