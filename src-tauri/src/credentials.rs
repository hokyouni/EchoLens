use keyring::Entry;
use thiserror::Error;

const SERVICE: &str = "echolens";

const KEY_NAME: &str = "dashscope-api-key";

#[derive(Error, Debug)]
pub enum CredentialError {
    #[error("Keyring operation failed")]
    Keyring(#[from] keyring::Error),
}

fn entry() -> Result<Entry, CredentialError> {
    Ok(Entry::new(SERVICE, KEY_NAME)?)
}

fn set_api_key_in(entry: &Entry, key: &str) -> Result<(), CredentialError> {
    entry.set_password(key)?;
    Ok(())
}

fn get_api_key_from(entry: &Entry) -> Result<Option<String>, CredentialError> {
    match entry.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(CredentialError::Keyring(e)),
    }
}

fn delete_api_key_in(entry: &Entry) -> Result<(), CredentialError> {
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(CredentialError::Keyring(e)),
    }
}

fn has_api_key_in(entry: &Entry) -> Result<bool, CredentialError> {
    Ok(get_api_key_from(entry)?.is_some())
}

pub fn set_api_key(key: &str) -> Result<(), CredentialError> {
    set_api_key_in(&entry()?, key)
}

pub fn get_api_key() -> Result<Option<String>, CredentialError> {
    get_api_key_from(&entry()?)
}

pub fn delete_api_key() -> Result<(), CredentialError> {
    delete_api_key_in(&entry()?)
}

pub fn has_api_key() -> Result<bool, CredentialError> {
    has_api_key_in(&entry()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use keyring::credential::{
        Credential, CredentialApi, CredentialBuilderApi, CredentialPersistence,
    };
    use keyring::set_default_credential_builder;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, MutexGuard, Once, OnceLock};

    type StoreKey = (Option<String>, String, String);

    #[derive(Debug, Default)]
    struct TestStore {
        secrets: HashMap<StoreKey, Vec<u8>>,
        errors: HashMap<StoreKey, keyring::Error>,
    }

    #[derive(Debug)]
    struct InMemoryCredential {
        key: StoreKey,
        store: Arc<Mutex<TestStore>>,
    }

    impl CredentialApi for InMemoryCredential {
        fn set_secret(&self, secret: &[u8]) -> keyring::Result<()> {
            let mut store = self.store.lock().unwrap();

            if let Some(error) = store.errors.remove(&self.key) {
                return Err(error);
            }

            store.secrets.insert(self.key.clone(), secret.to_vec());
            Ok(())
        }

        fn get_secret(&self) -> keyring::Result<Vec<u8>> {
            let mut store = self.store.lock().unwrap();

            if let Some(error) = store.errors.remove(&self.key) {
                return Err(error);
            }

            store
                .secrets
                .get(&self.key)
                .cloned()
                .ok_or(keyring::Error::NoEntry)
        }

        fn delete_credential(&self) -> keyring::Result<()> {
            let mut store = self.store.lock().unwrap();

            if let Some(error) = store.errors.remove(&self.key) {
                return Err(error);
            }

            store
                .secrets
                .remove(&self.key)
                .map(|_| ())
                .ok_or(keyring::Error::NoEntry)
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    #[derive(Debug)]
    struct InMemoryCredentialBuilder {
        store: Arc<Mutex<TestStore>>,
    }

    impl CredentialBuilderApi for InMemoryCredentialBuilder {
        fn build(
            &self,
            target: Option<&str>,
            service: &str,
            user: &str,
        ) -> keyring::Result<Box<Credential>> {
            Ok(Box::new(InMemoryCredential {
                key: (
                    target.map(str::to_owned),
                    service.to_owned(),
                    user.to_owned(),
                ),
                store: Arc::clone(&self.store),
            }))
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn persistence(&self) -> CredentialPersistence {
            CredentialPersistence::ProcessOnly
        }
    }

    fn test_store() -> Arc<Mutex<TestStore>> {
        static STORE: OnceLock<Arc<Mutex<TestStore>>> = OnceLock::new();
        Arc::clone(STORE.get_or_init(|| Arc::new(Mutex::new(TestStore::default()))))
    }

    fn init_test_keyring() {
        static INIT: Once = Once::new();
        INIT.call_once(|| {
            set_default_credential_builder(Box::new(InMemoryCredentialBuilder {
                store: test_store(),
            }));
        });
    }

    fn reset_test_keyring() {
        init_test_keyring();
        let store = test_store();
        let mut store = store.lock().unwrap();
        store.secrets.clear();
        store.errors.clear();
    }

    fn credential_test_guard() -> MutexGuard<'static, ()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(())).lock().unwrap()
    }

    fn public_key() -> StoreKey {
        (None, SERVICE.to_owned(), KEY_NAME.to_owned())
    }

    fn set_next_public_error(error: keyring::Error) {
        let store = test_store();
        let mut store = store.lock().unwrap();
        store.errors.insert(public_key(), error);
    }

    #[test]
    fn constants_match_production_identifiers() {
        assert_eq!(SERVICE, "echolens");
        assert_eq!(KEY_NAME, "dashscope-api-key");
    }

    #[test]
    #[ignore]
    fn set_get_delete_round_trip() {
        let _guard = credential_test_guard();
        reset_test_keyring();

        delete_api_key().ok();
        assert!(!has_api_key().unwrap());

        set_api_key("test-key-abc123").unwrap();
        assert!(has_api_key().unwrap());

        let key = get_api_key().unwrap().unwrap();
        assert_eq!(key, "test-key-abc123");

        delete_api_key().unwrap();
        assert!(!has_api_key().unwrap());
    }

    #[test]
    fn public_api_round_trip_works_with_in_memory_builder() {
        let _guard = credential_test_guard();
        reset_test_keyring();

        delete_api_key().ok();
        assert!(!has_api_key().unwrap());

        set_api_key("test-key-abc123").unwrap();
        assert!(has_api_key().unwrap());
        assert_eq!(get_api_key().unwrap().as_deref(), Some("test-key-abc123"));

        delete_api_key().unwrap();
        assert!(!has_api_key().unwrap());
    }

    #[test]
    fn get_missing_key_returns_none() {
        let _guard = credential_test_guard();
        reset_test_keyring();

        delete_api_key().ok();

        let result = get_api_key().unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn has_api_key_propagates_keyring_errors() {
        let _guard = credential_test_guard();
        reset_test_keyring();
        set_next_public_error(keyring::Error::Invalid(
            "mock".into(),
            "backend unavailable".into(),
        ));

        let err = has_api_key().unwrap_err();

        assert!(matches!(
            err,
            CredentialError::Keyring(keyring::Error::Invalid(_, _))
        ));
    }
}
