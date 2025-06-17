mod common;

use common::{run, scratch};
use seamwright::cli::{slug, FAILED, OK, USAGE};

#[test]
fn help_and_version() {
    let r = run(&["--help"]);
    assert_eq!(r.code, OK);
    assert!(
        r.out.contains("Flat patterns for sheet metal work"),
        "{}",
        r.out
    );
    assert!(r.out.contains("profile"));
    let r = run(&["--version"]);
    assert_eq!(r.code, OK);
    assert!(r.out.starts_with("seamwright "));
    let r = run(&["fold"]);
    assert_eq!(r.code, USAGE);
    assert!(r.err.contains("unrecognized subcommand"), "{}", r.err);
    assert_eq!(run(&[]).code, USAGE);
}

#[test]
fn one_bend() {
    let r = run(&[
        "bend",
        "--angle",
        "90",
        "--radius",
        "2",
        "--thickness",
        "2",
        "--k",
        "0.5",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let want = "\
bend 90 deg, inside radius 2, thickness 2, K 0.5
allowance        4.712 mm
outside setback  4 mm
inside setback   2 mm
deduction        3.288 mm
springback       bend to 90.22 deg at radius 1.993 mm
";
    assert_eq!(r.out, want);
}

#[test]
fn one_bend_in_inches_with_the_material_k() {
    let r = run(&[
        "bend",
        "--angle",
        "90",
        "--radius",
        "1/16",
        "--thickness",
        "0.0598",
        "--units",
        "in",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out
            .starts_with("bend 90 deg, inside radius 0.0625, thickness 0.0598, K 0.43\n"),
        "{}",
        r.out
    );
    assert!(r.out.contains(" in\n"));
}

#[test]
fn bend_errors() {
    let r = run(&[
        "bend",
        "--angle",
        "190",
        "--radius",
        "2",
        "--thickness",
        "2",
    ]);
    assert_eq!(r.code, FAILED);
    assert_eq!(
        r.err,
        "seamwright: bend angle: 190 is not between 0 and 180 degrees\n"
    );
    let r = run(&[
        "bend",
        "--angle",
        "90",
        "--radius",
        "2",
        "--thickness",
        "2",
        "--material",
        "wood",
    ]);
    assert_eq!(r.err, "seamwright: cannot read material from \"wood\"\n");
    let r = run(&["bend", "--angle", "90", "--radius", "2"]);
    assert_eq!(r.code, USAGE);
}

#[test]
fn gauge_tables() {
    let r = run(&["gauges", "galvanized", "--units", "in"]);
    assert_eq!(r.code, OK);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "gauge  in");
    assert!(lines.contains(&"   16  0.0635"), "{lines:?}");
    assert_eq!(lines.len(), 24);
    let r = run(&["gauges", "msg"]);
    assert!(r.out.contains("   10  3.4163\n"), "{}", r.out);
    assert_eq!(run(&["gauges", "imperial"]).code, FAILED);
}

#[test]
fn a_profile_on_the_command_line() {
    let r = run(&[
        "profile",
        "25 90 50 -90 25",
        "--radius",
        "1",
        "--thickness",
        "1",
        "--k",
        "0.5",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "blank 96.712 mm long");
    assert_eq!(lines[1], "bend 1  UP 90  at 24.178  from 23 to 25.356");
    assert_eq!(lines[2], "bend 2  DN 90  at 72.534  from 71.356 to 73.712");
    let r = run(&[
        "profile",
        "1 90 2 90 1",
        "--radius",
        "1/32",
        "--thickness",
        "0.03",
        "--units",
        "in",
        "--inside",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.starts_with("blank 4."), "{}", r.out);
    let r = run(&["profile", "25 90", "--radius", "1", "--thickness", "1"]);
    assert_eq!(r.code, FAILED);
    let r = run(&["profile", "25x 90 25", "--radius", "1", "--thickness", "1"]);
    assert_eq!(r.err, "seamwright: cannot read length from \"25x\"\n");
}

const JOB: &str = r#"
[job]
name = "test"
material = "galvanized"
gauge = 24

[[part]]
name = "Hood"
kind = "transition"
width = 300
length = 300
diameter = 150
height = 200
halves = true

[[part]]
name = "pipe"
kind = "cylinder"
diameter = 150
height = 500
quantity = 4
"#;

#[test]
fn drawing_a_job() {
    let dir = scratch("drawing_a_job");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    let out = dir.join("svg");
    let r = run(&["draw", spec.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert_eq!(r.out.lines().count(), 3);
    assert!(r.out.contains("pipe.svg (4 off)"), "{}", r.out);
    let svg = std::fs::read_to_string(out.join("hood-1-of-2.svg")).unwrap();
    assert!(svg.starts_with("<svg "));
    let r = run(&["draw", spec.to_str().unwrap(), "--piece", "pipe"]);
    assert_eq!(r.code, OK);
    assert!(r.out.contains(r#"<g id="pipe">"#));
    let r = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--format",
        "dxf",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.starts_with("999\nseamwright ") && r.out.ends_with("EOF\n"));
    let dxf = dir.join("dxf");
    let r = run(&[
        "draw",
        spec.to_str().unwrap(),
        "-o",
        dxf.to_str().unwrap(),
        "--format",
        "dxf",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(dxf.join("hood-2-of-2.dxf").exists());
    let r = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--format",
        "pdf",
    ]);
    assert_eq!(
        r.err,
        "seamwright: cannot read drawing format from \"pdf\"\n"
    );
    let r = run(&["draw", spec.to_str().unwrap(), "--piece", "lid"]);
    assert_eq!(r.err, "seamwright: draw: no piece named \"lid\"\n");
    let r = run(&["draw", spec.to_str().unwrap()]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("give --out FOLDER"));
    let r = run(&[
        "draw",
        dir.join("missing.toml").to_str().unwrap(),
        "-o",
        "x",
    ]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.starts_with("seamwright: spec: "), "{}", r.err);
}

#[test]
fn slugs() {
    assert_eq!(slug("Hood 1 of 2"), "hood-1-of-2");
    assert_eq!(slug("  elbow / end  "), "elbow-end");
    assert_eq!(slug("***"), "piece");
}

#[test]
fn the_cut_list() {
    let dir = scratch("the_cut_list");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    let r = run(&["list", spec.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out.starts_with("test\ngalvanized 24 gauge (0.701 mm)\n"),
        "{}",
        r.out
    );
    assert!(r.out.lines().last().unwrap().starts_with("total"));
    let r = run(&["list", spec.to_str().unwrap(), "--format", "csv"]);
    assert_eq!(r.out.lines().count(), 4);
    assert!(r.out.contains("\npipe,pipe,4,"), "{}", r.out);
    let r = run(&["list", spec.to_str().unwrap(), "--format", "xml"]);
    assert_eq!(r.err, "seamwright: cannot read list format from \"xml\"\n");
}

#[test]
fn nesting_a_job() {
    let dir = scratch("nesting_a_job");
    let spec = dir.join("job.toml");
    std::fs::write(
        &spec,
        JOB.replace(
            "gauge = 24\n",
            "gauge = 24\nsheet = \"2440 x 1220\"\ngap = 4\n",
        ),
    )
    .unwrap();
    let r = run(&["nest", spec.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert!(
        lines[0].starts_with("1 sheet of 2440 x 1220 mm, "),
        "{}",
        r.out
    );
    assert!(lines[1].starts_with("sheet 1: 6 blanks"), "{}", r.out);
    assert_eq!(lines.len(), 8);
    let out = dir.join("sheets");
    let r = run(&[
        "nest",
        spec.to_str().unwrap(),
        "--sheet",
        "96x48in",
        "--margin",
        "0",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out.starts_with("1 sheet of 2438.4 x 1219.2 mm"),
        "{}",
        r.out
    );
    let svg = std::fs::read_to_string(out.join("sheet-1.svg")).unwrap();
    assert_eq!(svg.matches("<g id=").count(), 7);
    let r = run(&[
        "nest",
        spec.to_str().unwrap(),
        "--sheet",
        "1000x600",
        "--gap",
        "10",
    ]);
    // Two pipes fill each sheet, so the hood halves need a third.
    assert!(r.out.starts_with("3 sheets of 1000 x 600 mm"), "{}", r.out);
    let r = run(&["nest", spec.to_str().unwrap(), "--sheet", "big"]);
    assert_eq!(r.err, "seamwright: cannot read sheet size from \"big\"\n");
    let plain = dir.join("plain.toml");
    std::fs::write(&plain, JOB).unwrap();
    let r = run(&["nest", plain.to_str().unwrap()]);
    assert_eq!(
        r.err,
        "seamwright: nest: give a --sheet size, or a sheet in the job\n"
    );
    let r = run(&["nest", plain.to_str().unwrap(), "--sheet", "300x300"]);
    assert!(r.err.contains("more than the 280 x 280"), "{}", r.err);
    let r = run(&[
        "nest",
        spec.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--format",
        "png",
    ]);
    assert_eq!(r.code, FAILED);
}

#[test]
fn checking_a_job() {
    use seamwright::cli::FINDINGS;
    let dir = scratch("checking_a_job");
    let clean = dir.join("clean.toml");
    std::fs::write(&clean, JOB).unwrap();
    let r = run(&["check", clean.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.out);
    assert_eq!(r.out, "test: no problems found\n");
    let warn = dir.join("warn.toml");
    std::fs::write(&warn, format!("{JOB}\n[[part]]\nname = \"bend\"\nkind = \"elbow\"\ndiameter = 150\nradius = 200\npieces = 3\n")).unwrap();
    let r = run(&["check", warn.to_str().unwrap()]);
    assert_eq!(r.code, FINDINGS);
    assert!(
        r.out
            .starts_with("warning: bend: each joint turns 45.0 degrees"),
        "{}",
        r.out
    );
    let bad = dir.join("bad.toml");
    std::fs::write(
        &bad,
        JOB.replace("gauge = 24\n", "gauge = 24\nsheet = \"400 x 400\"\n"),
    )
    .unwrap();
    let r = run(&["check", bad.to_str().unwrap()]);
    assert_eq!(r.code, FAILED);
    assert!(
        r.out
            .starts_with("error: Hood: Hood 1 of 2 is 514 x 257, bigger than the sheet"),
        "{}",
        r.out
    );
    assert!(r.out.contains("error: pipe: pipe is 500 x 473"));
    let r = run(&["check", dir.join("none.toml").to_str().unwrap()]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.starts_with("seamwright: spec: "));
}

#[test]
fn a_bend_too_open_to_form() {
    let r = run(&[
        "bend",
        "--angle",
        "30",
        "--radius",
        "3000",
        "--thickness",
        "1",
        "--material",
        "aluminium-6061",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.ends_with("springback       springback: a 3000 radius springs more than half way back: roll it instead\n"), "{}", r.out);
}

#[test]
fn a_profile_in_sixteenths() {
    let r = run(&[
        "profile",
        "1 90 2 90 1",
        "--radius",
        "1/16",
        "--thickness",
        "0.0598",
        "--units",
        "in",
        "--fractions",
        "16",
        "--k",
        "0.44",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "blank 3-13/16 in long", "{}", r.out);
    assert!(lines[1].starts_with("bend 1  UP 90  at "));
    let r = run(&[
        "bend",
        "--angle",
        "90",
        "--radius",
        "2",
        "--thickness",
        "2",
        "--fractions",
        "16",
    ]);
    assert_eq!(
        r.err,
        "seamwright: fractions: fractions are for lengths in inches\n"
    );
    let r = run(&[
        "bend",
        "--angle",
        "90",
        "--radius",
        "1/8",
        "--thickness",
        "1/16",
        "--units",
        "in",
        "--fractions",
        "5",
    ]);
    assert_eq!(r.code, FAILED);
}

#[test]
fn gauge_weights_and_the_nearest_gauge() {
    let r = run(&["gauges", "msg", "--material", "mild-steel"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "gauge  mm    kg/m2");
    // 16 gauge is 1.5189 mm; at 7850 kg a cubic metre a square metre weighs 11.92 kg.
    assert!(lines.contains(&"   16  1.5189     11.92"), "{}", r.out);
    let r = run(&[
        "gauges",
        "galvanized",
        "--units",
        "in",
        "--material",
        "galv",
    ]);
    assert!(r.out.starts_with("gauge  in   lb/ft2\n"), "{}", r.out);
    assert!(r.out.contains("   16  0.0635     2.593\n"), "{}", r.out);
    let r = run(&["gauges", "msg", "--nearest", "1.5"]);
    assert_eq!(r.out, "16 gauge, 1.5189 mm, +0.0189 from 1.5\n");
    let r = run(&[
        "gauges",
        "us-standard",
        "--nearest",
        "0.04in",
        "--units",
        "in",
    ]);
    assert_eq!(r.out, "20 gauge, 0.0375 in, -0.0025 from 0.04\n");
    let r = run(&["gauges", "msg", "--nearest", "0.9"]);
    assert_eq!(r.out, "20 gauge, 0.9119 mm, +0.0119 from 0.9\n");
    assert_eq!(run(&["gauges", "msg", "--material", "lead"]).code, FAILED);
}

#[test]
fn drawing_with_dimensions() {
    let dir = scratch("drawing_with_dimensions");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    let r = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--dimensions",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.contains(r#"<g class="dimensions">"#));
    assert!(r.out.contains(">500 mm</text>"), "{}", r.out);
    // DXF has no dimensions to add; the flag leaves it alone.
    let r = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--dimensions",
        "--format",
        "dxf",
    ]);
    assert!(r.out.ends_with("EOF\n"));
}

#[test]
fn drawing_with_a_kerf() {
    let dir = scratch("drawing_with_a_kerf");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    let plain = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--format",
        "dxf",
    ]);
    let cut = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--format",
        "dxf",
        "--kerf",
        "1.5",
    ]);
    assert_eq!(cut.code, OK, "{}", cut.err);
    assert_ne!(plain.out, cut.out);
    // The first vertex moves out by three quarters of a millimetre each way.
    assert!(
        cut.out.contains(" 10\n-0.75\n 20\n-0.75\n"),
        "{}",
        &cut.out[..600]
    );
    let r = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--kerf=-1",
    ]);
    assert_eq!(r.err, "seamwright: kerf: the kerf must be zero or more\n");
}

#[test]
fn two_pieces_one_file_name() {
    let dir = scratch("two_pieces_one_file_name");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, "[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"Hood\"\nkind = \"cylinder\"\ndiameter = 100\nheight = 100\n[[part]]\nname = \"hood\"\nkind = \"cylinder\"\ndiameter = 120\nheight = 100\n").unwrap();
    let out = dir.join("svg");
    let r = run(&["draw", spec.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, FAILED);
    assert_eq!(
        r.err,
        "seamwright: draw: \"Hood\" and \"hood\" would both be written to hood.svg\n"
    );
    assert!(!out.exists(), "nothing is written when names clash");
}

#[test]
fn a_bad_file_is_named() {
    let dir = scratch("a_bad_file_is_named");
    let spec = dir.join("broken.toml");
    std::fs::write(
        &spec,
        "[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = \n",
    )
    .unwrap();
    let r = run(&["list", spec.to_str().unwrap()]);
    assert_eq!(r.code, FAILED);
    let want = format!("seamwright: spec: {}: line 4, column ", spec.display());
    assert!(r.err.starts_with(&want), "{}", r.err);
    // A mistake in a part is not about the file, so it names the part instead.
    std::fs::write(&spec, "[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"c\"\nkind = \"cone\"\nbase = 10\n").unwrap();
    let r = run(&["list", spec.to_str().unwrap()]);
    assert_eq!(r.err, "seamwright: part \"c\": part: needs a height\n");
}

#[test]
fn nest_lists_offcuts_and_placements() {
    let dir = scratch("nest_lists_offcuts_and_placements");
    let spec = dir.join("job.toml");
    std::fs::write(
        &spec,
        JOB.replace("gauge = 24\n", "gauge = 24\nsheet = \"2440 x 1220\"\n"),
    )
    .unwrap();
    let r = run(&["nest", spec.to_str().unwrap()]);
    assert!(
        r.out.lines().nth(1).unwrap().contains(", offcut "),
        "{}",
        r.out
    );
    let r = run(&["nest", spec.to_str().unwrap(), "--list", "csv"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "sheet,piece,copy,x_mm,y_mm,width_mm,height_mm,turned"
    );
    assert_eq!(lines.len(), 1 + 6);
    assert!(
        lines.iter().any(|l| l.starts_with("1,pipe,4,")),
        "{}",
        r.out
    );
    let r = run(&["nest", spec.to_str().unwrap(), "--list", "xml"]);
    assert_eq!(r.err, "seamwright: cannot read nest list from \"xml\"\n");
}

#[test]
fn drawings_with_a_title_block() {
    let dir = scratch("drawings_with_a_title_block");
    let spec = dir.join("job.toml");
    std::fs::write(&spec, JOB).unwrap();
    let r = run(&["draw", spec.to_str().unwrap(), "--piece", "pipe", "--title"]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.contains(r#"<g class="title">"#));
    assert!(r.out.contains(">test</text>"));
    assert!(r.out.contains(">pipe, 4 off</text>"), "{}", r.out);
    assert!(r.out.contains(">galvanized 24 gauge (0.701 mm)</text>"));
    assert!(!r.out.contains("dimensions"));
    let both = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--title",
        "--dimensions",
    ]);
    assert!(both.out.contains("dimensions") && both.out.contains("title"));
}

#[test]
fn an_inch_job_draws_dxf_in_inches() {
    let dir = scratch("an_inch_job_draws_dxf_in_inches");
    let spec = dir.join("vent.toml");
    std::fs::write(&spec, "[job]\nname = \"v\"\nunits = \"in\"\nmaterial = \"galv\"\ngauge = 26\n[[part]]\nname = \"pipe\"\nkind = \"cylinder\"\ndiameter = 4\nheight = 10\n").unwrap();
    let r = run(&[
        "draw",
        spec.to_str().unwrap(),
        "--piece",
        "pipe",
        "--format",
        "dxf",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.contains("$INSUNITS\n 70\n1\n"), "{}", &r.out[..300]);
    // Ten inches tall, written as ten, not 254.
    assert!(r.out.contains(" 20\n10\n") && !r.out.contains(" 20\n254\n"));
}
