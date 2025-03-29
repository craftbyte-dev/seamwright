#![allow(dead_code)]

use std::path::PathBuf;

pub struct Run {
    pub code: i32,
    pub out: String,
    pub err: String,
}

/// Run the command line with these arguments after the program name.
pub fn run(args: &[&str]) -> Run {
    let mut argv = vec!["seamwright".to_string()];
    argv.extend(args.iter().map(|s| s.to_string()));
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = seamwright::cli::run(&argv, &mut out, &mut err);
    Run {
        code,
        out: String::from_utf8(out).unwrap(),
        err: String::from_utf8(err).unwrap(),
    }
}

/// A fresh folder under the target directory for one test to write into.
pub fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
