use seamwright::report::{area_in, csv, mass_in, rows, text, totals};
use seamwright::spec::Job;
use seamwright::units::Unit;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

const JOB: &str = r#"
[job]
name = "test duct"
material = "galvanized"
gauge = 24

[[part]]
name = "pipe, long"
kind = "cylinder"
diameter = 200
height = 1000
quantity = 3

[[part]]
name = "tee"
kind = "branch"
main = 300
diameter = 150
length = 300
"#;

#[test]
fn rows_and_totals() {
    let job = Job::parse(JOB).unwrap();
    let r = rows(&job, &job.pieces().unwrap());
    assert_eq!(r.len(), 3);
    let t = job.thickness;
    assert!(near(r[0].width, (200.0 + t) * PI, 1e-9));
    assert!(near(r[0].height, 1000.0, 1e-9));
    assert!(near(r[0].area, (200.0 + t) * PI * 1000.0, 1e-6));
    assert!(near(r[0].cut, 2.0 * ((200.0 + t) * PI + 1000.0), 1e-6));
    assert!(near(r[0].mass, r[0].area * t * 1e-9 * 7850.0, 1e-12));
    assert!(r[2].template);
    let tot = totals(&r);
    assert_eq!(tot.pieces, 4);
    assert!(near(tot.area, 3.0 * r[0].area + r[1].area, 1e-6));
    assert!(near(tot.mass, 3.0 * r[0].mass + r[1].mass, 1e-12));
}

#[test]
fn units_for_areas_and_weights() {
    assert_eq!(area_in(2e6, Unit::Mm), (2.0, "m2"));
    let (ft2, name) = area_in(304.8 * 304.8, Unit::Inch);
    assert!(near(ft2, 1.0, 1e-12) && name == "ft2");
    let (lb, name) = mass_in(0.45359237, Unit::Inch);
    assert!(near(lb, 1.0, 1e-12) && name == "lb");
    assert_eq!(mass_in(3.0, Unit::Mm), (3.0, "kg"));
}

#[test]
fn the_printed_list() {
    let job = Job::parse(JOB).unwrap();
    let r = rows(&job, &job.pieces().unwrap());
    let s = text(&job, &r);
    let lines: Vec<&str> = s.lines().collect();
    assert_eq!(lines[0], "test duct");
    assert_eq!(lines[1], "galvanized 24 gauge (0.701 mm)");
    assert!(lines[3].starts_with("piece     "), "{}", lines[3]);
    assert!(
        lines[3].ends_with("m2     cut m       kg"),
        "{:?}",
        lines[3]
    );
    assert!(
        lines[4] == "pipe, long    3       630.5 x 1000     0.631      3.26     3.47",
        "{}",
        lines[4]
    );
    assert!(lines[6].ends_with("template"));
    assert!(lines[7].starts_with("total         4"));
}

#[test]
fn an_inch_list() {
    let job = Job::parse(
        "[job]\nname = \"flue\"\nunits = \"in\"\nmaterial = \"stainless\"\nthickness = 0.03\n[[part]]\nkind = \"cylinder\"\ndiameter = 6\nheight = 24\n",
    )
    .unwrap();
    let s = text(&job, &rows(&job, &job.pieces().unwrap()));
    assert!(s.contains("stainless-304 0.03 in\n"), "{s}");
    assert!(s.contains("ft2") && s.contains("lb") && s.contains("cut ft"));
    assert!(
        s.contains("cylinder 1    1          18.9 x 24     3.157      7.16     3.94\n"),
        "{s}"
    );
}

#[test]
fn csv_output() {
    let job = Job::parse(JOB).unwrap();
    let c = csv(&rows(&job, &job.pieces().unwrap()));
    let lines: Vec<&str> = c.lines().collect();
    assert_eq!(
        lines[0],
        "piece,part,quantity,width_mm,height_mm,area_mm2,cut_mm,mass_kg,template"
    );
    assert!(
        lines[1].starts_with("\"pipe, long\",\"pipe, long\",3,630.5,1000.0,"),
        "{}",
        lines[1]
    );
    assert!(lines[3].starts_with("tee hole,tee,1,") && lines[3].ends_with(",true"));
}

#[test]
fn an_inch_list_in_fractions() {
    let job = Job::parse(
        "[job]\nname = \"flue\"\nunits = \"in\"\nfractions = 16\nmaterial = \"stainless\"\nthickness = 0.03\n[[part]]\nkind = \"cylinder\"\ndiameter = 6\nheight = 24\n",
    )
    .unwrap();
    assert_eq!(job.fractions, Some(16));
    let s = text(&job, &rows(&job, &job.pieces().unwrap()));
    // 6.03 in round rolls from a blank 18.94 in long: 18-15/16.
    assert!(s.contains(" 18-15/16 x 24 "), "{s}");
    assert!(s.contains("stainless-304 0.03 in\n"));
    let e =
        Job::parse("[job]\nname = \"f\"\nfractions = 16\nmaterial = \"steel\"\nthickness = 1\n")
            .unwrap_err();
    assert_eq!(e.to_string(), "job: fractions are for jobs in inches");
    let e = Job::parse("[job]\nname = \"f\"\nunits = \"in\"\nfractions = 12\nmaterial = \"steel\"\nthickness = 0.05\n").unwrap_err();
    assert!(e.to_string().starts_with("fractions: 12 is not one of"));
}
