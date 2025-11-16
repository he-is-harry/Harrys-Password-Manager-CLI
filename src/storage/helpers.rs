use std::path::PathBuf;
use directories::ProjectDirs;

use crate::constants::{STORAGE_APPLICATION, STORAGE_DB_FILE_NAME, STORAGE_ORGANIZATION, STORAGE_QUALIFIER};
use crate::errors::define_unwrap_function;

define_unwrap_function!(
    unwrap_file_system_error,
    std::io::Error,
    "An error occured when interacting with the file system"
);

define_unwrap_function!(
    unwrap_rusqlite_error,
    rusqlite::Error,
    "An error occured when interacting with the database storage"
);

define_unwrap_function!(
    unwrap_refinery_error,
    refinery::Error,
    "An error occured when running the migrations for the database"
);

pub(crate) fn get_data_dir() -> PathBuf {
    let proj_dirs_option = ProjectDirs::from(STORAGE_QUALIFIER, STORAGE_ORGANIZATION, STORAGE_APPLICATION);
    if let Some(proj_dirs) = proj_dirs_option {
        proj_dirs.data_dir().to_path_buf()
    } else {
        unwrap_file_system_error(std::env::current_dir()).join(".harrys-password-manager").join("data")
    }
}

pub(crate) fn get_db_path() -> PathBuf {
    get_data_dir().join(STORAGE_DB_FILE_NAME)
}
