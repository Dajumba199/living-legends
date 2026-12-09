//! End-to-end save system tests: schema, migrations, save/load round-trip,
//! determinism, transactions, backup, reopen, and long-simulation stability.

use game_core::{GameState, InventoryItem, LifeEvent};
use game_storage::{backup_database, open_database, SaveRepository, StorageError, SAVE_VERSION};
use uuid::Uuid;

fn make_state(seed: u64) -> GameState {
    let mut s = GameState::new("Test Hero", "Human", seed);
    s.character.age_years = 18;
    s.character.health = 88;
    s.character.gold = 1234;
    s.character.profession = Some("Farmer".to_string());
    s.character.attributes.insert("strength".to_string(), 12);
    s.character
        .attributes
        .insert("intelligence".to_string(), 15);
    s.character.skills.insert("farming".to_string(), 20);
    s.character.skills.insert("blacksmithing".to_string(), 3);
    s.character.traits.insert("Brave".to_string());
    s.character.traits.insert("Patient".to_string());
    s.character.inventory.push(InventoryItem {
        item_id: "seed_wheat".into(),
        name: "Wheat Seed".into(),
        quantity: 10,
    });
    s.character.inventory.push(InventoryItem {
        item_id: "tool_hoe".into(),
        name: "Iron Hoe".into(),
        quantity: 1,
    });
    for _ in 0..10 {
        s.rng.next_u64();
    }
    s.event_log.push(LifeEvent {
        sequence: 1,
        event_type: "birth".into(),
        title: "A hero is born".into(),
        description: "Born under a good star.".into(),
        year: 0,
        month: 1,
        day: 1,
    });
    s.event_log.push(LifeEvent {
        sequence: 2,
        event_type: "coming_of_age".into(),
        title: "Coming of age".into(),
        description: "Turned 18.".into(),
        year: 18,
        month: 6,
        day: 15,
    });
    s
}

fn repo_on<'a>(conn: &'a rusqlite::Connection, _dir: &'a tempfile::TempDir) -> SaveRepository<'a> {
    SaveRepository::new(conn)
}

#[test]
fn create_and_load_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = repo_on(&conn, &dir);

    let mut state = make_state(12345);
    state.calendar.advance_days(40); // year 0, month 2, day 11
    for _ in 0..250 {
        state.rng.next_u64();
    }

    let meta = repo.create_save("Roundtrip", &state).unwrap();
    assert_eq!(meta.name, "Roundtrip");
    assert_eq!(meta.save_version, SAVE_VERSION);
    assert!(!meta.created_at.is_empty());
    assert!(!meta.last_played_at.is_empty());

    let loaded = repo.load_save(&meta.id).unwrap();
    assert_eq!(loaded, state, "save/load must preserve exact state");
}

#[test]
fn deterministic_rng_and_sim_continuation() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = repo_on(&conn, &dir);

    let mut state = make_state(12345);
    for _ in 0..250 {
        state.rng.next_u64();
        state.calendar.advance_day();
    }
    let meta = repo.create_save("Determinism", &state).unwrap();

    let loaded = repo.load_save(&meta.id).unwrap();
    assert_eq!(loaded, state);

    // Continue both from the same point; they must stay identical.
    let mut a = state;
    let mut b = loaded;
    for _ in 0..5000 {
        assert_eq!(a.rng.next_u64(), b.rng.next_u64());
        a.calendar.advance_day();
        b.calendar.advance_day();
    }
    assert_eq!(a.calendar, b.calendar);
}

#[test]
fn list_and_multiple_save_slots() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = repo_on(&conn, &dir);

    let mut ids = Vec::new();
    for i in 0..3 {
        let meta = repo
            .create_save(&format!("Slot {i}"), &make_state(100 + i))
            .unwrap();
        ids.push(meta.id);
    }

    let listed = repo.list_saves().unwrap();
    assert_eq!(listed.len(), 3);
    let listed_ids: std::collections::HashSet<_> = listed.iter().map(|m| m.id).collect();
    let created_ids: std::collections::HashSet<_> = ids.iter().copied().collect();
    assert_eq!(listed_ids, created_ids);
}

