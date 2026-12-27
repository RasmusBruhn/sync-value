//!
//! This library contains the SyncValue struct which allows managing values
//! while also synchronizing them with some storage like a file.
//!

mod crypt;
mod error;
mod file;
mod value;

pub use crypt::{CryptFileID, CryptSyncID, SyncCryptFileType};
pub use error::{Error, Result};
pub use file::{FileSyncID, SyncFileType};
pub use value::{SyncType, SyncValue};
