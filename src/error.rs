//!
//! Structures and methods for handling errors
//!

/// A specialized `Result` type for operations that can return an `Error`
pub type Result<T> = std::result::Result<T, Error>;

/// Errors during compilation of expressions
#[derive(thiserror::Error, Debug, Clone, PartialEq)]
pub enum Error {
    /// No error
    #[error("No error")]
    None,
    /// Unable to save value, in SyncValue::save
    #[error("Unable to save value: {}", .0)]
    Save(String),
    /// Unable to delete value, in SyncValue::save
    #[error("Unable to delete value: {}", .0)]
    Delete(String),
}
