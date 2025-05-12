use seamwright::bend::Springback;
use seamwright::material::Material;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn of(material: &str, radius: f64, thickness: f64) -> Springback {
    let m = Material::by_name(material).unwrap();
    Springback::new(radius, thickness, m.yield_strength, m.modulus).unwrap()
}

#[test]
fn the_relation_holds_both_ways() {
    let s = Springback::new(6.0, 2.0, 275.0, 69_000.0).unwrap();
    let x = s.formed_radius * 275.0 / (69_000.0 * 2.0);
    let back = s.formed_radius / (4.0 * x.powi(3) - 3.0 * x + 1.0);
    assert!(near(back, 6.0, 1e-9), "{back}");
    assert!(s.formed_radius < 6.0);
    assert!(near(s.factor, (s.formed_radius + 1.0) / 7.0, 1e-12));
    assert!(s.bend_to(90.0) > 90.0);
}

#[test]
fn steel_hardly_springs_and_hard_aluminium_does() {
    let steel = of("mild-steel", 2.0, 2.0);
    let alloy = of("aluminium-6061", 6.0, 2.0);
    assert!(steel.bend_to(90.0) - 90.0 < 0.5, "{}", steel.bend_to(90.0));
    assert!(alloy.bend_to(90.0) - 90.0 > 2.0, "{}", alloy.bend_to(90.0));
    // Stainless springs more than mild steel at the same radius.
    let ss = of("stainless", 2.0, 2.0);
    assert!(ss.bend_to(90.0) > steel.bend_to(90.0));
}

#[test]
fn a_wider_radius_springs_further() {
    let tight = of("aluminium-5052", 1.0, 1.0);
    let open = of("aluminium-5052", 10.0, 1.0);
    assert!(open.factor < tight.factor);
    // A sharp bend springs back hardly at all.
    let sharp = of("aluminium-5052", 0.0, 1.0);
    assert!(near(sharp.factor, 1.0, 1e-9));
}

#[test]
fn bad_springbacks() {
    assert!(Springback::new(2.0, 0.0, 250.0, 200_000.0).is_err());
    assert!(Springback::new(-1.0, 1.0, 250.0, 200_000.0).is_err());
    assert!(Springback::new(2.0, 1.0, 0.0, 200_000.0).is_err());
    let e = Springback::new(5000.0, 1.0, 250.0, 200_000.0).unwrap_err();
    assert_eq!(
        e.to_string(),
        "springback: a 5000 radius springs more than half way back: roll it instead"
    );
}
