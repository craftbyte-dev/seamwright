//! Roof flashings: a round pipe through a pitched roof.
//!
//! The flashing is a flat plate laid on the roof with a hole for the pipe,
//! and a collar round the pipe cut to the pitch at its foot. Seen square to
//! the roof the pipe makes an ellipse: as wide as the pipe across the slope,
//! and longer up the slope by one over the cosine of the pitch. The collar
//! is a cylinder with its foot on the plane of the roof, so it is shortest on
//! the uphill side, where its height above the roof is given.

use crate::cylinder::{Cut, Cylinder};
use crate::error::{Error, Result};
use crate::geom::{p2, P2};
use crate::pattern::{LineKind, Pattern};
use crate::sample;
use std::f64::consts::TAU;

#[derive(Debug, Clone, PartialEq)]
pub struct Flashing {
    /// Mean diameter of the collar, which slips over the pipe.
    pub diameter: f64,
    /// Roof pitch in degrees from level.
    pub pitch: f64,
    /// Height of the collar above the roof on its uphill side.
    pub collar: f64,
    /// The plate, across the slope and up it.
    pub plate: (f64, f64),
}

/// The narrowest strip of plate left round the hole.
pub const MIN_UPSTAND: f64 = 50.0;

impl Flashing {
    pub fn new(diameter: f64, pitch: f64, collar: f64, plate: (f64, f64)) -> Result<Flashing> {
        if !(diameter > 0.0 && collar > 0.0) {
            return Err(Error::invalid(
                "flashing",
                "diameter and collar must be above zero",
            ));
        }
        if !(0.0..=75.0).contains(&pitch) {
            return Err(Error::invalid(
                "flashing",
                format!("a pitch of {pitch} degrees is not between 0 and 75"),
            ));
        }
        let f = Flashing {
            diameter,
            pitch,
            collar,
            plate,
        };
        let (a, b) = f.hole_size();
        if plate.0 < a + 2.0 * MIN_UPSTAND || plate.1 < b + 2.0 * MIN_UPSTAND {
            return Err(Error::invalid(
                "flashing",
                format!(
                    "a {:.0} x {:.0} plate leaves less than {MIN_UPSTAND} round a {a:.0} x {b:.0} hole",
                    plate.0, plate.1
                ),
            ));
        }
        Ok(f)
    }

    /// The hole across the slope and up it.
    pub fn hole_size(&self) -> (f64, f64) {
        (self.diameter, self.diameter / self.pitch.to_radians().cos())
    }

    /// The collar, foot cut to the pitch, seam on the downhill side.
    pub fn collar_pattern(&self, name: &str) -> Result<Pattern> {
        let r = self.diameter / 2.0;
        let rise = r * self.pitch.to_radians().tan();
        let mut c = Cylinder::new(
            self.diameter,
            Cut {
                height: 0.0,
                tilt: self.pitch,
            },
            Cut::square(self.collar + rise),
        )?;
        c.seam = 180.0;
        Ok(c.pattern(name))
    }

    /// The plate with the hole cut in its middle, the long way of the hole up
    /// the slope, which is +y.
    pub fn plate_pattern(&self, name: &str) -> Pattern {
        let (w, l) = self.plate;
        let mut p = Pattern::rectangle(name, w, l);
        let (a, b) = self.hole_size();
        let n = sample::or_auto(0, b / 2.0);
        let centre = p2(w / 2.0, l / 2.0);
        let hole: Vec<P2> = (0..n)
            .map(|i| {
                let t = TAU * i as f64 / n as f64;
                centre + p2(a / 2.0 * t.cos(), b / 2.0 * t.sin())
            })
            .collect();
        p.hole(hole);
        p.line(LineKind::Mark, vec![p2(w / 2.0, l - 10.0), p2(w / 2.0, l)]);
        p.label(p2(w / 2.0, l - 20.0), "UP SLOPE");
        p.name_edge("bottom", p2(0.0, 0.0), p2(w, 0.0));
        p.name_edge("right", p2(w, 0.0), p2(w, l));
        p.name_edge("top", p2(w, l), p2(0.0, l));
        p.name_edge("left", p2(0.0, l), p2(0.0, 0.0));
        p
    }
}
