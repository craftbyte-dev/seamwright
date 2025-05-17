mod common;

use common::{run, scratch};
use seamwright::cli::OK;
use seamwright::export::job_json;
use seamwright::spec::Job;
use serde_json::Value;

const JOB: &str = r#"
[job]
name = "vent"
units = "in"
material = "galvanized"
gauge = 26

[[part]]
name = "jack"
kind = "flashing"
diameter = 4
angle = 26.57
height = 4
width = 12
length = 14

[[part]]
name = "pipe"
kind = "cylinder"
diameter = 4
height = 24
quantity = 2
joint = "grooved 1/4"
"#;

fn doc() -> Value {
    let job = Job::parse(JOB).unwrap();
    let text = job_json(&job, &job.pieces().unwrap());
    assert!(text.ends_with("}\n"));
    serde_json::from_str(&text).unwrap()
}

#[test]
fn the_job_and_its_pieces() {
    let d = doc();
    assert!(d["generator"].as_str().unwrap().starts_with("seamwright "));
    assert_eq!(d["job"], "vent");
    assert_eq!(d["material"], "galvanized");
    assert_eq!(d["thickness_mm"], 0.5512);
    let pieces = d["pieces"].as_array().unwrap();
    let names: Vec<&str> = pieces.iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["jack collar", "jack plate", "pipe"]);
    assert_eq!(pieces[2]["quantity"], 2);
    assert_eq!(d["totals"]["pieces"], 4);
}

#[test]
fn geometry_in_millimetres() {
    let d = doc();
    let plate = &d["pieces"][1];
    assert_eq!(plate["width_mm"], 304.8);
    assert_eq!(plate["height_mm"], 355.6);
    assert_eq!(plate["holes"].as_array().unwrap().len(), 1);
    assert_eq!(plate["outline"][2], serde_json::json!([304.8, 355.6]));
    assert_eq!(plate["labels"][0]["text"], "UP SLOPE");
    let pipe = &d["pieces"][2];
    let kinds: Vec<&str> = pipe["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["kind"].as_str().unwrap())
        .collect();
    assert!(
        kinds.contains(&"seam") && kinds.contains(&"mark"),
        "{kinds:?}"
    );
    // No coordinate prints as minus zero.
    let text = serde_json::to_string(&d).unwrap();
    assert!(!text.contains("-0.0,") && !text.contains("-0.0]"));
}

#[test]
fn the_export_command() {
    let dir = scratch("the_export_command");
    let spec = dir.join("vent.toml");
    std::fs::write(&spec, JOB).unwrap();
    let r = run(&["export", spec.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    let d: Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(d["pieces"].as_array().unwrap().len(), 3);
    let out = dir.join("vent.json");
    let r = run(&[
        "export",
        spec.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(r.code, OK);
    assert_eq!(r.out, format!("wrote {}\n", out.display()));
    assert!(std::fs::read_to_string(&out)
        .unwrap()
        .starts_with("{\n  \"generator\""));
}
