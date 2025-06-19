use seamwright::bend::Bend;
use seamwright::pattern::LineKind;
use seamwright::spec::Job;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn job(parts: &str) -> Job {
    Job::parse(&format!(
        "[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n{parts}"
    ))
    .unwrap()
}

#[test]
fn a_cylinder_on_the_mean_line() {
    let j = job("[[part]]\nname = \"pipe\"\nkind = \"cylinder\"\ndiameter = 199\nheight = 300\nquantity = 3\n");
    let p = j.pieces().unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].quantity, 3);
    assert_eq!(p[0].part, "pipe");
    // An inside diameter of 199 in 1 mm sheet rolls on a mean diameter of 200.
    assert!(near(p[0].pattern.bounds().width(), 200.0 * PI, 1e-9));
}

#[test]
fn outside_and_mean_faces() {
    let outside = Job::parse(
        "[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\nfaces = \"outside\"\n[[part]]\nkind = \"cylinder\"\ndiameter = 201\nheight = 10\n",
    )
    .unwrap();
    let w = outside.pieces().unwrap()[0].pattern.bounds().width();
    assert!(near(w, 200.0 * PI, 1e-9));
}

#[test]
fn elbow_gores_multiply_by_quantity() {
    let j = job("[[part]]\nname = \"bend\"\nkind = \"elbow\"\ndiameter = 199\nradius = 300\npieces = 4\nquantity = 2\n");
    let p = j.pieces().unwrap();
    assert_eq!(p.len(), 2);
    assert_eq!((p[0].quantity, p[1].quantity), (4, 4));
    assert_eq!(p[0].pattern.name, "bend end");
}

#[test]
fn cones_and_transitions_in_pieces() {
    let j = job(concat!(
        "[[part]]\nname = \"bin\"\nkind = \"cone\"\nbase = 999\ntop = 399\nheight = 500\npieces = 2\n",
        "[[part]]\nname = \"hood\"\nkind = \"transition\"\nwidth = 599\nlength = 399\ndiameter = 249\nheight = 300\nhalves = true\nseam = \"corner\"\n",
        "[[part]]\nname = \"point\"\nkind = \"cone\"\nbase = 299\nheight = 300\n",
        "[[part]]\nname = \"lean\"\nkind = \"oblique\"\nbase = 299\ntop = 99\nheight = 300\noffset = [50, 0]\n",
    ));
    let p = j.pieces().unwrap();
    let names: Vec<_> = p.iter().map(|x| x.pattern.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "bin 1 of 2",
            "bin 2 of 2",
            "hood 1 of 2",
            "hood 2 of 2",
            "point",
            "lean"
        ]
    );
}

#[test]
fn a_profile_blank_with_bend_lines() {
    let j = job("[[part]]\nname = \"channel\"\nkind = \"profile\"\nprofile = \"25 90 50 -90 25\"\nlength = 1000\nradius = 1\n");
    let p = &j.pieces().unwrap()[0].pattern;
    let k = j.k_at(1.0);
    assert_eq!(k, 0.43);
    let one = Bend::new(90.0, 1.0, 1.0, k).unwrap();
    assert!(near(
        p.bounds().width(),
        100.0 - 2.0 * one.deduction(),
        1e-9
    ));
    assert!(near(p.bounds().height(), 1000.0, 1e-9));
    let bends: Vec<_> = p
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Bend)
        .collect();
    assert_eq!(bends.len(), 2);
    // Mild steel at a radius of one thickness springs back a quarter degree.
    assert_eq!(p.labels[0].text, "UP 90 to 90.2");
    assert_eq!(p.labels[1].text, "DN 90 to 90.2");
}

#[test]
fn the_job_k_factor_and_radius() {
    let j = Job::parse(
        "[job]\nname = \"t\"\nmaterial = \"stainless\"\nthickness = 2\nk = 0.4\n[[part]]\nkind = \"profile\"\nprofile = \"30 90 30\"\nlength = 100\n",
    )
    .unwrap();
    assert_eq!(j.k_at(0.1), 0.4);
    assert_eq!(j.default_radius(), 2.0);
    let w = j.pieces().unwrap()[0].pattern.bounds().width();
    let one = Bend::new(90.0, 2.0, 2.0, 0.4).unwrap();
    assert!(near(w, 60.0 - one.deduction(), 1e-9));
}

