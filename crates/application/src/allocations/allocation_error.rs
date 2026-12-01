use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AllocationError {
    #[error("the plan is not valid: {0}")]
    Invalid(String),
}