#[test]
fn update_save_replaces_state() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = repo_on(&conn, &dir);

    let mut state = make_state(42);
    let meta = repo.create_save("Update", &state).unwrap();

    // Mutate substantially, then overwrite.
    state.character.gold = 999_999;
    state.character.health = 10;
    state.character.traits.insert("Cursed".into());
    state.character.inventory.push(InventoryItem {
        item_id: "relic".into(),
        name: "Ancient Relic".into(),
        quantity: 1,
    });
    state.calendar.advance_years(3);
    for _ in 0..100 {
        state.rng.next_u64();
    }

    let meta2 = repo.save_state(&meta.id, &state).unwrap();
    assert_eq!(meta2.id, meta.id);
    let loaded = repo.load_save(&meta.id).unwrap();
    assert_eq!(loaded, state);
}

#[test]
fn delete_save_removes_all_rows() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = repo_on(&conn, &dir);

    let meta = repo.create_save("Delete me", &make_state(5)).unwrap();
    assert!(repo.delete_save(&meta.id).unwrap());
    assert!(!repo.delete_save(&meta.id).unwrap());

    let err = repo.load_save(&meta.id).unwrap_err();
    assert!(matches!(err, StorageError::SaveNotFound(_)));
    assert!(repo.list_saves().unwrap().is_empty());

    // Cascade must have removed child rows too.
    let orphans: i64 = conn
        .query_row("SELECT COUNT(*) FROM characters", [], |r| r.get(0))
        .unwrap();
    assert_eq!(orphans, 0);
}

#[test]
fn load_missing_save_is_error() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = repo_on(&conn, &dir);
    let err = repo.load_save(&Uuid::new_v4()).unwrap_err();
    assert!(matches!(err, StorageError::SaveNotFound(_)));
}

#[test]
fn save_state_on_missing_save_errors_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = repo_on(&conn, &dir);
    let err = repo
        .save_state(&Uuid::new_v4(), &make_state(1))
        .unwrap_err();
    assert!(matches!(err, StorageError::SaveNotFound(_)));
    assert!(repo.list_saves().unwrap().is_empty());
}

#[test]
fn foreign_key_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    // A character referencing a nonexistent save must be rejected.
    let err = conn.execute(
        "INSERT INTO characters (id, save_id, name, species) VALUES ('c1', 'missing', 'X', 'Human')",
        [],
    );
    assert!(err.is_err(), "orphan character must violate FK constraint");
}

#[test]
fn transaction_rolls_back_on_failure() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open_database(&dir.path().join("save.db")).unwrap();
    let tx = conn.transaction().unwrap();
    tx.execute(
        "INSERT INTO saves (id, name, save_version, created_at, updated_at, last_played_at)
         VALUES ('s1', 'x', 1, datetime('now'), datetime('now'), datetime('now'))",
        [],
    )
    .unwrap();
    // FK violation aborts the transaction; the saves insert above must roll back.
    let err = tx.execute(
        "INSERT INTO characters (id, save_id, name, species) VALUES ('c1', 'missing', 'X', 'Human')",
        [],
    );
    assert!(err.is_err());
    drop(tx); // rollback

    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM saves", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0, "partial writes must not survive a failed transaction");
}

#[test]
fn reopen_database_preserves_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("save.db");

    let mut state = make_state(777);
    state.calendar.advance_days(10);
    let meta;
    {
        let conn = open_database(&path).unwrap();
        let repo = SaveRepository::new(&conn);
        meta = repo.create_save("Reopen", &state).unwrap();
        // connection dropped here
    }

    let conn = open_database(&path).unwrap();
    let repo = SaveRepository::new(&conn);
    let loaded = repo.load_save(&meta.id).unwrap();
    assert_eq!(loaded, state);
}

#[test]
fn backup_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let state = make_state(2024);
    let meta = repo.create_save("Backup", &state).unwrap();

    let backup_path = dir.path().join("backup.db");
    backup_database(&conn, &backup_path).unwrap();
    assert!(backup_path.exists());

    let bconn = open_database(&backup_path).unwrap();
    let brepo = SaveRepository::new(&bconn);
    let loaded = brepo.load_save(&meta.id).unwrap();
    assert_eq!(loaded, state);
}

#[test]
fn wal_mode_is_enabled() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode.to_ascii_lowercase(), "wal");
}

#[test]
fn foreign_keys_are_enforced_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fk, 1);
}

