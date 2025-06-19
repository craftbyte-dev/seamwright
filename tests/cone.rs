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

#[test]
fn a_top_cut_on_a_slant() {
    let mut c = Cone::new(400.0, 200.0, 300.0).unwrap();
    c.top_tilt = 15.0;
    c.check_tilt().unwrap();
    // Check the reach against the point where the line down the surface
    // meets the plane, worked out in space.
    let (ha, l) = (c.apex_height(), c.outer_radius());
    for k in 0..8 {
        let phi = std::f64::consts::TAU * k as f64 / 8.0;
        let base = (200.0 * phi.cos(), 200.0 * phi.sin(), 0.0);
        let t = 15f64.to_radians().tan();
        // P = base + s (apex - base); z = s ha; x = base.x (1 - s); z = 300 + t x.
        let s = (300.0 + t * base.0) / (ha + t * base.0);
        let p = (base.0 * (1.0 - s), base.1 * (1.0 - s), s * ha);
        let to_apex = (p.0 * p.0 + p.1 * p.1 + (ha - p.2) * (ha - p.2)).sqrt();
        assert!(near(c.top_reach(phi), to_apex, 1e-9), "{k}");
        assert!(c.top_reach(phi) > 0.0 && c.top_reach(phi) < l);
    }
    // The cut is highest toward +x, so the top comes nearest the apex there.
    assert!(c.top_reach(0.0) < c.top_reach(std::f64::consts::PI));
    let p = c.tilted_pattern("reducer").unwrap();
    let names: Vec<_> = p.edges.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["base", "seam end", "top", "seam start"]);
    // The seam is on the short side: both seam edges are the longest lines.
    let (_, start) = p.edge_points("seam start").unwrap();
    assert!(near(
        start[0].dist(start[1]),
        l - c.top_reach(std::f64::consts::PI),
        1e-9
    ));
}

#[test]
fn no_tilt_is_the_plain_frustum() {
    let mut c = Cone::new(400.0, 200.0, 300.0).unwrap();
    let plain = c.patterns("r").remove(0).area();
    assert!(near(c.top_reach(1.0), c.inner_radius(), 1e-9));
    c.top_tilt = 1e-9;
    let tilted = c.tilted_pattern("r").unwrap().area();
    assert!(near(tilted, plain, plain * 1e-6), "{tilted} {plain}");
}

#[test]
fn tilts_that_cannot_be_made() {
    let mut point = Cone::new(400.0, 0.0, 300.0).unwrap();
    point.top_tilt = 10.0;
    assert_eq!(
        point.check_tilt().unwrap_err().to_string(),
        "cone: a tilted top needs a top narrower than the base"
    );
    let mut steep = Cone::new(400.0, 300.0, 50.0).unwrap();
    steep.top_tilt = 60.0;
    assert_eq!(
        steep.tilted_pattern("x").unwrap_err().to_string(),
        "cone: a top tilted 60 degrees runs out of the cone"
    );
    steep.top_tilt = 95.0;
    assert!(steep.check_tilt().is_err());
}
