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
    // Eight 500 by 300 panels take 1.2 square metres of a 3 square metre sheet.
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

#[test]
fn two_blanks_stack_beside_a_square_one() {
    // A square, two small blanks that stack beside it, and a long one below:
    // exactly a sheet. Shelves would put the second small blank on a new
    // sheet; free rectangles find it the space above the first.
    let mut stock = Stock::new(1000.0, 1000.0).unwrap();
    stock.margin = 0.0;
    stock.gap = 0.0;
    let n = nest(
        &[
            piece("square", 600.0, 600.0, 1),
            piece("small", 400.0, 300.0, 2),
            piece("long", 1000.0, 400.0, 1),
        ],
        stock,
    )
    .unwrap();
    assert_eq!(n.sheets.len(), 1, "{:?}", n.sheets.len());
    assert_eq!(n.placed(), 4);
    assert!((n.utilisation() - 1.0).abs() < 1e-12);
    check(&n);
}

#[test]
fn many_mixed_blanks_never_overlap() {
    let stock = Stock::new(2500.0, 1250.0).unwrap();
    let pieces: Vec<Piece> = (1..12)
        .map(|i| {
            piece(
                &format!("p{i}"),
                90.0 * i as f64,
                60.0 + 37.0 * (i % 5) as f64,
                1 + i % 3,
            )
        })
        .collect();
    let n = nest(&pieces, stock).unwrap();
    let wanted: usize = pieces.iter().map(|p| p.quantity).sum();
    assert_eq!(n.placed(), wanted);
    check(&n);
    // Every copy of every piece is there once.
    let mut seen: Vec<(usize, usize)> = n
        .sheets
        .iter()
        .flat_map(|s| s.placements.iter().map(|p| (p.piece, p.copy)))
        .collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), wanted);
}

#[test]
fn the_offcut_left_on_a_sheet() {
    let mut stock = Stock::new(1000.0, 1000.0).unwrap();
    stock.margin = 0.0;
    stock.gap = 0.0;
    let n = nest(&[piece("plate", 1000.0, 300.0, 1)], stock).unwrap();
    assert_eq!(n.sheets[0].offcut, Some((1000.0, 700.0)));
    let full = nest(&[piece("plate", 1000.0, 1000.0, 1)], stock).unwrap();
    assert_eq!(full.sheets[0].offcut, None);
    stock.gap = 10.0;
    let n = nest(&[piece("plate", 600.0, 300.0, 1)], stock).unwrap();
    let (w, h) = n.sheets[0].offcut.unwrap();
    assert!((w * h - 1000.0 * 690.0).abs() < 1e-6, "{w} {h}");
}
