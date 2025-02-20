use seamwright::bend::{k_from_allowance, k_from_test_strip, Bend};
use std::f64::consts::PI;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn right_angle_bend_in_two_millimetre_steel() {
    let b = Bend::new(90.0, 2.0, 2.0, 0.43).unwrap();
    assert!(near(b.allowance(), PI / 2.0 * 2.86));
    assert!(near(b.outside_setback(), 4.0));
    assert!(near(b.inside_setback(), 2.0));
    assert!(near(b.deduction(), 8.0 - PI / 2.0 * 2.86));
    assert!(near(b.outside_arc(), PI / 2.0 * 4.0));
    assert!(near(b.inside_arc(), PI));
}

#[test]
fn the_neutral_axis_lies_between_the_faces() {
    for &k in &[0.0, 0.33, 0.5, 1.0] {
        let b = Bend::new(60.0, 3.0, 1.5, k).unwrap();
        assert!(b.allowance() >= b.inside_arc() - 1e-12);
        assert!(b.allowance() <= b.outside_arc() + 1e-12);
    }
    let middle = Bend::new(60.0, 3.0, 1.5, 0.5).unwrap();
    assert!(near(
        middle.allowance(),
        (middle.inside_arc() + middle.outside_arc()) / 2.0
    ));
}

#[test]
fn open_and_sharp_bends() {
    // A 45 degree bend has a much smaller setback than its arc would suggest.
    let b = Bend::new(45.0, 1.0, 1.0, 0.5).unwrap();
    assert!(near(b.outside_setback(), (PI / 8.0).tan() * 2.0));
    // Past a right angle the mould line runs away from the bend.
    let b = Bend::new(150.0, 1.0, 1.0, 0.5).unwrap();
    assert!(b.outside_setback() > 7.0);
    assert!(b.deduction() > 0.0);
    assert!(near(Bend::angle_from_included(135.0), 45.0));
}

#[test]
fn zero_radius_bends_are_allowed() {
    let b = Bend::new(90.0, 0.0, 1.0, 0.33).unwrap();
    assert!(near(b.allowance(), PI / 2.0 * 0.33));
    assert!(near(b.inside_setback(), 0.0));
    let flat_k = Bend::new(90.0, 0.0, 1.0, 0.0).unwrap();
    assert!(flat_k.outside_strain().is_infinite());
}

#[test]
fn outside_strain() {
    // Inside radius equal to the thickness, axis in the middle: the outside is
    // 2 over 1.5 of the axis, a third longer.
    let b = Bend::new(90.0, 1.0, 1.0, 0.5).unwrap();
    assert!(near(b.outside_strain(), 1.0 / 3.0));
}

#[test]
fn bad_bends_are_refused() {
    assert!(Bend::new(0.0, 1.0, 1.0, 0.4).is_err());
    assert!(Bend::new(180.0, 1.0, 1.0, 0.4).is_err());
    assert!(Bend::new(f64::NAN, 1.0, 1.0, 0.4).is_err());
    assert!(Bend::new(90.0, -1.0, 1.0, 0.4).is_err());
    assert!(Bend::new(90.0, 1.0, 0.0, 0.4).is_err());
    assert!(Bend::new(90.0, 1.0, 1.0, 1.2).is_err());
    let e = Bend::new(200.0, 1.0, 1.0, 0.4).unwrap_err();
    assert_eq!(
        e.to_string(),
        "bend angle: 200 is not between 0 and 180 degrees"
    );
}

#[test]
fn k_factor_back_from_an_allowance() {
    let b = Bend::new(90.0, 2.5, 1.5, 0.41).unwrap();
    let k = k_from_allowance(b.allowance(), 90.0, 2.5, 1.5).unwrap();
    assert!(near(k, 0.41));
    assert!(k_from_allowance(100.0, 90.0, 2.5, 1.5).is_err());
    assert!(k_from_allowance(1.0, 0.0, 2.5, 1.5).is_err());
}

#[test]
fn k_factor_from_a_test_strip() {
    // Cut a strip, bend it, measure: work out what the strip would have read
    // with K = 0.44 and check the measurement gives it back.
    let b = Bend::new(90.0, 1.6, 1.2, 0.44).unwrap();
    let flat = 100.0;
    let a = 50.0;
    let bb = flat + b.deduction() - a;
    let k = k_from_test_strip(flat, a, bb, 90.0, 1.6, 1.2).unwrap();
    assert!(near(k, 0.44), "{k}");
    // A strip measured longer than any bend could make it.
    let e = k_from_test_strip(100.0, 60.0, 60.0, 90.0, 1.6, 1.2).unwrap_err();
    assert!(e.to_string().contains("outside 0 to 1"), "{e}");
}
