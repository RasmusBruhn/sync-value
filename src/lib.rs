//!
//! This library contains the SyncValue struct which allows managing values
//! while also synchronizing them with some storage like a file.
//!

mod error;
mod value;
mod file;

pub use error::{Error, Result};
pub use value::{SyncType, SyncValue};
pub use file::SyncFileType;
