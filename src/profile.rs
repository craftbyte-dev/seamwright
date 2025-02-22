//! A part folded on a press brake: legs joined by bends.
//!
//! A channel is written `25 90 50 90 25`, three legs and two right angle bends
//! between them. A negative angle bends the other way, so a Z is `25 90 50 -90 25`.
//! The legs are measured either to the outside mould lines, as most drawings
//! give them, or to the inside faces.

use crate::bend::Bend;
use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimensions {
    /// Each leg runs to the mould lines where the outside faces meet.
    Outside,
    /// Each leg runs to where the inside faces meet.
    Inside,
}

impl Dimensions {
    pub fn from_name(name: &str) -> Result<Dimensions> {
        match name.trim().to_ascii_lowercase().as_str() {
            "outside" | "ol" | "mould" | "mold" => Ok(Dimensions::Outside),
            "inside" | "il" => Ok(Dimensions::Inside),
            _ => Err(Error::parse("dimensioning", name)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub legs: Vec<f64>,
    /// Signed bend angles: positive bends up, negative bends down.
    pub angles: Vec<f64>,
}

/// One bend as it falls on the blank.
#[derive(Debug, Clone, PartialEq)]
pub struct BendLine {
    pub angle: f64,
    pub up: bool,
    /// From the start of the blank to the first tangent line of the bend.
    pub start: f64,
    /// From the start of the blank to the middle of the bend, where the brake
    /// sets the bend line.
    pub center: f64,
    /// From the start of the blank to the second tangent line.
    pub end: f64,
    pub allowance: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Blank {
    pub length: f64,
    /// The straight part of each leg, between its tangent lines.
    pub flats: Vec<f64>,
    pub bends: Vec<BendLine>,
}

impl Profile {
    pub fn new(legs: Vec<f64>, angles: Vec<f64>) -> Result<Profile> {
        if legs.is_empty() || angles.len() + 1 != legs.len() {
            return Err(Error::invalid("profile", "needs one more leg than bends"));
        }
        if let Some(l) = legs.iter().find(|l| !(**l > 0.0 && l.is_finite())) {
            return Err(Error::invalid(
                "profile",
                format!("leg {l} is not above zero"),
            ));
        }
        Ok(Profile { legs, angles })
    }

    /// Read `25 90 50 -90 25`: legs and signed angles in turn, commas allowed.
    pub fn parse(text: &str) -> Result<Profile> {
        let words: Vec<&str> = text
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|w| !w.is_empty())
            .collect();
        if words.len() % 2 == 0 {
            return Err(Error::invalid(
                "profile",
                format!(
                    "{text:?} should alternate legs and angles, starting and ending with a leg"
                ),
            ));
        }
        let mut legs = Vec::new();
        let mut angles = Vec::new();
        for (i, w) in words.iter().enumerate() {
            let v: f64 = w.parse().map_err(|_| Error::parse("profile", *w))?;
            if i % 2 == 0 {
                legs.push(v);
            } else {
                angles.push(v);
            }
        }
        Profile::new(legs, angles)
    }

    /// Lay the profile out flat. `k` gives the K factor for an inside radius.
    pub fn blank(
        &self,
        radius: f64,
        thickness: f64,
        dims: Dimensions,
        mut k: impl FnMut(f64) -> f64,
    ) -> Result<Blank> {
        let bends: Vec<Bend> = self
            .angles
            .iter()
            .map(|&a| Bend::new(a.abs(), radius, thickness, k(radius)))
            .collect::<Result<_>>()?;
        let setback = |b: &Bend| match dims {
            Dimensions::Outside => b.outside_setback(),
            Dimensions::Inside => b.inside_setback(),
        };
        let mut flats = Vec::with_capacity(self.legs.len());
        for (i, &leg) in self.legs.iter().enumerate() {
            let before = if i > 0 { setback(&bends[i - 1]) } else { 0.0 };
            let after = bends.get(i).map(setback).unwrap_or(0.0);
            let flat = leg - before - after;
            if flat < -1e-9 {
                return Err(Error::invalid(
                    "profile",
                    format!(
                        "leg {} is {leg} long but its bends take {:.3} of it",
                        i + 1,
                        before + after
                    ),
                ));
            }
            flats.push(flat.max(0.0));
        }
        let mut lines = Vec::with_capacity(bends.len());
        let mut at = 0.0;
        for (i, b) in bends.iter().enumerate() {
            at += flats[i];
            let ba = b.allowance();
            lines.push(BendLine {
                angle: b.angle,
                up: self.angles[i] > 0.0,
                start: at,
                center: at + ba / 2.0,
                end: at + ba,
                allowance: ba,
            });
            at += ba;
        }
        at += flats[flats.len() - 1];
        Ok(Blank {
            length: at,
            flats,
            bends: lines,
        })
    }

    /// The total of the legs as dimensioned.
    pub fn dimensioned_length(&self) -> f64 {
        self.legs.iter().sum()
    }
}
