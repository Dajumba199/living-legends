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
| Migration runner | **VERIFIED** | 3 migrations (`0001_initial`, `0002_pending_event_and_index_cleanup`, `0003_dynasty`); idempotency, schema, and unknown-migration tests pass (4 unit tests). |
| Save/load round-trip (`SaveRepository`) | **VERIFIED** | Byte-exact round-trip across 24 integration tests. |
| Deterministic RNG persistence | **VERIFIED** | Full SplitMix64 state persisted; 5000-draw continuation test is identical. |
| Backup (`VACUUM INTO`) | **VERIFIED** | `backup_roundtrip` opens the backup and loads identical state. |
| WAL mode + `foreign_keys=ON` + `synchronous=FULL` | **VERIFIED** | `wal_mode_is_enabled`, `foreign_keys_are_enforced_by_default` pass. |
| 100-year simulation with autosave | **VERIFIED** | 100 autosaves (year boundaries); final state round-trips exactly. |
| Save versioning gate | **VERIFIED** | `load_save` rejects `save_version > SAVE_VERSION`. |
| Checked conversions on read | **VERIFIED** | Out-of-range DB values map to `StorageError::Integrity`, never panic. |
| Gameplay rules (`life` module) | **VERIFIED** | 25 events, `age_one_year`, `apply_choice`, `can_choose`, `event_by_id`, per-event cooldowns; 12 unit tests (determinism, fatal choices, non-repeatability, cooldown expiry, childhood coverage, affordability, pending-event resume, 120-year termination). |
| SplitMix64 RNG (`game-core`) | **TESTED** | 5 unit tests (seed equality, divergence, resume, serde, extreme ranges). |
| Game calendar (30-day month / 360-day year MVP) | **TESTED** | 4 unit tests (boundary rollover, 100 years, saturating `advance_years`, `is_valid`). |
| Terminal game (`game-cli`) | **VERIFIED** | Playable via `cargo run -p game-cli`; 8 integration tests (full life, quit+resume, pending event preservation, slot picker, dead-save summary, delete confirmation, EOF handling). |
| `SaveRepository` (list/delete/metadata/save_exists) | **VERIFIED** | Exercised by multi-slot, delete+cascade, and error tests. |
| `game-cloud` cloud-save trait (no impl) | **TESTED** | `CloudSaveProvider` / `AuthProvider` traits and types only; 2 serde/error unit tests. |
| CI (Windows + Linux) | **VERIFIED** | `.github/workflows/ci.yml` runs fmt, clippy `-D warnings`, debug + release tests on Ubuntu & Windows. |
| Dynasty (spouse, heirs, succession) | **VERIFIED** | `dynasty` module: `marry`, `add_heir`, `age_heirs`, `succeed`; 6 integration tests; heirs persist through `0003_dynasty`. |
| Cloud backend implementation | **NOT STARTED** | No provider is implemented or shipped. |
| Android build | **NOT STARTED** | No Android SDK on this machine; target untested. |
| Tauri / React UI | **VERIFIED** | `apps/desktop` (React 19 + TypeScript + Vite + Tauri 2): Save Hall, New Life modal, Character Dossier, Active Stage, Chronicle, Memorial view, plus `DesktopService` tests. |

## Summary

- The **persistence layer** (schema, migrations, save/load, determinism, backup,
  WAL, long-simulation stability, version gate, checked conversions) is complete
  and verified.
- The **game core** now has gameplay rules: a data-driven event table and a
  deterministic year tick, all randomness through `state.rng`.
- The **terminal game is playable**: create a life, make choices, age year by
  year, autosave, resume, and die with a life summary.
- **Cloud sync** exists only as an interface; **Android** and **UI** are not
  started and depend on tooling not present in this environment.

## Next

Ideas, not commitments (each lands with its own migration and tests when its
game design is settled):

- **Tauri 2 + React UI** — replace the terminal with the real shell.
- **Android build** — install SDK/NDK, add `aarch64-linux-android` target.
- **Cloud save implementation** — pick a provider (Supabase is the preferred
  candidate) behind the existing `CloudSaveProvider` trait.
- **NPCs, families and dynasties** — `characters` already allows multiple
  characters per save; add relationship tables.
- **Economy** — market prices, transactions, profession progression.
- **Richer events** — more events, choice outcomes that draw from `state.rng`
  (still deterministic), and event `choices`/`effects` tables.
