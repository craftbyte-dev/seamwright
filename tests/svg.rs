use seamwright::geom::{p2, Bounds};
use seamwright::pattern::{LineKind, Pattern};
use seamwright::svg::{escape, num, page, pattern, MARGIN};

#[test]
fn numbers_for_drawings() {
    assert_eq!(num(12.0), "12");
    assert_eq!(num(12.5), "12.5");
    assert_eq!(num(0.12345), "0.123");
    assert_eq!(num(-0.0001), "0");
    assert_eq!(num(-3.25), "-3.25");
}

#[test]
fn text_is_escaped() {
    assert_eq!(escape(r#"a<b & "c">"#), "a&lt;b &amp; &quot;c&quot;&gt;");
    assert_eq!(escape("plain"), "plain");
}

#[test]
fn a_rectangle_full_size() {
    let mut p = Pattern::rectangle("panel <A>", 100.0, 50.0);
    p.line(LineKind::Bend, vec![p2(20.0, 0.0), p2(20.0, 50.0)]);
    p.label(p2(50.0, 25.0), "UP 90");
    let s = pattern(&p);
    let w = 100.0 + 2.0 * MARGIN;
    assert!(s.starts_with(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}mm" height="70mm" viewBox="0 0 {w} 70">"#
    )));
    // y turns over: the sheet's origin lands at the bottom left inside the margin.
    assert!(
        s.contains(r#"<polygon points="10,60 110,60 110,10 10,10""#),
        "{s}"
    );
    assert!(s.contains(r#"class="bend" points="30,60 30,10""#), "{s}");
    assert!(s.contains(r#"<text x="60" y="35""#), "{s}");
    assert!(s.contains(">UP 90</text>"));
    assert!(s.contains(r#"<g id="panel &lt;A&gt;">"#));
    assert!(s.ends_with("</svg>\n"));
}

#[test]
fn line_styles_differ_by_kind() {
    let mut p = Pattern::rectangle("p", 10.0, 10.0);
    p.line(LineKind::Mark, vec![p2(0.0, 0.0), p2(10.0, 10.0)]);
    p.line(LineKind::Seam, vec![p2(0.0, 5.0), p2(10.0, 5.0)]);
    let s = pattern(&p);
    assert!(s.contains(r#"class="mark""#) && s.contains(r#"stroke-width="0.25""#));
    assert!(s.contains(r#"class="seam""#) && s.contains(r#"stroke-dasharray="2 2""#));
}

#[test]
fn several_patterns_on_a_page() {
    let a = Pattern::rectangle("a", 10.0, 10.0);
    let mut b = Pattern::rectangle("b", 10.0, 10.0);
    b.translate(p2(20.0, 0.0));
    let area = a.bounds().union(b.bounds());
    let s = page(&[&a, &b], area);
    assert_eq!(s.matches("<g id=").count(), 2);
    assert!(s.contains(r#"viewBox="0 0 50 30""#));
    let empty = page(
        &[],
        Bounds {
            min: p2(0.0, 0.0),
            max: p2(0.0, 0.0),
        },
    );
    assert!(empty.contains(r#"viewBox="0 0 20 20""#));
}

#[test]
fn overall_dimensions() {
    use seamwright::svg::{dimensioned, Dimensions, DIMENSION_SPACE};
    use seamwright::units::{Unit, MM_PER_INCH};
    let p = Pattern::rectangle("plate", 100.0, 50.0);
    let s = dimensioned(
        &p,
        Dimensions {
            unit: Unit::Mm,
            fractions: None,
        },
    );
    let w = 100.0 + 2.0 * MARGIN + DIMENSION_SPACE;
    assert!(s.contains(&format!(r#"viewBox="0 0 {w} 90""#)), "{s}");
    assert!(
        s.contains(">100 mm</text>") && s.contains(">50 mm</text>"),
        "{s}"
    );
    assert!(s.contains(r#"transform="rotate(-90 "#));
    assert_eq!(s.matches("<polyline").count(), 6);
    let p = Pattern::rectangle("plate", 24.375 * MM_PER_INCH, 12.0 * MM_PER_INCH);
    let s = dimensioned(
        &p,
        Dimensions {
            unit: Unit::Inch,
            fractions: Some(8),
        },
    );
    assert!(
        s.contains(">24-3/8 in</text>") && s.contains(">12 in</text>"),
        "{s}"
    );
    // Without dimensions the drawing is as before.
    assert!(!pattern(&p).contains("dimensions"));
}

#[test]
fn a_title_block_makes_room_above() {
    use seamwright::svg::{shop_drawing, TITLE_LINE};
    let p = Pattern::rectangle("plate", 100.0, 50.0);
    let plain = shop_drawing(&p, None, &[]);
    assert_eq!(plain, pattern(&p));
    let titled = shop_drawing(&p, None, &["job".into(), "plate & lid".into()]);
    let h = 50.0 + 2.0 * MARGIN + 2.0 * TITLE_LINE;
    assert!(
        titled.contains(&format!(r#"viewBox="0 0 120 {h}""#)),
        "{titled}"
    );
    assert!(titled.contains(">plate &amp; lid</text>"));
    // The pattern moves down to leave the room: its top corner sits below the title.
    assert!(
        titled.contains(r#"<polygon points="10,72 110,72 110,22 10,22""#),
        "{titled}"
    );
}
