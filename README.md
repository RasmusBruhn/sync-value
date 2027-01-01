# Sync-Value

This crate implements the SyncType trait which allows an object to be
syncronized with a storage object like a file, allowing the data to be saved
easily and retrieved again on later executions of the software.

It also implements the helper traits SyncFileType and SyncCryptFileType which
implements synchronization with a file either directly or by encrypting the
content. This is the most common use cases for this crate.

## Examples

Setup and use of normal file synchronization

```rust
use sync_value::{SyncFileType, SyncType};
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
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

let path = PathBuf::from("test/readme_examples_normal_file.bin");
let input = Test { value: 25 };
input.write(&path).unwrap();
let output = Test::read(&path).unwrap();

assert_eq!(input, output);
```

Setup and use of encrypted file synchronization

```rust
use sync_value::{CryptFileID, SyncCryptFileType, SyncType};
use persist_crypt::PersistCrypt;
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
struct Test {
    value: i32,
}

impl SyncCryptFileType for Test {
    fn to_bytes_raw(&self, _sync_id: &CryptFileID) -> std::result::Result<Vec<u8>, String> {
        return Ok(self.value.to_le_bytes().to_vec());
    }

    fn from_bytes_raw(bytes: &[u8], _sync_id: &CryptFileID) -> std::result::Result<Self, String> {
        let num_bytes = match bytes.try_into() {
            Ok(v) => v,
            Err(e) => return Err(format!("Input bytes has wrong format: {}", e)),
        };

        let value = i32::from_le_bytes(num_bytes);

        return Ok(Test { value });
    }
}

let path = PathBuf::from("test/readme_examples_encrypted_file.bin");
let crypt = PersistCrypt::from_str("Password", &[1, 2, 3, 4]);
let sync_id = CryptFileID::new(path, crypt.into());
let input = Test { value: 25 };
input.write(&sync_id).unwrap();
let output = Test::read(&sync_id).unwrap();

assert_eq!(input, output);
```

## Changelog

### Version 0.2.0

- Updated dependencies
- Added methods 'unpack' and 'unpack_or_default' for 'SyncValue' to extract the
  values from the sync value
- Added method 'from_value' for 'SyncValue' to construct it with an initial value
