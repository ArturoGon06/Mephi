use std::fmt;

#[derive(Debug, PartialEq)]
pub enum MError {
    Something,
    FailedTerm,
}

impl fmt::Display for MError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MError::Something => write!(f, "Something"),
            MError::FailedTerm => write!(f, "Failed to restore term"),
        }
    }
}
impl std::error::Error for MError {}