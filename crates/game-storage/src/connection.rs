//! Database open/configure. All durability/integrity pragmas are set here so
//! every connection through `open_database` gets the same guarantees.

use std::path::Path;

use rusqlite::Connection;

use crate::error::Result;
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
    // WAL improves concurrency and crash-safety without sacrificing durability.
    // `journal_mode` returns a value, so it must be queried, not pragma_update'd.
    let _mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    // FULL is the SQLite default. We do NOT relax durability for speed.
    conn.pragma_update(None, "synchronous", "FULL")?;
    Ok(())
}
