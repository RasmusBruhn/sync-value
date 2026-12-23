use crate::SyncType;
use std::{fmt::Display, fs, path::PathBuf, str::FromStr};

/// Defines a type which can be read from and writen to a file
pub trait SyncFileType: Sized + FromStr + ToString
where
    Self::Err: Display,
{
}

impl<T: SyncFileType> SyncType<PathBuf> for T
where
    T::Err: Display,
{
    fn read(sync_id: &PathBuf) -> std::result::Result<Self, String> {
        // Attempt to read file to string
        let content = match fs::read_to_string(&sync_id) {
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
        return match content.parse::<T>() {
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
        let parsed = self.to_string();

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
    use std::num::ParseIntError;

    mod read {
        use super::*;

        #[test]
        fn valid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_read_valid.txt");
            fs::write(&path, "25").unwrap();
            let result = Test::read(&path).unwrap().value;

            assert_eq!(result, 25);
        }

        #[test]
        fn invalid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_file_read_invalid.txt");
            fs::write(&path, "25e").unwrap();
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

    impl ToString for Test {
        fn to_string(&self) -> String {
            return self.value.to_string();
        }
    }

    impl FromStr for Test {
        type Err = ParseIntError;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            let value = s.parse::<i32>()?;

            return Ok(Self { value });
        }
    }

    impl SyncFileType for Test {}
}
