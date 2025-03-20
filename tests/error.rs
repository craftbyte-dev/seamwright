use seamwright::cone::Cone;
use seamwright::error::PartContext;
use seamwright::Error;
use std::error::Error as _;

#[test]
fn messages() {
    assert_eq!(
        Error::parse("length", "12xx").to_string(),
        "cannot read length from \"12xx\""
    );
    assert_eq!(
        Error::invalid("thickness", "must be above zero").to_string(),
        "thickness: must be above zero"
    );
}

#[test]
fn a_part_names_itself() {
    let e = Error::invalid("cone", "height must be above zero").in_part("hopper");
    assert_eq!(
        e.to_string(),
        "part \"hopper\": cone: height must be above zero"
    );
    assert_eq!(
        e.source().map(|s| s.to_string()),
        Some("cone: height must be above zero".to_string())
    );
    assert_eq!(
        e.root(),
        &Error::invalid("cone", "height must be above zero")
    );
}

#[test]
fn the_innermost_name_wins() {
    let e = Error::parse("angle", "x").in_part("inner").in_part("outer");
    assert_eq!(
        e.to_string(),
        "part \"inner\": cannot read angle from \"x\""
    );
    assert_eq!(e.root(), &Error::parse("angle", "x"));
    assert!(Error::parse("angle", "x").source().is_none());
}

#[test]
fn results_take_a_part_name() {
    let r = Cone::new(100.0, 100.0, 50.0).part("reducer");
    let e = r.unwrap_err();
    assert!(matches!(&e, Error::Part { part, .. } if part == "reducer"));
    assert_eq!(
        e.to_string(),
        "part \"reducer\": cone: top and base are the same size: that is a cylinder"
    );
    let ok = Cone::new(100.0, 50.0, 50.0).part("reducer");
    assert!(ok.is_ok());
}
