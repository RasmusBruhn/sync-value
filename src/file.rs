use crate::SyncType;
use std::{fs, path::PathBuf};

/// Defines a type which can be read from and writen to a file
pub trait SyncFileType: Sized {
    /// Converts the object to bytes which can be reconverted back into the
    /// object
    fn to_bytes(&self) -> Vec<u8>;

    /// Converts raw bytes into the object
    ///
    /// # Parameters
    ///
    /// bytes: The raw bytes to use
    fn from_bytes(bytes: &[u8]) -> std::result::Result<Self, String>;
}

impl<T: SyncFileType> SyncType<PathBuf> for T {
    fn read(sync_id: &PathBuf) -> std::result::Result<Self, String> {
        // Attempt to read file to bytes
        let content = match fs::read(&sync_id) {
            Ok(v) => v,
            Err(e) => {
                return Err(format!(
                    "Unable to read file \"{}\": {}",
                    sync_id.to_string_lossy(),
                    e
                ));
            }
        };

        // Parse into value
        return match T::from_bytes(&content) {
            Ok(v) => Ok(v),
            Err(e) => Err(format!(
                "Unable to parse file \"{}\": {}",
                sync_id.to_string_lossy(),
                e
            )),
        };
    }

    fn write(&self, sync_id: &PathBuf) -> std::result::Result<(), String> {
        // Convert into file
        let parsed = self.to_bytes();

        // Make sure directory exists
        let parent_path = match sync_id.parent() {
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
        if let Err(e) = fs::write(sync_id, parsed) {
            return Err(format!(
                "Unable to write file \"{}\": {}",
                sync_id.to_string_lossy(),
                e
            ));
        }

        return Ok(());
    }

    fn delete(sync_id: &PathBuf) -> std::result::Result<(), String> {
        // Make sure it exists
        match fs::exists(sync_id) {
            Ok(v) => {
                if !v {
                    return Ok(());
                }
            }
            Err(e) => {
                return Err(format!(
                    "Unable to verify existence of file \"{}\": {}",
                    sync_id.to_string_lossy(),
                    e
                ));
            }
        }

        // Delete file
        if let Err(e) = fs::remove_file(sync_id) {
            return Err(format!(
                "Unable to delete file \"{}\": {}",
                sync_id.to_string_lossy(),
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
            let path = PathBuf::from("test/test_file_read_valid.txt");
            fs::write(&path, &[25, 0, 0, 0]).unwrap();
            let result = Test::read(&path).unwrap().value;

            assert_eq!(result, 25);
        }

        #[test]
        fn invalid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_read_invalid.txt");
            fs::write(&path, &[25, 0, 0, 0, 0]).unwrap();
            Test::read(&path).unwrap_err();
        }

        #[test]
        fn not_exist() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_read_not_exist.txt");
            Test::read(&path).unwrap_err();
        }
    }

    mod write {
        use super::*;

        #[test]
        fn valid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_write_valid.txt");
            let test = Test { value: 25 };
            test.write(&path).unwrap();
        }

        #[test]
        fn dir() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_write_dir/test.txt");
            let test = Test { value: 25 };
            test.write(&path).unwrap();
        }

        #[test]
        fn invalid_file() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_write_invalid?file.txt");
            let test = Test { value: 25 };
            test.write(&path).unwrap_err();
        }

        #[test]
        fn invalid_dir() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_write_invalid?dir/test.txt");
            let test = Test { value: 25 };
            test.write(&path).unwrap_err();
        }
    }

    mod delete {
        use super::*;

        #[test]
        fn valid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_delete_valid.txt");
            fs::write(&path, "25").unwrap();
            Test::delete(&path).unwrap();
        }

        #[test]
        fn invalid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_delete?invalid.txt");
            Test::delete(&path).unwrap_err();
        }

        #[test]
        fn not_exist() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_delete_not_exist.txt");
            Test::delete(&path).unwrap();
        }
    }

    #[derive(Debug)]
    struct Test {
        value: i32,
    }

    impl SyncFileType for Test {
        fn to_bytes(&self) -> Vec<u8> {
            return self.value.to_le_bytes().to_vec();
        }

        fn from_bytes(bytes: &[u8]) -> std::result::Result<Self, String> {
            let num_bytes = match bytes.try_into() {
                Ok(v) => v,
                Err(e) => return Err(format!("Input bytes has wrong format: {}", e)),
            };

            let value = i32::from_le_bytes(num_bytes);

            return Ok(Test { value });
        }
    }
}
