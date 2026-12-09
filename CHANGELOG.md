# Changelog

All notable changes to the Living Legends workspace are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-09

Initial release of the Living Legends persistence layer and simulation core.

### Added

- **`game-core`** — pure simulation state and logic, free of SQLite, async
  runtimes, and UI:
  - `GameState` / `Character` / `World` / `GameCalendar` / `LifeEvent` domain model.
  - Deterministic SplitMix64 RNG (`RngState`) with full-state persistence
    (`state` + `steps`) for resumable, reproducible simulations.
  - Fixed 30-day-month / 360-day-year calendar (MVP).
- **`game-storage`** — SQLite persistence via `rusqlite` (bundled):
  - Nine-domain-table schema (`saves`, `characters`, `character_attributes`,
    `character_skills`, `character_traits`, `character_inventory`,
    `world_state`, `simulation_state`, `life_events`) with `ON DELETE CASCADE`
    foreign keys.
  - Append-only migration runner with `schema_migrations` tracking and embedded
    SQL (`include_str!`).
  - `SaveRepository` with create / save / load / list / delete / metadata /
    exists, all transactional (replace-state semantics).
  - WAL journal mode, `foreign_keys = ON`, `synchronous = FULL` on every
    connection.
  - Backup via `VACUUM INTO` (`backup_database`).
  - Save-format versioning (`SAVE_VERSION = 1`).
- **`game-cloud`** — provider-agnostic cloud-save abstraction (traits and types
  only, no provider implementation): `CloudSaveProvider`, `AuthProvider`,
  `CloudSave`, `SyncStatus`, `CloudError`.
- **Tests** — 22 passing: 6 `game-core` unit tests, 2 migration unit tests, 14
  storage integration tests (round-trip, determinism, multi-slot, update,
  delete+cascade, FK enforcement, rollback, reopen, backup, WAL, 100-year
  simulation with autosave).

### Not included (deferred)

- Cloud backend implementation (traits only).
- Android build (no Android SDK in the current environment).
- Tauri / React UI.
