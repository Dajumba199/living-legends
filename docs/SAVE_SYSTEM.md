# Save System

The save system maps the in-memory `game_core::GameState` to the relational
schema via `SaveRepository`, with strong guarantees around atomicity, durability,
determinism, and recovery.

## 1. `SaveRepository` API

`SaveRepository<'a>` wraps a borrowed `&Connection` and exposes the full
save-slot lifecycle. All methods are synchronous.

| Method | Signature | Behavior |
| --- | --- | --- |
| `new` | `new(conn: &Connection) -> Self` | Borrows a connection; no state. |
| `create_save` | `(name: &str, state: &GameState) -> Result<SaveMetadata>` | Generates a UUID v4 save id, inserts the `saves` header and all child rows, returns metadata. |
| `save_state` | `(save_id: &Uuid, state: &GameState) -> Result<SaveMetadata>` | Replaces the state of an existing save (manual save / autosave); errors with `SaveNotFound` if it does not exist. |
| `load_save` | `(save_id: &Uuid) -> Result<GameState>` | Reads the full state; touches `last_played_at`; errors with `SaveNotFound` if absent. |
| `list_saves` | `() -> Result<Vec<SaveMetadata>>` | All slots, most-recently-played first (`ORDER BY last_played_at DESC`). |
| `metadata` | `(save_id: &Uuid) -> Result<Option<SaveMetadata>>` | Header only; `None` if absent. |
| `save_exists` | `(save_id: &Uuid) -> Result<bool>` | Cheap existence check. |
| `delete_save` | `(save_id: &Uuid) -> Result<bool>` | Hard delete; returns whether a row existed. |

`SaveMetadata` carries the non-content fields: `id`, `name`, `save_version`,
`created_at`, `updated_at`, `last_played_at`.

## 2. Transaction / atomicity — replace-state semantics

Every write is **one transaction**, giving replace-state semantics:

- `create_save` inserts the `saves` row and all child rows in a single
  `unchecked_transaction`, then commits. A failure rolls everything back — there
  is never a header without its children.
- `save_state` first verifies the save exists, then in one transaction:
  1. updates `saves.updated_at` / `last_played_at`,
  2. deletes the existing child rows (characters cascade to attributes, skills,
     traits, inventory; world/simulation state and life events are deleted
     explicitly),
  3. re-inserts the fresh state,
  4. commits.

  The save keeps its id across overwrites; its contents are replaced atomically.
  A crash or error mid-write leaves the previous state intact, never a partial
  mix.

The repository uses `unchecked_transaction()` deliberately: the connection is
owned by a single thread and there is no possibility of nested transactions, so
rusqlite's runtime transaction guard is unnecessary (the source documents this).

## 3. WAL + durability

`open_database` configures, on every connection:

- `PRAGMA journal_mode = WAL` — write-ahead logging; crash-safe and
  reader-friendly (asserted on open).
- `PRAGMA busy_timeout = 5000` (5 seconds) — avoids immediate `SQLITE_BUSY`
  failures on concurrent access.
- `PRAGMA foreign_keys = ON` — referential integrity (cascade deletes, orphan
  rejection).
- `PRAGMA synchronous = FULL` — durability is **not** relaxed. A committed save
  survives a power loss; there is no `synchronous=NORMAL`/`OFF` trade-off.

This is asserted by integration tests (`wal_mode_is_enabled`,
`foreign_keys_are_enforced_by_default`, and the reopen test).

## 4. Autosave design

Autosave is a **policy on top of `save_state`**, not a separate code path. The
design rule: checkpoint at meaningful boundaries, not on every minor operation.

- **Year boundaries** — after each simulated year, write a checkpoint. The
  100-year integration test autosaves at every year boundary (100 autosaves
  across 100 years) and asserts the final state round-trips exactly.
- **Major life decisions** — events that materially change the character's
  trajectory (coming of age, marriage, profession change, major purchases) are
  the other natural checkpoint points.

Every minor simulation step (advancing a day, drawing an RNG value) is *not* a
save. This keeps write volume bounded while ensuring the player can always
recover to a meaningful, consistent point.

## 5. Deterministic RNG persistence

Determinism depends on persisting the **full RNG state**, not just the world
seed. `game-core/src/rng.rs` implements **SplitMix64**, whose entire generator
state is a single `u64` word (`state`), plus a `steps` counter for diagnostics.

- `simulation_state.rng_state` stores `RngState::state()` (the `u64` word) and
  `rng_steps` stores `RngState::steps()`, both cast bit-preserving to/from
  SQLite `INTEGER` (the repository comments this).
- On load, `RngState::from_parts(rng_state as u64, rng_steps as u64)` reconstructs
  the exact generator, so the *same* saved simulation resumes the *same* random
  sequence — not merely a re-seeded world.

`deterministic_rng_and_sim_continuation` verifies that loading a save and
continuing both the loaded and original states for 5000 draws stay byte-identical.

## 6. Save versioning & integrity gates

`SAVE_VERSION` (currently `1`) is the on-disk save-format version, defined in
`repository.rs` and stored in `saves.save_version`. It is bumped when the format
or schema changes in a way that requires a conversion pass to keep old saves
readable. Both `load_save` and `save_state` reject saves with
`save_version > SAVE_VERSION` (`StorageError::SaveVersionTooNew`), and
`load_save` validates numeric ranges (including calendar month `1..=12`, day
`1..=30`, boolean `0/1`, and required child rows) returning
`StorageError::Integrity` on corruption. Schema versioning (via
`schema_migrations`) and save-format versioning (via `SAVE_VERSION`) are
distinct concerns: the former tracks database shape, the latter tracks save
payload compatibility.

## 7. Backup and recovery

Backups use SQLite's `VACUUM INTO` (`game-storage/src/backup.rs`, re-exported as
`backup_database`), which writes a **consistent snapshot** to a new file while
the database is open, including in WAL mode.

- The destination file must not already exist.
- The path is passed as a bound parameter (`VACUUM INTO ?1`) via `Connection::execute`.
- The backup is a fully independent, migrated database: the test
  `backup_roundtrip` opens the backup with `open_database` and loads the save,
  asserting it equals the original state.

Recovery is therefore: copy/restore the backup file, open it (migrations run
idempotently), load. No special restore command is required.

## 8. Delete with app-layer confirmation

`delete_save` is a **hard, immediate** delete at the storage layer: a single
`DELETE FROM saves WHERE id = ?` that cascades to characters, their child rows,
world/simulation state, and life events. It returns `true` if the save existed,
`false` otherwise.

The storage layer performs **no confirmation** — that is an application-layer
concern. The CLI (`game-cli`) prompts for explicit `y/N` confirmation before
invoking `delete_save`. The cascade itself guarantees no orphan rows are left
behind (asserted by `delete_save_removes_all_rows`).
