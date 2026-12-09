# Changelog

All notable changes to the Living Legends workspace are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Portrait Customizer & Deep Gameplay (`feat/deep-gameplay-and-portraits`)**:
  - `Appearance` struct + layered SVG `CharacterPortrait` (skin tone, hair style/color, eye style/color, facial hair, accessories, species ears, and age graying) in New Life customizer, Save Hall, Dossier, and Memorial.
  - 4 active attributes (`STR`, `INT`, `CHA`, `END`), species starting bonuses & distinct lifespans, `Mood`, `Fame` / Legend Rank, annual profession wages, probabilistic deterministic `SkillCheck`s (with live `%` badges), 2 annual Activities per year, and usable/passive Inventory items.
  - Expanded event catalog to **42 events** across childhood, youth, adulthood, careers, adventure, intrigue, elder years, and species/fame milestones.
  - SQLite migration `0003_appearance_and_depth` + `perform_activity_cmd` / `use_item_cmd` Tauri commands.

### Added (Desktop UI)

- **`apps/desktop` (Tauri 2 + React + TypeScript UI)** — full desktop GUI with
  Save Hall, New Life modal, Character Dossier (vitality, treasury, traits,
  skills), Active Stage (event crossroads, keyboard shortcuts `1-3` /
  `Enter`), Chronicle timeline, Memorial epilogue, and `DesktopService`
  unit tests.
- **`SaveRepository::list_save_summaries`** — joined character/calendar preview
  for save slot cards.

### Added (Terminal MVP & Hardening)

- **`game-core::life`** — data-driven event table (16 events across childhood,
  adulthood, and old age), `age_one_year`, `apply_choice`, `event_by_id`,
  `can_choose`, profession updates, non-repeatable milestones, and fatal-choice
  death handling.
- **`game-cli`** — playable terminal MVP (`cargo run -p game-cli`) with slot
  picker on Continue, read-only summary for completed lives, `y/N` delete
  confirmation, pending-event persistence across quit/resume, and 8 integration
  tests.
- **Storage hardening & migration `0002_pending_event_and_index_cleanup`** —
  `simulation_state.pending_event_id`, dropped redundant indexes,
  `busy_timeout`, parameterized `VACUUM INTO ?1`, `SaveVersionTooNew` checks on
  both load and save, strict calendar/boolean/missing-row integrity checks.
- **CI** — `.github/workflows/ci.yml` on Windows + Ubuntu (`rustfmt`, `clippy
  -D warnings`, debug + release `cargo test --workspace`, `Swatinem/rust-cache`).

### Fixed

- Composite `(save_id, id)` primary key for `characters` so the same state can
  be saved to multiple slots; `Character.traits` changed to `BTreeSet<String>`;
  `RngState::range_i64`/`range_i32` extreme-bound overflow.
- `GameCalendar::advance_years` saturating `O(1)` arithmetic.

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
