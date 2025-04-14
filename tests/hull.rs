use seamwright::cone::Cone;
use seamwright::geom::{p2, signed_area, P2};
use seamwright::hull::{convex_hull, min_rectangle};
use seamwright::pattern::Pattern;

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn hull_of_a_square_with_points_inside() {
    let pts = [
        p2(0.0, 0.0),
        p2(10.0, 0.0),
        p2(5.0, 5.0),
        p2(10.0, 10.0),
        p2(0.0, 10.0),
        p2(5.0, 0.0),
        p2(2.0, 8.0),
    ];
    let h = convex_hull(&pts);
    assert_eq!(
        h,
        vec![p2(0.0, 0.0), p2(10.0, 0.0), p2(10.0, 10.0), p2(0.0, 10.0)]
    );
    assert!(signed_area(&h) > 0.0);
}

#[test]
fn small_hulls() {
    assert!(convex_hull(&[]).is_empty());
    assert_eq!(
        convex_hull(&[p2(1.0, 1.0), p2(1.0, 1.0)]),
        vec![p2(1.0, 1.0)]
    );
    assert_eq!(convex_hull(&[p2(2.0, 0.0), p2(0.0, 0.0)]).len(), 2);
    // Points all on one line keep only the two ends.
    let line: Vec<P2> = (0..5).map(|i| p2(i as f64, 2.0 * i as f64)).collect();
    assert_eq!(convex_hull(&line), vec![p2(0.0, 0.0), p2(4.0, 8.0)]);
}

#[test]
fn a_tilted_rectangle_squares_up() {
    let mut p = Pattern::rectangle("r", 100.0, 40.0);
    p.rotate(30.0);
    let fit = min_rectangle(&p.outline).unwrap();
    assert!(
        near(fit.width, 100.0, 1e-9) && near(fit.height, 40.0, 1e-9),
        "{fit:?}"
    );
    let angle = p.turn_to_fit();
    assert!(
        near(angle.abs() % 180.0, 30.0, 1e-9) || near(angle.abs() % 180.0, 150.0, 1e-9),
        "{angle}"
    );
    let b = p.bounds();
    assert!(near(b.width(), 100.0, 1e-9) && near(b.height(), 40.0, 1e-9));
    assert!(near(b.min.x, 0.0, 1e-9) && near(b.min.y, 0.0, 1e-9));
}

#[test]
fn a_tall_rectangle_lies_down() {
    let p = Pattern::rectangle("r", 20.0, 80.0);
    let fit = min_rectangle(&p.outline).unwrap();
    assert!(near(fit.width, 80.0, 1e-9) && near(fit.height, 20.0, 1e-9));
    assert!(near(fit.angle.abs(), 90.0, 1e-9));
}

#[test]
fn a_cone_sector_takes_less_sheet_turned() {
    let c = Cone::new(600.0, 300.0, 400.0).unwrap();
    let mut p = c.patterns("reducer").remove(0);
    let before = p.bounds();
    p.turn_to_fit();
    let after = p.bounds();
    assert!(after.width() * after.height() <= before.width() * before.height() + 1e-6);
    assert!(after.width() >= after.height());
    let area = p.area();
    assert!(area <= after.width() * after.height());
}

#[test]
fn a_triangle() {
    let t = [p2(0.0, 0.0), p2(4.0, 0.0), p2(0.0, 3.0)];
    let fit = min_rectangle(&t).unwrap();
    // Laid on either leg the box is 4 by 3; on the long side it is 5 by 2.4.
    assert!(near(fit.area(), 12.0, 1e-9), "{fit:?}");
    assert!(min_rectangle(&[]).is_none());
    let one = min_rectangle(&[p2(3.0, 3.0)]).unwrap();
    assert_eq!(one.area(), 0.0);
}
