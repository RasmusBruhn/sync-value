//!
//! This file implements the SyncType trait and SyncValue struct which
//! implements synchronization with a generic storage
//!

use crate::{Error, Result};
use std::{fmt::Debug, mem};

/// Defines a type which can be read from and writen to a storage like a file
pub trait SyncType<S>: Sized {
    /// Read the value from storage
    ///
    /// # Parameters
    ///
    /// sync_id: The data required for identifying the object in storage, like a
    /// path for file storage
    fn read(sync_id: &S) -> std::result::Result<Self, String>;

    /// Write the value to storage
    ///
    /// # Parameters
    ///
    /// sync_id: The data required for identifying the object in storage, like a
    /// path for file storage
    fn write(&self, sync_id: &S) -> std::result::Result<(), String>;

    /// Deletes the value from storage
    ///
    /// # Parameters
    ///
    /// sync_id: The data required for identifying the object in storage, like a
    /// path for file storage
    fn delete(sync_id: &S) -> std::result::Result<(), String>;
}

/// A single value and logic for synchronizing it with storage
#[derive(Debug)]
pub struct SyncValue<S: Debug, T: Debug + SyncType<S>> {
    /// The value being stored
    value: Value<T>,
    /// The id of the value in the storage
    sync_id: S,
}

impl<S: Debug, T: Debug + SyncType<S>> SyncValue<S, T> {
    /// Constructs a new uninitialized sync value
    ///
    /// # Parameters
    ///
    /// sync_id: The data required for identifying the object in storage, like a
    /// path for file storage
    pub fn new(sync_id: S) -> Self {
        let value = Value::Uninitialized;

        return Self { value, sync_id };
    }

    /// Constructs a new modified sync value
    ///
    /// # Parameters
    ///
    /// sync_id: The data required for identifying the object in storage, like a
    /// path for file storage
    ///
    /// value: The initial value to set
    pub fn from_value(sync_id: S, value: T) -> Self {
        return Self {
            value: Value::Modified(value),
            sync_id,
        };
    }

    /// Consumes the sync value to extract the sync id and stored value, returns
    /// None value if it is not set and cannot be retrieved from storage
    pub fn unpack(mut self) -> (S, Option<T>) {
        self.initialize();

        let value = match self.value {
            Value::Uninitialized | Value::Deleted => None,
            Value::Initialized(v) | Value::Modified(v) => Some(v),
        };

        return (self.sync_id, value);
    }

    /// Consumes the sync value to extract the sync id and the stored value,
    /// returns default value if it is not set and cannot be retrieved from
    /// storage
    pub fn unpack_or_default(mut self) -> (S, T)
    where
        T: Default,
    {
        self.initialize_or_default();

        let value = match self.value {
            Value::Uninitialized | Value::Deleted => panic!("This cannot happen"),
            Value::Initialized(v) | Value::Modified(v) => v,
        };

        return (self.sync_id, value);
    }

    /// Retrieves the stored value, loading from storage if needed, returns None
    /// if deleted or unable to load
    pub fn get(&mut self) -> Option<&T> {
        self.initialize();

        return match &self.value {
            Value::Uninitialized | Value::Deleted => None,
            Value::Initialized(v) | Value::Modified(v) => Some(v),
        };
    }

    /// Retrieves the stored value, loading from storage if needed or creating
    /// default if deleted or unable to load
    pub fn get_or_default(&mut self) -> &T
    where
        T: Default,
    {
        self.initialize_or_default();

        return match &self.value {
            Value::Uninitialized | Value::Deleted => panic!("This cannot happen"),
            Value::Initialized(v) | Value::Modified(v) => v,
        };
    }

    /// Retrieves the stored value mutably, loading from storage if needed, returns None
    /// if deleted or unable to load
    pub fn get_mut(&mut self) -> Option<&mut T> {
        self.initialize();
        self.modify();

        return match &mut self.value {
            Value::Uninitialized | Value::Deleted => None,
            Value::Initialized(v) | Value::Modified(v) => Some(v),
        };
    }

    /// Retrieves the stored value mutably, loading from storage if needed or creating
    /// default if deleted or unable to load
    pub fn get_mut_or_default(&mut self) -> &mut T
    where
        T: Default,
    {
        self.initialize_or_default();
        self.modify();

        return match &mut self.value {
            Value::Uninitialized | Value::Deleted => panic!("This cannot happen"),
            Value::Initialized(v) | Value::Modified(v) => v,
        };
    }

    /// Sets the value
    ///
    /// # Parameters
    ///
    /// value: The value to set
    pub fn set(&mut self, value: T) {
        self.value = Value::Modified(value);
    }

    /// Deletes the value
    pub fn delete(&mut self) {
        self.value = Value::Deleted;
    }

    /// Clears the value, setting it to be uninitialized
    pub fn clear(&mut self) {
        self.value = Value::Uninitialized;
    }

