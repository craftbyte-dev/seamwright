//! The arithmetic of one bend.
//!
//! The sheet stretches on the outside of a bend and squeezes on the inside;
//! somewhere between lies the neutral axis, which keeps its length. The K
//! factor says where: the distance from the inside face to the axis, as a
//! fraction of the thickness. The flat blank is the neutral axis laid straight.
//!
//! Angles here are *bend* angles, how far the sheet turns: a right angle bend
//! is 90 and a sheet left flat is 0. Drawings often give the *included* angle
//! between the flanges instead, which is 180 less the bend angle.

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bend {
    /// Bend angle in degrees, above 0 and below 180.
    pub angle: f64,
    /// Inside radius in millimetres.
    pub radius: f64,
    /// Sheet thickness in millimetres.
    pub thickness: f64,
    /// Position of the neutral axis, as a fraction of the thickness.
    pub k: f64,
}

impl Bend {
    pub fn new(angle: f64, radius: f64, thickness: f64, k: f64) -> Result<Bend> {
        if !(angle > 0.0 && angle < 180.0) {
            return Err(Error::invalid(
                "bend angle",
                format!("{angle} is not between 0 and 180 degrees"),
            ));
        }
        if !(radius >= 0.0 && radius.is_finite()) {
            return Err(Error::invalid("inside radius", "must be zero or more"));
        }
        if !(thickness > 0.0 && thickness.is_finite()) {
            return Err(Error::invalid("thickness", "must be above zero"));
        }
        if !(0.0..=1.0).contains(&k) {
            return Err(Error::invalid(
                "k factor",
                format!("{k} is not between 0 and 1"),
            ));
        }
        Ok(Bend {
            angle,
            radius,
            thickness,
            k,
        })
    }

    /// The bend angle for flanges that meet at `included` degrees.
    pub fn angle_from_included(included: f64) -> f64 {
        180.0 - included
    }

    fn rad(&self) -> f64 {
        self.angle.to_radians()
    }

    /// Length of the neutral axis through the bend.
    pub fn allowance(&self) -> f64 {
        self.rad() * (self.radius + self.k * self.thickness)
    }

    /// From the start of the bend to the mould line, where the outside faces
    /// of the two flanges would meet if they ran on straight.
    pub fn outside_setback(&self) -> f64 {
        (self.rad() / 2.0).tan() * (self.radius + self.thickness)
    }

    /// From the start of the bend to where the inside faces would meet.
    pub fn inside_setback(&self) -> f64 {
        (self.rad() / 2.0).tan() * self.radius
    }

    /// What to take off the sum of the outside flange lengths to get the blank.
    pub fn deduction(&self) -> f64 {
        2.0 * self.outside_setback() - self.allowance()
    }

    /// The arc length of the outside face, which takes the stretch.
    pub fn outside_arc(&self) -> f64 {
        self.rad() * (self.radius + self.thickness)
    }

    /// The arc length of the inside face.
    pub fn inside_arc(&self) -> f64 {
        self.rad() * self.radius
    }

    /// Stretch of the outside fibre, as a fraction of the neutral axis length.
    pub fn outside_strain(&self) -> f64 {
        let neutral = self.radius + self.k * self.thickness;
        if neutral == 0.0 {
            return f64::INFINITY;
        }
        (self.radius + self.thickness) / neutral - 1.0
    }
}

/// The K factor that a measured bend allowance implies.
pub fn k_from_allowance(allowance: f64, angle: f64, radius: f64, thickness: f64) -> Result<f64> {
    if !(angle > 0.0 && angle < 180.0) || thickness <= 0.0 {
        return Err(Error::invalid(
            "test bend",
            "needs an angle and a thickness",
        ));
    }
    let k = (allowance / angle.to_radians() - radius) / thickness;
    if !(0.0..=1.0).contains(&k) {
        return Err(Error::invalid(
            "test bend",
            format!("the measurements give a K factor of {k:.3}, outside 0 to 1"),
        ));
    }
    Ok(k)
}

/// The K factor from a test strip: cut it `flat` long, bend it once to `angle`,
/// and measure both outside flanges to the mould line.
pub fn k_from_test_strip(
    flat: f64,
    flange_a: f64,
    flange_b: f64,
    angle: f64,
    radius: f64,
    thickness: f64,
) -> Result<f64> {
    let deduction = flange_a + flange_b - flat;
    let setback = (angle.to_radians() / 2.0).tan() * (radius + thickness);
    k_from_allowance(2.0 * setback - deduction, angle, radius, thickness)
}

/// What springback does to a bend in a material, by Gardiner's relation for
/// a sheet bent in pure bending: with x = R Y / (E T), a bend formed at
/// radius R springs out to R / (4x^3 - 3x + 1). The neutral axis keeps its
/// length, so the angle opens in the same ratio as the radius to the middle
/// of the sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Springback {
    /// The inside radius to form, so the part springs out to the radius drawn.
    pub formed_radius: f64,
    /// Final angle over formed angle, below one.
    pub factor: f64,
}

impl Springback {
    /// The springback of a bend drawn at inside radius `radius` in sheet of
    /// `thickness`, for a material of yield `yield_strength` and modulus `modulus`.
    pub fn new(
        radius: f64,
        thickness: f64,
        yield_strength: f64,
        modulus: f64,
    ) -> Result<Springback> {
        if !(thickness > 0.0 && yield_strength > 0.0 && modulus > 0.0)
            || radius.is_nan()
            || radius < 0.0
        {
            return Err(Error::invalid(
                "springback",
                "needs a radius, a thickness and the material's strength",
            ));
        }
        let ratio = |formed: f64| {
            let x = formed * yield_strength / (modulus * thickness);
            4.0 * x.powi(3) - 3.0 * x + 1.0
        };
        // The drawn radius grows without end as x nears a half, where the bend
        // is all elastic and springs straight; the formed radius stays below it.
        let formed_max = 0.5 * modulus * thickness / yield_strength;
        let (mut lo, mut hi) = (0.0, radius.min(formed_max));
        for _ in 0..100 {
            let mid = (lo + hi) / 2.0;
            if mid / ratio(mid) < radius {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let formed = (lo + hi) / 2.0;
        let half = thickness / 2.0;
        let factor = (formed + half) / (radius + half);
        if factor < 0.5 {
            return Err(Error::invalid(
                "springback",
                format!("a {radius} radius springs more than half way back: roll it instead"),
            ));
        }
        Ok(Springback {
            formed_radius: formed,
            factor,
        })
    }

    /// The angle to bend to so the part springs back to `angle`.
    pub fn bend_to(&self, angle: f64) -> f64 {
        angle / self.factor
    }
}
