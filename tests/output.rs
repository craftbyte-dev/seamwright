//! Every command reports a failing output stream as an error, never a panic.

mod common;

use common::scratch;
use seamwright::cli::{run, FAILED};
use std::io::{self, Write};

/// A writer that refuses everything, like a closed pipe or a full disk.
struct Broken;

impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "the pipe is closed",
        ))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

const JOB: &str = r#"
[job]
name = "out"
material = "steel"
thickness = 1
sheet = "2500 x 1250"

[[part]]
name = "pipe"
kind = "cylinder"
diameter = 200
height = 300

[[part]]
name = "angle"
kind = "profile"
profile = "30 90 30"
length = 500

[[part]]
name = "warn"
kind = "elbow"
diameter = 200
radius = 300
pieces = 3
"#;

fn fails(args: &[&str]) {
    let mut argv = vec!["seamwright".to_string()];
    argv.extend(args.iter().map(|s| s.to_string()));
    let mut err = Vec::new();
    let code = run(&argv, &mut Broken, &mut err);
    let err = String::from_utf8(err).unwrap();
    assert_eq!(code, FAILED, "{args:?}: {err}");
    assert_eq!(err, "seamwright: output: the pipe is closed\n", "{args:?}");
}

#[test]
fn shop_commands() {
    fails(&["bend", "--angle", "90", "--radius", "1", "--thickness", "1"]);
    fails(&["gauges", "msg"]);
    fails(&["gauges", "msg", "--nearest", "1.5"]);
    fails(&["profile", "30 90 30", "--radius", "1", "--thickness", "1"]);
    fails(&["format"]);
}

#[test]
fn job_commands() {
    let dir = scratch("output_job_commands");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    let s = spec.to_str().unwrap();
    fails(&["check", s]);
    fails(&["list", s]);
    fails(&["list", s, "--format", "csv"]);
    fails(&["nest", s]);
    fails(&["nest", s, "--list", "csv"]);
    fails(&["draw", s, "--piece", "pipe"]);
    fails(&["export", s]);
    fails(&["table", s, "--part", "angle"]);
    fails(&["estimate", s]);
}

#[test]
fn a_clean_check_that_cannot_say_so() {
    let dir = scratch("output_clean_check");
    let spec = dir.join("job.toml");
    std::fs::write(
        &spec,
        "[job]\nname = \"c\"\nmaterial = \"steel\"\nthickness = 1\n",
    )
    .unwrap();
    fails(&["check", spec.to_str().unwrap()]);
}

#[test]
fn a_folder_that_cannot_be_made() {
    let dir = scratch("output_folder_that_cannot_be_made");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    // A file stands where the folder should go.
    let blocked = dir.join("blocked");
    std::fs::write(&blocked, "not a folder").unwrap();
    for cmd in ["draw", "nest"] {
        let mut argv: Vec<String> = [
            "seamwright",
            cmd,
            spec.to_str().unwrap(),
            "-o",
            blocked.to_str().unwrap(),
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        if cmd == "nest" {
            argv.push("--format".into());
            argv.push("dxf".into());
        }
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run(&argv, &mut out, &mut err), FAILED, "{cmd}");
        assert!(
            String::from_utf8(err)
                .unwrap()
                .starts_with("seamwright: output: "),
            "{cmd}"
        );
    }
}
