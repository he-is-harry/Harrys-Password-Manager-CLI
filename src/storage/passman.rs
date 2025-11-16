use std::process;
use harrys_password_manager_core::{errors::{EncryptError}, types::EncryptedPassword};
use rusqlite::{Connection, params};
use zeroize::Zeroizing;

use crate::{errors::{PasswordRetrivalError, define_unwrap_function}, storage::helpers::{get_db_path, unwrap_rusqlite_error}};

define_unwrap_function!(
    unwrap_encrypt_error,
    EncryptError,
    "An error occured when encrypting the password"
);

fn get_db_conn() -> Connection {
    let db_path = get_db_path();
    unwrap_rusqlite_error(Connection::open(&db_path))
}

const UPSERT_PASSWORD_SQL: &str = r#"
INSERT INTO passwords (
    name, argon2_salt, hkdf_salt, kem_nonce, kem_ciphertext,
    password_nonce, password_ciphertext, updated_at
) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, CURRENT_TIMESTAMP)
ON CONFLICT(name) DO UPDATE SET
    argon2_salt=excluded.argon2_salt,
    hkdf_salt=excluded.hkdf_salt,
    kem_nonce=excluded.kem_nonce,
    kem_ciphertext=excluded.kem_ciphertext,
    password_nonce=excluded.password_nonce,
    password_ciphertext=excluded.password_ciphertext,
    updated_at=CURRENT_TIMESTAMP;
"#;

pub(crate) fn save_password(name: &str, master_password: &str, encaps_key: &[u8], actual_password: &str) {
    let encrypted_password = unwrap_encrypt_error(harrys_password_manager_core::encrypt_password(master_password.as_bytes(), encaps_key, actual_password.as_bytes()));

    let conn = get_db_conn();

    unwrap_rusqlite_error(conn.execute(
        UPSERT_PASSWORD_SQL,
        params![
            name,
            encrypted_password.argon2_salt,
            encrypted_password.hkdf_salt,
            encrypted_password.kem_nonce,
            encrypted_password.kem_ciphertext,
            encrypted_password.password_nonce,
            encrypted_password.password_ciphertext,
        ],
    ));
}

const SELECT_PASSWORD_SQL: &str = r#"
SELECT 
    argon2_salt,
    hkdf_salt,
    kem_nonce,
    kem_ciphertext,
    password_nonce,
    password_ciphertext
    FROM passwords
WHERE name = ?1
"#;

pub(crate) fn decrypt_password(name: &str, master_password: &str, decaps_key: &[u8]) -> Result<Zeroizing<String>, PasswordRetrivalError> {
    let conn = get_db_conn();
    let password_result = conn
        .query_one(
            SELECT_PASSWORD_SQL,
            params![name],
            |row| {
                Ok(EncryptedPassword {
                    argon2_salt: row.get(0)?,
                    hkdf_salt: row.get(1)?,
                    kem_nonce: row.get(2)?,
                    kem_ciphertext: {
                        let vec: Vec<u8> = row.get(3)?;
                        vec.try_into()
                            .map_err(|_| rusqlite::Error::InvalidColumnType(3, "kem_ciphertext expected [u8; 1104]".into(), rusqlite::types::Type::Blob))?
                    },
                    password_nonce: row.get(4)?,
                    password_ciphertext: row.get(5)?,
                })
            },
        );
    
    if let Err(password_error) = password_result {
        match password_error {
            rusqlite::Error::QueryReturnedNoRows => {
                return Err(PasswordRetrivalError::QueryReturnedNoRows);
            }
            other_error => {
                eprintln!("An error occured when fetching the password data: {}", other_error);
                process::exit(1);
            }
        }
    }

    let decrypted_password_result = harrys_password_manager_core::decrypt_password(master_password.as_bytes(), decaps_key, &password_result.unwrap())?;

    let decrypted_password = Zeroizing::new(String::from_utf8(decrypted_password_result.to_vec())?);
    Ok(decrypted_password)
}

const SELECT_ALL_PASSWORD_NAMES_SQL: &str = "SELECT name FROM passwords";

pub(crate) fn get_all_password_names() -> Result<Vec<String>, rusqlite::Error> {
    let conn = get_db_conn();
    let mut stmt = conn.prepare(SELECT_ALL_PASSWORD_NAMES_SQL)?;
    let names = stmt
        .query_map([], |row| row.get(0))? // get the first (and only) column as String
        .collect::<Result<Vec<String>, rusqlite::Error>>()?;
    Ok(names)
}
