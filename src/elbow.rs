//! Segmented round elbows, the lobster back.
//!
//! An elbow turning through angle A in n pieces has n - 2 full gores and a
//! half gore at each end, so the joints share the turn evenly: each joint
//! turns A / (n - 1). A full gore is a cylinder cut at half that angle at both
//! ends, leaning opposite ways; a half gore is square at its free end. Along
//! the centreline each joint sits on a polygon drawn round the bend radius,
//! so a full gore measures 2 R tan(theta / 2) on its axis.

use crate::cylinder::{Cut, Cylinder};
use crate::error::{Error, Result};
use crate::pattern::Pattern;

#[derive(Debug, Clone, PartialEq)]
pub struct Elbow {
    /// Mean diameter of the pipe.
    pub diameter: f64,
    /// Centreline radius of the bend.
    pub radius: f64,
    /// Total turn in degrees.
    pub angle: f64,
    /// Number of pieces, the two half gores included.
    pub pieces: usize,
    /// Straight length added to the square end of each half gore.
    pub tangent: f64,
    /// Where the seams fall, degrees round from the heel. 180 puts them on the throat.
    pub seam: f64,
    /// Points round the part; 0 works it out from the chord tolerance.
    pub divisions: usize,
}

/// One kind of gore and how many of it the elbow takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Gore {
    pub pattern: Pattern,
    pub quantity: usize,
    /// Length along the outside of the bend.
    pub heel: f64,
    /// Length along the inside of the bend.
    pub throat: f64,
}

impl Elbow {
    pub fn new(diameter: f64, radius: f64, angle: f64, pieces: usize) -> Result<Elbow> {
        if !(diameter > 0.0 && diameter.is_finite()) {
            return Err(Error::invalid("elbow", "diameter must be above zero"));
        }
        if !(radius >= 0.0 && radius.is_finite()) {
            return Err(Error::invalid("elbow", "bend radius must be zero or more"));
        }
        if !(angle > 0.0 && angle <= 180.0) {
            return Err(Error::invalid(
                "elbow",
                format!("a turn of {angle} degrees is not between 0 and 180"),
            ));
        }
        if pieces < 2 {
            return Err(Error::invalid("elbow", "an elbow has at least two pieces"));
        }
        let e = Elbow {
            diameter,
            radius,
            angle,
            pieces,
            tangent: 0.0,
            seam: 180.0,
            divisions: 0,
        };
        if e.joint_angle() >= 180.0 {
            return Err(Error::invalid("elbow", "one joint cannot turn 180 degrees"));
        }
        Ok(e)
    }

    /// How far each joint turns, in degrees.
    pub fn joint_angle(&self) -> f64 {
        self.angle / (self.pieces - 1) as f64
    }

    /// The tilt of each cut from square: half the joint angle.
    pub fn cut_angle(&self) -> f64 {
        self.joint_angle() / 2.0
    }

    fn half_tan(&self) -> f64 {
        self.cut_angle().to_radians().tan()
    }

    /// Axis length of a full gore.
    pub fn full_length(&self) -> f64 {
        2.0 * self.radius * self.half_tan()
    }

    /// Axis length of a half gore, its tangent included.
    pub fn half_length(&self) -> f64 {
        self.radius * self.half_tan() + self.tangent
    }

    /// The length of the elbow along its centreline, as the polygon of joints
    /// runs: a little longer than the arc of the bend.
    pub fn centreline(&self) -> f64 {
        2.0 * self.half_length() + (self.pieces - 2) as f64 * self.full_length()
    }

    fn cylinder(&self, bottom: Cut, top: Cut) -> Result<Cylinder> {
        let mut c = Cylinder::new(self.diameter, bottom, top).map_err(|_| {
            Error::invalid(
                "elbow",
                format!(
                    "the bend radius {} is too tight for a {} pipe in {} pieces: the throat closes up",
                    self.radius, self.diameter, self.pieces
                ),
            )
        })?;
        c.seam = self.seam;
        c.divisions = self.divisions;
        Ok(c)
    }

    /// The gores, half gores first.
    pub fn gores(&self, name: &str) -> Result<Vec<Gore>> {
        let tilt = self.cut_angle();
        let half = self.cylinder(
            Cut::square(0.0),
            Cut {
                height: self.half_length(),
                tilt,
            },
        )?;
        let mut out = vec![Gore {
            pattern: half.pattern(&format!("{name} end")),
            quantity: 2,
            heel: half.longest(),
            throat: half.shortest(),
        }];
        if self.pieces > 2 {
            let full = self.cylinder(
                Cut {
                    height: 0.0,
                    tilt: -tilt,
                },
                Cut {
                    height: self.full_length(),
                    tilt,
                },
            )?;
            out.push(Gore {
                pattern: full.pattern(&format!("{name} middle")),
                quantity: self.pieces - 2,
                heel: full.longest(),
                throat: full.shortest(),
            });
        }
        Ok(out)
    }
}
