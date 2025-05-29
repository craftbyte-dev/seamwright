//! The sheet materials of a fabrication shop and what they do in a bend.

use crate::error::{Error, Result};
use crate::gauge::GaugeSystem;

/// How a material behaves when bent, which sets where its neutral axis sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Temper {
    Soft,
    Medium,
    Hard,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub name: &'static str,
    /// Kilograms per cubic metre.
    pub density: f64,
    /// Ultimate tensile strength in MPa, a typical value for the temper.
    pub tensile: f64,
    /// Yield strength in MPa, which sets how far a bend springs back.
    pub yield_strength: f64,
    /// Young's modulus in MPa.
    pub modulus: f64,
    /// The smallest inside radius, in thicknesses, that bends without cracking.
    pub min_radius: f64,
    pub temper: Temper,
    pub gauge: Option<GaugeSystem>,
}

const MATERIALS: [Material; 9] = [
    Material {
        name: "mild-steel",
        density: 7850.0,
        tensile: 400.0,
        yield_strength: 250.0,
        modulus: 200_000.0,
        min_radius: 1.0,
        temper: Temper::Medium,
        gauge: Some(GaugeSystem::Manufacturers),
    },
    Material {
        name: "galvanized",
        density: 7850.0,
        tensile: 360.0,
        yield_strength: 280.0,
        modulus: 200_000.0,
        min_radius: 1.0,
        temper: Temper::Medium,
        gauge: Some(GaugeSystem::Galvanized),
    },
    Material {
        name: "stainless-304",
        density: 8000.0,
        tensile: 620.0,
        yield_strength: 290.0,
        modulus: 193_000.0,
        min_radius: 1.0,
        temper: Temper::Hard,
        gauge: Some(GaugeSystem::UsStandard),
    },
    Material {
        name: "stainless-316",
        density: 8000.0,
        tensile: 580.0,
        yield_strength: 290.0,
        modulus: 193_000.0,
        min_radius: 1.0,
        temper: Temper::Hard,
        gauge: Some(GaugeSystem::UsStandard),
    },
    Material {
        name: "aluminium-3003",
        density: 2730.0,
        tensile: 150.0,
        yield_strength: 145.0,
        modulus: 69_000.0,
        min_radius: 0.5,
        temper: Temper::Soft,
        gauge: Some(GaugeSystem::BrownSharpe),
    },
    Material {
        name: "aluminium-5052",
        density: 2680.0,
        tensile: 230.0,
        yield_strength: 195.0,
        modulus: 70_000.0,
        min_radius: 1.0,
        temper: Temper::Soft,
        gauge: Some(GaugeSystem::BrownSharpe),
    },
    Material {
        name: "aluminium-6061",
        density: 2700.0,
        tensile: 310.0,
        yield_strength: 275.0,
        modulus: 69_000.0,
        min_radius: 3.0,
        temper: Temper::Hard,
        gauge: Some(GaugeSystem::BrownSharpe),
    },
    Material {
        name: "copper",
        density: 8940.0,
        tensile: 260.0,
        yield_strength: 200.0,
        modulus: 117_000.0,
        min_radius: 0.5,
        temper: Temper::Soft,
        gauge: None,
    },
    Material {
        name: "brass",
        density: 8530.0,
        tensile: 340.0,
        yield_strength: 300.0,
        modulus: 100_000.0,
        min_radius: 1.0,
        temper: Temper::Medium,
        gauge: Some(GaugeSystem::BrownSharpe),
    },
];

impl Material {
    pub fn all() -> &'static [Material] {
        &MATERIALS
    }

    /// Find a material by name. `aluminum` reads as `aluminium`, and a bare
    /// `aluminium` or `stainless` takes the commonest alloy.
    pub fn by_name(name: &str) -> Result<&'static Material> {
        let n = name
            .trim()
            .to_ascii_lowercase()
            .replace("aluminum", "aluminium");
        let n = match n.as_str() {
            "steel" | "ms" | "crs" => "mild-steel",
            "galvanised" | "galv" => "galvanized",
            "stainless" | "304" => "stainless-304",
            "316" => "stainless-316",
            "aluminium" => "aluminium-5052",
            other => other,
        };
        MATERIALS
            .iter()
            .find(|m| m.name == n)
            .ok_or_else(|| Error::parse("material", name))
    }

    /// The K factor for an inside radius, the fraction of the thickness from the
    /// inside face to the neutral axis. Air bending rule of thumb: the axis moves
    /// toward the middle as the radius opens, and sits there from three thicknesses.
    pub fn k_factor(&self, radius: f64, thickness: f64) -> f64 {
        let r = radius / thickness;
        let (tight, open) = match self.temper {
            Temper::Soft => (0.33, 0.40),
            Temper::Medium => (0.38, 0.43),
            Temper::Hard => (0.40, 0.45),
        };
        if r < 1.0 {
            tight
        } else if r < 3.0 {
            open
        } else {
            0.5
        }
    }

    /// The weight of a square metre of sheet `thickness` millimetres thick, in kilograms.
    pub fn sheet_weight(&self, thickness: f64) -> f64 {
        thickness * self.density / 1000.0
    }

    /// The mass of a blank of `area` square millimetres, in kilograms.
    pub fn mass(&self, area: f64, thickness: f64) -> f64 {
        area * thickness * 1e-9 * self.density
    }
}
