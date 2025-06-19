use seamwright::geom::p2;
use seamwright::spec::{Faces, Job, Kind};
use seamwright::units::Unit;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

const HOOD: &str = r#"
[job]
name = "kitchen extract"
material = "galvanized"
gauge = 22

[[part]]
name = "hood"
kind = "transition"
width = 600
length = 400
diameter = 250
height = 300
offset = [0, "50mm"]

[[part]]
kind = "elbow"
diameter = 250
radius = 375
pieces = 5
quantity = 2

[[part]]
name = "reducer"
kind = "cone"
base = 250
top = "150"
height = 200
"#;

#[test]
fn a_whole_job() {
    let job = Job::parse(HOOD).unwrap();
    assert_eq!(job.name, "kitchen extract");
    assert_eq!(job.unit, Unit::Mm);
    assert_eq!(job.material.name, "galvanized");
    assert!(near(job.thickness, 0.0336 * 25.4));
    assert_eq!(job.gauge, Some(22));
    assert_eq!(job.faces, Faces::Inside);
    assert_eq!(job.parts.len(), 3);
    assert_eq!(job.parts[1].name, "elbow 2");
    assert_eq!(job.parts[1].quantity, 2);
    match &job.parts[0].kind {
        Kind::Transition {
            offset,
            corner_seam,
            halves,
            ..
        } => {
            assert_eq!(*offset, p2(0.0, 50.0));
            assert!(!corner_seam && !halves);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        job.parts[1].kind,
        Kind::Elbow {
            diameter: 250.0,
            radius: 375.0,
            angle: 90.0,
            pieces: 5,
            tangent: 0.0,
            strip: false
        }
    );
    assert_eq!(
        job.parts[2].kind,
        Kind::Cone {
            base: 250.0,
            top: 150.0,
            height: 200.0,
            pieces: 1,
            tilt: 0.0
        }
    );
}

#[test]
fn inch_jobs() {
    let job = Job::parse(
        r#"
[job]
name = "flue"
units = "in"
material = "stainless"
thickness = "0.024in"
faces = "outside"

[[part]]
kind = "cylinder"
diameter = 6
height = "2' 0\""
tilt = "22.5deg"
"#,
    )
    .unwrap();
    assert!(near(job.thickness, 0.6096));
    assert_eq!(job.faces, Faces::Outside);
    // Six inches and two feet come out a hair under 152.4 and 609.6 in floating point.
    match job.parts[0].kind {
        Kind::Cylinder {
            diameter,
            height,
            tilt,
            pieces,
        } => {
            assert!(
                near(diameter, 152.4) && near(height, 609.6),
                "{diameter} {height}"
            );
            assert_eq!((tilt, pieces), (22.5, 1));
        }
        ref other => panic!("{other:?}"),
    }
}

#[test]
fn profiles_and_obliques() {
    let job = Job::parse(
        r#"
[job]
name = "trim"
material = "aluminium"
thickness = 1.2
k = 0.42

[[part]]
name = "drip"
kind = "profile"
profile = "15 90 40 135 10"
length = 2400
dimensions = "inside"

[[part]]
kind = "oblique"
base = 300
height = 200
offset = [100, 0]
"#,
    )
    .unwrap();
    assert_eq!(job.k, Some(0.42));
    assert_eq!(
        job.parts[0].kind,
        Kind::Profile {
            profile: "15 90 40 135 10".into(),
            length: 2400.0,
            radius: None,
            inside: true
        }
    );
    assert_eq!(
        job.parts[1].kind,
        Kind::Oblique {
            base: 300.0,
            top: 0.0,
            height: 200.0,
            offset: p2(100.0, 0.0)
        }
    );
}

#[test]
fn faces_to_the_mean_line() {
    assert_eq!(Faces::Inside.to_mean(100.0, 1.0), 101.0);
    assert_eq!(Faces::Outside.to_mean(100.0, 1.0), 99.0);
    assert_eq!(Faces::Mean.to_mean(100.0, 1.0), 100.0);
}

fn error(text: &str) -> String {
    Job::parse(text).unwrap_err().to_string()
}

const HEAD: &str = "[job]\nname = \"x\"\nmaterial = \"steel\"\nthickness = 1\n";

#[test]
fn spec_errors() {
    assert_eq!(
        error("[job]\nname = \"x\"\nmaterial = \"steel\"\n"),
        "job: needs a thickness or a gauge"
    );
    assert_eq!(
        error("[job]\nname = \"x\"\nmaterial = \"copper\"\ngauge = 16\n"),
        "job: copper is not sold by gauge: give a thickness"
    );
    assert_eq!(
        error("[job]\nname = \"x\"\nmaterial = \"steel\"\ngauge = 16\nthickness = 1\n"),
        "job: give a thickness or a gauge, not both"
    );
    assert_eq!(
        error("[job]\nname = \"x\"\nmaterial = \"steel\"\nthickness = 0\n"),
        "job: thickness must be above zero"
    );
    assert!(error("[job]\nname = \"x\"\nmaterial = \"steel\"\ngauge = 2\n").contains("no 2 gauge"));
    assert!(error("[job]\nname = 1\n").starts_with("spec: "));
    assert!(
        error("[job]\nname = \"x\"\nmaterial = \"steel\"\nthickness = 1\ncolour = 2\n")
            .contains("unknown field `colour`")
    );
    assert_eq!(
        error(&format!("{HEAD}faces = \"middle\"\n")),
        "cannot read faces from \"middle\""
    );
}

#[test]
fn part_errors_name_the_part() {
    assert_eq!(
        error(&format!("{HEAD}[[part]]\nkind = \"cone\"\nbase = 100\n")),
        "part \"cone 1\": part: needs a height"
    );
    assert_eq!(
        error(&format!(
            "{HEAD}[[part]]\nname = \"a\"\nkind = \"cone\"\nbase = 1\nheight = 1\nradius = 3\n"
        )),
        "part \"a\": part: a cone has no radius"
    );
    assert!(
        error(&format!("{HEAD}[[part]]\nkind = \"sphere\"\n")).contains(
            "kind \"sphere\" is not one of cylinder, cone, oblique, transition, elbow, flashing, hopper, rect-elbow, branch, profile"
        )
    );
    assert_eq!(
        error(&format!(
            "{HEAD}[[part]]\nkind = \"profile\"\nlength = 10\n"
        )),
        "part \"profile 1\": part: needs a profile"
    );
    assert_eq!(
        error(&format!(
            "{HEAD}[[part]]\nkind = \"cylinder\"\ndiameter = 1\nheight = 1\nquantity = 0\n"
        )),
        "part \"cylinder 1\": part: quantity must be at least one"
    );
    assert_eq!(
        error(&format!(
            "{HEAD}[[part]]\nkind = \"cylinder\"\ndiameter = \"1x\"\nheight = 1\n"
        )),
        "part \"cylinder 1\": cannot read length from \"1x\""
    );
    assert!(error(&format!("{HEAD}[[part]]\nkind = \"transition\"\nwidth = 1\nlength = 1\ndiameter = 1\nheight = 1\nseam = \"top\"\n"))
        .ends_with("cannot read seam from \"top\""));
    assert!(error(&format!(
        "{HEAD}[[part]]\nkind = \"elbow\"\ndiameter = 1\nradius = 2\nangle = \"wide\"\n"
    ))
    .ends_with("cannot read angle from \"wide\""));
    let dup =
        format!("{HEAD}[[part]]\nname = \"a\"\nkind = \"cylinder\"\ndiameter = 1\nheight = 1\n");
    let twice =
        format!("{dup}[[part]]\nname = \"a\"\nkind = \"cylinder\"\ndiameter = 1\nheight = 1\n");
    assert_eq!(error(&twice), "job: two parts are named \"a\"");
}

#[test]
fn a_job_with_no_parts_reads() {
    let job = Job::parse(HEAD).unwrap();
    assert!(job.parts.is_empty());
    assert_eq!(job.material.name, "mild-steel");
}

#[test]
fn the_article_fits_the_kind() {
    assert_eq!(
        error(&format!("{HEAD}[[part]]\nname = \"e\"\nkind = \"elbow\"\ndiameter = 1\nradius = 2\nprofile = \"1\"\n")),
        "part \"e\": part: an elbow has no profile"
    );
    assert_eq!(
        error(&format!("{HEAD}[[part]]\nname = \"o\"\nkind = \"oblique\"\nbase = 1\nheight = 2\nhalves = true\n")),
        "part \"o\": part: an oblique has no halves"
    );
}

#[test]
fn a_job_sheet() {
    let job = Job::parse(&format!(
        "{HEAD}sheet = \"96 x 48in\"\ngap = 3\nmargin = \"1/2in\"\n"
    ))
    .unwrap();
    let s = job.sheet.unwrap();
    assert!(near(s.width, 2438.4) && near(s.height, 1219.2));
    assert_eq!(s.gap, 3.0);
    assert!(near(s.margin, 12.7));
    assert_eq!(
        error(&format!("{HEAD}gap = 3\n")),
        "job: a gap or margin needs a sheet"
    );
    assert_eq!(
        error(&format!("{HEAD}sheet = \"wide\"\n")),
        "cannot read sheet size from \"wide\""
    );
    assert_eq!(
        error(&format!("{HEAD}sheet = \"0 x 100\"\n")),
        "sheet: width must be above zero"
    );
    assert!(Job::parse(HEAD).unwrap().sheet.is_none());
    assert_eq!(
        seamwright::spec::parse_sheet("1200X600mm", Unit::Inch).unwrap(),
        (1200.0, 600.0)
    );
}

#[test]
fn errors_say_where_they_are() {
    let e = error("[job]\nname = \"x\"\nmaterial = \"steel\"\nthickness = \n");
    assert!(e.starts_with("spec: line 4, column "), "{e}");
    let e = error("[job]\nname = \"x\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nkind = \"cone\"\nbase = [1, 2]\n");
    assert!(e.starts_with("spec: line "), "{e}");
    assert_eq!(seamwright::spec::line_and_column("ab\ncd", 4), (2, 2));
    assert_eq!(seamwright::spec::line_and_column("ab", 99), (1, 3));
}

#[test]
fn windows_files_read_the_same() {
    let unix = format!(
        "{HEAD}[[part]]\nname = \"pipe\"\nkind = \"cylinder\"\ndiameter = 100\nheight = 200\n"
    );
    let crlf = unix.replace('\n', "\r\n");
    let bom = format!("{}{crlf}", char::from_u32(0xfeff).unwrap());
    let a = Job::parse(&unix).unwrap();
    assert_eq!(Job::parse(&crlf).unwrap(), a);
    assert_eq!(Job::parse(&bom).unwrap(), a);
}
