//! Sheet gauges, the numbers that stand for thicknesses in the trade.
//!
//! A gauge number means a different thickness in each system: 16 gauge is
//! 0.0598 in of black steel, 0.0635 in galvanised, 0.0625 in stainless and
//! 0.0508 in aluminium.

use crate::error::{Error, Result};
use crate::units::MM_PER_INCH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaugeSystem {
    /// Manufacturers' Standard Gauge for uncoated carbon steel sheet.
    Manufacturers,
    /// Galvanised sheet: the steel gauge plus the zinc coating.
    Galvanized,
    /// The United States Standard Gauge of 1893, still used for stainless.
    UsStandard,
    /// Brown and Sharpe, the American Wire Gauge, for aluminium, brass and copper.
    BrownSharpe,
}

/// Manufacturers' Standard Gauge in inches, gauges 3 to 30.
const MSG: [(u32, f64); 28] = [
    (3, 0.2391),
    (4, 0.2242),
    (5, 0.2092),
    (6, 0.1943),
    (7, 0.1793),
    (8, 0.1644),
    (9, 0.1495),
    (10, 0.1345),
    (11, 0.1196),
    (12, 0.1046),
    (13, 0.0897),
    (14, 0.0747),
    (15, 0.0673),
    (16, 0.0598),
    (17, 0.0538),
    (18, 0.0478),
    (19, 0.0418),
    (20, 0.0359),
    (21, 0.0329),
    (22, 0.0299),
    (23, 0.0269),
    (24, 0.0239),
    (25, 0.0209),
    (26, 0.0179),
    (27, 0.0164),
    (28, 0.0149),
    (29, 0.0135),
    (30, 0.0120),
];

/// Galvanised sheet gauge in inches, gauges 8 to 30.
const GALVANIZED: [(u32, f64); 23] = [
    (8, 0.1681),
    (9, 0.1532),
    (10, 0.1382),
    (11, 0.1233),
    (12, 0.1084),
    (13, 0.0934),
    (14, 0.0785),
    (15, 0.0710),
    (16, 0.0635),
    (17, 0.0575),
    (18, 0.0516),
    (19, 0.0456),
    (20, 0.0396),
    (21, 0.0366),
    (22, 0.0336),
    (23, 0.0306),
    (24, 0.0276),
    (25, 0.0247),
    (26, 0.0217),
    (27, 0.0202),
    (28, 0.0187),
    (29, 0.0172),
    (30, 0.0157),
];

/// United States Standard Gauge in inches, gauges 7 to 30. The act defined it
/// by weight, 40 oz per square foot per tenth of an inch of iron.
const US_STANDARD: [(u32, f64); 24] = [
    (7, 0.1875),
    (8, 0.171875),
    (9, 0.15625),
    (10, 0.140625),
    (11, 0.125),
    (12, 0.109375),
    (13, 0.09375),
    (14, 0.078125),
    (15, 0.0703125),
    (16, 0.0625),
    (17, 0.05625),
    (18, 0.05),
    (19, 0.04375),
    (20, 0.0375),
    (21, 0.034375),
    (22, 0.03125),
    (23, 0.028125),
    (24, 0.025),
    (25, 0.021875),
    (26, 0.01875),
    (27, 0.0171875),
    (28, 0.015625),
    (29, 0.0140625),
    (30, 0.0125),
];

impl GaugeSystem {
    pub fn name(self) -> &'static str {
        match self {
            GaugeSystem::Manufacturers => "msg",
            GaugeSystem::Galvanized => "galvanized",
            GaugeSystem::UsStandard => "us-standard",
            GaugeSystem::BrownSharpe => "brown-sharpe",
        }
    }

    pub fn from_name(name: &str) -> Result<GaugeSystem> {
        match name.trim().to_ascii_lowercase().as_str() {
            "msg" | "manufacturers" | "steel" => Ok(GaugeSystem::Manufacturers),
            "galvanized" | "galvanised" | "galv" => Ok(GaugeSystem::Galvanized),
            "us-standard" | "uss" | "stainless" => Ok(GaugeSystem::UsStandard),
            "brown-sharpe" | "awg" | "b&s" | "aluminium" | "aluminum" => {
                Ok(GaugeSystem::BrownSharpe)
            }
            _ => Err(Error::parse("gauge system", name)),
        }
    }

    /// The gauges this system defines for sheet, thinnest last.
    pub fn gauges(self) -> Vec<u32> {
        match self {
            GaugeSystem::BrownSharpe => (0..=30).collect(),
            _ => self.table().iter().map(|&(g, _)| g).collect(),
        }
    }

    fn table(self) -> &'static [(u32, f64)] {
        match self {
            GaugeSystem::Manufacturers => &MSG,
            GaugeSystem::Galvanized => &GALVANIZED,
            GaugeSystem::UsStandard => &US_STANDARD,
            GaugeSystem::BrownSharpe => &[],
        }
    }

    /// The thickness of a gauge in inches, if the system defines it.
    pub fn inches(self, gauge: u32) -> Option<f64> {
        match self {
            GaugeSystem::BrownSharpe if gauge <= 30 => {
                // 36 gauge is 0.005 in and 0000 is 0.46 in, with 39 steps between.
                let d = 0.005 * 92f64.powf((36.0 - gauge as f64) / 39.0);
                Some((d * 10_000.0).round() / 10_000.0)
            }
            GaugeSystem::BrownSharpe => None,
            _ => self
                .table()
                .iter()
                .find(|&&(g, _)| g == gauge)
                .map(|&(_, t)| t),
        }
    }

    /// The thickness of a gauge in millimetres.
    pub fn thickness(self, gauge: u32) -> Result<f64> {
        self.inches(gauge)
            .map(|t| t * MM_PER_INCH)
            .ok_or_else(|| Error::invalid("gauge", format!("{} has no {gauge} gauge", self.name())))
    }

    /// The gauge whose thickness is nearest `mm`, and how far off it is.
    pub fn nearest(self, mm: f64) -> (u32, f64) {
        let mut best = (0, f64::INFINITY);
        for g in self.gauges() {
            let t = self.thickness(g).expect("listed gauge");
            if (t - mm).abs() < best.1.abs() {
                best = (g, t - mm);
            }
        }
        best
    }
}
