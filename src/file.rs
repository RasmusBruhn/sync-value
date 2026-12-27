//!
//! This file implements the SyncFileType trait which implements the SyncType
//! traits for saving to and reading from files
//!

use crate::SyncType;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Defines a sync id for a file
pub trait FileSyncID {
    /// Extracts the path from the sync id
    fn get_path(&self) -> &Path;
}

impl FileSyncID for PathBuf {
    fn get_path(&self) -> &Path {
        return &self;
    }
}

/// Defines a type which can be read from and writen to a file
pub trait SyncFileType<S: FileSyncID = PathBuf>: Sized {
    /// Converts the object to bytes which can be reconverted back into the
    /// object
    ///
    /// # Parameters
    ///
    /// sync_id: The sync id for the object
    fn to_bytes(&self, sync_id: &S) -> std::result::Result<Vec<u8>, String>;

    /// Converts raw bytes into the object
    ///
    /// # Parameters
    ///
    /// bytes: The raw bytes to use
    ///
    /// sync_id: The sync id for the object
    fn from_bytes(bytes: &[u8], sync_id: &S) -> std::result::Result<Self, String>;
}

impl<S: FileSyncID, T: SyncFileType<S>> SyncType<S> for T {
    fn read(sync_id: &S) -> std::result::Result<Self, String> {
        let path = sync_id.get_path();

        // Attempt to read file to bytes
        let content = match fs::read(path) {
            Ok(v) => v,
            Err(e) => {
                return Err(format!(
                    "Unable to read file \"{}\": {}",
                    path.to_string_lossy(),
                    e
                ));
            }
        };

        // Parse into value
        return match T::from_bytes(&content, sync_id) {
            Ok(v) => Ok(v),
            Err(e) => Err(format!(
                "Unable to parse file \"{}\": {}",
                path.to_string_lossy(),
                e
            )),
        };
    }

    fn write(&self, sync_id: &S) -> std::result::Result<(), String> {
        let path = sync_id.get_path();

        // Convert into file
        let parsed = self.to_bytes(sync_id)?;

        // Make sure directory exists
        let parent_path = match path.parent() {
            Some(v) => v,
            None => return Err(format!("Invalid path")),
        };
        if let Err(e) = fs::create_dir_all(parent_path) {
            return Err(format!(
                "Unable to construct directory \"{}\": {}",
                parent_path.to_string_lossy(),
                e
            ));
        }

        // Save to file
        if let Err(e) = fs::write(path, parsed) {
            return Err(format!(
                "Unable to write file \"{}\": {}",
                path.to_string_lossy(),
                e
            ));
        }

        return Ok(());
    }

    fn delete(sync_id: &S) -> std::result::Result<(), String> {
        let path = sync_id.get_path();

        // Make sure it exists
        match fs::exists(path) {
            Ok(v) => {
                if !v {
                    return Ok(());
                }
            }
            Err(e) => {
                return Err(format!(
                    "Unable to verify existence of file \"{}\": {}",
                    path.to_string_lossy(),
                    e
                ));
            }
        }

        // Delete file
        if let Err(e) = fs::remove_file(path) {
            return Err(format!(
                "Unable to delete file \"{}\": {}",
                path.to_string_lossy(),
                e
            ));
        }

        return Ok(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod read {
        use super::*;

        #[test]
        fn valid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_read_valid.bin");
            fs::write(&path, &[25, 0, 0, 0]).unwrap();
            let result = Test::read(&path).unwrap().value;

            assert_eq!(result, 25);
        }

        #[test]
        fn invalid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_read_invalid.bin");
            fs::write(&path, &[25, 0, 0, 0, 0]).unwrap();
            Test::read(&path).unwrap_err();
        }

        #[test]
        fn not_exist() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_read_not_exist.bin");
            Test::read(&path).unwrap_err();
        }
    }

    mod write {
        use super::*;

        #[test]
        fn valid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_write_valid.bin");
            let test = Test { value: 25 };
            test.write(&path).unwrap();
        }

        #[test]
        fn dir() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_write_dir/test.bin");
            let test = Test { value: 25 };
            test.write(&path).unwrap();
        }

        #[test]
        fn invalid_file() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_write_invalid?file.bin");
            let test = Test { value: 25 };
            test.write(&path).unwrap_err();
        }

        #[test]
        fn invalid_dir() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_write_invalid?dir/test.bin");
            let test = Test { value: 25 };
            test.write(&path).unwrap_err();
        }
    }

    mod delete {
        use super::*;

        #[test]
        fn valid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_delete_valid.bin");
            fs::write(&path, "25").unwrap();
            Test::delete(&path).unwrap();
        }

        #[test]
        fn invalid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_delete?invalid.bin");
            Test::delete(&path).unwrap_err();
        }

        #[test]
        fn not_exist() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_delete_not_exist.bin");
            Test::delete(&path).unwrap();
        }
    }

    #[derive(Debug)]
    struct Test {
        value: i32,
    }

    impl SyncFileType for Test {
        fn to_bytes(&self, _sync_id: &PathBuf) -> std::result::Result<Vec<u8>, String> {
            return Ok(self.value.to_le_bytes().to_vec());
        }

        fn from_bytes(bytes: &[u8], _sync_id: &PathBuf) -> std::result::Result<Self, String> {
            let num_bytes = match bytes.try_into() {
                Ok(v) => v,
                Err(e) => return Err(format!("Input bytes has wrong format: {}", e)),
            };

            let value = i32::from_le_bytes(num_bytes);

            return Ok(Test { value });
        }
    }
}
