use seamwright::geom::{
    angle_between, centroid, p2, p3, path_length, perimeter, project_on_segment, signed_area,
    Bounds, P2,
};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn near2(a: P2, b: P2) -> bool {
    near(a.x, b.x) && near(a.y, b.y)
}

#[test]
fn vector_arithmetic() {
    let a = p2(3.0, 4.0);
    assert_eq!(a.len(), 5.0);
    assert_eq!(a + p2(1.0, 1.0), p2(4.0, 5.0));
    assert_eq!(a - p2(1.0, 1.0), p2(2.0, 3.0));
    assert_eq!(a * 2.0, p2(6.0, 8.0));
    assert_eq!(-a, p2(-3.0, -4.0));
    assert_eq!(a.dot(p2(1.0, 0.0)), 3.0);
    assert_eq!(p2(1.0, 0.0).cross(p2(0.0, 1.0)), 1.0);
    assert_eq!(a.perp(), p2(-4.0, 3.0));
    assert!(near2(a.unit(), p2(0.6, 0.8)));
    assert_eq!(P2::default().unit(), P2::default());
    assert!(near2(p2(0.0, 0.0).lerp(p2(10.0, 20.0), 0.25), p2(2.5, 5.0)));
}

#[test]
fn rotation_and_angle() {
    assert!(near2(p2(1.0, 0.0).rotate(90.0), p2(0.0, 1.0)));
    assert!(near2(p2(2.0, 0.0).rotate(-90.0), p2(0.0, -2.0)));
    assert!(near(p2(0.0, 1.0).angle(), 90.0));
    assert!(near(p2(-1.0, 0.0).angle(), 180.0));
    assert!(near(p2(1.0, -1.0).angle(), -45.0));
}

#[test]
fn space_vectors() {
    let x = p3(1.0, 0.0, 0.0);
    let y = p3(0.0, 1.0, 0.0);
    assert_eq!(x.cross(y), p3(0.0, 0.0, 1.0));
    assert_eq!(p3(1.0, 2.0, 2.0).len(), 3.0);
    assert_eq!(p3(1.0, 2.0, 2.0).dist(p3(1.0, 2.0, 0.0)), 2.0);
    assert!(near(angle_between(x, y), 90.0));
    assert!(near(angle_between(x, p3(1.0, 1.0, 0.0)), 45.0));
    assert!(near(angle_between(x, -x), 180.0));
    assert!(near(p3(0.0, 3.0, 4.0).unit().len(), 1.0));
    assert_eq!(p3(0.0, 0.0, 0.0).unit(), p3(0.0, 0.0, 0.0));
    assert_eq!(x.lerp(y, 0.5), p3(0.5, 0.5, 0.0));
}

#[test]
fn bounds() {
    let pts = [p2(1.0, 2.0), p2(-3.0, 5.0), p2(4.0, -1.0)];
    let b = Bounds::of(&pts).unwrap();
    assert_eq!(b.min, p2(-3.0, -1.0));
    assert_eq!(b.max, p2(4.0, 5.0));
    assert_eq!(b.width(), 7.0);
    assert_eq!(b.height(), 6.0);
    assert_eq!(b.center(), p2(0.5, 2.0));
    assert!(Bounds::of(&[]).is_none());
    let u = b.union(Bounds::of(&[p2(10.0, 0.0)]).unwrap());
    assert_eq!(u.max.x, 10.0);
    assert_eq!(u.min, b.min);
}

#[test]
fn outlines() {
    let square = [p2(0.0, 0.0), p2(10.0, 0.0), p2(10.0, 10.0), p2(0.0, 10.0)];
    assert_eq!(signed_area(&square), 100.0);
    let mut cw = square;
    cw.reverse();
    assert_eq!(signed_area(&cw), -100.0);
    assert_eq!(perimeter(&square), 40.0);
    assert_eq!(path_length(&square), 30.0);
    assert!(near2(centroid(&square).unwrap(), p2(5.0, 5.0)));
    assert!(near2(centroid(&cw).unwrap(), p2(5.0, 5.0)));
    assert_eq!(signed_area(&square[..2]), 0.0);
    assert_eq!(perimeter(&square[..1]), 0.0);
    assert!(centroid(&[p2(0.0, 0.0), p2(1.0, 1.0), p2(2.0, 2.0)]).is_none());
}

#[test]
fn centroid_of_an_l() {
    // Two 10 by 10 squares side by side and one on top of the left one.
    let l = [
        p2(0.0, 0.0),
        p2(20.0, 0.0),
        p2(20.0, 10.0),
        p2(10.0, 10.0),
        p2(10.0, 20.0),
        p2(0.0, 20.0),
    ];
    assert_eq!(signed_area(&l), 300.0);
    let c = centroid(&l).unwrap();
    assert!(near2(c, p2(25.0 / 3.0, 25.0 / 3.0)), "{c:?}");
}

#[test]
fn projection_on_a_segment() {
    let (t, d) = project_on_segment(p2(5.0, 3.0), p2(0.0, 0.0), p2(10.0, 0.0));
    assert!(near(t, 0.5) && near(d, 3.0));
    let (t, d) = project_on_segment(p2(-4.0, 3.0), p2(0.0, 0.0), p2(10.0, 0.0));
    assert!(near(t, 0.0) && near(d, 5.0));
    let (t, d) = project_on_segment(p2(1.0, 1.0), p2(2.0, 2.0), p2(2.0, 2.0));
    assert_eq!(t, 0.0);
    assert!(near(d, 2f64.sqrt()));
}
