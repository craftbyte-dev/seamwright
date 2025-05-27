//! The one error type of the crate.

use thiserror::Error;

/// Everything that can go wrong while reading a dimension or laying out a part.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum Error {
    /// A value could not be read, such as a length written as `12xx`.
    #[error("cannot read {what} from {text:?}")]
    Parse { what: &'static str, text: String },
    /// A value was read but cannot be used, such as a negative thickness.
    #[error("{what}: {reason}")]
    Invalid { what: &'static str, reason: String },
    /// Something went wrong with one part of a job; the part is named so the
    /// drawing can be found.
    #[error("part {part:?}: {source}")]
    Part {
        part: String,
        #[source]
        source: Box<Error>,
    },
}

impl Error {
    pub fn parse(what: &'static str, text: impl Into<String>) -> Self {
        Error::Parse {
            what,
            text: text.into(),
        }
    }

    pub fn invalid(what: &'static str, reason: impl Into<String>) -> Self {
        Error::Invalid {
            what,
            reason: reason.into(),
        }
    }

    /// Name the part this error belongs to. An error already naming a part
    /// keeps its own name, the innermost being the most useful.
    pub fn in_part(self, part: impl Into<String>) -> Self {
        match self {
            e @ Error::Part { .. } => e,
            e => Error::Part {
                part: part.into(),
                source: Box::new(e),
            },
        }
    }

    /// The error under any part names.
    pub fn root(&self) -> &Error {
        match self {
            Error::Part { source, .. } => source.root(),
            e => e,
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Refuse a size that is not above zero, naming the part and the size.
pub fn positive(what: &'static str, field: &str, v: f64) -> Result<()> {
    if v > 0.0 && v.is_finite() {
        Ok(())
    } else {
        Err(Error::invalid(what, format!("{field} must be above zero")))
    }
}

/// Refuse a size below zero, such as an inside radius, which may be nothing.
pub fn at_least_zero(what: &'static str, field: &str, v: f64) -> Result<()> {
    if v >= 0.0 && v.is_finite() {
        Ok(())
    } else {
        Err(Error::invalid(
            what,
            format!("{field} must be zero or more"),
        ))
    }
}

/// Name the part on the error of a result.
pub trait PartContext<T> {
    fn part(self, name: &str) -> Result<T>;
}

impl<T> PartContext<T> for Result<T> {
    fn part(self, name: &str) -> Result<T> {
        self.map_err(|e| e.in_part(name))
    }
}
