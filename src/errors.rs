
pub(crate) enum KeyringExistsError {
    EncapsKeyExists,
    DecapsKeyExists,
    BothKeysExist,
}

impl std::fmt::Display for KeyringExistsError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            KeyringExistsError::EncapsKeyExists => {
                write!(f, "Encapsulation key already exists in os secure store")
            }
            KeyringExistsError::DecapsKeyExists => {
                write!(f, "Decapsulation key already exists in os secure store")
            }
            KeyringExistsError::BothKeysExist => {
                write!(f, "Both encapsulation and decapsulation key already exists in os secure store")
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct NoKeyringEntryError;

impl std::fmt::Display for NoKeyringEntryError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "No keyring entry")
    }
}

impl std::error::Error for NoKeyringEntryError {}

pub(crate) enum KeygenError {
    KeyringExistsError(KeyringExistsError),
    OsRngError(rand_core::OsError),
}

impl From<KeyringExistsError> for KeygenError {
    fn from(err: KeyringExistsError) -> KeygenError {
        KeygenError::KeyringExistsError(err)
    }
}

impl From<rand_core::OsError> for KeygenError {
    fn from(err: rand_core::OsError) -> KeygenError {
        KeygenError::OsRngError(err)
    }
}

impl std::fmt::Display for KeygenError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            KeygenError::KeyringExistsError(e) => e.fmt(f),
            KeygenError::OsRngError(e) => e.fmt(f),
        }
    }
}

#[derive(Debug)]
pub(crate) enum PasswordRetrivalError {
    DecryptError,
    QueryReturnedNoRows,
    FromUtf8Error,
}

impl From<DecryptError> for PasswordRetrivalError {
    fn from(_: DecryptError) -> PasswordRetrivalError {
        PasswordRetrivalError::DecryptError
    }
}

impl From<rusqlite::Error> for PasswordRetrivalError {
    fn from(_: rusqlite::Error) -> PasswordRetrivalError {
        PasswordRetrivalError::QueryReturnedNoRows
    }
}

impl From<FromUtf8Error> for PasswordRetrivalError {
    fn from(_: FromUtf8Error) -> PasswordRetrivalError {
        PasswordRetrivalError::FromUtf8Error
    }
}

// Macro to define unwrap functions for specific types of errors
macro_rules! define_unwrap_function {
    (
        $fn_name:ident,
        $err_type:path,
        $error_message:expr
    ) => {
        pub(crate) fn $fn_name<T>(result: Result<T, $err_type>) -> T {
            match result {
                Ok(val) => val,
                Err(e) => {
                    eprintln!("{}: {}", $error_message, e);
                    std::process::exit(1);
                }
            }
        }
    };
}

use std::string::FromUtf8Error;

pub(crate) use define_unwrap_function;
use harrys_password_manager_core::errors::DecryptError;

