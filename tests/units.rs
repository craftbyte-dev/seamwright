use seamwright::units::{
    format_fraction, format_length, parse_angle, parse_length, parse_number, Unit, MM_PER_INCH,
};
use seamwright::Error;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn numbers_plain_and_fractional() {
    assert!(close(parse_number("38").unwrap(), 38.0));
    assert!(close(parse_number(" 2.5 ").unwrap(), 2.5));
    assert!(close(parse_number("3/16").unwrap(), 0.1875));
    assert!(close(parse_number("1-1/2").unwrap(), 1.5));
    assert!(close(parse_number("1 1/2").unwrap(), 1.5));
    assert!(close(parse_number("-2").unwrap(), -2.0));
    assert!(close(parse_number("-1 1/4").unwrap(), -1.25));
}

#[test]
fn numbers_refused() {
    for bad in [
        "", "x", "1/0", "1//2", "1e3", "inf", "NaN", "1-x/2", "1.2.3",
    ] {
        assert!(parse_number(bad).is_err(), "{bad:?} should not read");
    }
}

#[test]
fn lengths_in_every_unit() {
    assert!(close(parse_length("38", Unit::Mm).unwrap(), 38.0));
    assert!(close(parse_length("38mm", Unit::Inch).unwrap(), 38.0));
    assert!(close(parse_length("3.8 cm", Unit::Mm).unwrap(), 38.0));
    assert!(close(parse_length("1.5in", Unit::Mm).unwrap(), 38.1));
    assert!(close(parse_length("1-1/2\"", Unit::Mm).unwrap(), 38.1));
    assert!(close(parse_length("3/16 in", Unit::Mm).unwrap(), 4.7625));
    assert!(close(parse_length("2", Unit::Inch).unwrap(), 50.8));
    assert!(close(parse_length("2ft", Unit::Mm).unwrap(), 609.6));
}

#[test]
fn feet_and_inches() {
    assert!(close(
        parse_length("2' 6\"", Unit::Mm).unwrap(),
        30.0 * MM_PER_INCH
    ));
    assert!(close(
        parse_length("2'6", Unit::Mm).unwrap(),
        30.0 * MM_PER_INCH
    ));
    assert!(close(
        parse_length("3'", Unit::Mm).unwrap(),
        36.0 * MM_PER_INCH
    ));
    assert!(close(
        parse_length("1' 1-1/2\"", Unit::Mm).unwrap(),
        13.5 * MM_PER_INCH
    ));
    assert!(parse_length("x' 6\"", Unit::Mm).is_err());
    assert!(parse_length("2' y\"", Unit::Mm).is_err());
}

#[test]
fn length_errors_name_the_text() {
    let e = parse_length("12xx", Unit::Mm).unwrap_err();
    assert_eq!(e, Error::parse("length", "12xx"));
    assert_eq!(e.to_string(), "cannot read length from \"12xx\"");
    let e = Error::invalid("thickness", "must be above zero");
    assert_eq!(e.to_string(), "thickness: must be above zero");
}

#[test]
fn angles() {
    assert!(close(parse_angle("90").unwrap(), 90.0));
    assert!(close(parse_angle("22.5deg").unwrap(), 22.5));
    assert!(close(parse_angle("45°").unwrap(), 45.0));
    assert!((parse_angle("1.5707963267948966rad").unwrap() - 90.0).abs() < 1e-12);
    assert!(parse_angle("right").is_err());
    assert!(parse_angle("xrad").is_err());
}

#[test]
fn units_by_name() {
    assert_eq!(Unit::from_name("MM").unwrap(), Unit::Mm);
    assert_eq!(Unit::from_name("inches").unwrap(), Unit::Inch);
    assert_eq!(Unit::from_name("\"").unwrap(), Unit::Inch);
    assert!(Unit::from_name("cubit").is_err());
    assert_eq!(Unit::Inch.name(), "in");
    assert_eq!(Unit::Mm.name(), "mm");
}

#[test]
fn printing_lengths() {
    assert_eq!(format_length(38.0, Unit::Mm, 2), "38");
    assert_eq!(format_length(38.125, Unit::Mm, 2), "38.12");
    assert_eq!(format_length(38.1, Unit::Inch, 3), "1.5");
    assert_eq!(format_length(-0.0001, Unit::Mm, 2), "0");
    assert_eq!(format_length(12.0, Unit::Mm, 0), "12");
}

#[test]
fn printing_fractions() {
    assert_eq!(format_fraction(38.1, 16), "1-1/2");
    assert_eq!(format_fraction(4.7625, 16), "3/16");
    assert_eq!(format_fraction(25.4, 16), "1");
    assert_eq!(format_fraction(0.1, 16), "0");
    assert_eq!(format_fraction(-34.925, 16), "-1-3/8");
    // 0.97 in is nearer 31/32 than 1 at thirty seconds, but rounds to 1 at sixteenths.
    assert_eq!(format_fraction(0.97 * MM_PER_INCH, 32), "31/32");
    assert_eq!(format_fraction(0.97 * MM_PER_INCH, 16), "1");
}

#[test]
fn shop_lengths() {
    use seamwright::units::{check_denominator, shop_length};
    assert_eq!(shop_length(619.125, Unit::Inch, 3, Some(16)), "24-3/8");
    assert_eq!(shop_length(619.125, Unit::Inch, 3, None), "24.375");
    assert_eq!(shop_length(619.125, Unit::Mm, 1, Some(16)), "619.1");
    assert_eq!(check_denominator(16).unwrap(), 16);
    assert_eq!(
        check_denominator(10).unwrap_err().to_string(),
        "fractions: 10 is not one of 2, 4, 8, 16 or 32"
    );
}
