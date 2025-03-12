use seamwright::geom::{p2, path_length};
use seamwright::transition::RectToRound;
use std::f64::consts::PI;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn square_to_round_centred() {
    let t = RectToRound::new(400.0, 400.0, 300.0, 250.0).unwrap();
    let e = t.elements();
    assert_eq!(e.len(), 4 * 13);
    // A centred square to round has the same four fans.
    for k in 0..13 {
        let first = e[k].length;
        for corner in 1..4 {
            assert!(near(e[corner * 13 + k].length, first, 1e-9));
        }
    }
    // Each fan is symmetric about its middle line.
    for k in 0..13 {
        assert!(near(e[k].length, e[12 - k].length, 1e-9));
    }
    // The shortest line in a fan is to the circle point nearest the corner.
    let corner_to_middle = (200f64.hypot(200.0) - 150.0).hypot(250.0);
    assert!(near(e[6].length, corner_to_middle, 1e-9));
    assert!(near(t.seam_length(), 50f64.hypot(250.0), 1e-9));
}

#[test]
fn the_flat_pattern_keeps_its_edges() {
    let t = RectToRound::new(500.0, 300.0, 250.0, 200.0).unwrap();
    let flat = t.flat().unwrap();
    // Along the rectangle: half a side, three whole sides, half a side.
    assert!(near(path_length(&flat.a), 2.0 * (500.0 + 300.0), 1e-9));
    let n = 48.0;
    let polygon = n * 2.0 * 125.0 * (PI / n).sin();
    assert!(near(path_length(&flat.b), polygon, 1e-9));
    // Both seam edges have the seam's true length.
    let last = flat.a.len() - 1;
    assert!(near(flat.a[0].dist(flat.b[0]), t.seam_length(), 1e-9));
    assert!(near(
        flat.a[last].dist(flat.b[flat.b.len() - 1]),
        t.seam_length(),
        1e-9
    ));
    // The straight sides of the rectangle stay straight on the pattern.
    let side = flat.a[2] - flat.a[1];
    assert!(near(side.len(), 300.0, 1e-9));
}

#[test]
fn an_offset_round() {
    let mut t = RectToRound::new(400.0, 400.0, 200.0, 300.0).unwrap();
    t.offset = p2(80.0, 0.0);
    let e = t.elements();
    // The round leans toward +x, so corners 1 and 2 have the shorter fans.
    let fan = |c: usize| {
        e.iter()
            .filter(|x| x.corner == c)
            .map(|x| x.length)
            .sum::<f64>()
    };
    assert!(fan(1) < fan(3));
    assert!(near(fan(1), fan(2), 1e-9));
    assert!(near(fan(3), fan(4), 1e-9));
    let p = t.pattern("offset").unwrap();
    assert_eq!(p.lines.len(), 52);
    assert_eq!(p.labels[0].text, "offset");
}

#[test]
fn fewer_points_per_quarter() {
    let mut t = RectToRound::new(300.0, 300.0, 200.0, 150.0).unwrap();
    t.quarter = 3;
    assert_eq!(t.elements().len(), 16);
    let flat = t.flat().unwrap();
    assert_eq!(flat.b.len(), 13);
    assert_eq!(flat.a.len(), 6);
    t.quarter = 0;
    assert_eq!(t.flat().unwrap().b.len(), 5);
}

#[test]
fn bad_transitions() {
    assert!(RectToRound::new(0.0, 1.0, 1.0, 1.0).is_err());
    let e = RectToRound::new(100.0, 100.0, 100.0, -5.0).unwrap_err();
    assert_eq!(e.to_string(), "transition: height must be above zero");
    assert!(RectToRound::new(100.0, f64::INFINITY, 100.0, 5.0).is_err());
}
