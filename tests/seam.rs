use seamwright::cone::Cone;
use seamwright::cylinder::{Cut, Cylinder};
use seamwright::geom::{p2, P2};
use seamwright::pattern::{LineKind, Pattern};
use seamwright::seam::{extend_edge, join, offset_chain, Seam};
use seamwright::transition::RectToRound;
use seamwright::units::{Unit, MM_PER_INCH};
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn near2(a: P2, b: P2) -> bool {
    near(a.x, b.x, 1e-9) && near(a.y, b.y, 1e-9)
}

#[test]
fn reading_seams() {
    assert_eq!(
        Seam::parse("lap 12", Unit::Mm).unwrap(),
        Seam::Lap { width: 12.0 }
    );
    assert_eq!(
        Seam::parse("pittsburgh 5/16in", Unit::Mm).unwrap(),
        Seam::Pittsburgh {
            depth: 5.0 / 16.0 * MM_PER_INCH
        }
    );
    assert_eq!(
        Seam::parse("Wired 1/8", Unit::Inch).unwrap(),
        Seam::Wired { wire: 3.175 }
    );
    assert_eq!(
        Seam::parse("double-hem 6", Unit::Mm).unwrap().name(),
        "double-hem"
    );
    assert!(Seam::parse("rivet 6", Unit::Mm).is_err());
    assert!(Seam::parse("lap", Unit::Mm).is_err());
    assert!(Seam::parse("lap 0", Unit::Mm).is_err());
    assert!(Seam::parse("lap x", Unit::Mm).is_err());
}

#[test]
fn allowances_by_kind() {
    assert_eq!(Seam::Lap { width: 12.0 }.allowances(), (12.0, 0.0));
    assert_eq!(Seam::Grooved { width: 6.0 }.allowances(), (9.0, 9.0));
    assert_eq!(Seam::Standing { width: 10.0 }.allowances(), (20.0, 10.0));
    assert_eq!(Seam::Hem { width: 8.0 }.allowances(), (8.0, 0.0));
    assert_eq!(Seam::DoubleHem { width: 8.0 }.allowances(), (16.0, 0.0));
    assert_eq!(Seam::Wired { wire: 4.0 }.allowances(), (10.0, 0.0));
    assert_eq!(Seam::Flange { width: 15.0 }.allowances(), (15.0, 0.0));
    // The common 5/16 in Pittsburgh takes an inch on the pocket edge.
    let (pocket, flange) = Seam::Pittsburgh {
        depth: 5.0 / 16.0 * MM_PER_INCH,
    }
    .allowances();
    assert!(near(pocket, MM_PER_INCH, 1e-9));
    assert!(near(flange, 7.9375, 1e-9));
}

#[test]
fn offsetting_a_chain() {
    // Along +x the outside of an anticlockwise outline is below.
    let o = offset_chain(&[p2(0.0, 0.0), p2(10.0, 0.0)], 2.0);
    assert!(near2(o[0], p2(0.0, -2.0)) && near2(o[1], p2(10.0, -2.0)));
    // A right angle corner is mitred out to the corner of the offset lines.
    let o = offset_chain(&[p2(0.0, 0.0), p2(10.0, 0.0), p2(10.0, 10.0)], 2.0);
    assert!(near2(o[1], p2(12.0, -2.0)), "{o:?}");
    assert!(near2(o[2], p2(12.0, 10.0)));
    // A hairpin is held to twice the distance.
    let o = offset_chain(&[p2(0.0, 0.0), p2(10.0, 0.0), p2(0.0, 0.001)], 1.0);
    assert!(o[1].dist(p2(10.0, 0.0)) <= 2.0 + 1e-9);
    assert!(offset_chain(&[p2(1.0, 1.0)], 5.0) == vec![p2(1.0, 1.0)]);
}

#[test]
fn a_cylinder_names_its_edges() {
    let c = Cylinder::new(100.0, Cut::square(0.0), Cut::square(200.0)).unwrap();
    let p = c.pattern("pipe");
    let names: Vec<_> = p.edges.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["bottom", "seam end", "top", "seam start"]);
    let (_, start) = p.edge_points("seam start").unwrap();
    assert_eq!(start.len(), 2);
    assert!(start.iter().all(|q| q.x.abs() < 1e-9));
    assert_eq!(p.edge_points("bottom").unwrap().1.len(), 49);
    assert!(p.edge_points("side").is_none());
}

