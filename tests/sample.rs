use seamwright::cone::Cone;
use seamwright::cylinder::{Cut, Cylinder};
use seamwright::sample::{deviation, divisions, or_auto, AT_LEAST, TOLERANCE};

#[test]
fn small_circles_keep_the_minimum() {
    assert_eq!(divisions(50.0, 360.0, TOLERANCE, AT_LEAST), 48);
    assert_eq!(or_auto(0, 100.0), 48);
    assert_eq!(or_auto(10, 5000.0), 10);
    assert_eq!(or_auto(2, 5000.0), 4);
}

#[test]
fn big_circles_get_more_points() {
    let n = divisions(1000.0, 360.0, TOLERANCE, AT_LEAST);
    assert_eq!(n % 4, 0);
    assert!(deviation(1000.0, 360.0, n) <= TOLERANCE, "{n}");
    assert!(deviation(1000.0, 360.0, n - 4) > TOLERANCE * 0.9, "{n}");
    assert_eq!(n, 100);
    // A quarter arc needs a quarter of the points.
    assert_eq!(divisions(1000.0, 90.0, TOLERANCE, 1), 28);
}

#[test]
fn odd_inputs_fall_back_to_the_minimum() {
    assert_eq!(divisions(0.2, 360.0, 0.5, 6), 8);
    assert_eq!(divisions(100.0, 0.0, 0.5, 6), 8);
    assert_eq!(divisions(100.0, 360.0, 0.0, 0), 4);
    assert_eq!(deviation(100.0, 360.0, 0), 200.0);
}

#[test]
fn a_big_pipe_cuts_true() {
    let c = Cylinder::new(
        2000.0,
        Cut::square(0.0),
        Cut {
            height: 800.0,
            tilt: 30.0,
        },
    )
    .unwrap();
    let p = c.pattern("big");
    let n = p.edge_points("top").unwrap().1.len() - 1;
    assert!(n > 48 && n % 4 == 0, "{n}");
    assert!(deviation(1000.0, 360.0, n) <= TOLERANCE);
}

#[test]
fn a_big_cone_follows_its_arc() {
    let c = Cone::new(4000.0, 1000.0, 1500.0).unwrap();
    let p = &c.patterns("bin")[0];
    let n = p.edge_points("base").unwrap().1.len() - 1;
    assert!(
        deviation(c.outer_radius(), c.sector_angle(), n) <= TOLERANCE,
        "{n}"
    );
    let mut fixed = c.clone();
    fixed.divisions = 12;
    assert_eq!(
        fixed.patterns("bin")[0]
            .edge_points("base")
            .unwrap()
            .1
            .len(),
        13
    );
}
