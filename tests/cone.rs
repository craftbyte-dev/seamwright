use seamwright::cone::Cone;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn a_cone_that_unrolls_to_a_half_circle() {
    // Radius 100, height 100 root 3: the side is 200, twice the radius, so the
    // pattern is half a circle.
    let c = Cone::new(200.0, 0.0, 100.0 * 3f64.sqrt()).unwrap();
    assert!(near(c.outer_radius(), 200.0, 1e-9));
    assert_eq!(c.inner_radius(), 0.0);
    assert!(near(c.sector_angle(), 180.0, 1e-9));
    assert!(near(c.side_angle(), 60.0, 1e-9));
    assert!(near(c.surface_area(), PI * 100.0 * 200.0, 1e-6));
    assert!(near(c.outer_chord(), 400.0, 1e-9));
    let p = &c.patterns("hood")[0];
    assert!(near(p.bounds().width(), 400.0, 1e-9));
    assert!(near(p.bounds().height(), 200.0, 1e-9));
    assert!(near(p.area(), c.surface_area(), c.surface_area() * 2e-3));
}

#[test]
fn a_frustum() {
    let c = Cone::new(200.0, 100.0, 50.0 * 3f64.sqrt()).unwrap();
    assert!(near(c.apex_height(), 100.0 * 3f64.sqrt(), 1e-9));
    assert!(near(c.outer_radius(), 200.0, 1e-9));
    assert!(near(c.inner_radius(), 100.0, 1e-9));
    assert!(near(c.slant(), 100.0, 1e-9));
    assert!(near(c.sector_angle(), 180.0, 1e-9));
    let p = &c.patterns("reducer")[0];
    assert!(near(
        p.area(),
        PI * 150.0 * 100.0,
        PI * 150.0 * 100.0 * 2e-3
    ));
    assert_eq!(p.lines.len(), 3);
    assert_eq!(p.labels[0].text, "reducer");
}

#[test]
fn upside_down_is_the_same_pattern() {
    let a = Cone::new(300.0, 120.0, 200.0).unwrap();
    let b = Cone::new(120.0, 300.0, 200.0).unwrap();
    assert!(near(a.sector_angle(), b.sector_angle(), 1e-12));
    assert!(near(a.outer_radius(), b.outer_radius(), 1e-12));
    assert!(near(a.surface_area(), b.surface_area(), 1e-9));
}

#[test]
fn a_flat_cone_has_a_wide_sector() {
    // A low hopper: the sector comes close to a full circle.
    let c = Cone::new(1000.0, 0.0, 100.0).unwrap();
    assert!(c.sector_angle() > 350.0, "{}", c.sector_angle());
    let steep = Cone::new(100.0, 0.0, 1000.0).unwrap();
    assert!(steep.sector_angle() < 20.0);
}

#[test]
fn big_cones_in_pieces() {
    let mut c = Cone::new(2000.0, 800.0, 600.0).unwrap();
    let whole = c.patterns("bin")[0].area();
    c.pieces = 3;
    let parts = c.patterns("bin");
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[1].name, "bin 2 of 3");
    let sum: f64 = parts.iter().map(|p| p.area()).sum();
    // Each piece has the full count of points along a third of the arc, so the
    // pieces follow the curve closer than the whole does.
    let true_area = c.surface_area();
    assert!(near(sum, true_area, true_area * 2e-4), "{sum} {true_area}");
    assert!(
        near(whole, true_area, true_area * 2e-3),
        "{whole} {true_area}"
    );
    assert!((true_area - sum).abs() < (true_area - whole).abs());
    assert!(parts.iter().all(|p| p.bounds().min.x.abs() < 1e-9));
    let one = c.outer_chord();
    c.pieces = 1;
    assert!(one < c.outer_chord());
}

#[test]
fn bad_cones() {
    assert!(Cone::new(0.0, 0.0, 10.0).is_err());
    assert!(Cone::new(100.0, -1.0, 10.0).is_err());
    assert!(Cone::new(100.0, 50.0, 0.0).is_err());
    let e = Cone::new(100.0, 100.0, 10.0).unwrap_err();
    assert_eq!(
        e.to_string(),
        "cone: top and base are the same size: that is a cylinder"
    );
}
