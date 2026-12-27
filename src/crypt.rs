//!
//! This file implements the SyncCryptFileType traits which implements the
//! SyncType trait for writing bytes and files that are encrypted
//!

use crate::{SyncFileType, file::FileSyncID};
use persist_crypt::PersistCrypt;
use std::{path::PathBuf, rc::Rc};

/// A simple crypt object which can handle importing from and exporting to
/// encrypted files
pub struct CryptFileID {
    /// The path to the file
    path: PathBuf,
    /// The crypt object for encrypting/decrypting the file
    crypt: Rc<PersistCrypt>,
}

impl CryptFileID {
    /// Constructs a new crypt file id object
    ///
    /// # Parameters
    ///
    /// path: The path to the file
    ///
    /// crypt: The crypt object for encrypting/decrypting the file
    pub fn new(path: PathBuf, crypt: Rc<PersistCrypt>) -> Self {
        return Self { path, crypt };
    }
}

impl CryptSyncID for CryptFileID {
    fn get_crypt(&self) -> &PersistCrypt {
        return self.crypt.as_ref();
    }
}

impl FileSyncID for CryptFileID {
    fn get_path(&self) -> &std::path::Path {
        return &self.path;
    }
}

/// Defines a crypt object to do encryption/decryption
pub trait CryptSyncID {
    /// Extracts the crypt object itself
    fn get_crypt(&self) -> &PersistCrypt;
}

impl CryptSyncID for PersistCrypt {
    fn get_crypt(&self) -> &PersistCrypt {
        return &self;
    }
}

/// Defines a type which can be read from and writen to an encrypted file
pub trait SyncCryptFileType<S: FileSyncID + CryptSyncID = CryptFileID>: Sized {
    /// Converts the object to bytes which can be reconverted back into the
    /// object
    ///
    /// # Parameters
    ///
    /// sync_id: The sync id for the object
    fn to_bytes_raw(&self, sync_id: &S) -> std::result::Result<Vec<u8>, String>;

    /// Converts raw bytes into the object
    ///
    /// # Parameters
    ///
    /// bytes: The raw bytes to use
    ///
    /// sync_id: The sync id for the object
    fn from_bytes_raw(bytes: &[u8], sync_id: &S) -> std::result::Result<Self, String>;
}

impl<S: FileSyncID + CryptSyncID, T: SyncCryptFileType<S>> SyncFileType<S> for T {
    fn to_bytes(&self, sync_id: &S) -> std::result::Result<Vec<u8>, String> {
        let crypt = sync_id.get_crypt();

        // Get the raw bytes
        let raw_content = self.to_bytes_raw(sync_id)?;

        // Encrypt
        return match crypt.encrypt(&raw_content) {
            Ok(v) => Ok(v),
            Err(e) => Err(format!(
                "Unable to encrypt content for \"{}\": {}",
                sync_id.get_path().to_string_lossy(),
                e
            )),
        };
    }

    fn from_bytes(bytes: &[u8], sync_id: &S) -> std::result::Result<Self, String> {
        let crypt = sync_id.get_crypt();

        // Decrypt
        let raw_bytes = match crypt.decrypt(bytes) {
            Ok(v) => v,
            Err(e) => {
                return Err(format!(
                    "Unable to decrypt content for \"{}\": {}",
                    sync_id.get_path().to_string_lossy(),
                    e
                ));
            }
        };

        return Self::from_bytes_raw(&raw_bytes, sync_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod roundtrip {
        use super::*;
        use crate::SyncType;
        use std::fs;

        #[test]
        fn valid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_crypt_roundtrip_valid.bin");
            let crypt1 = Rc::new(PersistCrypt::from_str("Password", &[]));
            let sync_id1 = CryptFileID::new(path.clone(), crypt1);
            let input = Test { value: 25 };
            input.write(&sync_id1).unwrap();

            let crypt2 = Rc::new(PersistCrypt::from_str("Password", &[]));
            let sync_id2 = CryptFileID::new(path.clone(), crypt2);
            let result = Test::read(&sync_id2).unwrap().value;

            assert_eq!(result, 25);
        }

        #[test]
        fn invalid() {
            fs::create_dir_all("test").unwrap();
            let path = PathBuf::from("test/test_crypt_roundtrip_invalid.bin");
            let crypt1 = Rc::new(PersistCrypt::from_str("Password", &[]));
            let sync_id1 = CryptFileID::new(path.clone(), crypt1);
            let input = Test { value: 25 };
            input.write(&sync_id1).unwrap();

            let crypt2 = Rc::new(PersistCrypt::from_str("_Password", &[]));
            let sync_id2 = CryptFileID::new(path.clone(), crypt2);
            Test::read(&sync_id2).unwrap_err();
        }
    }

    #[derive(Debug)]
    struct Test {
        value: i32,
    }

    impl SyncCryptFileType for Test {
        fn to_bytes_raw(&self, _sync_id: &CryptFileID) -> std::result::Result<Vec<u8>, String> {
            return Ok(self.value.to_le_bytes().to_vec());
        }

        fn from_bytes_raw(
            bytes: &[u8],
            _sync_id: &CryptFileID,
        ) -> std::result::Result<Self, String> {
            let num_bytes = match bytes.try_into() {
                Ok(v) => v,
                Err(e) => return Err(format!("Input bytes has wrong format: {}", e)),
            };

            let value = i32::from_le_bytes(num_bytes);

            return Ok(Test { value });
        }
    }
}