#[test]
fn hundred_year_simulation_with_autosave() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut state = make_state(7);
    let meta = repo.create_save("Century", &state).unwrap();

    let start = std::time::Instant::now();
    for _year in 0..100 {
        for _day in 0..360 {
            state.calendar.advance_day();
            state.rng.next_u64();
        }
        // Autosave checkpoint at every year boundary.
        repo.save_state(&meta.id, &state).unwrap();
    }
    let elapsed = start.elapsed();

    let loaded = repo.load_save(&meta.id).unwrap();
    assert_eq!(loaded, state);
    assert_eq!(loaded.calendar.year, 100);
    assert_eq!(loaded.calendar.month, 1);
    assert_eq!(loaded.calendar.day, 1);
    eprintln!("100-year simulation (100 autosaves): {elapsed:?}");
}

#[test]
fn same_state_can_be_saved_to_two_slots() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let state = make_state(31);
    let a = repo.create_save("Slot A", &state).unwrap();
    let b = repo.create_save("Slot B", &state).unwrap();

    assert_eq!(repo.load_save(&a.id).unwrap(), state);
    assert_eq!(repo.load_save(&b.id).unwrap(), state);
    // Deleting one slot must leave the other intact.
    assert!(repo.delete_save(&a.id).unwrap());
    assert_eq!(repo.load_save(&b.id).unwrap(), state);
}

#[test]
fn gaining_a_trait_twice_does_not_break_saving() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut state = make_state(8);
    state.character.traits.insert("Brave".to_string()); // already has "Brave"
    let meta = repo.create_save("Dup trait", &state).unwrap();

    let loaded = repo.load_save(&meta.id).unwrap();
    assert_eq!(loaded, state);
    assert_eq!(
        loaded
            .character
            .traits
            .iter()
            .filter(|t| *t == "Brave")
            .count(),
        1
    );
}

#[test]
fn load_save_rejects_future_save_version() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let state = make_state(1);
    let meta = repo.create_save("Future", &state).unwrap();
    conn.execute(
        "UPDATE saves SET save_version = ?1 WHERE id = ?2",
        rusqlite::params![SAVE_VERSION + 1, meta.id.to_string()],
    )
    .unwrap();

    let err = repo.load_save(&meta.id).unwrap_err();
    assert!(matches!(err, StorageError::SaveVersionTooNew { .. }));
}

#[test]
fn corrupted_out_of_range_values_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let state = make_state(1);
    let meta = repo.create_save("Corrupt", &state).unwrap();
    conn.execute(
        "UPDATE simulation_state SET calendar_month = -1 WHERE save_id = ?1",
        [meta.id.to_string()],
    )
    .unwrap();

    let err = repo.load_save(&meta.id).unwrap_err();
    assert!(matches!(err, StorageError::Integrity(_)));
}

#[test]
fn bad_uuid_in_database_is_error_not_panic() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);
    conn.execute(
        "INSERT INTO saves (id, name, save_version, created_at, updated_at, last_played_at)
         VALUES ('not-a-uuid', 'bad', 1, datetime('now'), datetime('now'), datetime('now'))",
        [],
    )
    .unwrap();

    let err = repo.list_saves().unwrap_err();
    assert!(matches!(err, StorageError::Integrity(_)));
}

#[test]
fn pending_event_id_roundtrips() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut state = make_state(99);
    state.pending_event_id = Some("war_call".to_string());
    let meta = repo.create_save("Pending", &state).unwrap();
    assert_eq!(repo.load_save(&meta.id).unwrap(), state);

    state.pending_event_id = None;
    repo.save_state(&meta.id, &state).unwrap();
    assert_eq!(repo.load_save(&meta.id).unwrap(), state);
}

#[test]
fn save_state_rejects_future_save_version() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let state = make_state(1);
    let meta = repo.create_save("Future", &state).unwrap();
    conn.execute(
        "UPDATE saves SET save_version = ?1 WHERE id = ?2",
        rusqlite::params![SAVE_VERSION + 1, meta.id.to_string()],
    )
    .unwrap();

    let err = repo.save_state(&meta.id, &state).unwrap_err();
    assert!(matches!(err, StorageError::SaveVersionTooNew { .. }));
}

