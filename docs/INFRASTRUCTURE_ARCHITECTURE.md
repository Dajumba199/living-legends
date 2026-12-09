# Infrastructure Architecture

Living Legends is a **single-player, offline-first** life-simulation game. For the initial target
of **~100 players**, it runs with **zero server infrastructure**: the Rust engine runs entirely on
the player's device, and every save lives in a local SQLite database on that device.

---

## 1. Core principles

1. **The engine runs on the device.** There is no game server, no authoritative simulation in the
   cloud, and no server-side game loop. `game-core` is compiled into the player's app and advances
   the simulation locally.
2. **SQLite is the primary database.** Each player has their own local SQLite file (`game-storage`,
   `rusqlite` bundled, WAL mode). 100 players = 100 independent, isolated databases — there is no
   shared mutable state between players.
3. **No permanent VPS.** There is nothing to host for the MVP. No dedicated server, no always-on
   instance, no monthly compute bill.
4. **Offline-first.** The game is fully playable with no network. Cloud is optional and only exists
   (later) to move saves between devices or recover from data loss.
5. **Cloud is deferred and optional.** When it ships, it is per-player save sync (PostgreSQL via
   Supabase is the preferred *candidate*), never a game server. See `CLOUD_SAVE_ROADMAP.md`.

---

## 2. The 100-player / zero-server model

For a single-player text-driven game, "100 players" does **not** mean "100 concurrent users hitting
a backend". It means 100 people, each running a self-contained app. There is no load to serve, no
session to host, no leaderboard to compute, no economy to reconcile.

```
Player 1 device            Player 2 device            ...            Player N device
┌──────────────────┐      ┌──────────────────┐                       ┌──────────────────┐
│  game-core (sim) │      │  game-core (sim) │                       │  game-core (sim) │
│        │         │      │        │         │                       │        │         │
│  game-storage    │      │  game-storage    │                       │  game-storage    │
│   SQLite (WAL)   │      │   SQLite (WAL)   │                       │   SQLite (WAL)   │
│   save1.db       │      │   save1.db       │                       │   saveN.db       │
└──────────────────┘      └──────────────────┘                       └──────────────────┘
        (no server between devices; each device is self-sufficient)
```

There is no box in the middle. The only thing that would ever connect devices is the optional
future cloud-save sync, and even then each device talks to the cloud **only about its own saves**.

---

## 3. Architecture diagram

```mermaid
flowchart TB
    subgraph Device["Player device (Windows desktop or Android)"]
        UI["UI layer (future: React/TS + Tauri 2)"]
        CORE["game-core<br/>(pure simulation: calendar, character, rng, state, world)"]
        STORAGE["game-storage<br/>(rusqlite bundled)"]
        DB[("SQLite file<br/>WAL + foreign_keys + synchronous=FULL")]
        UI --> CORE
        CORE --> STORAGE
        STORAGE --> DB
    end

    subgraph FutureCloud["Future optional cloud (deferred, replaceable)"]
        SYNC["Sync layer (future)<br/>implements CloudSaveProvider + AuthProvider"]
        PROVIDER["Provider backend (Supabase = preferred candidate)<br/>PostgreSQL + object storage"]
        SYNC --> PROVIDER
    end

    STORAGE -. "save payload (opaque bytes), only when syncing" .-> SYNC
    CORE -. "never depends on cloud" .-x PROVIDER
```

### Legend

- **Solid arrows** — in-process Rust calls within the app.
- **Dashed arrow** — an optional network hop that does not exist in the MVP and is never on the
  critical path of playing the game.
- **Crossed-out arrow** — the key constraint: `game-core` has zero knowledge of any cloud provider.

---

## 4. Component responsibilities

| Component | Crate | Responsibility | Depends on |
|---|---|---|---|
| Simulation engine | `game-core` | Advance the life simulation; construct/serialize `GameState`. Pure, sync, no I/O. | `serde`, `uuid` only |
| Persistence | `game-storage` | Open SQLite at an explicit `Path`; run migrations; save/load/list/delete `GameState`; backup. | `game-core`, `rusqlite` (bundled) |
| Cloud interface | `game-cloud` | Define `CloudSaveProvider`, `AuthProvider`, and the sync types. **No implementation.** | `serde`, `uuid`, `async-trait`, `thiserror` |
| UI / app shell | *future* | React/TS UI, Tauri 2 desktop shell, Android wrapper; resolves the app-data directory. | everything above |

### Why the simulation is local

- A life-simulation is **inherently single-player**: there is no cross-player interaction in the MVP
  design, so there is nothing to reconcile server-side.
- Local simulation means **zero latency** (no round-trip per turn) and **zero marginal cost** per
  player (no CPU or bandwidth we pay for).
- Deterministic RNG (SplitMix64) + a persisted calendar/RNG state mean the simulation can be
  saved, restored, and resumed exactly — entirely on-device.

---

## 5. What does *not* exist (and deliberately so)

| Thing | Why it is absent |
|---|---|
| Game server / authoritative server | Nothing to host for a single-player game; no player-to-player state. |
| Permanent VPS | Would be a monthly cost serving no MVP purpose. |
| Mandatory cloud database | Local SQLite is the primary DB by a locked decision; PostgreSQL is a *future* cloud backend only. |
| Dedicated server for 100 players | 100 independent devices need no server at all. |
| Credentials / secrets in code | Cloud is deferred; nothing authenticates in the MVP. |

---

## 6. Optional cloud (future), and what it changes

If/when cloud save ships (see `CLOUD_SAVE_ROADMAP.md` and `SCALING_PLAN.md`):

- The cloud is a **save-sync backplane only** — it stores opaque serialized `GameState` payloads
  keyed by `SaveId` (UUID) + revision. It never runs the simulation.
- Supabase (PostgreSQL + object storage) is the **preferred candidate** because it is
  serverless/managed, has a usable free tier, and exposes the upload/download/metadata/delete
  semantics `CloudSaveProvider` requires. The provider stays **replaceable** — the trait interface
  has no Supabase-specific types.
- The local SQLite database **remains the source of truth** even after cloud is added. The cloud is
  a backup/sync layer, never the system of record for a running game.

The infrastructure cost implications are covered in `INFRASTRUCTURE_COST_ESTIMATE.md`.
