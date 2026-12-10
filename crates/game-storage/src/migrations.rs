//! Versioned migration runner. Migrations are embedded at compile time and
//! applied in order inside a transaction each. Applied versions are recorded in
//! `schema_migrations`; re-running is a no-op.

use std::collections::HashSet;

use rusqlite::Connection;

use crate::error::{Result, StorageError};

/// Ordered, append-only list of migrations. Never edit an applied migration;
/// add a new one instead. Each entry is `(version, sql)`.
const MIGRATIONS: &[(&str, &str)] = &[
    (
        "0001_initial",
        include_str!("../migrations/0001_initial.sql"),
    ),
    (
        "0002_pending_event_and_index_cleanup",
        include_str!("../migrations/0002_pending_event_and_index_cleanup.sql"),
    ),
    (
        "0003_dynasty",
        include_str!("../migrations/0003_dynasty.sql"),
    ),
    (
        "0004_character_progression",
        include_str!("../migrations/0004_character_progression.sql"),
    ),
];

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

    #[test]
    fn migration_0002_adds_pending_event_and_drops_redundant_indexes() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();

        let cols: Vec<String> = {
            let mut stmt = conn.prepare("PRAGMA table_info(simulation_state)").unwrap();
            let rows = stmt.query_map([], |r| r.get::<_, String>(1)).unwrap();
            rows.collect::<std::result::Result<_, _>>().unwrap()
        };
        assert!(
            cols.contains(&"pending_event_id".to_string()),
            "missing pending_event_id column: {:?}",
            cols
        );

        let indexes: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT name FROM sqlite_master WHERE type='index'")
                .unwrap();
            let rows = stmt.query_map([], |r| r.get::<_, String>(0)).unwrap();
            rows.collect::<std::result::Result<_, _>>().unwrap()
        };
        for dropped in [
            "idx_attributes_character",
            "idx_skills_character",
            "idx_traits_character",
            "idx_life_events_save",
        ] {
            assert!(
                !indexes.contains(&dropped.to_string()),
                "redundant index {dropped} should have been dropped"
            );
        }
    }

    #[test]
    fn migration_0004_adds_progression_columns_with_defaults() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();

        let cols: Vec<(String, i64, Option<i64>)> = {
            let mut stmt = conn.prepare("PRAGMA table_info(characters)").unwrap();
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(3)?,          // notnull
                        r.get::<_, Option<i64>>(4)?,  // dflt_value
                    ))
                })
                .unwrap();
            rows.collect::<std::result::Result<_, _>>().unwrap()
        };
        let find = |name: &str| cols.iter().find(|(c, _, _)| c == name);
        let (_, xp_notnull, xp_default) = find("xp").expect("xp column");
        assert_eq!(*xp_notnull, 1);
        assert_eq!(*xp_default, Some(0));
        let (_, level_notnull, level_default) = find("level").expect("level column");
        assert_eq!(*level_notnull, 1);
        assert_eq!(*level_default, Some(1));
        let (_, class_notnull, _) = find("class").expect("class column");
        assert_eq!(*class_notnull, 0, "class must be nullable");

        // A row inserted the old way (no progression columns named) still
        // works and picks up the defaults.
        conn.execute(
            "INSERT INTO saves (id, name, save_version) VALUES ('x', 'legacy', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO characters (id, save_id, name, species, age_years, health, gold, is_alive)
             VALUES ('c', 'x', 'Old', 'Human', 40, 80, 12, 1)",
            [],
        )
        .unwrap();
        let (xp, level, class): (i64, i64, Option<String>) = conn
            .query_row(
                "SELECT xp, level, class FROM characters WHERE id = 'c'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(xp, 0);
        assert_eq!(level, 1);
        assert!(class.is_none());
    }
}
