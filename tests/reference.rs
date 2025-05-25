mod common;

use common::run;
use seamwright::check::check;
use seamwright::cli::OK;
use seamwright::reference::REFERENCE;
use seamwright::spec::{kinds, Job};

#[test]
fn the_reference_reads_and_checks_clean() {
    let job = Job::parse(REFERENCE).unwrap();
    assert_eq!(job.parts.len(), kinds().len());
    let found = check(&job);
    assert!(found.is_empty(), "{found:?}");
    let pieces = job.pieces().unwrap();
    assert!(pieces.len() > job.parts.len());
}

#[test]
fn every_kind_and_field_is_shown() {
    for (kind, fields) in kinds() {
        let at = REFERENCE
            .find(&format!("kind = \"{kind}\""))
            .unwrap_or_else(|| panic!("no {kind} in the reference"));
        let block = REFERENCE[at..].split("[[part]]").next().unwrap();
        for f in *fields {
            let shown = block
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{f} = ")));
            assert!(shown, "{kind} does not show {f}");
        }
    }
}

#[test]
fn the_format_command_prints_it() {
    let r = run(&["format"]);
    assert_eq!(r.code, OK);
    assert_eq!(r.out, REFERENCE);
    assert!(r.out.starts_with("# seamwright job reference."));
}
