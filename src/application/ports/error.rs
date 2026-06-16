use thiserror::Error;

#[derive(Debug, Clone, Error)]
#[error("{0}")]
pub struct RepositoryError(String);

impl RepositoryError {
    // The private field prevents this custom error from being created directly in other files.
    // The constructor solves that problem.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}
