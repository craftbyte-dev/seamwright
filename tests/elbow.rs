use seamwright::elbow::Elbow;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn five_piece_ninety() {
    let e = Elbow::new(300.0, 450.0, 90.0, 5).unwrap();
    assert!(near(e.joint_angle(), 22.5, 1e-12));
    assert!(near(e.cut_angle(), 11.25, 1e-12));
    let t = 11.25f64.to_radians().tan();
    assert!(near(e.full_length(), 900.0 * t, 1e-9));
    assert!(near(e.half_length(), 450.0 * t, 1e-9));
    let g = e.gores("duct").unwrap();
    assert_eq!(g.len(), 2);
    assert_eq!((g[0].quantity, g[1].quantity), (2, 3));
    assert!(near(g[1].heel, 2.0 * 600.0 * t, 1e-9));
    assert!(near(g[1].throat, 2.0 * 300.0 * t, 1e-9));
    assert!(near(g[0].heel, 600.0 * t, 1e-9));
    assert!(near(g[0].throat, 300.0 * t, 1e-9));
    assert_eq!(g[0].pattern.name, "duct end");
    assert_eq!(g[1].pattern.name, "duct middle");
}

#[test]
fn the_polygon_runs_a_little_longer_than_the_arc() {
    let e = Elbow::new(200.0, 300.0, 90.0, 5).unwrap();
    let arc = 300.0 * PI / 2.0;
    assert!(e.centreline() > arc);
    assert!(e.centreline() < arc * 1.02);
    // More pieces follow the arc closer.
    let fine = Elbow::new(200.0, 300.0, 90.0, 9).unwrap();
    assert!(fine.centreline() - arc < e.centreline() - arc);
}

#[test]
fn the_gores_hold_the_whole_surface() {
    let mut e = Elbow::new(250.0, 375.0, 60.0, 4).unwrap();
    e.tangent = 50.0;
    let g = e.gores("e").unwrap();
    let area: f64 = g.iter().map(|x| x.pattern.area() * x.quantity as f64).sum();
    let surface = PI * 250.0 * e.centreline();
    assert!(near(area, surface, surface * 1e-9), "{area} {surface}");
    assert!(near(
        g[0].throat - g[0].heel,
        -2.0 * 125.0 * 10f64.to_radians().tan(),
        1e-9
    ));
}

#[test]
fn a_two_piece_mitre() {
    let e = Elbow::new(100.0, 100.0, 90.0, 2).unwrap();
    assert_eq!(e.joint_angle(), 90.0);
    let g = e.gores("mitre").unwrap();
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].quantity, 2);
    assert!(near(g[0].heel, 150.0, 1e-9));
    assert!(near(g[0].throat, 50.0, 1e-9));
}

#[test]
fn a_tight_radius_closes_the_throat() {
    let e = Elbow::new(300.0, 100.0, 90.0, 5).unwrap();
    let err = e.gores("tight").unwrap_err();
    assert_eq!(
        err.to_string(),
        "elbow: the bend radius 100 is too tight for a 300 pipe in 5 pieces: the throat closes up"
    );
    // A straight tangent rescues the end pieces, but not the middle ones.
    let mut e = Elbow::new(300.0, 100.0, 90.0, 2).unwrap();
    e.tangent = 100.0;
    assert!(e.gores("tight").is_ok());
}

#[test]
fn seams_move_round() {
    let mut e = Elbow::new(200.0, 300.0, 90.0, 3).unwrap();
    e.seam = 90.0;
    let g = e.gores("side seam").unwrap();
    let b = g[1].pattern.bounds();
    assert!(near(b.height(), g[1].heel, 1e-6));
}

#[test]
fn bad_elbows() {
    assert!(Elbow::new(0.0, 100.0, 90.0, 3).is_err());
    assert!(Elbow::new(100.0, -1.0, 90.0, 3).is_err());
    assert!(Elbow::new(100.0, 100.0, 0.0, 3).is_err());
    assert!(Elbow::new(100.0, 100.0, 190.0, 3).is_err());
    assert!(Elbow::new(100.0, 100.0, 90.0, 1).is_err());
    let e = Elbow::new(100.0, 100.0, 180.0, 2).unwrap_err();
    assert_eq!(e.to_string(), "elbow: one joint cannot turn 180 degrees");
}

#[test]
fn every_gore_from_one_strip() {
    let e = Elbow::new(250.0, 375.0, 90.0, 5).unwrap();
    let strip = e.strip("bend").unwrap();
    assert_eq!(strip.name, "bend strip");
    let gores: f64 = e
        .gores("bend")
        .unwrap()
        .iter()
        .map(|g| g.pattern.area() * g.quantity as f64)
        .sum();
    // Nothing is lost between the gores: the strip is their area exactly.
    assert!(
        near(strip.area(), gores, gores * 1e-9),
        "{} {gores}",
        strip.area()
    );
    let cuts: Vec<_> = strip
        .lines
        .iter()
        .filter(|l| l.kind == seamwright::pattern::LineKind::Cut)
        .collect();
    assert_eq!(cuts.len(), 4);
    // Neighbouring joints wave opposite ways.
    let rise = 125.0 * 11.25f64.to_radians().tan();
    let first = cuts[0].points[0].y - e.half_length();
    let second = cuts[1].points[0].y - e.half_length() - e.full_length();
    assert!(
        near(first, -second, 1e-9) && near(first.abs(), rise, 1e-9),
        "{first} {second}"
    );
    assert!(strip.cut_length() > 2.0 * (250.0 * PI + e.centreline()) + 4.0 * 250.0 * PI);
}

#[test]
fn a_strip_needs_makeable_gores() {
    let e = Elbow::new(300.0, 100.0, 90.0, 5).unwrap();
    assert!(e.strip("tight").is_err());
    let mitre = Elbow::new(100.0, 100.0, 90.0, 2).unwrap();
    assert_eq!(mitre.strip("m").unwrap().lines.len(), 1);
}
