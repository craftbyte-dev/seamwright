use seamwright::geom::{p2, path_length, signed_area};
use seamwright::transition::{RectToRound, Seam};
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
    // Left at 0 the count comes from the chord tolerance: 12 a quarter at least.
    t.quarter = 0;
    assert_eq!(t.flat().unwrap().b.len(), 49);
}

#[test]
fn bad_transitions() {
    assert!(RectToRound::new(0.0, 1.0, 1.0, 1.0).is_err());
    let e = RectToRound::new(100.0, 100.0, 100.0, -5.0).unwrap_err();
    assert_eq!(e.to_string(), "transition: height must be above zero");
    assert!(RectToRound::new(100.0, f64::INFINITY, 100.0, 5.0).is_err());
}

#[test]
fn seam_up_a_corner() {
    let mut t = RectToRound::new(400.0, 300.0, 200.0, 250.0).unwrap();
    let side = t.flat().unwrap();
    t.seam = Seam::Corner;
    assert!(near(
        t.seam_length(),
        (200f64 - 0.0).hypot(150.0 - 100.0).hypot(250.0),
        1e-9
    ));
    let corner = t.flat().unwrap();
    assert_eq!(corner.a.len(), 5);
    // The same surface either way: the same area.
    let a = signed_area(&side.outline()).abs();
    let b = signed_area(&corner.outline()).abs();
    assert!(near(a, b, a * 1e-9), "{a} {b}");
    let p = t.pattern("corner seam").unwrap();
    assert_eq!(p.lines.len(), 52);
}

#[test]
fn cut_in_halves() {
    let mut t = RectToRound::new(800.0, 600.0, 500.0, 400.0).unwrap();
    let whole = t.pattern("hood").unwrap().area();
    t.halves = true;
    let parts = t.patterns("hood").unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].name, "hood 1 of 2");
    assert_eq!(parts[1].labels[0].text, "hood 2 of 2");
    let sum = parts[0].area() + parts[1].area();
    assert!(near(sum, whole, whole * 1e-9));
    // A centred part cuts into two halves that mirror each other.
    assert!(near(parts[0].area(), parts[1].area(), whole * 1e-9));
    // A 500 round keeps its chords within half a millimetre with 16 points a
    // quarter, so each half carries two fans of 17 lines.
    assert_eq!(parts[0].lines.len(), 34);
    t.seam = Seam::Corner;
    let parts = t.patterns("hood").unwrap();
    let sum = parts[0].area() + parts[1].area();
    assert!(near(sum, whole, whole * 1e-9));
}

#[test]
fn the_true_length_table() {
    let mut t = RectToRound::new(400.0, 400.0, 300.0, 250.0).unwrap();
    t.quarter = 2;
    let table = t.table();
    let lines: Vec<&str> = table.lines().collect();
    assert_eq!(lines[0], "corner  point  true length");
    assert_eq!(lines.len(), 1 + 12 + 1);
    let corner_to_middle = (200f64.hypot(200.0) - 150.0).hypot(250.0);
    assert_eq!(lines[2], format!("     1      1  {corner_to_middle:>11.1}"));
    assert!(lines[13].starts_with("seam "));
}

#[test]
fn how_far_the_sides_lean() {
    let t = RectToRound::new(600.0, 400.0, 250.0, 300.0).unwrap();
    let s = t.side_slopes();
    assert!(near(s[0], (75f64).atan2(300.0).to_degrees(), 1e-9), "{s:?}");
    assert!(near(s[1], (175f64).atan2(300.0).to_degrees(), 1e-9));
    assert!(near(s[0], s[2], 1e-12) && near(s[1], s[3], 1e-12));
    let c = t.corner_slopes();
    let run = 300f64.hypot(200.0) - 125.0;
    assert!(near(c[0], run.atan2(300.0).to_degrees(), 0.5), "{c:?}");
    // Moving the round toward +x stands the +x side up and lays the -x side down.
    let mut t = t;
    t.offset = p2(175.0, 0.0);
    let s = t.side_slopes();
    assert!(near(s[1], 0.0, 1e-9) && s[3] > 45.0, "{s:?}");
}
