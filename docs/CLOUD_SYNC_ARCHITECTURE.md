# Cloud Sync Architecture

> Status: **interface only**. The provider-independent cloud-save abstraction is defined in
> `crates/game-cloud` and shipped in the MVP as traits and types only. **No provider is
> implemented, no cloud backend is deployed, and no credentials live in code.** Cloud save is
> deferred until after initial development and testing.

This document describes how the future cloud-save/sync layer is designed, what the interface
guarantees, and the boundaries that keep the offline game independent of any cloud provider.

---

## 1. The trait interface (verbatim from `crates/game-cloud/src/lib.rs`)

```rust
//! Provider-independent cloud save abstraction. Interfaces and types only — no
//! live provider is implemented or shipped in MVP v0.1.
//!
//! The simulation core never depends on this crate. It exists so a future sync
//! layer can be added without touching `game-core` or `game-storage`.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type SaveId = Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncStatus {
    InSync,
    LocalOnly,
    CloudOnly,
    Conflict,
    PendingUpload,
    PendingDownload,
}

/// A save plus its sync metadata, as it would travel to/from a provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSave {
    pub save_id: SaveId,
    /// Monotonic local revision, incremented on every local write.
    pub local_revision: u64,
    /// Revision recorded on the cloud for this save, if any.
    pub cloud_revision: Option<u64>,
    pub updated_at: String,
    pub sync_status: SyncStatus,
    /// Serialized save payload (opaque to the provider).
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSaveMetadata {
    pub save_id: SaveId,
    pub revision: u64,
    pub updated_at: String,
    pub content_hash: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CloudError {
    #[error("authentication required")]
    AuthenticationRequired,
    #[error("network error: {0}")]
    Network(String),
    #[error("conflict: local revision {local} vs cloud revision {cloud}")]
    Conflict { local: u64, cloud: u64 },
    #[error("save not found on cloud: {0}")]
    NotFound(SaveId),
    #[error("provider error: {0}")]
    Provider(String),
}

#[async_trait::async_trait]
pub trait CloudSaveProvider: Send + Sync {
    async fn upload_save(&self, save: CloudSave) -> Result<CloudSaveMetadata, CloudError>;
    async fn download_save(&self, save_id: SaveId) -> Result<CloudSave, CloudError>;
    async fn get_metadata(&self, save_id: SaveId) -> Result<CloudSaveMetadata, CloudError>;
    async fn delete_save(&self, save_id: SaveId) -> Result<(), CloudError>;
}

/// Authentication abstraction for the future sync layer. MVP ships no
/// implementation; offline play needs nothing.
#[async_trait::async_trait]
pub trait AuthProvider: Send + Sync {
    async fn user_id(&self) -> Result<Option<String>, CloudError>;
}
```

### Dependencies of `game-cloud`

| Dependency | Purpose |
|---|---|
| `serde` (derive) | Serialize/deserialize save payloads and metadata for transport |
| `uuid` (v4, serde) | `SaveId` — a save's identity is a UUID v4, matching the storage layer |
| `async-trait` | Ergonomic `async fn` in the two traits |
| `thiserror` | `CloudError` derive |