#[test]
fn invalid_calendar_and_boolean_values_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let state = make_state(1);
    let meta = repo.create_save("BadRange", &state).unwrap();
    let sid = meta.id.to_string();

    for (sql, val) in [
        (
            "UPDATE simulation_state SET calendar_month = ?1 WHERE save_id = ?2",
            0i64,
        ),
        (
            "UPDATE simulation_state SET calendar_month = ?1 WHERE save_id = ?2",
            13i64,
        ),
        (
            "UPDATE simulation_state SET calendar_day = ?1 WHERE save_id = ?2",
            0i64,
        ),
        (
            "UPDATE simulation_state SET calendar_day = ?1 WHERE save_id = ?2",
            31i64,
        ),
    ] {
        conn.execute(sql, rusqlite::params![val, &sid]).unwrap();
        let err = repo.load_save(&meta.id).unwrap_err();
        assert!(
            matches!(err, StorageError::Integrity(_)),
            "sql={sql} val={val}"
        );
        // Restore valid values before next check.
        conn.execute(
            "UPDATE simulation_state SET calendar_month = 1, calendar_day = 1 WHERE save_id = ?1",
            [&sid],
        )
        .unwrap();
    }

    conn.execute(
        "UPDATE characters SET is_alive = 2 WHERE save_id = ?1",
        [&sid],
    )
    .unwrap();
    let err = repo.load_save(&meta.id).unwrap_err();
    assert!(matches!(err, StorageError::Integrity(_)));
}

#[test]
fn missing_child_rows_return_integrity_error() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let state = make_state(1);
    let meta = repo.create_save("Broken", &state).unwrap();
    let sid = meta.id.to_string();
    conn.execute("DELETE FROM world_state WHERE save_id = ?1", [&sid])
        .unwrap();
    let err = repo.load_save(&meta.id).unwrap_err();
    assert!(matches!(err, StorageError::Integrity(_)));

    conn.execute("DELETE FROM characters WHERE save_id = ?1", [&sid])
        .unwrap();
    let err = repo.load_save(&meta.id).unwrap_err();
    assert!(matches!(err, StorageError::Integrity(_)));
}

#[test]
fn backup_handles_apostrophe_in_path_and_busy_timeout_is_set() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let timeout: i64 = conn
        .query_row("PRAGMA busy_timeout", [], |r| r.get(0))
        .unwrap();
    assert!(timeout > 0, "expected positive busy_timeout, got {timeout}");

    let repo = SaveRepository::new(&conn);
    let state = make_state(2025);
    let meta = repo.create_save("Apostrophe", &state).unwrap();

    let backup_path = dir.path().join("hero's_backup.db");
    backup_database(&conn, &backup_path).unwrap();
    let bconn = open_database(&backup_path).unwrap();
    let brepo = SaveRepository::new(&bconn);
    assert_eq!(brepo.load_save(&meta.id).unwrap(), state);
}

#[test]
fn list_save_summaries_returns_character_preview() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("save.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut s1 = make_state(11);
    s1.character.name = "Lyra".into();
    s1.character.species = "Elf".into();
    s1.character.age_years = 42;
    s1.character.profession = Some("Merchant".into());
    s1.character.is_alive = true;
    repo.create_save("Lyra (Elf)", &s1).unwrap();

    let mut s2 = make_state(22);
    s2.character.name = "Borin".into();
    s2.character.species = "Dwarf".into();
    s2.character.age_years = 95;
    s2.character.health = 0;
    s2.character.is_alive = false;
    repo.create_save("Borin (Dwarf)", &s2).unwrap();

    let summaries = repo.list_save_summaries().unwrap();
    assert_eq!(summaries.len(), 2);
    assert_eq!(summaries[0].character_name, "Borin");
    assert_eq!(summaries[0].species, "Dwarf");
    assert!(!summaries[0].is_alive);
    assert_eq!(summaries[1].character_name, "Lyra");
    assert_eq!(summaries[1].profession.as_deref(), Some("Merchant"));
    assert!(summaries[1].is_alive);
}

#[test]
fn spouse_and_heirs_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("dynasty.db")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut state = make_state(31);
    state.character.spouse = Some("Aster".to_string());
    state.character.children = vec![
        game_core::Heir {
            name: "Rowan".to_string(),
            age_years: 12,
            traits: vec!["Brave".to_string()],
        },
        game_core::Heir {
            name: "Wren".to_string(),
            age_years: 4,
            traits: vec![],
        },
    ];

    let meta = repo.create_save("Hero (Human)", &state).unwrap();
    let id = meta.id;
    let loaded = repo.load_save(&id).unwrap();

    assert_eq!(loaded.character.spouse.as_deref(), Some("Aster"));
    assert_eq!(loaded.character.children.len(), 2);
    assert_eq!(loaded.character.children[0].name, "Rowan");
    assert_eq!(loaded.character.children[0].age_years, 12);
    assert_eq!(
        loaded.character.children[0].traits,
        vec!["Brave".to_string()]
    );
    assert_eq!(loaded.character.children[1].name, "Wren");
}