#[test]
fn errors_carry_the_part_name() {
    let j =
        job("[[part]]\nname = \"short\"\nkind = \"profile\"\nprofile = \"1 90 50\"\nlength = 10\n");
    let e = j.pieces().unwrap_err();
    assert_eq!(
        e.to_string(),
        "part \"short\": profile: leg 1 is 1 long but its bends take 2.000 of it"
    );
    let j = job("[[part]]\nname = \"tight\"\nkind = \"elbow\"\ndiameter = 299\nradius = 100\n");
    assert!(j
        .pieces()
        .unwrap_err()
        .to_string()
        .starts_with("part \"tight\": elbow: the bend radius"));
}

#[test]
fn joints_and_edge_finishes() {
    let plain =
        job("[[part]]\nname = \"pipe\"\nkind = \"cylinder\"\ndiameter = 199\nheight = 300\n");
    let seamed = job(concat!(
        "[[part]]\nname = \"pipe\"\nkind = \"cylinder\"\ndiameter = 199\nheight = 300\n",
        "joint = \"grooved 6\"\nedges = { top = \"flange 12\", bottom = \"wired 4\" }\n",
    ));
    assert_eq!(seamed.parts[0].edges.len(), 2);
    assert_eq!(seamed.parts[0].edges[0].0, "bottom");
    let a = plain.pieces().unwrap()[0].pattern.bounds();
    let b = seamed.pieces().unwrap()[0].pattern.bounds();
    assert!(near(b.width(), a.width() + 18.0, 1e-9));
    assert!(near(b.height(), a.height() + 12.0 + 10.0, 1e-9));
}

#[test]
fn elbow_gores_take_their_joints() {
    let j = job(concat!(
        "[[part]]\nname = \"bend\"\nkind = \"elbow\"\ndiameter = 199\nradius = 300\npieces = 3\n",
        "joint = \"pittsburgh 8\"\nedges = { top = \"lap 10\" }\n",
    ));
    let p = j.pieces().unwrap();
    assert_eq!(p.len(), 2);
    for piece in &p {
        let seams = piece
            .pattern
            .lines
            .iter()
            .filter(|l| l.kind == LineKind::Seam)
            .count();
        assert_eq!(seams, 3, "{}", piece.pattern.name);
    }
}

#[test]
fn bad_edges() {
    let j = job("[[part]]\nname = \"pipe\"\nkind = \"cylinder\"\ndiameter = 99\nheight = 30\nedges = { side = \"hem 5\" }\n");
    assert_eq!(
        j.pieces().unwrap_err().to_string(),
        "part \"pipe\": seam: pipe has no edge \"side\""
    );
    let e = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"p\"\nkind = \"cylinder\"\ndiameter = 99\nheight = 30\njoint = \"lap 5\"\nedges = { \"seam end\" = \"hem 5\" }\n").unwrap_err();
    assert_eq!(
        e.to_string(),
        "part \"p\": part: the seam end edge already takes the joint"
    );
    let e = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"p\"\nkind = \"profile\"\nprofile = \"10\"\nlength = 30\njoint = \"lap 5\"\n").unwrap_err();
    assert_eq!(e.to_string(), "part \"p\": part: a profile has no joint");
    let e = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"p\"\nkind = \"cone\"\nbase = 9\nheight = 9\njoint = \"glue 5\"\n").unwrap_err();
    assert_eq!(e.to_string(), "part \"p\": cannot read seam from \"glue\"");
}