Note what is **not** present: no `tokio`, no `reqwest`, no provider SDK, no keys. The crate
declares an async interface but does not itself require any async runtime — the runtime is a
decision for the future sync layer (and, on desktop, likely Tauri's runtime).

---

## 2. Offline-first model

Living Legends is a single-player, offline-first game. The **local SQLite database is the source
of truth**. The cloud is an optional, best-effort secondary copy used only to move a save between
devices or to recover from data loss.

The rules that follow from offline-first:

1. The game is fully playable with no network and no account. `game-cloud` is never required to
   start, load, save, or exit.
2. A save is always written to local storage **first**. Only after a successful local write does a
   background sync consider uploading.
3. Cloud state can be behind, ahead, or absent relative to local state at any time. The interface
   models all of these (`SyncStatus`) rather than assuming the cloud is authoritative.
4. Sync is idempotent and can be interrupted at any point without corrupting local data. Local
   durability (WAL + `synchronous=FULL`) is independent of sync.

---

## 3. Revision tracking (`local_revision` / `cloud_revision`)

Every cloud-tracked save carries two revision counters:

- **`local_revision` (`u64`)** — monotonic, incremented on every local write. It is the client's
  own clock for "how many changes have I made to this save".
- **`cloud_revision` (`Option<u64>`)** — the last revision the cloud acknowledged for this save.
  `None` means the cloud has never seen this save (it is `LocalOnly`).

> **Important accuracy note (current code).** Revision counters today exist **only** in the
> `game-cloud` interface types. The `game-storage` schema does **not** yet persist a sync revision.
> The `saves` table stores a `save_version` column, but that is a *save-format/schema* version
> (`SAVE_VERSION = 1`), **not** a sync revision. Wiring `local_revision`/`cloud_revision` into the
> storage layer (or tracking them in the sync layer above it) is future work listed in
> `CLOUD_SAVE_ROADMAP.md`. Until then no revision is actually maintained.

### Why two counters?

With a single device and no cloud, one counter suffices. With two devices and a cloud, a naive
"latest write wins" model silently destroys data (device A overwrites a newer change made on
device B). The `(local_revision, cloud_revision)` pair gives the sync layer enough information to
detect divergence: if a device uploads with a `local_revision` that does not match what the cloud
currently holds, that is a fork, not a clean fast-forward.

---

## 4. Conflict detection

Conflicts are detected by comparing revisions, not by diffing payloads (the provider treats the
payload as opaque bytes — see §6).

- A **clean upload** is a fast-forward: the uploading device's `local_revision` continues from the
  `cloud_revision` the cloud already recorded.
- A **conflict** exists when the cloud already holds a revision the uploading device has never
  seen. The provider surfaces this as:

  ```rust
  CloudError::Conflict { local: u64, cloud: u64 }
  ```

  with the local revision the client tried to push and the revision the cloud actually holds.

`SyncStatus::Conflict` marks a save that has been detected as forked and is awaiting resolution.
The resolution policy (automatic merge, "keep local", "keep cloud", or full conflict copy) is a
future decision for the sync layer and is deliberately **not** encoded in the interface — the
interface only reports the conflict, the UI/game layer decides how to resolve it. Because payloads
are opaque, any merge is performed on the deserialized `GameState` by the application layer, never
by the provider.

---

## 5. `SyncStatus` semantics

| Variant | Meaning |
|---|---|
| `InSync` | Local and cloud agree (same revision). |
| `LocalOnly` | Save exists only on this device; cloud has never seen it. |
| `CloudOnly` | Save exists only on the cloud (e.g. another device, this device hasn't pulled it). |
| `Conflict` | Local and cloud have diverged; needs resolution. |
| `PendingUpload` | A local change has not yet been accepted by the cloud. |
| `PendingDownload` | A cloud change has not yet been applied locally. |

These variants describe the *state of a single save* with respect to the cloud, not the transport
progress of a request. The sync layer maps its own queue/in-flight state onto these at rest.

---

## 6. Auth abstraction

Cloud identity is isolated behind `AuthProvider`:

```rust
pub async fn user_id(&self) -> Result<Option<String>, CloudError>
```

Design intent:

- The game/sync layer only ever needs an opaque **user identifier** (a string). It does not care
  whether that comes from Supabase Auth, OAuth, an email/password flow, or a custom system.
- `None` means "not signed in" — a legitimate, normal state for an offline-first game. The sync
  layer treats `None` as "do not sync" rather than an error.
- `AuthenticationRequired` (a `CloudError`) is the signal that a request reached a provider but the
  session is invalid/expired; the sync layer responds by re-authenticating, not by discarding local
  data.

Auth implementation, like the save provider, is **not** shipped in the MVP.

---

## 7. Provider-independence

`CloudSaveProvider` is a Rust trait with `Send + Sync` bounds — any backend is a trait object or a
generic parameter. The interface was designed so that:

- **Supabase is a candidate, not a commitment.** The project has no Supabase SDK dependency and no
  Supabase-specific types. A Supabase implementation would be one `struct` implementing
  `CloudSaveProvider` + `AuthProvider`, and could be removed/replaced without touching
  `game-core` or `game-storage`.
- **The provider can be swapped** for any system exposing upload/download/metadata/delete semantics
  (Supabase Postgres + Storage, another BaaS, a self-hosted service, even a files-over-HTTP sync
  endpoint). The interface does not leak provider concepts.
- **The payload is opaque to the provider.** `CloudSave.payload` is `Vec<u8>`; the provider is a
  dumb byte-mover. Serialization format, `GameState` layout, and compression are the application's
  concern and can evolve independently of any backend.

---

## 8. Why `game-core` never depends on `game-cloud`

The dependency direction is one-way and enforced by design:

```
game-core   (pure simulation: calendar, character, rng, state, world)
   ↑
game-storage (SQLite persistence of game_core::GameState)
   ↑
game-cloud   (traits + types only; depends on neither of the above)
   ↑
future sync layer (not yet written; implements CloudSaveProvider/AuthProvider)
```

Concretely:

1. `game-core` declares only `serde` and `uuid`. It has **no SQLite, no async runtime, no network,
   no UI**. Its job is to build and serialize `GameState` and advance the simulation.
2. The core is compiled and tested on its own with no knowledge that persistence or cloud exist.
   This is what makes the same core run identically on Windows desktop and Android.
3. Cloud save is layered **on top**, consuming `game-core`'s types rather than being consumed by
   them. A cloud sync layer can be added, swapped, or deleted without recompiling or changing the
   simulation.

---

## 9. Retry and recovery (future sync layer)

The interface supports — but does not yet implement — the following recovery behaviors. They are
documented here as the intended contract for the future sync layer:

- **Transient `Network` errors** → retry with exponential backoff + jitter; never retry in a tight
  loop; never treat a network failure as data loss (local data is already durable).
- **`AuthenticationRequired`** → trigger re-auth (via `AuthProvider`), then retry the request once;
  do not upload unauthenticated.
- **`Conflict`** → surface to the player, set `SyncStatus::Conflict`, and do **not** silently
  overwrite either side.
- **`NotFound`** → the cloud has no record of the save; treat as `LocalOnly` and re-upload rather
  than erroring.
- **`Provider`** → log and back off; this is a backend problem, not a local one.
- **Idempotency / crash recovery** → every sync operation must be re-runnable. The revision
  comparison is the idempotency key: re-uploading the same revision is a no-op at the provider;
  re-downloading the same revision is a no-op locally.

All of the above is **design intent**, not shipped behavior. The MVP ships none of it.
