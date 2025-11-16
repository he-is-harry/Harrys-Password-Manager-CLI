use keyring::Entry;
use std::process;
use zeroize::Zeroizing;

use crate::constants::{DECAPS_KEY_NAME, ENCAPS_KEY_NAME, SERVICE_NAME};
use crate::errors::{NoKeyringEntryError, define_unwrap_function};
use crate::errors::{KeygenError, KeyringExistsError};

static KEYRING_ERROR: &str = "An error occured when interacting with the OS secure store";

define_unwrap_function!(
    unwrap_keyring_error,
    keyring::Error,
    KEYRING_ERROR
);

pub fn entry_exists(entry: &Entry) -> bool {
    match entry.get_secret() {
        Ok(_existing) => {
            true
        }
        Err(e) => {
            match e {
                keyring::Error::NoEntry => {
                    false
                }
                other_error => {
                    eprintln!("{KEYRING_ERROR}: {}", other_error);
                    process::exit(1);
                }
            }
        }
    }
}


pub fn get_existing_key_error(encaps_key_exists: bool, decaps_key_exists: bool) -> KeyringExistsError {
    if encaps_key_exists {
        if decaps_key_exists {
            KeyringExistsError::BothKeysExist
        } else {
            KeyringExistsError::EncapsKeyExists
        }
    } else {
        KeyringExistsError::DecapsKeyExists
    }
}

pub(crate) fn keygen(overwrite: Option<bool>) -> Result<(), KeygenError> {
    let encaps_entry = unwrap_keyring_error(Entry::new(SERVICE_NAME, ENCAPS_KEY_NAME));
    let decaps_entry = unwrap_keyring_error(Entry::new(SERVICE_NAME, DECAPS_KEY_NAME));
    if !overwrite.unwrap_or(false) {
        // Check if encaps key / decaps key already exists
        let encaps_key_exists = entry_exists(&encaps_entry);
        let decaps_key_exists = entry_exists(&decaps_entry);

        if encaps_key_exists || decaps_key_exists {
            return Err(KeygenError::KeyringExistsError(get_existing_key_error(encaps_key_exists, decaps_key_exists)));
        }
    }

    // Encaps key and decaps key do not exist
    let key_pair = harrys_password_manager_core::keygen()?;
    unwrap_keyring_error(encaps_entry.set_secret(&key_pair.encryption_key));
    unwrap_keyring_error(decaps_entry.set_secret(&key_pair.decryption_key));

    Ok(())
}

macro_rules! define_get_key {
    ($name:expr) => {{
        let entry = unwrap_keyring_error(keyring::Entry::new(SERVICE_NAME, $name));
        match entry.get_secret() {
            Ok(secret) => Ok(Zeroizing::new(secret)),
            Err(keyring::Error::NoEntry) => Err(NoKeyringEntryError),
            Err(other) => {
                eprintln!("{KEYRING_ERROR}: {}", other);
                std::process::exit(1);
            }
        }
    }};
}

pub(crate) fn get_encaps_key() -> Result<Zeroizing<Vec<u8>>, NoKeyringEntryError> {
    define_get_key!(ENCAPS_KEY_NAME)
}

pub(crate) fn get_decaps_key() -> Result<Zeroizing<Vec<u8>>, NoKeyringEntryError> {
    define_get_key!(DECAPS_KEY_NAME)
}

macro_rules! define_key_exists {
    ($name:expr) => {{
        let entry = unwrap_keyring_error(keyring::Entry::new(SERVICE_NAME, $name));
        entry_exists(&entry)
    }};
}

pub(crate) fn encaps_key_exists() -> bool {
    define_key_exists!(ENCAPS_KEY_NAME)
}

pub(crate) fn decaps_key_exists() -> bool {
    define_key_exists!(DECAPS_KEY_NAME)
}

pub(crate) fn delete_encaps_key() {
    let encaps_entry = unwrap_keyring_error(Entry::new(SERVICE_NAME, ENCAPS_KEY_NAME));
    unwrap_keyring_error(encaps_entry.delete_credential());
}

pub(crate) fn delete_decaps_key() {
    let decaps_entry = unwrap_keyring_error(Entry::new(SERVICE_NAME, DECAPS_KEY_NAME));
    unwrap_keyring_error(decaps_entry.delete_credential());
}

