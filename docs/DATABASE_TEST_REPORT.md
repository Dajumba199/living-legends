# Database Test Report

This report records the commands actually executed against the workspace and
their real results, together with what the tests cover and what they do not.

## 1. Commands executed and results

All commands were run from the workspace root (`E:\living-legends`) on the MSVC
toolchain, `rustc 1.100.1`.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Clean (no formatting diffs) |
| `cargo check --workspace` | Green (no errors) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Green — **0 warnings** |
| `cargo test --workspace` | **22 tests passed** (0 failed) |
| `cargo build --workspace --release` | Green (LTO + strip per the release profile) |

## 2. Test breakdown — 22 passing tests

### game-core unit tests (6)

| Test | Module | What it verifies |
| --- | --- | --- |
| `same_seed_same_sequence` | `rng` | SplitMix64 produces identical sequences for identical seeds (1000 draws). |
| `different_seed_differs` | `rng` | Different seeds diverge immediately. |
| `resume_from_persisted_state` | `rng` | Restoring a snapshot reproduces the subsequent 500 draws exactly. |
| `state_survives_serialization` | `rng` | The RNG state round-trips through serde JSON. |
| `advances_across_month_and_year_boundaries` | `calendar` | Day 30 / month 12 rolls to year+1, month 1, day 1. |
| `hundred_years` | `calendar` | `advance_years(100)` lands on year 100, month 1, day 1 (30-day/360-day MVP). |

### game-storage migration unit tests (2)

| Test | Module | What it verifies |
| --- | --- | --- |
| `migrations_are_idempotent` | `migrations` | Running the runner twice records exactly `MIGRATIONS.len()` rows (no double-apply). |
| `migration_creates_expected_tables` | `migrations` | All expected tables exist after `run` (10 tables including `schema_migrations`). |

### game-storage integration tests (14)

| Test | What it verifies |
| --- | --- |
| `create_and_load_roundtrip` | Full state (character, attributes, skills, traits, inventory, world, calendar, RNG, event log) survives create → load with byte-exact equality. |
| `deterministic_rng_and_sim_continuation` | Loaded and original states stay identical for 5000 further RNG draws and day advances. |
| `list_and_multiple_save_slots` | Three save slots are listed and their ids match those created. |
| `update_save_replaces_state` | `save_state` overwrites in place, keeps the id, and the new state round-trips. |
| `delete_save_removes_all_rows` | Delete returns `true` then `false`; load errors `SaveNotFound`; no orphan `characters` rows remain (cascade). |
| `load_missing_save_is_error` | Loading an unknown id errors `SaveNotFound`. |
| `save_state_on_missing_save_errors_without_writing` | Overwriting an unknown id errors and leaves the store empty. |
| `foreign_key_enforced` | Inserting a character with a nonexistent save id is rejected. |
| `transaction_rolls_back_on_failure` | A failed transaction leaves no partial `saves` row (rollback works). |
| `reopen_database_preserves_state` | Closing and reopening the file preserves a saved state exactly. |
| `backup_roundtrip` | `VACUUM INTO` produces a valid, migrated database from which the save loads identically. |
| `wal_mode_is_enabled` | `PRAGMA journal_mode` reports `wal`. |
| `foreign_keys_are_enforced_by_default` | `PRAGMA foreign_keys` reports `1` on a fresh connection. |
| `hundred_year_simulation_with_autosave` | 100 simulated years (36,000 days) with an autosave each year round-trips exactly; calendar lands on year 100. |

## 3. What is covered

- **Schema correctness** — all tables and their constraints exist and are enforced.
- **Migrations** — idempotency and table creation.
- **Save/load round-trip** — full fidelity, including deterministic RNG resume.
- **Multi-slot lifecycle** — create, list, update, delete.
- **Integrity** — FK enforcement, cascade delete, transaction rollback.
- **Durability config** — WAL mode and foreign keys ON.
- **Recovery** — backup (`VACUUM INTO`) and reopen.

## 4. What is not yet covered

- **Cloud save** — `game-cloud` ships traits only; there is no provider, so no
  upload/download/conflict tests exist.
- **Save-version upgrade path** — `SAVE_VERSION` is `1`; there is no test that
  migrates a hypothetical v0/v2 payload because none exists yet.
- **Concurrent access** — the design is single-connection, single-threaded; no
  multi-process locking or contention test exists (and none is needed for the
  MVP's single-player model).
- **Crash/power-loss simulation** — durability is configured (`synchronous=FULL`,
  WAL) but not fault-injection tested (e.g. killing the process mid-commit).
- **Android target** — no Android SDK on this machine; the Android build is
  untested (see `IMPLEMENTATION_STATUS.md`).
