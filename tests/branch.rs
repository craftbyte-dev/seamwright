use seamwright::branch::Branch;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn an_equal_square_tee() {
    let b = Branch::new(200.0, 200.0, 90.0, 300.0).unwrap();
    assert!(near(b.reach(), 100.0, 1e-9));
    // Every point of the cut lies on both pipes.
    for q in b.intersection() {
        assert!(near(q.y.hypot(q.z), 100.0, 1e-9));
        assert!(near(q.x.hypot(q.y), 100.0, 1e-9));
    }
    let p = b.branch_pattern("tee");
    let bb = p.bounds();
    assert!(near(bb.width(), 200.0 * PI, 1e-9));
    // From the full length at the sides down to 200 over the top of the main.
    assert!(near(bb.height(), 300.0, 1e-9));
    let shortest = p.outline.iter().map(|q| q.y).fold(f64::INFINITY, f64::min);
    assert!(near(shortest, 0.0, 1e-9));
    // The cut on an equal tee is two flat ellipses; on the pattern it is a
    // wave whose area under it is that of the arcs: 4 r squared.
    assert!(near(
        p.area(),
        200.0 * PI * 300.0 - 4.0 * 100.0 * 100.0,
        200.0
    ));
}

#[test]
fn the_hole_in_the_main() {
    let b = Branch::new(200.0, 200.0, 90.0, 300.0).unwrap();
    let h = b.hole("hole");
    let hb = h.bounds();
    // As wide as the branch along the main, and half way round it.
    assert!(near(hb.width(), 200.0, 1e-9));
    assert!(near(hb.height(), 100.0 * PI, 1e-6));
    let small = Branch::new(400.0, 100.0, 90.0, 400.0).unwrap();
    let hb = small.hole("hole").bounds();
    assert!(near(hb.width(), 100.0, 1e-9));
    // Round a 200 radius main, a 50 radius branch spans 2 asin(1/4) of it.
    assert!(near(hb.height(), 200.0 * 2.0 * 0.25f64.asin(), 1e-6));
}

#[test]
fn a_lateral() {
    let b = Branch::new(300.0, 200.0, 45.0, 500.0).unwrap();
    let pts = b.intersection();
    for q in &pts {
        assert!(near(q.y.hypot(q.z), 150.0, 1e-9), "{q:?}");
    }
    // A 45 degree lateral reaches much further up its own axis than a tee.
    let tee = Branch::new(300.0, 200.0, 90.0, 500.0).unwrap();
    assert!(
        b.reach() > tee.reach() * 1.5,
        "{} {}",
        b.reach(),
        tee.reach()
    );
    // Its hole is longer along the main than the branch is wide.
    assert!(b.hole("h").bounds().width() > 200.0 * 1.3);
}

#[test]
fn off_centre_branches() {
    let mut b = Branch::new(300.0, 100.0, 90.0, 300.0).unwrap();
    b.offset = 100.0;
    b.validate().unwrap();
    for q in b.intersection() {
        assert!(near(q.y.hypot(q.z), 150.0, 1e-9));
        assert!(near(q.x.hypot(q.y - 100.0), 50.0, 1e-9));
    }
    // Set off to one side, the hole shifts round the main.
    let h = b.hole("h");
    assert!(h.bounds().center().y > 50.0);
    b.offset = 120.0;
    assert!(b.validate().is_err());
}

#[test]
fn the_branch_pattern_names_its_edges() {
    let b = Branch::new(250.0, 150.0, 60.0, 400.0).unwrap();
    let p = b.branch_pattern("lateral");
    let names: Vec<_> = p.edges.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["foot", "seam end", "end", "seam start"]);
    assert_eq!(p.edge_points("foot").unwrap().1.len(), 49);
    assert_eq!(p.lines.len(), 3);
}

#[test]
fn bad_branches() {
    assert!(Branch::new(0.0, 100.0, 90.0, 300.0).is_err());
    assert!(Branch::new(200.0, 100.0, 0.0, 300.0).is_err());
    assert!(Branch::new(200.0, 100.0, 180.0, 300.0).is_err());
    let e = Branch::new(200.0, 300.0, 90.0, 300.0).unwrap_err();
    assert_eq!(
        e.to_string(),
        "branch: the branch runs off the side of the main: it must fit inside its diameter"
    );
    let e = Branch::new(200.0, 200.0, 90.0, 80.0).unwrap_err();
    assert_eq!(
        e.to_string(),
        "branch: a length of 80 does not clear the main, which reaches 100.0 up the branch"
    );
}

#[test]
fn the_hole_cut_in_a_length_of_main() {
    let b = Branch::new(300.0, 150.0, 90.0, 400.0).unwrap();
    let main = b.main_pattern("main", 600.0).unwrap();
    assert_eq!(main.holes.len(), 1);
    let bb = main.bounds();
    assert!(near(bb.width(), 300.0 * PI, 1e-9) && near(bb.height(), 600.0, 1e-9));
    // The hole sits in the middle of the blank, 150 long down the main.
    let hole = seamwright::geom::Bounds::of(&main.holes[0]).unwrap();
    assert!(
        near(hole.center().x, 150.0 * PI, 1e-6),
        "{:?}",
        hole.center()
    );
    assert!(near(hole.center().y, 300.0, 1e-6));
    assert!(near(hole.height(), 150.0, 1e-9));
    let hole_area = seamwright::geom::signed_area(&main.holes[0]).abs();
    assert!(near(main.area(), 300.0 * PI * 600.0 - hole_area, 1e-6));
    let e = b.main_pattern("main", 160.0).unwrap_err();
    assert_eq!(
        e.to_string(),
        "branch: a run of 160 is too short for a hole 150 long with 10 each side"
    );
}
