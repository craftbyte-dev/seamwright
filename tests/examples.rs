//! Every example job reads, checks clean, nests on its own sheet and draws.

mod common;

use common::{run, scratch};
use seamwright::check::check;
use seamwright::cli::OK;
use seamwright::nest::nest;
use seamwright::spec::Job;
use std::path::PathBuf;

fn examples() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    out.sort();
    out
}

fn load(path: &PathBuf) -> Job {
    let text = std::fs::read_to_string(path).unwrap();
    Job::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn there_are_examples() {
    let names: Vec<String> = examples()
        .iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    assert!(names.len() >= 4, "{names:?}");
    assert!(names.contains(&"kitchen-extract".to_string()));
}

#[test]
fn every_example_checks_clean() {
    for path in examples() {
        let job = load(&path);
        let found = check(&job);
        assert!(found.is_empty(), "{}: {found:?}", path.display());
        assert!(job.sheet.is_some(), "{} names no sheet", path.display());
    }
}

#[test]
fn every_example_nests_on_its_sheet() {
    for path in examples() {
        let job = load(&path);
        let pieces = job.pieces().unwrap();
        let n = nest(&pieces, job.sheet.unwrap()).unwrap();
        let wanted: usize = pieces
            .iter()
            .filter(|p| !p.template)
            .map(|p| p.quantity)
            .sum();
        assert_eq!(n.placed(), wanted, "{}", path.display());
        assert!(
            n.utilisation() > 0.2,
            "{}: {}",
            path.display(),
            n.utilisation()
        );
    }
}

#[test]
fn every_piece_draws_both_ways() {
    for path in examples() {
        let job = load(&path);
        for p in job.pieces().unwrap() {
            let svg = seamwright::svg::pattern(&p.pattern);
            assert!(svg.contains("<polygon points=\""), "{}", p.pattern.name);
            let dxf = seamwright::dxf::pattern(&p.pattern);
            assert!(dxf.ends_with("EOF\n"));
            assert!(p.pattern.area() > 0.0, "{}", p.pattern.name);
        }
    }
}

#[test]
fn the_command_line_runs_every_example() {
    let out = scratch("the_command_line_runs_every_example");
    for path in examples() {
        let spec = path.to_str().unwrap();
        let r = run(&["check", spec]);
        assert_eq!(r.code, OK, "{spec}: {}", r.out);
        let r = run(&["list", spec]);
        assert_eq!(r.code, OK, "{spec}: {}", r.err);
        assert!(r.out.contains("\ntotal"));
        let dir = out.join(path.file_stem().unwrap());
        let r = run(&["nest", spec, "-o", dir.to_str().unwrap()]);
        assert_eq!(r.code, OK, "{spec}: {}", r.err);
        assert!(dir.join("sheet-1.svg").exists());
    }
}
