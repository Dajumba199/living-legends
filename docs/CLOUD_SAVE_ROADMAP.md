# Cloud Save Roadmap

> **Milestones, not dates.** Phases are ordered by dependency; none of them ships until the prior
> one is complete and the game is playable offline. Cloud save is **deferred** until after initial
> development and testing, and every phase keeps Supabase **replaceable** (and optional).

The interface (`CloudSaveProvider`, `AuthProvider`, and the sync types) already exists in
`crates/game-cloud` — but it ships as traits/types only, with no implementation. This roadmap
covers turning that interface into a working, optional, provider-swappable sync feature.

---

## Phase 0 — MVP: offline, no cloud (current)

**Goal:** a complete, playable, offline-first game with zero cloud and zero infrastructure.

- [x] `game-core` — pure simulation (`GameState`, calendar, character, RNG, world).
- [x] `game-storage` — SQLite persistence: save/load/list/delete, migrations, WAL, backup.
- [x] `game-cloud` — provider-independent interface only (traits + types, no impl).
- [ ] UI / app shell (React/TS + Tauri 2 desktop; Android wrapper) — future work.
- [ ] Playable loop on Windows (and, after validation, Android).

**Exit criteria:** the game is fully playable and savable with no network and no account. Nothing
in this phase may require a server, a login, or a payment method.

---

## Phase 1 — Local revision tracking (foundation for sync)

Before any cloud work, sync needs local bookkeeping that does not exist yet.

> **Accuracy note:** `game-storage` currently has **no** revision column. The `saves` table stores
> `save_version` (save-format version, `SAVE_VERSION = 1`), which is *not* a sync revision.

- [ ] Introduce a monotonic **`local_revision`** per save, incremented on every write
      (`create_save`, `save_state`). Decide where it lives: a column on `saves` via a new migration,
      or tracked by a sync layer above storage.
- [ ] Persist `updated_at` in a way the sync layer can compare (the schema already stores
      `updated_at` / `last_played_at` as `datetime('now')` strings).
- [ ] Add tests proving revisions are monotonic across save/overwrite/reopen.

**Exit criteria:** every local write bumps a durable, monotonic revision that survives reopen.
Still no cloud and no network.

---

## Phase 2 — Auth abstraction (implementation)

- [ ] Implement `AuthProvider` for the chosen candidate (Supabase Auth first, because Supabase is
      the preferred backend).
- [ ] The sync layer treats `user_id() == None` as "signed out → don't sync", and maps an expired
      session to `CloudError::AuthenticationRequired` → re-auth.
- [ ] Keep the auth implementation behind the trait: the game only sees an opaque user id, never a
      provider SDK type.

**Exit criteria:** a player can (optionally) sign in, the game obtains an opaque user id, and
signing out cleanly disables sync. No save data flows yet. Offline play is unaffected.

---

## Phase 3 — Provider implementation (Supabase, behind the trait)

- [ ] Implement `CloudSaveProvider` against Supabase (Postgres table keyed by `SaveId` + `revision`,
      payload as opaque bytes in Postgres/Storage).
- [ ] `upload_save`, `download_save`, `get_metadata`, `delete_save` all map to Supabase operations.
- [ ] The implementation is a standalone `struct`; `game-core`/`game-storage` are untouched, proving
      the provider is replaceable (a second, trivial in-memory/test provider is the test of this).

**Exit criteria:** a save can be pushed to and pulled from the backend through the trait, with no
Supabase type leaking into the rest of the app.

---

## Phase 4 — Sync and conflict resolution

- [ ] Sync engine: after a local write, mark `PendingUpload`; background-upload with backoff; pull
      `CloudOnly`/`PendingDownload` saves from the cloud.
- [ ] Detect divergence via `local_revision` vs `cloud_revision`; surface `CloudError::Conflict` and
      set `SyncStatus::Conflict`.
- [ ] Resolve conflicts per the app's policy (automatic merge on deserialized `GameState`, or
      keep-local / keep-cloud / keep-both). The interface only reports the conflict; the app decides.
- [ ] Retry/recovery per `CLOUD_SYNC_ARCHITECTURE.md` §9 (backoff on `Network`, re-auth on
      `AuthenticationRequired`, no-overwrite on `Conflict`).

**Exit criteria:** a player with two devices can move a save between them, and a genuine fork is
detected and resolved without silently losing data. Offline-first guarantees are unchanged.

---

## Phase 5 — Release hardening and cost gate

- [ ] Re-cost the backend against `INFRASTRUCTURE_COST_ESTIMATE.md` **before** any card is attached.
- [ ] Confirm the IDR 100,000/month ceiling: if the backend exceeds it, re-evaluate provider
      (Free-tier caveats, self-host, or revisit the ceiling as an explicit, documented decision).
- [ ] Privacy/security: no credentials in the repo, secrets via environment/secret store, TLS for
      transport, and the save payload is opaque to the provider.
- [ ] Ship cloud save as **optional and off by default**; the game remains fully playable offline.

**Exit criteria:** cloud save is a shipped, optional feature with the provider still swappable and
the monthly cost within the documented ceiling (or the ceiling explicitly revisited and recorded).

---

## Keeping Supabase replaceable (applies to every phase)

- No phase may add a Supabase SDK/type to `game-core` or `game-storage`.
- `CloudSaveProvider`/`AuthProvider` stay the only contact surface. Supabase appears only in a
  standalone implementation crate/module.
- A reference **in-memory/fake provider** is maintained in tests, so the sync engine is testable
  without any real backend — and so swapping providers is a demonstrated, not hypothetical,
  capability.
