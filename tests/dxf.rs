use seamwright::dxf::{page, pairs, pattern, LAYERS};
use seamwright::geom::p2;
use seamwright::pattern::{LineKind, Pattern};

fn panel() -> Pattern {
    let mut p = Pattern::rectangle("panel", 100.0, 50.0);
    p.line(LineKind::Bend, vec![p2(20.0, 0.0), p2(20.0, 50.0)]);
    p.line(LineKind::Mark, vec![p2(0.0, 25.0), p2(100.0, 25.0)]);
    p.label(p2(50.0, 25.0), "UP 90\nsecond line");
    p
}

#[test]
fn a_drawing_in_release_twelve() {
    let d = pattern(&panel());
    let v = pairs(&d);
    // A comment naming the program comes first, then the sections.
    assert_eq!(v[0].0, 999);
    assert_eq!(v[1], (0, "SECTION".into()));
    assert!(v.contains(&(1, "AC1009".into())));
    assert_eq!(v.last().unwrap(), &(0, "EOF".into()));
    // Every code sits right aligned in three columns, value on the next line.
    assert!(d.starts_with("999\nseamwright "));
    assert!(d.contains("\n  0\nSECTION\n  2\nHEADER\n"));
    let layers: Vec<_> = v
        .windows(2)
        .filter(|w| w[0] == (0, "LAYER".into()) && w[1].0 == 2)
        .map(|w| w[1].1.clone())
        .collect();
    assert_eq!(
        layers,
        LAYERS.iter().map(|l| l.0.to_string()).collect::<Vec<_>>()
    );
}

#[test]
fn outline_lines_and_text() {
    let v = pairs(&pattern(&panel()));
    let polylines: Vec<usize> = v
        .iter()
        .enumerate()
        .filter(|(_, p)| **p == (0, "POLYLINE".into()))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(polylines.len(), 3);
    // The outline is closed and on CUT; the lines are open on their layers.
    assert_eq!(v[polylines[0] + 1], (8, "CUT".into()));
    assert_eq!(v[polylines[0] + 3], (70, "1".into()));
    assert_eq!(v[polylines[1] + 1], (8, "BEND".into()));
    assert_eq!(v[polylines[1] + 3], (70, "0".into()));
    assert_eq!(v[polylines[2] + 1], (8, "MARK".into()));
    let vertices = v.iter().filter(|p| **p == (0, "VERTEX".into())).count();
    assert_eq!(vertices, 4 + 2 + 2);
    let xs: Vec<_> = v
        .iter()
        .filter(|p| p.0 == 10)
        .map(|p| p.1.as_str())
        .collect();
    assert_eq!(&xs[..4], ["0", "100", "100", "0"]);
    assert!(v.contains(&(1, "UP 90 second line".into())));
}

#[test]
fn several_patterns() {
    let a = panel();
    let mut b = panel();
    b.translate(p2(0.0, 60.0));
    let v = pairs(&page(&[&a, &b]));
    assert_eq!(
        v.iter().filter(|p| **p == (8, "CUT".into())).count(),
        2 * (1 + 4 + 1)
    );
    assert_eq!(v.iter().filter(|p| **p == (0, "TEXT".into())).count(), 2);
    assert!(v.contains(&(20, "110".into())));
}

#[test]
fn pairs_ignore_a_dangling_line() {
    assert_eq!(pairs("  0\nEOF\n999"), vec![(0, "EOF".into())]);
    assert_eq!(pairs("x\ny\n"), vec![]);
}

#[test]
fn open_cuts_go_on_the_cut_layer() {
    let mut p = Pattern::rectangle("strip", 100.0, 100.0);
    p.line(LineKind::Cut, vec![p2(0.0, 50.0), p2(100.0, 50.0)]);
    let v = pairs(&pattern(&p));
    let cut_polylines = v
        .windows(2)
        .filter(|w| w[0] == (0, "POLYLINE".into()) && w[1] == (8, "CUT".into()))
        .count();
    assert_eq!(cut_polylines, 2);
    assert_eq!(p.cut_length(), 500.0);
    assert!(seamwright::svg::pattern(&p).contains(r#"class="cut""#));
}

#[test]
fn drawings_in_inches_and_the_generator() {
    use seamwright::dxf::page_in;
    use seamwright::units::{Unit, MM_PER_INCH};
    let p = Pattern::rectangle("plate", 12.0 * MM_PER_INCH, 6.0 * MM_PER_INCH);
    let v = pairs(&page_in(&[&p], Unit::Inch));
    assert_eq!(v[0], (999, seamwright::GENERATOR.to_string()));
    let units = v
        .iter()
        .position(|x| *x == (9, "$INSUNITS".into()))
        .unwrap();
    assert_eq!(v[units + 1], (70, "1".into()));
    let xs: Vec<_> = v
        .iter()
        .filter(|x| x.0 == 10)
        .map(|x| x.1.as_str())
        .collect();
    assert_eq!(&xs[..4], ["0", "12", "12", "0"]);
    let mm = pairs(&pattern(&p));
    let units = mm
        .iter()
        .position(|x| *x == (9, "$INSUNITS".into()))
        .unwrap();
    assert_eq!(mm[units + 1], (70, "4".into()));
    assert!(seamwright::svg::pattern(&p)
        .contains(&format!("<desc>drawn by {}</desc>", seamwright::GENERATOR)));
    assert!(seamwright::GENERATOR.starts_with("seamwright 0."));
}
