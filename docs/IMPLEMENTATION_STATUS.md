# Implementation Status

Status values (single vocabulary):

- **NOT STARTED** — no code exists.
- **IN PROGRESS** — partially built, not yet complete.
- **IMPLEMENTED** — code exists and compiles, but no dedicated automated tests.
- **TESTED** — code exists and has automated tests that pass.
- **VERIFIED** — tested *and* actually executed in this environment today (green
  build/test run).

`VERIFIED` is reserved for the items actually run today: schema, migrations,
save/load round-trip, determinism, backup, WAL, and the 100-year simulation.

## Feature status

| Feature | Status | Notes |
| --- | --- | --- |
| SQLite schema (9 domain tables + `schema_migrations`) | **VERIFIED** | Created by `0001_initial` + runner; table-existence and FK/cascade tests pass. |
| Migration runner | **VERIFIED** | Idempotency and table-creation unit tests pass. |
| Save/load round-trip (`SaveRepository`) | **VERIFIED** | `create_save` / `load_save` / `save_state` byte-exact round-trip across 14 integration tests. |
| Deterministic RNG persistence | **VERIFIED** | Full SplitMix64 state persisted; 5000-draw continuation test is identical. |
| Backup (`VACUUM INTO`) | **VERIFIED** | `backup_roundtrip` opens the backup and loads identical state. |
| WAL mode + `foreign_keys=ON` + `synchronous=FULL` | **VERIFIED** | `wal_mode_is_enabled`, `foreign_keys_are_enforced_by_default` pass. |
| 100-year simulation with autosave | **VERIFIED** | 100 autosaves (year boundaries); final state round-trips exactly. |
| SplitMix64 RNG (`game-core`) | **TESTED** | 4 unit tests (seed equality, divergence, resume, serde). |
| Game calendar (30-day month / 360-day year MVP) | **TESTED** | 2 unit tests (boundary rollover, 100 years). |
| Character / World / GameState domain model (`game-core`) | **IMPLEMENTED** | Compiles and is exercised by storage tests; no dedicated unit tests of its own. |
| `SaveRepository` (list/delete/metadata/save_exists) | **VERIFIED** | Exercised by multi-slot, delete+cascade, and error tests. |
| `game-cloud` cloud-save trait (no impl) | **IMPLEMENTED** | `CloudSaveProvider` / `AuthProvider` traits and types only; no provider. |
| Cloud backend implementation | **NOT STARTED** | No provider is implemented or shipped in v0.1. |
| Android build | **NOT STARTED** | No Android SDK on this machine; target untested. |
| Tauri / React UI | **NOT STARTED** | No UI crate exists. |

## Summary

- The **persistence layer** (schema, migrations, save/load, determinism, backup,
  WAL, long-simulation stability) is complete and verified today.
- The **game core** simulation model is implemented and unit/integration tested.
- **Cloud sync** exists only as an interface (traits), with no implementation.
- **Android** and **UI** are not started and depend on tooling not present in
  this environment.
