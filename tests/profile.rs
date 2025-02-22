use seamwright::bend::Bend;
use seamwright::profile::{Dimensions, Profile};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn reading_profiles() {
    let p = Profile::parse("25 90 50 90 25").unwrap();
    assert_eq!(p.legs, vec![25.0, 50.0, 25.0]);
    assert_eq!(p.angles, vec![90.0, 90.0]);
    let z = Profile::parse("20, 90, 40, -90, 20").unwrap();
    assert_eq!(z.angles, vec![90.0, -90.0]);
    assert_eq!(z.dimensioned_length(), 80.0);
    assert_eq!(Profile::parse("100").unwrap().angles.len(), 0);
    assert!(Profile::parse("25 90").is_err());
    assert!(Profile::parse("25 x 50").is_err());
    assert!(Profile::parse("").is_err());
    assert!(Profile::parse("25 90 0").is_err());
    assert!(Profile::new(vec![], vec![]).is_err());
}

#[test]
fn channel_to_outside_dimensions() {
    let p = Profile::parse("25 90 50 90 25").unwrap();
    let b = p.blank(2.0, 2.0, Dimensions::Outside, |_| 0.43).unwrap();
    let one = Bend::new(90.0, 2.0, 2.0, 0.43).unwrap();
    assert!(near(b.length, 100.0 - 2.0 * one.deduction()));
    assert_eq!(b.flats.len(), 3);
    assert!(near(b.flats[0], 21.0));
    assert!(near(b.flats[1], 42.0));
    assert!(near(b.bends[0].start, 21.0));
    assert!(near(b.bends[0].center, 21.0 + one.allowance() / 2.0));
    assert!(near(b.bends[1].end, b.length - 21.0));
    assert!(b.bends.iter().all(|l| l.up));
}

#[test]
fn inside_dimensions_take_less_off() {
    let p = Profile::parse("30 90 30").unwrap();
    let out = p.blank(1.0, 1.5, Dimensions::Outside, |_| 0.4).unwrap();
    let ins = p.blank(1.0, 1.5, Dimensions::Inside, |_| 0.4).unwrap();
    let one = Bend::new(90.0, 1.0, 1.5, 0.4).unwrap();
    assert!(near(
        ins.length,
        60.0 - 2.0 * one.inside_setback() + one.allowance()
    ));
    assert!(ins.length > out.length);
}

#[test]
fn bends_both_ways() {
    let z = Profile::parse("20 90 40 -90 20").unwrap();
    let b = z.blank(1.0, 1.0, Dimensions::Outside, |_| 0.5).unwrap();
    assert!(b.bends[0].up);
    assert!(!b.bends[1].up);
    assert_eq!(b.bends[1].angle, 90.0);
    let c = Profile::parse("20 90 40 90 20").unwrap();
    let cb = c.blank(1.0, 1.0, Dimensions::Outside, |_| 0.5).unwrap();
    assert!(near(b.length, cb.length));
}

#[test]
fn the_k_factor_follows_the_radius() {
    let p = Profile::parse("40 90 40").unwrap();
    let mut seen = Vec::new();
    let b = p
        .blank(3.0, 1.0, Dimensions::Outside, |r| {
            seen.push(r);
            0.5
        })
        .unwrap();
    assert_eq!(seen, vec![3.0]);
    assert!(near(
        b.bends[0].allowance,
        std::f64::consts::FRAC_PI_2 * 3.5
    ));
}

#[test]
fn flat_strip_and_open_bends() {
    let flat = Profile::parse("120").unwrap();
    let b = flat.blank(1.0, 1.0, Dimensions::Outside, |_| 0.4).unwrap();
    assert_eq!(b.length, 120.0);
    assert!(b.bends.is_empty());
    let open = Profile::parse("50 30 50").unwrap();
    let b = open.blank(2.0, 1.0, Dimensions::Outside, |_| 0.4).unwrap();
    assert!(b.length < 100.0 && b.length > 99.0, "{}", b.length);
}

#[test]
fn legs_too_short_for_their_bends() {
    let p = Profile::parse("3 90 50 90 3").unwrap();
    let e = p
        .blank(2.0, 2.0, Dimensions::Outside, |_| 0.43)
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "profile: leg 1 is 3 long but its bends take 4.000 of it"
    );
    let e = Profile::parse("30 190 30")
        .unwrap()
        .blank(1.0, 1.0, Dimensions::Outside, |_| 0.4)
        .unwrap_err();
    assert!(e.to_string().starts_with("bend angle"), "{e}");
}

#[test]
fn dimensioning_by_name() {
    assert_eq!(Dimensions::from_name("OL").unwrap(), Dimensions::Outside);
    assert_eq!(Dimensions::from_name("inside").unwrap(), Dimensions::Inside);
    assert!(Dimensions::from_name("centre").is_err());
}
