//! seamwright lays out flat patterns for sheet metal work.
//!
//! The crate starts from the dimensions a drawing gives and works back to the
//! blank that has to be cut so that, once bent, rolled or formed, the part
//! comes out to those dimensions.

pub mod bend;
pub mod brake;
pub mod branch;
pub mod check;
pub mod cli;
pub mod cone;
pub mod cylinder;
pub mod dxf;
pub mod elbow;
pub mod error;
pub mod estimate;
pub mod export;
pub mod flashing;
pub mod gauge;
pub mod geom;
pub mod hopper;
pub mod hull;
pub mod job;
pub mod material;
pub mod nest;
pub mod oblique;
pub mod pattern;
pub mod profile;
pub mod rect;
pub mod reference;
pub mod report;
pub mod sample;
pub mod seam;
pub mod spec;
pub mod svg;
pub mod table;
pub mod transition;
pub mod unfold;
pub mod units;

pub use error::{Error, Result};

/// The program and version, written into every drawing and export.
pub const GENERATOR: &str = concat!("seamwright ", env!("CARGO_PKG_VERSION"));