#[test]
fn a_grooved_seam_on_a_pipe() {
    let c = Cylinder::new(100.0, Cut::square(0.0), Cut::square(200.0)).unwrap();
    let mut p = c.pattern("pipe");
    let before = p.bounds().width();
    join(
        &mut p,
        Seam::Grooved { width: 6.0 },
        "seam start",
        "seam end",
    )
    .unwrap();
    assert!(near(p.bounds().width(), before + 18.0, 1e-9));
    assert!(near(p.area(), (100.0 * PI + 18.0) * 200.0, 1e-6));
    let seams: Vec<_> = p
        .lines
        .iter()
        .filter(|l| l.kind == LineKind::Seam)
        .collect();
    assert_eq!(seams.len(), 2);
    // A second allowance on the same edge goes on beyond the first.
    extend_edge(&mut p, "seam end", 5.0).unwrap();
    assert!(near(p.bounds().width(), before + 23.0, 1e-9));
}

#[test]
fn a_pittsburgh_on_a_slant_cut() {
    let c = Cylinder::new(
        150.0,
        Cut::square(0.0),
        Cut {
            height: 200.0,
            tilt: 30.0,
        },
    )
    .unwrap();
    let mut p = c.pattern("gore");
    let area = p.area();
    let (pocket, flange) = Seam::Pittsburgh { depth: 8.0 }.allowances();
    join(
        &mut p,
        Seam::Pittsburgh { depth: 8.0 },
        "seam start",
        "seam end",
    )
    .unwrap();
    // Both seam edges are the short side of the gore.
    let short = c.shortest();
    assert!(near(p.area(), area + (pocket + flange) * short, 1e-6));
}

#[test]
fn a_wired_edge_follows_the_curve() {
    let c = Cylinder::new(
        200.0,
        Cut::square(0.0),
        Cut {
            height: 150.0,
            tilt: 20.0,
        },
    )
    .unwrap();
    let mut p = c.pattern("collar");
    let top = p.edge_points("top").unwrap().1;
    let length: f64 = top.windows(2).map(|w| w[0].dist(w[1])).sum();
    let area = p.area();
    extend_edge(&mut p, "top", 5.0).unwrap();
    // A band 5 wide along the wave, give or take its gentle curvature.
    let added = p.area() - area;
    assert!(
        near(added, 5.0 * length, 5.0 * length * 0.01),
        "{added} {}",
        5.0 * length
    );
    let e = p.edge("top").unwrap();
    assert!(e.start.y > top[0].y);
}

#[test]
fn cones_and_transitions_name_their_edges() {
    let cone = Cone::new(300.0, 100.0, 200.0).unwrap();
    let p = &cone.patterns("reducer")[0];
    let names: Vec<_> = p.edges.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["base", "seam end", "top", "seam start"]);
    assert_eq!(p.edge_points("seam end").unwrap().1.len(), 2);
    let point = Cone::new(300.0, 0.0, 200.0).unwrap();
    let p = &point.patterns("cap")[0];
    assert!(p.edge("top").is_none());
    assert_eq!(p.edge_points("seam start").unwrap().1.len(), 2);
    let t = RectToRound::new(400.0, 300.0, 200.0, 250.0).unwrap();
    let mut p = t.pattern("hood").unwrap();
    assert_eq!(p.edge_points("rectangle").unwrap().1.len(), 6);
    assert_eq!(p.edge_points("round").unwrap().1.len(), 49);
    let width =
        p.edge_points("seam start").unwrap().1[0].dist(p.edge_points("seam start").unwrap().1[1]);
    assert!(near(width, t.seam_length(), 1e-9));
    let area = p.area();
    join(&mut p, Seam::Lap { width: 10.0 }, "seam start", "seam end").unwrap();
    assert!(near(p.area(), area + 10.0 * t.seam_length(), 1e-6));
}

