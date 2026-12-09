//! Database backup via SQLite's `VACUUM INTO`, which writes a consistent
//! snapshot to a new file while the database is open (including in WAL mode).
//! The destination file must not already exist.

use std::path::Path;

use rusqlite::Connection;

use crate::error::{Result, StorageError};

pub fn backup(conn: &Connection, dst: &Path) -> Result<()> {
    let dst = dst
        .to_str()
        .ok_or_else(|| StorageError::Integrity("backup path is not valid UTF-8".into()))?;
    // VACUUM INTO takes a literal filename (no bind parameters). The path comes
    // from our own code, not user input; escape single quotes defensively.
    let escaped = dst.replace('\'', "''");
    conn.execute_batch(&format!("VACUUM INTO '{escaped}'"))?;
    Ok(())
}