#[test]
fn a_branch_and_its_hole() {
    let j = job(concat!(
        "[[part]]\nname = \"take off\"\nkind = \"branch\"\nmain = 299\ndiameter = 149\nlength = 300\n",
        "eccentric = 25\nangle = 60\nquantity = 2\njoint = \"lap 10\"\nedges = { foot = \"flange 8\" }\n",
    ));
    let p = j.pieces().unwrap();
    assert_eq!(p.len(), 2);
    assert_eq!(p[0].pattern.name, "take off");
    assert_eq!(p[1].pattern.name, "take off hole");
    assert!(!p[0].template && p[1].template);
    assert_eq!((p[0].quantity, p[1].quantity), (2, 2));
    // Allowances go on the branch, never on the template.
    assert!(p[1].pattern.lines.iter().all(|l| l.kind != LineKind::Seam));
    let seams = p[0]
        .pattern
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Seam)
        .count();
    assert_eq!(seams, 2);
    match j.parts[0].kind {
        seamwright::spec::Kind::Branch {
            eccentric, angle, ..
        } => {
            assert_eq!((eccentric, angle), (25.0, 60.0));
        }
        ref other => panic!("{other:?}"),
    }
}

#[test]
fn a_branch_too_wide_for_its_main() {
    let j = job("[[part]]\nname = \"t\"\nkind = \"branch\"\nmain = 149\ndiameter = 149\neccentric = 20\nlength = 300\n");
    assert!(j
        .pieces()
        .unwrap_err()
        .to_string()
        .contains("runs off the side of the main"));
}

#[test]
fn a_rectangular_elbow_with_pittsburgh_corners() {
    let plain = job(
        "[[part]]\nname = \"e\"\nkind = \"rect-elbow\"\nwidth = 399\ndepth = 299\nradius = 200\n",
    );
    let locked = job("[[part]]\nname = \"e\"\nkind = \"rect-elbow\"\nwidth = 399\ndepth = 299\nradius = 200\ntangent = 50\njoint = \"pittsburgh 8\"\nedges = { start = \"flange 20\" }\nquantity = 3\n");
    let a = plain.pieces().unwrap();
    let b = locked.pieces().unwrap();
    assert_eq!(a.len(), 3);
    assert_eq!((b[0].quantity, b[1].quantity, b[2].quantity), (6, 3, 3));
    // The wrappers widen by a flange on each side, the cheeks by a pocket
    // on the heel and the throat.
    let w0 = a[2].pattern.bounds().height();
    let w1 = b[2].pattern.bounds().height();
    assert!(near(w1 - w0, 16.0, 1e-9), "{w0} {w1}");
    let seams = b[0]
        .pattern
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Seam)
        .count();
    assert_eq!(seams, 3);
}

#[test]
fn hoppers_whole_or_in_sides() {
    let whole = job("[[part]]\nname = \"bin\"\nkind = \"hopper\"\nwidth = 799\nlength = 599\noutlet = [299, 199]\nheight = 400\njoint = \"lap 15\"\n");
    let p = whole.pieces().unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!(
        p[0].pattern
            .lines
            .iter()
            .filter(|l| l.kind == LineKind::Bend)
            .count(),
        3
    );
    let apart = job("[[part]]\nname = \"bin\"\nkind = \"hopper\"\nwidth = 799\nlength = 599\noutlet = [299, 199]\nheight = 400\nseparate = true\noffset = [50, 0]\n");
    let p = apart.pieces().unwrap();
    assert_eq!(p.len(), 4);
    assert_eq!(p[3].pattern.name, "bin side 4");
    let e = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"b\"\nkind = \"hopper\"\nwidth = 9\nlength = 9\nheight = 9\n").unwrap_err();
    assert_eq!(e.to_string(), "part \"b\": part: needs an outlet");
}

#[test]
fn a_roof_flashing() {
    let j = job("[[part]]\nname = \"vent\"\nkind = \"flashing\"\ndiameter = 99\nangle = 30\nheight = 150\nwidth = 400\nlength = 500\njoint = \"lap 10\"\nedges = { top = \"hem 8\" }\n");
    let p = j.pieces().unwrap();
    assert_eq!(p.len(), 2);
    assert_eq!(p[0].pattern.name, "vent collar");
    assert_eq!(p[1].pattern.name, "vent plate");
    assert_eq!(p[1].pattern.holes.len(), 1);
    let seams = p[0]
        .pattern
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Seam)
        .count();
    assert_eq!(seams, 2);
    let e = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"v\"\nkind = \"flashing\"\ndiameter = 99\nheight = 150\nwidth = 400\nlength = 500\n").unwrap_err();
    assert_eq!(e.to_string(), "part \"v\": part: needs an angle");
}

