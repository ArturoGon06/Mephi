//! Terminal and decoding errors.
use std::fmt;

/// Input, terminal configuration or sequence decoding failure.
#[derive(Debug, PartialEq)]
pub enum MError {
    Something,
    FailedTerm,
    PollError,
    InvalidFd,
    Hangup,
    IncompleteSeq,
    UnknownSeq,
}

impl fmt::Display for MError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MError::Something => write!(f, "Terminal operation failed or unsupported input"),
            MError::FailedTerm => write!(f, "Failed to restore term"),
            MError::PollError => write!(f, "Poll error"),
            MError::InvalidFd => write!(f, "Invalid fd"),
            MError::Hangup => write!(f, "Hangup"),
            MError::IncompleteSeq => write!(f, "Incomplete sequence"),
            MError::UnknownSeq => write!(f, "Unknown sequence"),
        }
    }
}
impl std::error::Error for MError {}
