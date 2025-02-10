//! The one error type of the crate.

use std::fmt;

/// Everything that can go wrong while reading a dimension or laying out a part.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A value could not be read, such as a length written as `12xx`.
    Parse { what: &'static str, text: String },
    /// A value was read but cannot be used, such as a negative thickness.
    Invalid { what: &'static str, reason: String },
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
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Parse { what, text } => write!(f, "cannot read {what} from {text:?}"),
            Error::Invalid { what, reason } => write!(f, "{what}: {reason}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
