//! How many points to put along a curve.
//!
//! A pattern's curves are cut as straight chords between points. A chord of
//! a circle radius r turning through angle a strays r (1 - cos(a / 2)) from
//! the true curve at its middle, so a curve needs enough points that no chord
//! strays more than the tolerance. Small parts still get a sensible minimum,
//! so their outlines look round on paper as well as cutting true.

/// Half a millimetre: inside the kerf of a plasma cut.
pub const TOLERANCE: f64 = 0.5;

/// The fewest points round a whole circle, whatever its size.
pub const AT_LEAST: usize = 48;

/// The number of chords along an arc of `radius` turning through `angle`
/// degrees, so that none strays more than `tolerance`; never fewer than
/// `at_least`, and always a multiple of four, so quarters fall on points.
pub fn divisions(radius: f64, angle: f64, tolerance: f64, at_least: usize) -> usize {
    let at_least = at_least.max(1);
    let round = |n: usize| n.div_ceil(4) * 4;
    if !(radius > tolerance && tolerance > 0.0 && angle > 0.0) {
        return round(at_least);
    }
    let step = 2.0 * (1.0 - tolerance / radius).acos();
    let n = (angle.to_radians() / step).ceil() as usize;
    round(n.max(at_least))
}

/// The divisions a part should use: its own count if it gives one, otherwise
/// enough for the tolerance on a full circle of `radius`.
pub fn or_auto(given: usize, radius: f64) -> usize {
    if given > 0 {
        given.max(4)
    } else {
        divisions(radius, 360.0, TOLERANCE, AT_LEAST)
    }
}

/// How far the worst chord strays when `n` chords make up an arc.
pub fn deviation(radius: f64, angle: f64, n: usize) -> f64 {
    let a = angle.to_radians() / n.max(1) as f64;
    radius * (1.0 - (a / 2.0).cos())
}
