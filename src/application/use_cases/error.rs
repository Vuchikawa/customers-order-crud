use thiserror::Error;

use crate::application::ports::RepositoryError;

#[derive(Debug, Error)]
pub enum ServiceError {
    // Defines a `Validation` error that receives a string. `{0}` references that string.
    #[error("{0}")]
    Validation(String),

    // Defines a `Repository` error that forwards `RepositoryError`.
    // `?` does more than propagate errors: it can also convert them when a `From` implementation exists.
    // Any `RepositoryError` returned by the repository is converted into `ServiceError` because the service returns `Result<_, ServiceError>`.
    // The `#[from]` macro implements `From` to convert one error into another.
    // Rust does not support a result type such as `Result<Pet, ValidationError, RepositoryError>`.
    // Returning `RepositoryError` from one function and `ServiceError` from the next will not compile unless the conversion is implemented manually or with `#[from]`.
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

impl ServiceError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }
}
