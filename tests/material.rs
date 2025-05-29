use seamwright::gauge::GaugeSystem;
use seamwright::material::{Material, Temper};

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn sixteen_gauge_differs_by_system() {
    assert_eq!(GaugeSystem::Manufacturers.inches(16), Some(0.0598));
    assert_eq!(GaugeSystem::Galvanized.inches(16), Some(0.0635));
    assert_eq!(GaugeSystem::UsStandard.inches(16), Some(0.0625));
    assert_eq!(GaugeSystem::BrownSharpe.inches(16), Some(0.0508));
}

#[test]
fn galvanized_is_steel_plus_coating() {
    for g in GaugeSystem::Galvanized.gauges() {
        let black = GaugeSystem::Manufacturers.inches(g).unwrap();
        let galv = GaugeSystem::Galvanized.inches(g).unwrap();
        assert!(
            near(galv - black, 0.0037, 0.0002),
            "gauge {g}: {black} {galv}"
        );
    }
}

#[test]
fn brown_sharpe_from_its_formula() {
    let known = [
        (0, 0.3249),
        (10, 0.1019),
        (12, 0.0808),
        (14, 0.0641),
        (20, 0.032),
        (24, 0.0201),
    ];
    for (g, t) in known {
        assert_eq!(GaugeSystem::BrownSharpe.inches(g), Some(t), "gauge {g}");
    }
    assert_eq!(GaugeSystem::BrownSharpe.inches(31), None);
    assert_eq!(GaugeSystem::BrownSharpe.gauges().len(), 31);
}

#[test]
fn every_table_gets_thinner() {
    for sys in [
        GaugeSystem::Manufacturers,
        GaugeSystem::Galvanized,
        GaugeSystem::UsStandard,
        GaugeSystem::BrownSharpe,
    ] {
        let t: Vec<f64> = sys
            .gauges()
            .iter()
            .map(|&g| sys.thickness(g).unwrap())
            .collect();
        assert!(t.windows(2).all(|w| w[0] > w[1]), "{}", sys.name());
        assert_eq!(GaugeSystem::from_name(sys.name()).unwrap(), sys);
    }
}

#[test]
fn thickness_in_millimetres_and_errors() {
    assert!(near(
        GaugeSystem::Manufacturers.thickness(10).unwrap(),
        3.4163,
        1e-9
    ));
    let e = GaugeSystem::Galvanized.thickness(3).unwrap_err();
    assert_eq!(e.to_string(), "gauge: galvanized has no 3 gauge");
    assert!(GaugeSystem::from_name("birmingham").is_err());
    assert_eq!(
        GaugeSystem::from_name("AWG").unwrap(),
        GaugeSystem::BrownSharpe
    );
    assert_eq!(
        GaugeSystem::from_name("galvanised").unwrap(),
        GaugeSystem::Galvanized
    );
}

#[test]
fn nearest_gauge() {
    let (g, off) = GaugeSystem::Manufacturers.nearest(1.5);
    assert_eq!(g, 16);
    assert!(near(off, 0.0598 * 25.4 - 1.5, 1e-12));
    assert_eq!(GaugeSystem::UsStandard.nearest(1.0).0, 20);
    assert_eq!(GaugeSystem::BrownSharpe.nearest(3.0).0, 9);
}

#[test]
fn materials_by_name() {
    assert_eq!(Material::by_name("Mild-Steel").unwrap().density, 7850.0);
    assert_eq!(
        Material::by_name("aluminum").unwrap().name,
        "aluminium-5052"
    );
    assert_eq!(
        Material::by_name("aluminum-6061").unwrap().name,
        "aluminium-6061"
    );
    assert_eq!(Material::by_name("304").unwrap().name, "stainless-304");
    assert_eq!(
        Material::by_name("galv").unwrap().gauge,
        Some(GaugeSystem::Galvanized)
    );
    assert_eq!(Material::by_name("copper").unwrap().gauge, None);
    assert!(Material::by_name("unobtainium").is_err());
    let names: Vec<_> = Material::all().iter().map(|m| m.name).collect();
    let mut sorted = names.clone();
    sorted.dedup();
    assert_eq!(names.len(), sorted.len());
}

#[test]
fn k_factor_moves_to_the_middle() {
    let steel = Material::by_name("steel").unwrap();
    assert_eq!(steel.temper, Temper::Medium);
    assert_eq!(steel.k_factor(0.5, 1.0), 0.38);
    assert_eq!(steel.k_factor(1.0, 1.0), 0.43);
    assert_eq!(steel.k_factor(2.9, 1.0), 0.43);
    assert_eq!(steel.k_factor(3.0, 1.0), 0.5);
    let soft = Material::by_name("aluminium-3003").unwrap();
    assert_eq!(soft.k_factor(0.0, 2.0), 0.33);
    let hard = Material::by_name("stainless").unwrap();
    assert_eq!(hard.k_factor(2.0, 1.0), 0.45);
}

#[test]
fn mass_of_a_blank() {
    // A metre square of 1 mm mild steel weighs 7.85 kg.
    let steel = Material::by_name("steel").unwrap();
    assert!(near(steel.mass(1e6, 1.0), 7.85, 1e-12));
    let al = Material::by_name("aluminium-5052").unwrap();
    assert!(near(al.mass(500.0 * 400.0, 2.0), 1.072, 1e-12));
}

#[test]
fn weight_of_a_square_metre() {
    let steel = Material::by_name("steel").unwrap();
    assert!(near(steel.sheet_weight(1.0), 7.85, 1e-12));
    let copper = Material::by_name("copper").unwrap();
    assert!(near(copper.sheet_weight(0.55), 4.917, 1e-12));
    // A square metre of sheet weighs what a square metre blank does.
    assert!(near(steel.sheet_weight(2.0), steel.mass(1e6, 2.0), 1e-12));
}
