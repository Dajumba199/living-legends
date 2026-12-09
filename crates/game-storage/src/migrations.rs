//! Versioned migration runner. Migrations are embedded at compile time and
//! applied in order inside a transaction each. Applied versions are recorded in
//! `schema_migrations`; re-running is a no-op.

use std::collections::HashSet;

use rusqlite::Connection;

use crate::error::{Result, StorageError};

/// Ordered, append-only list of migrations. Never edit an applied migration;
/// add a new one instead. Each entry is `(version, sql)`.
const MIGRATIONS: &[(&str, &str)] = &[(
    "0001_initial",
    include_str!("../migrations/0001_initial.sql"),
)];

pub fn run(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version    TEXT PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;

    let applied: HashSet<String> = {
        let mut stmt = conn.prepare("SELECT version FROM schema_migrations")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        rows.collect::<std::result::Result<_, _>>()?
    };

    // A database that has applied a migration this build does not know is from
    // a newer release. Refuse to touch it rather than silently half-migrating.
    for version in &applied {
        if !MIGRATIONS.iter().any(|(v, _)| v == version) {
            return Err(StorageError::Migration(format!(
                "database has applied migration '{version}' that this build does not know"
            )));
        }
    }

    for (version, sql) in MIGRATIONS {
        if applied.contains(*version) {
            continue;
        }
        // unchecked_transaction: single connection, single thread — no nested
        // transactions are possible, so the runtime guard is unnecessary.
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(sql)
            .map_err(|e| StorageError::Migration(format!("{version}: {e}")))?;
        tx.execute(
            "INSERT INTO schema_migrations (version) VALUES (?1)",
            [version],
        )?;
        tx.commit()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        run(&conn).unwrap(); // second run must be a no-op
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, MIGRATIONS.len() as i64);
    }

    #[test]
    fn migration_creates_expected_tables() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        let tables: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
                .unwrap();
            let rows = stmt.query_map([], |r| r.get(0)).unwrap();
            rows.collect::<std::result::Result<_, _>>().unwrap()
        };
        for expected in [
            "schema_migrations",
            "saves",
            "characters",
            "character_attributes",
            "character_skills",
            "character_traits",
            "character_inventory",
            "world_state",
            "simulation_state",
            "life_events",
        ] {
            assert!(
                tables.contains(&expected.to_string()),
                "missing table {expected}"
            );
        }
    }

    #[test]
    fn unknown_applied_migration_is_an_error() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        conn.execute(
            "INSERT INTO schema_migrations (version) VALUES ('9999_unknown')",
            [],
        )
        .unwrap();
        let err = run(&conn).unwrap_err();
        assert!(matches!(err, StorageError::Migration(_)));
    }
}