    /// Saves the value to the storage
    pub fn save(&mut self) -> Result<()> {
        let old = mem::take(&mut self.value);

        let (new, ret) = match old {
            Value::Uninitialized => (Value::Uninitialized, Ok(())),
            Value::Initialized(v) => (Value::Initialized(v), Ok(())),
            Value::Modified(v) => match v.write(&self.sync_id) {
                Ok(_) => (Value::Initialized(v), Ok(())),
                Err(e) => (Value::Modified(v), Err(Error::Save(e))),
            },
            Value::Deleted => match T::delete(&self.sync_id) {
                Ok(_) => (Value::Uninitialized, Ok(())),
                Err(e) => (Value::Deleted, Err(Error::Delete(e))),
            },
        };

        self.value = new;
        return ret;
    }

    /// If uninitialized then attempt to load value
    fn initialize(&mut self) {
        if let Value::Uninitialized = &self.value {
            if let Ok(v) = T::read(&self.sync_id) {
                self.value = Value::Initialized(v);
            }
        }
    }

    /// If uninitialized then attempt to load value, if it fails or it is
    /// deleted then set to default
    fn initialize_or_default(&mut self)
    where
        T: Default,
    {
        match &self.value {
            Value::Uninitialized => {
                if let Ok(v) = T::read(&self.sync_id) {
                    self.value = Value::Initialized(v);
                } else {
                    self.value = Value::Modified(T::default());
                }
            }
            Value::Deleted => self.value = Value::Modified(T::default()),
            _ => (),
        }
    }

    /// If initialized then change it to be modified
    fn modify(&mut self) {
        let old = mem::take(&mut self.value);
        self.value = match old {
            Value::Uninitialized => Value::Uninitialized,
            Value::Initialized(v) | Value::Modified(v) => Value::Modified(v),
            Value::Deleted => Value::Deleted,
        }
    }
}

/// A single value and its synchronization state
#[derive(Debug)]
enum Value<T: Debug> {
    /// The value is uninitialized and must be read from storage
    Uninitialized,
    /// The value is initialized and up to date with storage
    Initialized(T),
    /// The value has been modified and is not reflected in storage
    Modified(T),
    /// The value has been deleted and is not reflected in storage
    Deleted,
}

impl<T: Debug> Default for Value<T> {
    fn default() -> Self {
        return Self::Uninitialized;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    mod new {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
        }
    }

    mod from_value {
        use super::*;

