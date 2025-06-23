mod common;

use common::{run, scratch};
use seamwright::cli::{FAILED, OK};
use seamwright::estimate::Estimate;
use seamwright::spec::Job;

const JOB: &str = r#"
[job]
name = "trim"
material = "steel"
thickness = 1
sheet = "2500 x 1250"

[[part]]
name = "channel"
kind = "profile"
profile = "25 90 50 90 25"
length = 1000
quantity = 3

[[part]]
name = "pipe"
kind = "cylinder"
diameter = 199
height = 500
"#;

#[test]
fn adding_up_a_job() {
    let job = Job::parse(JOB).unwrap();
    let pieces = job.pieces().unwrap();
    let e = Estimate::new(&job, &pieces, job.sheet).unwrap();
    assert_eq!(e.pieces, 4);
    assert_eq!(e.bends, 6);
    assert_eq!(e.sheets, Some(1));
    // A whole sheet bought: 3.125 square metres of 1 mm steel.
    assert!((e.bought.unwrap() - 3.125 * 7.85).abs() < 1e-9);
    let y = e.yield_ratio().unwrap();
    assert!(y > 0.0 && y < 1.0);
    assert!((e.cutting_minutes(2000.0) - e.cut / 2000.0).abs() < 1e-12);
    let no_sheet = Estimate::new(&job, &pieces, None).unwrap();
    assert_eq!(
        (no_sheet.sheets, no_sheet.bought, no_sheet.yield_ratio()),
        (None, None, None)
    );
    assert_eq!(no_sheet.used, e.used);
}

#[test]
fn the_printed_estimate() {
    let job = Job::parse(JOB).unwrap();
    let pieces = job.pieces().unwrap();
    let e = Estimate::new(&job, &pieces, job.sheet).unwrap();
    let s = e.text(&job, Some(2.0), Some(3000.0));
    let lines: Vec<&str> = s.lines().collect();
    assert_eq!(lines[0], "trim");
    assert_eq!(lines[2], "pieces                    4");
    assert_eq!(lines[3], "sheets                    1");
    assert_eq!(lines[4], "metal bought           24.5 kg");
    assert!(lines[7].starts_with("cut ") && lines[7].ends_with(" m"));
    assert_eq!(lines[8], "bends                     6");
    assert_eq!(
        lines[9],
        format!("metal cost       {:>10.2}", 3.125 * 7.85 * 2.0)
    );
    assert!(lines[10].starts_with("cutting ") && lines[10].ends_with(" min"));
    let bare = e.text(&job, None, None);
    assert!(!bare.contains("cost") && !bare.contains("cutting"));
}

#[test]
fn the_estimate_command() {
    let dir = scratch("the_estimate_command");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    let r = run(&[
        "estimate",
        spec.to_str().unwrap(),
        "--price",
        "1.8",
        "--speed",
        "2500",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.contains("\nmetal cost ") && r.out.contains("\ncutting "));
    let r = run(&["estimate", spec.to_str().unwrap(), "--speed", "0"]);
    assert_eq!(r.code, FAILED);
    assert_eq!(
        r.err,
        "seamwright: estimate: the cutting speed must be above zero\n"
    );
    let r = run(&["estimate", spec.to_str().unwrap(), "--price=-1"]);
    assert_eq!(
        r.err,
        "seamwright: estimate: the price must be zero or more\n"
    );
}
