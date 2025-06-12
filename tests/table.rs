mod common;

use common::{run, scratch};
use seamwright::cli::{FAILED, OK};
use seamwright::spec::Job;
use seamwright::table::table;

const JOB: &str = r#"
[job]
name = "tables"
material = "steel"
thickness = 1
faces = "mean"

[[part]]
name = "reducer"
kind = "cone"
base = 200
top = 100
height = 86.60254037844386

[[part]]
name = "offset"
kind = "oblique"
base = 200
height = 300
offset = [100, 0]

[[part]]
name = "hood"
kind = "transition"
width = 400
length = 400
diameter = 300
height = 250

[[part]]
name = "bin"
kind = "hopper"
width = 400
length = 300
outlet = [400, 300]
height = 200

[[part]]
name = "bend"
kind = "elbow"
diameter = 200
radius = 300
pieces = 3

[[part]]
name = "tee"
kind = "branch"
main = 200
diameter = 200
length = 300

[[part]]
name = "pipe"
kind = "cylinder"
diameter = 100
height = 100
"#;

fn job() -> Job {
    Job::parse(JOB).unwrap()
}

fn of(name: &str) -> String {
    let j = job();
    let p = j.parts.iter().find(|p| p.name == name).unwrap();
    table(&j, p).unwrap()
}

#[test]
fn a_cone_table() {
    let t = of("reducer");
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines[0], "reducer");
    let row = |what: &str, v: &str| format!("{what:<20} {v:>10} mm");
    let deg = |what: &str, v: &str| format!("{what:<20} {v:>10} deg");
    assert_eq!(lines[1], row("outer radius", "200"));
    assert_eq!(lines[2], row("inner radius", "100"));
    assert_eq!(lines[3], row("slant", "100"));
    assert_eq!(lines[4], deg("sector", "180.00"));
    assert_eq!(lines[5], row("chord", "400"));
    assert_eq!(lines[6], deg("side to base", "60.00"));
}

#[test]
fn stations_of_an_oblique_cone() {
    let t = of("offset");
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines[1], "station  angle  true length");
    assert_eq!(lines.len(), 2 + 13);
    assert_eq!(lines[2], "      0    0.0          300");
    assert!(
        lines[8].starts_with("      6  180.0        360.6"),
        "{}",
        lines[8]
    );
}

#[test]
fn true_lengths_of_a_transition() {
    let t = of("hood");
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines[1], "corner  point  true length");
    assert_eq!(lines.len(), 2 + 16 + 1);
    assert!(lines.last().unwrap().starts_with("seam "));
}

#[test]
fn corners_of_a_box() {
    let t = of("bin");
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines[1], "corner  true length  fold");
    for l in &lines[2..] {
        assert!(l.ends_with("          200   90.0"), "{l}");
    }
}

#[test]
fn gores_and_branches() {
    let t = of("bend");
    assert!(t.contains("joint                     45.00 deg\n"), "{t}");
    assert!(t.contains("bend end x2\n") && t.contains("bend middle x1\n"));
    let t = of("tee");
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines[1], "station  from the end");
    assert_eq!(lines.len(), 2 + 13);
    // An equal tee: full length at the sides, 200 over the top of the main.
    assert!(lines[2].ends_with("300"), "{}", lines[2]);
    assert!(lines[5].ends_with("200"), "{}", lines[5]);
}

#[test]
fn parts_without_a_table() {
    let j = job();
    let pipe = j.parts.iter().find(|p| p.name == "pipe").unwrap();
    // A cylinder has nothing to set out by hand beyond its own drawing.
    let e = table(&j, pipe).unwrap_err();
    assert!(
        e.to_string()
            .starts_with("table: pipe is laid out by its drawing"),
        "{e}"
    );
}

#[test]
fn the_table_command() {
    let dir = scratch("the_table_command");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    let r = run(&["table", spec.to_str().unwrap(), "--part", "reducer"]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.starts_with("reducer\nouter radius"));
    let r = run(&["table", spec.to_str().unwrap(), "--part", "lid"]);
    assert_eq!(r.code, FAILED);
    assert_eq!(r.err, "seamwright: table: no part named \"lid\"\n");
}

#[test]
fn a_brake_table() {
    let j = Job::parse(
        "[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 2\nk = 0.5\n[[part]]\nname = \"channel\"\nkind = \"profile\"\nprofile = \"25 90 50 -90 25\"\nlength = 1000\nradius = 2\n",
    )
    .unwrap();
    let t = table(&j, &j.parts[0]).unwrap();
    let lines: Vec<&str> = t.lines().collect();
    let row = |what: &str, v: &str| format!("{what:<20} {v:>10} mm");
    // 100 of legs less two deductions of 8 - 3pi/2 each.
    let blank = 100.0 - 2.0 * (8.0 - 1.5 * std::f64::consts::PI);
    assert_eq!(lines[1], row("blank", &format!("{blank:.1}")));
    assert_eq!(lines[3], row("die", "12"));
    assert!(
        lines[5].starts_with("force") && lines[5].ends_with(" t"),
        "{}",
        lines[5]
    );
    assert_eq!(lines[6], "bend  way  angle  bend to  from start  from end");
    assert!(
        lines[7].starts_with("   1  up    90.0     90.2"),
        "{}",
        lines[7]
    );
    assert!(lines[8].starts_with("   2  dn    90.0"), "{}", lines[8]);
    // The two bends sit the same distance from opposite ends.
    let cols = |l: &str| l.split_whitespace().map(String::from).collect::<Vec<_>>();
    assert_eq!(cols(lines[7])[4], cols(lines[8])[5]);
}
