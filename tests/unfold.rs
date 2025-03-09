use seamwright::geom::{p2, p3, signed_area, P3};
use seamwright::unfold::{shortest_diagonals, swing, unfold, Step};
use std::f64::consts::{PI, TAU};

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn ring(r: f64, z: f64, n: usize) -> Vec<P3> {
    (0..=n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            p3(r * a.cos(), r * a.sin(), z)
        })
        .collect()
}

#[test]
fn swinging_a_point_from_two_others() {
    let p = swing(p2(0.0, 0.0), p2(0.0, 4.0), 3.0, 5.0, -1.0);
    assert!(near(p.x, 3.0, 1e-12) && near(p.y, 0.0, 1e-12), "{p:?}");
    let p = swing(p2(0.0, 0.0), p2(0.0, 4.0), 3.0, 5.0, 1.0);
    assert!(near(p.x, -3.0, 1e-12));
    // Lengths that cannot close a triangle settle on the line between.
    let p = swing(p2(0.0, 0.0), p2(10.0, 0.0), 2.0, 2.0, 1.0);
    assert!(near(p.y, 0.0, 1e-12) && near(p.x, 5.0, 1e-12), "{p:?}");
    assert_eq!(
        swing(p2(1.0, 1.0), p2(1.0, 1.0), 3.0, 3.0, 1.0),
        p2(1.0, 1.0)
    );
}

#[test]
fn shortest_diagonals_walk_both_rails() {
    let a = ring(100.0, 0.0, 8);
    let b = ring(100.0, 50.0, 8);
    let steps = shortest_diagonals(&a, &b);
    assert_eq!(steps.len(), 16);
    assert_eq!(steps.iter().filter(|s| **s == Step::A).count(), 8);
    // Rails of four and nine points, as a square meeting a quarter circle.
    let short = vec![p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)];
    let long = ring(5.0, 10.0, 8);
    let steps = shortest_diagonals(&short, &long);
    assert_eq!(steps.len(), 9);
    assert_eq!(steps.iter().filter(|s| **s == Step::A).count(), 1);
}

#[test]
fn a_cylinder_unrolls_to_its_circumference() {
    let n = 96;
    let a = ring(100.0, 0.0, n);
    let b = ring(100.0, 300.0, n);
    let f = unfold(&a, &b, &shortest_diagonals(&a, &b)).unwrap();
    let chord = 2.0 * 100.0 * (PI / n as f64).sin();
    let last = f.a[n];
    assert!(near(last.x, chord * n as f64, 1e-6), "{last:?}");
    assert!(near(last.y, 0.0, 1e-6));
    assert!(near(f.b[n].y, 300.0, 1e-6));
    assert!(near(
        signed_area(&f.outline()).abs(),
        chord * n as f64 * 300.0,
        1e-3
    ));
    assert_eq!(f.rungs.len(), 2 * n + 1);
    assert_eq!(f.rungs[0].length, 300.0);
}

#[test]
fn every_true_length_survives() {
    // An oblique strip: a tilted top over a flat bottom, offset to one side.
    let a: Vec<P3> = (0..=12).map(|i| p3(i as f64 * 20.0, 0.0, 0.0)).collect();
    let b: Vec<P3> = (0..=7)
        .map(|i| p3(40.0 + i as f64 * 25.0, 30.0, 80.0 + i as f64 * 5.0))
        .collect();
    let steps = shortest_diagonals(&a, &b);
    let f = unfold(&a, &b, &steps).unwrap();
    for w in 0..a.len() - 1 {
        assert!(near(f.a[w].dist(f.a[w + 1]), a[w].dist(a[w + 1]), 1e-9));
    }
    for w in 0..b.len() - 1 {
        assert!(near(f.b[w].dist(f.b[w + 1]), b[w].dist(b[w + 1]), 1e-9));
    }
    for r in &f.rungs {
        assert!(near(f.a[r.a].dist(f.b[r.b]), r.length, 1e-9));
    }
}

#[test]
fn an_apex_rail_is_a_fan() {
    // A rail of one repeated point, the apex of a cone.
    let base = ring(100.0, 0.0, 24);
    let apex = vec![p3(0.0, 0.0, 100.0)];
    let steps = vec![Step::A; 24];
    let f = unfold(&base, &apex, &steps).unwrap();
    let slant = 100.0f64.hypot(100.0);
    for p in &f.a {
        assert!(near(p.dist(f.b[0]), slant, 1e-9));
    }
    assert_eq!(f.rungs.len(), 25);
}

#[test]
fn steps_must_match_the_rails() {
    let a = vec![p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)];
    let b = vec![p3(0.0, 1.0, 0.0), p3(1.0, 1.0, 0.0)];
    assert!(unfold(&a, &b, &[Step::A]).is_err());
    assert!(unfold(&a, &b, &[Step::A, Step::A]).is_err());
    assert!(unfold(&[], &b, &[]).is_err());
    let e = unfold(&a, &b, &[Step::B, Step::B]).unwrap_err();
    assert_eq!(
        e.to_string(),
        "triangulation: the steps do not walk both rails to their ends"
    );
    assert!(unfold(&a, &b, &[Step::B, Step::A]).is_ok());
}
