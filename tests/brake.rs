use seamwright::brake::{
    air_radius, choose_die, ideal_opening, min_flange, tonnage, Setup, DIE_OPENINGS,
};
use seamwright::material::{Material, Temper};

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn die_openings_grow_with_the_sheet() {
    assert_eq!(ideal_opening(1.0), 6.0);
    assert_eq!(ideal_opening(3.0), 24.0);
    assert_eq!(ideal_opening(10.0), 100.0);
    assert_eq!(ideal_opening(15.0), 180.0);
    assert!(DIE_OPENINGS.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn nearest_listed_die() {
    assert_eq!(choose_die(1.0), 6.0);
    assert_eq!(choose_die(1.5), 10.0);
    assert_eq!(choose_die(2.0), 12.0);
    assert_eq!(choose_die(3.0), 25.0);
    assert_eq!(choose_die(6.0), 50.0);
    assert_eq!(choose_die(30.0), 250.0);
}

#[test]
fn radius_from_the_opening() {
    assert!(near(air_radius(16.0, Temper::Medium), 2.56, 1e-12));
    assert!(near(air_radius(16.0, Temper::Hard), 3.36, 1e-12));
    assert!(near(air_radius(16.0, Temper::Soft), 2.24, 1e-12));
}

#[test]
fn shortest_flange() {
    assert!(near(min_flange(16.0, 90.0), 8.0 * 2f64.sqrt(), 1e-12));
    assert!(min_flange(16.0, 30.0) < min_flange(16.0, 90.0));
    assert!(min_flange(16.0, 135.0) > 20.0);
}

#[test]
fn force_per_metre() {
    // Two millimetre mild steel over a 16 mm die: about fourteen and a half tonnes a metre.
    let f = tonnage(400.0, 2.0, 16.0, 1000.0);
    assert!(near(f.kilonewtons, 142.0, 1e-9));
    assert!(near(f.tonnes(), 14.48, 0.01));
    let half = tonnage(400.0, 2.0, 16.0, 500.0);
    assert!(near(half.kilonewtons, 71.0, 1e-9));
    // Doubling the opening halves the force; doubling the sheet quadruples it.
    assert!(near(
        tonnage(400.0, 2.0, 32.0, 1000.0).kilonewtons,
        71.0,
        1e-9
    ));
    assert!(near(
        tonnage(400.0, 4.0, 16.0, 1000.0).kilonewtons,
        568.0,
        1e-9
    ));
}

#[test]
fn setup_for_a_stainless_bend() {
    let ss = Material::by_name("stainless").unwrap();
    let s = Setup::plan(ss, 1.5, 90.0, 1200.0, None).unwrap();
    assert_eq!(s.die, 10.0);
    assert!(near(s.radius, 2.1, 1e-12));
    assert!(near(s.min_flange, 5.0 * 2f64.sqrt(), 1e-12));
    assert!(near(
        s.force.kilonewtons,
        1.42 * 620.0 * 2.25 / 10.0 * 1.2,
        1e-9
    ));
}

#[test]
fn a_chosen_die_and_bad_setups() {
    let steel = Material::by_name("steel").unwrap();
    let s = Setup::plan(steel, 2.0, 90.0, 1000.0, Some(16.0)).unwrap();
    assert_eq!(s.die, 16.0);
    assert!(near(s.radius, 2.56, 1e-12));
    let e = Setup::plan(steel, 6.0, 90.0, 1000.0, Some(10.0)).unwrap_err();
    assert_eq!(
        e.to_string(),
        "die: a 10 mm opening is too narrow for 6 mm sheet"
    );
    assert!(Setup::plan(steel, 0.0, 90.0, 1000.0, None).is_err());
    assert!(Setup::plan(steel, 1.0, 180.0, 1000.0, None).is_err());
}
