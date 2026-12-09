//! Database open/configure. All durability/integrity pragmas are set here so
//! every connection through `open_database` gets the same guarantees.

use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::error::{Result, StorageError};
use crate::migrations;

/// Opens (creating if needed) the database at `path`, applies pending
/// migrations, and enables WAL + foreign keys + full durability.
pub fn open_database(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    configure(&conn)?;
    migrations::run(&conn)?;
    Ok(conn)
}

pub fn configure(conn: &Connection) -> Result<()> {
    conn.busy_timeout(Duration::from_secs(5))?;
    // WAL improves concurrency and crash-safety without sacrificing durability.
    // `journal_mode` returns a value, so it must be queried, not pragma_update'd.
    let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    let mode_lower = mode.to_ascii_lowercase();
    if mode_lower != "wal" && mode_lower != "memory" {
        return Err(StorageError::Integrity(format!(
            "expected WAL journal mode, got {mode}"
        )));
    }
    conn.pragma_update(None, "foreign_keys", "ON")?;
    // FULL is the SQLite default. We do NOT relax durability for speed.
    conn.pragma_update(None, "synchronous", "FULL")?;
    Ok(())
}
