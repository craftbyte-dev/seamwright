//! Air bending on a press brake: which die, what radius it leaves, and the force.
//!
//! In air bending the punch pushes the sheet into a V die without bottoming,
//! so the inside radius comes from the die opening, not from the punch tip.
//! These are the rules of thumb a brake operator starts from; the brake's own
//! chart has the last word.

use crate::error::{Error, Result};
use crate::material::{Material, Temper};

/// Common V die openings in millimetres.
pub const DIE_OPENINGS: [f64; 18] = [
    4.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 25.0, 32.0, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0,
    200.0, 250.0,
];

/// The die opening a thickness wants: six thicknesses for thin sheet, rising
/// to twelve for plate.
pub fn ideal_opening(thickness: f64) -> f64 {
    let n = if thickness < 3.0 {
        6.0
    } else if thickness < 10.0 {
        8.0
    } else if thickness < 12.0 {
        10.0
    } else {
        12.0
    };
    n * thickness
}

/// The listed die opening nearest the ideal for this thickness. Between two
/// equally near, the wider wins: it needs less force and marks the sheet less.
pub fn choose_die(thickness: f64) -> f64 {
    let want = ideal_opening(thickness);
    DIE_OPENINGS
        .iter()
        .copied()
        .min_by(|a, b| {
            (a - want)
                .abs()
                .total_cmp(&(b - want).abs())
                .then(b.total_cmp(a))
        })
        .expect("die list is not empty")
}

/// The inside radius an air bend takes in a die of opening `v`, as a share of
/// the opening that grows with the strength of the material.
pub fn air_radius(v: f64, temper: Temper) -> f64 {
    let share = match temper {
        Temper::Soft => 0.14,
        Temper::Medium => 0.16,
        Temper::Hard => 0.21,
    };
    v * share
}

/// The shortest flange, from the bend line, that still rests on the die
/// shoulder at the end of a bend of `angle` degrees.
pub fn min_flange(v: f64, angle: f64) -> f64 {
    v / 2.0 / (angle.to_radians() / 2.0).cos()
}

/// The force to air bend `length` millimetres of sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Force {
    pub kilonewtons: f64,
}

impl Force {
    /// The same force in metric tonnes, as most brakes are rated.
    pub fn tonnes(&self) -> f64 {
        self.kilonewtons / 9.806_65
    }
}

/// The air bending force: 1.42 times the tensile strength times the thickness
/// squared over the die opening, for each metre of bend.
pub fn tonnage(tensile: f64, thickness: f64, v: f64, length: f64) -> Force {
    let per_metre = 1.42 * tensile * thickness * thickness / v;
    Force {
        kilonewtons: per_metre * length / 1000.0,
    }
}

/// Everything the brake needs to know for one bend.
#[derive(Debug, Clone, PartialEq)]
pub struct Setup {
    pub die: f64,
    pub radius: f64,
    pub min_flange: f64,
    pub force: Force,
}

impl Setup {
    /// The setup for bending `length` of a material through `angle` degrees,
    /// in the listed die nearest the ideal, or in `die` if one is given.
    pub fn plan(
        material: &Material,
        thickness: f64,
        angle: f64,
        length: f64,
        die: Option<f64>,
    ) -> Result<Setup> {
        if !(thickness > 0.0 && thickness.is_finite()) {
            return Err(Error::invalid("thickness", "must be above zero"));
        }
        if !(angle > 0.0 && angle < 180.0) {
            return Err(Error::invalid(
                "bend angle",
                format!("{angle} is not between 0 and 180 degrees"),
            ));
        }
        let v = die.unwrap_or_else(|| choose_die(thickness));
        if v < 2.0 * thickness {
            return Err(Error::invalid(
                "die",
                format!("a {v} mm opening is too narrow for {thickness} mm sheet"),
            ));
        }
        Ok(Setup {
            die: v,
            radius: air_radius(v, material.temper),
            min_flange: min_flange(v, angle),
            force: tonnage(material.tensile, thickness, v, length),
        })
    }
}
