# Database Architecture

This document describes how Living Legends persists player saves: the choice of
database library, how the workspace is layered, and why the storage layer is
synchronous by design.

## 1. Library decision: `rusqlite` (bundled)

The persistence layer uses **SQLite** through **`rusqlite`** with the `bundled`
feature. This is the single database library for the whole workspace.

### Why rusqlite over SQLx

| Consideration | rusqlite (bundled) | SQLx |
| --- | --- | --- |
| Concurrency model | Synchronous — matches a single-player, offline-first game | Requires an async runtime (tokio) for its core paths |
| SQLite source | Compiles the same SQLite C source on every target, including Windows and Android | Depends on linking a SQLite library (often `libsqlite3-sys`); cross-compiling to Android needs extra care |
| Query checking | Plain SQL strings with runtime validation | Compile-time checked queries add build friction and a heavier dependency tree |
| Maturity | Mature, actively maintained, widely used in the Tauri ecosystem | Mature, but oriented toward async server workloads |

Rationale, in short:

- **Single-player, offline-first** means saves are written to a local file, one
  process at a time. A synchronous API is the correct, simplest model — there is
  no server, no connection pool, and no need for an async runtime.
- **`bundled`** compiles SQLite from source inside the crate, so the identical
  SQLite version links on Windows (desktop) and Android (future mobile target).
  No system SQLite dependency, no per-platform linking variance.
- **Tauri-ecosystem-friendly**: Tauri applications commonly embed a bundled
  SQLite for local data, so this choice fits the planned desktop shell.
- **One library only**: SQLx was rejected because its async (tokio) overhead buys
  nothing in a single-player game, its compile-time checked queries add build
  friction, and it pulls a heavier dependency tree.

`rusqlite` is declared once, in `crates/game-storage/Cargo.toml`:

```toml
rusqlite = { version = "0.32", features = ["bundled"] }
```

## 2. Crate layering

The workspace has three crates, each with a single responsibility. SQLite
touches exactly one of them.

```
┌─────────────────────────┐
│  game-core              │  Pure simulation state + logic
│  (no SQLite, no async,  │  serde, uuid
│   no UI)                │
└───────────┬─────────────┘
            │  GameState, Character, World, GameCalendar, RngState
            ▼
┌─────────────────────────┐
│  game-storage           │  Owns persistence: SQLite + migrations + save/load
│  (rusqlite bundled,     │  depends on game-core only
│   synchronous)          │
└─────────────────────────┘
            ▲
            │  (future sync layer, not wired into storage)
┌─────────────────────────┐
│  game-cloud             │  Provider-agnostic cloud-save traits only.
│  (async-trait, no impl) │  No live provider shipped in v0.1.
└─────────────────────────┘
```

### game-core — independent of SQLite

`game-core` models the simulation (`GameState`, `Character`, `World`,
`GameCalendar`, `RngState`, `LifeEvent`). It depends only on `serde` and `uuid`.
It knows nothing about SQLite, async runtimes, or UI. This keeps the same core
runnable on Windows desktop and Android.

### game-storage — owns persistence

`game-storage` is the only crate that touches SQLite. It provides:

- `open_database` — open (or create) a database file, configure pragmas, run migrations.
- `SaveRepository` — create / save / load / list / delete saves.
- `backup_database` — `VACUUM INTO` snapshot.
- `migrations` — append-only versioned schema runner.
- `error` — one `StorageError` enum for the layer.

It depends only on `game-core` (plus `rusqlite`, `thiserror`, `uuid`). It does
not depend on `game-cloud`.

### game-cloud — traits only, no implementation

`game-cloud` defines the provider-agnostic cloud-save abstraction
(`CloudSaveProvider`, `AuthProvider`, `CloudSave`, `SyncStatus`, `CloudError`).
It ships **no implementation** in v0.1 — offline play needs nothing, and the
traits exist so a future sync layer can be added without touching `game-core` or
`game-storage`. Its async trait definitions are intentional: cloud I/O is the
one place async is warranted, and it is isolated here, away from the synchronous
local-storage path.

## 3. Synchronous by design

Every storage call is synchronous (`Connection`, not `Pool`, no `async`). This is
a deliberate property, not a limitation:

- A single-player game has **one** connection to a **local file**. There is no
  contention to amortize with an async runtime.
- `rusqlite`'s `Connection` is not `Send`, which is exactly the right constraint
  for a single-threaded ownership model: one connection, used from one place.
- Async is added only where it genuinely applies — network I/O in `game-cloud` —
  and that layer is not yet implemented.

## 4. Durability and integrity configuration

All connections are configured identically in `game-storage/src/connection.rs`
via `open_database`:

- **WAL** journal mode — better crash safety and concurrency without
  sacrificing durability.
- **`foreign_keys = ON`** — referential integrity enforced on every connection
  (SQLite's default is OFF).
- **`synchronous = FULL`** — the SQLite default, and deliberately *not* relaxed.
  Durability is not traded away for speed.

Every connection through `open_database` therefore gets the same guarantees; no
caller can accidentally open a database with foreign keys disabled or the
journal in rollback mode.
