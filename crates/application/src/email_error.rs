use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("email failed: {0}")]
pub struct EmailError(pub String);