        #[test]
        fn value() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let v = TestSyncValue::from_value(
                TestStorage {
                    value: storage.clone(),
                    writeable: true,
                },
                TestValue { value: 10 },
            );

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
        }
    }

    mod unpack {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let (result_s, result_v) = v.unpack();
            let result_v = result_v.map(|v| v.value);

            assert_eq!(*storage.borrow(), None);
            assert_eq!(storage.as_ptr(), result_s.value.as_ptr());
            assert_eq!(result_v, None);
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let (result_s, result_v) = v.unpack();
            let result_v = result_v.map(|v| v.value);

            assert_eq!(*storage.borrow(), Some(5));
            assert_eq!(storage.as_ptr(), result_s.value.as_ptr());
            assert_eq!(result_v, Some(5));
        }

        #[test]
        fn set() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            let (result_s, result_v) = v.unpack();
            let result_v = result_v.map(|v| v.value);

            assert_eq!(*storage.borrow(), Some(5));
            assert_eq!(storage.as_ptr(), result_s.value.as_ptr());
            assert_eq!(result_v, Some(10));
        }
    }

    mod unpack_or_default {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let (result_s, result_v) = v.unpack_or_default();
            let result_v = result_v.value;

            assert_eq!(*storage.borrow(), None);
            assert_eq!(storage.as_ptr(), result_s.value.as_ptr());
            assert_eq!(result_v, 0);
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let (result_s, result_v) = v.unpack_or_default();
            let result_v = result_v.value;

            assert_eq!(*storage.borrow(), Some(5));
            assert_eq!(storage.as_ptr(), result_s.value.as_ptr());
            assert_eq!(result_v, 5);
        }

        #[test]
        fn set() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            let (result_s, result_v) = v.unpack_or_default();
            let result_v = result_v.value;

            assert_eq!(*storage.borrow(), Some(5));
            assert_eq!(storage.as_ptr(), result_s.value.as_ptr());
            assert_eq!(result_v, 10);
        }
    }

    mod set {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
        }
    }

    mod get {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let result = v.get().map(|v| v.value);

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
            assert_eq!(result, None);
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let result = v.get().map(|v| v.value);

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Initialized(v) => assert_eq!(v.value, 5),
                _ => assert!(false),
            }
            assert_eq!(result, Some(5));
        }

        #[test]
        fn set() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            let result = v.get().map(|v| v.value);

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
            assert_eq!(result, Some(10));
        }
    }

    mod get_or_default {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let result = v.get_or_default().value;

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 0),
                _ => assert!(false),
            }
            assert_eq!(result, 0);
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let result = v.get_or_default().value;

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Initialized(v) => assert_eq!(v.value, 5),
                _ => assert!(false),
            }
            assert_eq!(result, 5);
        }

        #[test]
        fn set() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            let result = v.get_or_default().value;

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
            assert_eq!(result, 10);
        }
    }

    mod get_mut {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let result = v.get_mut().map(|v| v.value);

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
            assert_eq!(result, None);
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let result = v.get_mut().map(|v| v.value);

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 5),
                _ => assert!(false),
            }
            assert_eq!(result, Some(5));
        }

        #[test]
        fn set() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            let result = v.get_mut().map(|v| v.value);

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
            assert_eq!(result, Some(10));
        }
    }

    mod get_mut_or_default {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let result = v.get_mut_or_default().value;

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 0),
                _ => assert!(false),
            }
            assert_eq!(result, 0);
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            let result = v.get_mut_or_default().value;

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 5),
                _ => assert!(false),
            }
            assert_eq!(result, 5);
        }

        #[test]
        fn set() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            let result = v.get_mut_or_default().value;

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Modified(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
            assert_eq!(result, 10);
        }
    }

    mod delete {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.get().map(|v| v.value);
            v.delete();

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Deleted => (),
                _ => assert!(false),
            }
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.get().map(|v| v.value);
            v.delete();

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Deleted => (),
                _ => assert!(false),
            }
        }

        #[test]
        fn set() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            v.delete();

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Deleted => (),
                _ => assert!(false),
            }
        }
    }

    mod clear {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.get().map(|v| v.value);
            v.clear();

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.get().map(|v| v.value);
            v.clear();

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
        }

        #[test]
        fn set() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            v.clear();

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
        }
    }

    mod save {
        use super::*;

        #[test]
        fn none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            v.save().unwrap();

            assert_eq!(*storage.borrow(), Some(10));
            match v.value {
                Value::Initialized(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
        }

        #[test]
        fn some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.set(TestValue { value: 10 });
            v.save().unwrap();

            assert_eq!(*storage.borrow(), Some(10));
            match v.value {
                Value::Initialized(v) => assert_eq!(v.value, 10),
                _ => assert!(false),
            }
        }

        #[test]
        fn delete_none() {
            let storage = Rc::new(RefCell::new(None));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.delete();
            v.save().unwrap();

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
        }

        #[test]
        fn delete_some() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.delete();
            v.save().unwrap();

            assert_eq!(*storage.borrow(), None);
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
        }

        #[test]
        fn uninitialized() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: true,
            });
            v.save().unwrap();

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Uninitialized => (),
                _ => assert!(false),
            }
        }

        #[test]
        fn write_error() {
            let storage = Rc::new(RefCell::new(Some(5)));
            let mut v = TestSyncValue::new(TestStorage {
                value: storage.clone(),
                writeable: false,
            });
            v.delete();
            v.save().unwrap_err();

            assert_eq!(*storage.borrow(), Some(5));
            match v.value {
                Value::Deleted => (),
                _ => assert!(false),
            }
        }
    }

    #[derive(Debug)]
    struct TestStorage {
        value: Rc<RefCell<Option<i32>>>,
        writeable: bool,
    }

    #[derive(Debug)]
    struct TestValue {
        value: i32,
    }

    impl Default for TestValue {
        fn default() -> Self {
            return Self { value: 0 };
        }
    }

    impl SyncType<TestStorage> for TestValue {
        fn read(sync_id: &TestStorage) -> std::result::Result<Self, String> {
            return match sync_id.value.try_borrow() {
                Ok(v) => match *v {
                    Some(v) => Ok(Self { value: v }),
                    None => Err("No value".to_string()),
                },
                Err(e) => Err(e.to_string()),
            };
        }

        fn write(&self, sync_id: &TestStorage) -> std::result::Result<(), String> {
            return match sync_id.writeable {
                true => match sync_id.value.try_borrow_mut() {
                    Ok(mut data) => {
                        *data = Some(self.value);
                        Ok(())
                    }
                    Err(e) => Err(e.to_string()),
                },
                false => Err("Not writeable".to_string()),
            };
        }

        fn delete(sync_id: &TestStorage) -> std::result::Result<(), String> {
            return match sync_id.writeable {
                true => match sync_id.value.try_borrow_mut() {
                    Ok(mut data) => {
                        *data = None;
                        Ok(())
                    }
                    Err(e) => Err(e.to_string()),
                },
                false => Err("Not writeable".to_string()),
            };
        }
    }

    type TestSyncValue = SyncValue<TestStorage, TestValue>;
}
