use seamwright::flashing::Flashing;
use seamwright::geom::{p2, signed_area};
use seamwright::pattern::Pattern;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn the_hole_stretches_up_the_slope() {
    let f = Flashing::new(150.0, 30.0, 100.0, (400.0, 500.0)).unwrap();
    let (a, b) = f.hole_size();
    assert_eq!(a, 150.0);
    assert!(near(b, 150.0 / 30f64.to_radians().cos(), 1e-12));
    let p = f.plate_pattern("plate");
    assert_eq!(p.holes.len(), 1);
    let hole = signed_area(&p.holes[0]).abs();
    let ellipse = PI * 75.0 * b / 2.0;
    assert!(near(hole, ellipse, ellipse * 3e-3), "{hole} {ellipse}");
    assert!(near(p.area(), 400.0 * 500.0 - hole, 1e-6));
    assert!(p.cut_length() > 2.0 * 900.0 + PI * 150.0);
}

#[test]
fn a_flat_roof_takes_a_round_hole() {
    let f = Flashing::new(100.0, 0.0, 80.0, (300.0, 300.0)).unwrap();
    assert_eq!(f.hole_size(), (100.0, 100.0));
    let c = f.collar_pattern("collar").unwrap();
    assert!(near(c.bounds().height(), 80.0, 1e-9));
}

#[test]
fn the_collar_is_shortest_uphill() {
    let f = Flashing::new(200.0, 35.0, 75.0, (500.0, 600.0)).unwrap();
    let c = f.collar_pattern("collar").unwrap();
    let rise = 100.0 * 35f64.to_radians().tan();
    // From 75 on the uphill side to 75 plus twice the rise downhill.
    assert!(near(c.bounds().height(), 75.0 + 2.0 * rise, 1e-9));
    assert!(near(c.bounds().width(), 200.0 * PI, 1e-9));
    let area = 200.0 * PI * (75.0 + rise);
    assert!(near(c.area(), area, area * 1e-9));
    // The seam goes downhill, where the collar is longest.
    let start = c.edge_points("seam start").unwrap().1;
    assert!(near(start[0].dist(start[1]), 75.0 + 2.0 * rise, 1e-9));
}

#[test]
fn holes_move_with_the_pattern_and_draw() {
    let mut p = Pattern::rectangle("plate", 100.0, 100.0);
    p.hole(vec![
        p2(40.0, 40.0),
        p2(60.0, 40.0),
        p2(60.0, 60.0),
        p2(40.0, 60.0),
    ]);
    p.translate(p2(10.0, 0.0));
    assert_eq!(p.holes[0][0], p2(50.0, 40.0));
    assert_eq!(p.area(), 10_000.0 - 400.0);
    assert_eq!(p.cut_length(), 480.0);
    let svg = seamwright::svg::pattern(&p);
    assert!(svg.contains(r#"<polygon class="hole" points="#));
    let dxf = seamwright::dxf::pairs(&seamwright::dxf::pattern(&p));
    let closed_cuts = dxf
        .windows(4)
        .filter(|w| w[0] == (0, "POLYLINE".into()) && w[1] == (8, "CUT".into()))
        .count();
    assert_eq!(closed_cuts, 2);
}

#[test]
fn bad_flashings() {
    assert!(Flashing::new(0.0, 30.0, 100.0, (400.0, 400.0)).is_err());
    assert!(Flashing::new(100.0, 80.0, 100.0, (900.0, 900.0)).is_err());
    let e = Flashing::new(300.0, 45.0, 100.0, (350.0, 500.0)).unwrap_err();
    assert_eq!(
        e.to_string(),
        "flashing: a 350 x 500 plate leaves less than 50 round a 300 x 424 hole"
    );
}
