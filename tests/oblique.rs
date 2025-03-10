use seamwright::cone::Cone;
use seamwright::geom::{p2, signed_area};
use seamwright::oblique::Oblique;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn no_offset_is_a_right_cone() {
    let o = Oblique::new(200.0, 0.0, 100.0 * 3f64.sqrt(), p2(0.0, 0.0)).unwrap();
    let flat = o.flat().unwrap();
    let apex = flat.b[0];
    for p in &flat.a {
        assert!(near(p.dist(apex), 200.0, 1e-9));
    }
    // The ends of the base rail sit half a circle apart round the apex.
    let first = flat.a[0] - apex;
    let last = flat.a[flat.a.len() - 1] - apex;
    let turn = first.angle() - last.angle();
    let chord_angle = 2.0 * (PI / 48.0).sin() * 100.0 / 200.0;
    let polygon_sector = 48.0 * 2.0 * (chord_angle / 2.0).asin().to_degrees();
    assert!(near(turn.abs(), polygon_sector, 1e-6), "{turn}");
    let right = Cone::new(200.0, 0.0, 100.0 * 3f64.sqrt()).unwrap();
    assert!(near(polygon_sector, right.sector_angle(), 0.2));
}

#[test]
fn stations_round_an_oblique_cone() {
    let o = Oblique::new(200.0, 0.0, 300.0, p2(100.0, 0.0)).unwrap();
    let st = o.stations();
    assert_eq!(st.len(), 49);
    // The seam goes on the shortest line, which leans the way the apex does.
    assert_eq!(st[0].angle, 0.0);
    assert!(near(st[0].length, 300.0, 1e-9));
    assert!(near(st[24].angle, 180.0, 1e-9));
    assert!(near(st[24].length, 200.0f64.hypot(300.0), 1e-9));
    assert!(st.iter().all(|s| s.length >= st[0].length - 1e-9));
    assert!(near(st[48].length, st[0].length, 1e-9));
    // The two halves mirror each other.
    for i in 0..=24 {
        assert!(near(st[i].length, st[48 - i].length, 1e-9));
    }
}

#[test]
fn an_offset_frustum_keeps_its_area() {
    let o = Oblique::new(400.0, 200.0, 250.0, p2(60.0, -80.0)).unwrap();
    let flat = o.flat().unwrap();
    let area = signed_area(&flat.outline()).abs();
    // The flat strip has the area of the polygon surface it came from; with
    // forty eight stations that is within a fraction of a percent of the smooth
    // part, which lies between the right frustums on the shortest and longest lines.
    let st = o.stations();
    let short = st.iter().map(|s| s.length).fold(f64::INFINITY, f64::min);
    let long = st.iter().map(|s| s.length).fold(0.0, f64::max);
    assert!(area > PI * 300.0 * short * 0.99, "{area}");
    assert!(area < PI * 300.0 * long, "{area}");
    assert!(near(o.shortest_angle(), p2(60.0, -80.0).angle(), 1e-12));
}

#[test]
fn a_larger_top_leans_the_other_way() {
    let o = Oblique::new(100.0, 300.0, 200.0, p2(0.0, 50.0)).unwrap();
    assert!(near(o.shortest_angle(), -90.0, 1e-12));
    let st = o.stations();
    let min = st.iter().map(|s| s.length).fold(f64::INFINITY, f64::min);
    assert!(near(st[0].length, min, 1e-9));
}

#[test]
fn the_seam_can_be_moved() {
    let mut o = Oblique::new(200.0, 100.0, 150.0, p2(50.0, 0.0)).unwrap();
    o.seam = Some(90.0);
    assert_eq!(o.stations()[0].angle, 90.0);
    let p = o.pattern("offset reducer").unwrap();
    assert_eq!(p.labels[0].text, "offset reducer");
    assert_eq!(p.lines.len(), 11);
    assert!(p.bounds().min.x.abs() < 1e-9 && p.bounds().min.y.abs() < 1e-9);
    o.seam = None;
    let cone = Oblique::new(200.0, 0.0, 150.0, p2(50.0, 0.0)).unwrap();
    let p = cone.pattern("oblique").unwrap();
    assert_eq!(p.outline.len(), 50);
}

#[test]
fn bad_oblique_cones() {
    assert!(Oblique::new(0.0, 10.0, 10.0, p2(0.0, 0.0)).is_err());
    assert!(Oblique::new(10.0, -1.0, 10.0, p2(0.0, 0.0)).is_err());
    assert!(Oblique::new(10.0, 5.0, 0.0, p2(0.0, 0.0)).is_err());
    assert!(Oblique::new(10.0, 5.0, 10.0, p2(f64::NAN, 0.0)).is_err());
}