#[test]
fn edges_survive_moves_and_mirrors() {
    let mut p = Pattern::rectangle("r", 30.0, 10.0);
    p.name_edge("left", p2(0.0, 10.0), p2(0.0, 0.0));
    p.translate(p2(5.0, 5.0));
    assert!(near2(p.edge("left").unwrap().start, p2(5.0, 15.0)));
    p.mirror();
    let (_, pts) = p.edge_points("left").unwrap();
    assert_eq!(pts.len(), 2);
    assert!(pts.iter().all(|q| near(q.x, 30.0, 1e-9)), "{pts:?}");
    let e = extend_edge(&mut p, "right", 3.0).unwrap_err();
    assert_eq!(e.to_string(), "seam: r has no edge \"right\"");
    extend_edge(&mut p, "left", 0.0).unwrap();
    assert_eq!(p.outline.len(), 4);
    assert!(!p.replace_edge("left", vec![p2(0.0, 0.0)]));
    assert!(!p.replace_edge("nothing", vec![p2(0.0, 0.0), p2(1.0, 1.0)]));
}

#[test]
fn a_strip_given_clockwise_still_names_its_edges() {
    // Rail a along the top, rail b along the bottom: the outline runs
    // clockwise and is turned round when the pattern is made.
    let (a0, a1, b0, b1) = (p2(0.0, 10.0), p2(10.0, 10.0), p2(0.0, 0.0), p2(10.0, 0.0));
    let mut p = Pattern::new("strip", vec![a0, a1, b1, b0]);
    assert_eq!(p.outline[0], b0);
    p.name_strip((a0, a1), (b0, b1), ["upper", "right", "lower", "left"]);
    for (name, x, y) in [
        ("upper", None, Some(10.0)),
        ("lower", None, Some(0.0)),
        ("right", Some(10.0), None),
        ("left", Some(0.0), None),
    ] {
        let (_, pts) = p.edge_points(name).unwrap();
        assert_eq!(pts.len(), 2, "{name}");
        for q in pts {
            if let Some(x) = x {
                assert!(near(q.x, x, 1e-12), "{name} {q:?}");
            }
            if let Some(y) = y {
                assert!(near(q.y, y, 1e-12), "{name} {q:?}");
            }
        }
    }
    // Extending the upper rail moves it up, out of the strip.
    extend_edge(&mut p, "upper", 4.0).unwrap();
    assert!(near(p.bounds().max.y, 14.0, 1e-12));
}

#[test]
fn kerf_moves_outlines_out_and_holes_in() {
    use seamwright::seam::{kerf_compensated, offset_closed};
    let square = vec![
        p2(0.0, 0.0),
        p2(100.0, 0.0),
        p2(100.0, 100.0),
        p2(0.0, 100.0),
    ];
    let out = offset_closed(&square, 1.0);
    assert!(
        near2(out[0], p2(-1.0, -1.0)) && near2(out[2], p2(101.0, 101.0)),
        "{out:?}"
    );
    assert_eq!(offset_closed(&square, 0.0), square);
    let mut p = Pattern::rectangle("plate", 100.0, 100.0);
    p.hole(vec![
        p2(40.0, 40.0),
        p2(60.0, 40.0),
        p2(60.0, 60.0),
        p2(40.0, 60.0),
    ]);
    let k = kerf_compensated(&p, 2.0);
    let b = k.bounds();
    assert!(near(b.width(), 102.0, 1e-9) && near(b.height(), 102.0, 1e-9));
    let hole = seamwright::geom::Bounds::of(&k.holes[0]).unwrap();
    assert!(near(hole.width(), 18.0, 1e-9), "{hole:?}");
    assert_eq!(p.holes[0][0], p2(40.0, 40.0));
    // A round outline grows by half the kerf times its perimeter, near enough.
    let c = Cylinder::new(100.0, Cut::square(0.0), Cut::square(100.0)).unwrap();
    let pipe = c.pattern("pipe");
    let grown = kerf_compensated(&pipe, 3.0);
    let want = pipe.area() + 1.5 * pipe.cut_length();
    assert!(
        near(grown.area(), want, want * 1e-3),
        "{} {want}",
        grown.area()
    );
}
