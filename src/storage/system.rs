use std::fs;
use rusqlite::Connection;

use crate::storage::helpers::{get_data_dir, get_db_path, unwrap_file_system_error, unwrap_refinery_error, unwrap_rusqlite_error};

mod embedded_migrations {
    use refinery::embed_migrations;
    embed_migrations!("./migrations");
}

pub(crate) fn run_migrations(conn: &mut Connection) {
    unwrap_refinery_error(embedded_migrations::migrations::runner().run(conn));
}

pub(crate) fn initialize_if_needed() {
    let data_dir = get_data_dir();
    if !data_dir.exists() {
        unwrap_file_system_error(fs::create_dir_all(&data_dir));
    }

    let db_path = get_db_path();
    if !db_path.exists() {
        println!("🛠  First time setup: creating storage...");
        let mut conn = unwrap_rusqlite_error(Connection::open(&db_path));
        run_migrations(&mut conn);
        println!("✅ Storage setup complete!");
    }
}

pub(crate) fn delete_data() {
    let data_dir = get_data_dir();
    if data_dir.exists() {
        unwrap_file_system_error(fs::remove_dir_all(&data_dir));
    } else {
        println!("⏩ Data directory does not exist. Skipping deletion.");
    }
}
