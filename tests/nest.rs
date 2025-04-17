use seamwright::geom::Bounds;
use seamwright::job::Piece;
use seamwright::nest::{nest, sheet_bounds, sheet_outline, Stock};
use seamwright::pattern::Pattern;

fn piece(name: &str, w: f64, h: f64, quantity: usize) -> Piece {
    Piece {
        part: name.into(),
        pattern: Pattern::rectangle(name, w, h),
        quantity,
        template: false,
    }
}

fn overlaps(a: Bounds, b: Bounds) -> bool {
    a.min.x < b.max.x - 1e-9
        && b.min.x < a.max.x - 1e-9
        && a.min.y < b.max.y - 1e-9
        && b.min.y < a.max.y - 1e-9
}

fn check(n: &seamwright::nest::Nest) {
    let inside = Bounds {
        min: seamwright::geom::p2(n.stock.margin, n.stock.margin),
        max: seamwright::geom::p2(
            n.stock.width - n.stock.margin,
            n.stock.height - n.stock.margin,
        ),
    };
    for s in &n.sheets {
        for (i, a) in s.placements.iter().enumerate() {
            let ab = a.pattern.bounds();
            assert!(
                ab.min.x >= inside.min.x - 1e-9 && ab.max.x <= inside.max.x + 1e-9,
                "{ab:?}"
            );
            assert!(
                ab.min.y >= inside.min.y - 1e-9 && ab.max.y <= inside.max.y + 1e-9,
                "{ab:?}"
            );
            for b in &s.placements[i + 1..] {
                assert!(
                    !overlaps(ab, b.pattern.bounds()),
                    "{} and {}",
                    a.pattern.name,
                    b.pattern.name
                );
            }
        }
    }
}

#[test]
fn one_sheet_of_panels() {
    let stock = Stock::new(2440.0, 1220.0).unwrap();
    let n = nest(&[piece("panel", 500.0, 300.0, 8)], stock).unwrap();
    assert_eq!(n.sheets.len(), 1);
    assert_eq!(n.placed(), 8);
    check(&n);
    // Four along a shelf of 2420, three shelves would fit, two are used.
    let ys: std::collections::BTreeSet<i64> = n.sheets[0]
        .placements
        .iter()
        .map(|p| p.pattern.bounds().min.y.round() as i64)
        .collect();
    assert_eq!(ys.len(), 2);
    let used = 8.0 * 500.0 * 300.0 / (2440.0 * 1220.0);
    assert!((n.utilisation() - used).abs() < 1e-12);
}

#[test]
fn spills_onto_more_sheets() {
    let stock = Stock::new(1000.0, 1000.0).unwrap();
    let n = nest(&[piece("big", 900.0, 600.0, 3)], stock).unwrap();
    assert_eq!(n.sheets.len(), 3);
    check(&n);
    assert_eq!(n.sheets[2].placements[0].copy, 2);
}

#[test]
fn small_pieces_fill_beside_big_ones() {
    let stock = Stock::new(1220.0, 1220.0).unwrap();
    let n = nest(
        &[
            piece("big", 900.0, 700.0, 1),
            piece("small", 250.0, 200.0, 4),
        ],
        stock,
    )
    .unwrap();
    assert_eq!(n.sheets.len(), 1);
    check(&n);
}

#[test]
fn a_piece_turns_to_fit() {
    let mut stock = Stock::new(1000.0, 2000.0).unwrap();
    stock.margin = 0.0;
    stock.gap = 0.0;
    let n = nest(&[piece("strip", 1500.0, 400.0, 2)], stock).unwrap();
    assert_eq!(n.sheets.len(), 1);
    assert!(n.sheets[0].placements.iter().all(|p| p.turned));
    check(&n);
    let b = n.sheets[0].placements[0].pattern.bounds();
    assert!((b.height() - 1500.0).abs() < 1e-9);
}

#[test]
fn templates_are_not_nested() {
    let stock = Stock::new(1000.0, 1000.0).unwrap();
    let mut t = piece("hole", 100.0, 100.0, 1);
    t.template = true;
    let n = nest(&[t, piece("plate", 100.0, 100.0, 1)], stock).unwrap();
    assert_eq!(n.placed(), 1);
    assert_eq!(n.sheets[0].placements[0].piece, 1);
}

#[test]
fn too_big_for_the_sheet() {
    let stock = Stock::new(1000.0, 1000.0).unwrap();
    let e = nest(&[piece("door", 1200.0, 300.0, 1)], stock).unwrap_err();
    assert_eq!(
        e.to_string(),
        "nest: door needs 1200 x 300, more than the 980 x 980 a sheet leaves inside its margin"
    );
    assert!(Stock::new(0.0, 10.0).is_err());
    let empty = nest(&[], stock).unwrap();
    assert_eq!(empty.utilisation(), 0.0);
    assert_eq!(sheet_outline(stock).area(), 1e6);
    assert_eq!(sheet_bounds(stock).width(), 1000.0);
}