#[test]
fn elbow_gores_from_a_strip() {
    let j = job("[[part]]\nname = \"bend\"\nkind = \"elbow\"\ndiameter = 199\nradius = 300\npieces = 4\nstrip = true\nquantity = 2\njoint = \"grooved 5\"\n");
    let p = j.pieces().unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].pattern.name, "bend strip");
    assert_eq!(p[0].quantity, 2);
    let cuts = p[0]
        .pattern
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Cut)
        .count();
    assert_eq!(cuts, 3);
    // The grooved seam runs the length of the strip, both edges.
    let seams = p[0]
        .pattern
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Seam)
        .count();
    assert_eq!(seams, 2);
}

#[test]
fn a_branch_with_its_main() {
    let j = job("[[part]]\nname = \"tee\"\nkind = \"branch\"\nmain = 299\ndiameter = 149\nlength = 300\nrun = 500\njoint = \"lap 10\"\nedges = { foot = \"flange 8\" }\n");
    let p = j.pieces().unwrap();
    assert_eq!(p.len(), 2);
    assert_eq!(p[1].pattern.name, "tee main");
    assert!(!p[1].template);
    assert_eq!(p[1].pattern.holes.len(), 1);
    // The joint closes both pipes; the foot flange is the branch's alone.
    let seams = |x: &seamwright::pattern::Pattern| {
        x.lines.iter().filter(|l| l.kind == LineKind::Seam).count()
    };
    assert_eq!((seams(&p[0].pattern), seams(&p[1].pattern)), (2, 1));
}

#[test]
fn both_hands_of_an_offset_part() {
    let j = job("[[part]]\nname = \"lean\"\nkind = \"oblique\"\nbase = 299\ntop = 149\nheight = 300\noffset = [60, 40]\nhand = \"both\"\nquantity = 2\n");
    let p = j.pieces().unwrap();
    let names: Vec<_> = p.iter().map(|x| x.pattern.name.as_str()).collect();
    assert_eq!(names, ["lean right", "lean left"]);
    assert_eq!((p[0].quantity, p[1].quantity), (2, 2));
    // A mirror image: the same area, the outline turned over.
    assert!(near(p[0].pattern.area(), p[1].pattern.area(), 1e-6));
    let a = p[0].pattern.outline[3];
    let w = p[0].pattern.bounds().width();
    assert!(p[1]
        .pattern
        .outline
        .iter()
        .any(|q| near(q.x, w - a.x, 1e-6) && near(q.y, a.y, 1e-6)));
    let left = job("[[part]]\nname = \"lean\"\nkind = \"oblique\"\nbase = 299\nheight = 300\noffset = [60, 0]\nhand = \"left\"\n");
    assert_eq!(left.pieces().unwrap()[0].pattern.name, "lean");
    let e = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"p\"\nkind = \"cylinder\"\ndiameter = 9\nheight = 9\nhand = \"up\"\n").unwrap_err();
    assert_eq!(e.to_string(), "part \"p\": cannot read hand from \"up\"");
}

#[test]
fn a_reducer_cut_to_a_slope() {
    let j = job("[[part]]\nname = \"r\"\nkind = \"cone\"\nbase = 399\ntop = 199\nheight = 300\ntilt = 10\njoint = \"lap 8\"\n");
    let p = j.pieces().unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!(
        p[0].pattern
            .lines
            .iter()
            .filter(|l| l.kind == LineKind::Seam)
            .count(),
        1
    );
    let e = Job::parse("[job]\nname = \"t\"\nmaterial = \"steel\"\nthickness = 1\n[[part]]\nname = \"r\"\nkind = \"cone\"\nbase = 399\ntop = 199\nheight = 300\ntilt = 10\npieces = 2\n").unwrap().pieces().unwrap_err();
    assert_eq!(
        e.to_string(),
        "part \"r\": cone: a cone with a tilted top is laid out in one piece"
    );
}
