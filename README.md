# Living Legends

> **Every Life Is a Legend. Become Anything.**

Living Legends is a **single-player, text-driven, choice-based fantasy life-simulation game**,
inspired by *BitLife*, *D&D*, *Crusader Kings*, and *RimWorld*. You live entire lives in a
generated fantasy world: make choices, build a character, and watch each life become a legend.

**Offline-first.** The game runs entirely on your device — no account, no server, no internet
required. Your lives are saved locally and are yours.

---

## Tech stack

| Layer | Technology |
|---|---|
| Engine / simulation | Rust (workspace, edition 2021) |
| Local persistence | SQLite via `rusqlite` (bundled C source, WAL mode) |
| Serialization | `serde` |
| Cloud save interface | Traits + types only (`game-cloud`) — no backend shipped |
| UI | React 19 / TypeScript / Vite |
| Desktop shell | Tauri 2 (`apps/desktop/src-tauri`) |
| Mobile (future) | Android (not yet validated — see docs) |

## Workspace layout

```
living-legends/
├── Cargo.toml                      # workspace root (5 crates)
├── apps/
│   └── desktop/                    # Tauri 2 + React + TypeScript desktop UI
│       ├── src/                    # React UI (Save Hall, Dossier, Active Stage, Chronicle, Memorial)
│       └── src-tauri/              # Tauri 2 Rust shell & commands
├── crates/
│   ├── game-core/                  # pure simulation: calendar, character, life, rng, state, world
│   ├── game-storage/               # SQLite persistence of game_core::GameState
│   │   ├── migrations/             # versioned schema migrations (0001_initial, 0002_...)
│   │   └── tests/save_system.rs    # end-to-end save/load integration tests
│   ├── game-cloud/                 # CloudSaveProvider / AuthProvider traits + types (no impl)
│   └── game-cli/                   # playable terminal MVP (BufRead / Write loops + integration tests)
└── docs/                           # architecture, cost, cross-platform, roadmap, scaling
```

### Crate responsibilities

- **`game-core`** — the simulation. Pure Rust, no SQLite, no async runtime, no UI. Depends only on
  `serde` and `uuid`. Defines `GameState` (character + world + calendar + RNG + event log) and
  `life` gameplay rules.
- **`game-storage`** — persistence. Opens SQLite at an explicit `Path`, runs migrations, and
  provides `SaveRepository` (create / save / load / list / delete / backup). Uses `rusqlite` with
  the `bundled` feature so the same SQLite C source compiles on Windows and Android.
- **`apps/desktop`** — Tauri 2 + React + TypeScript desktop application (`living-legends-desktop`).
- **`game-cli`** — terminal UI. Reads input, prints status/events/summary, and persists via
  `game-storage`.
- **`game-cloud`** — standalone *interface* for a future optional cloud-save layer
  (`CloudSaveProvider`, `AuthProvider`, `SyncStatus`, `CloudSave`, `CloudSaveMetadata`,
  `CloudError`). Depends on neither `game-core` nor `game-storage`. No implementation, no
  credentials, no backend.

The dependency direction is one-way: `game-core` ← `game-storage` ← `game-cli`. The simulation
core never knows cloud or persistence exist.

---

## Quick start

```bash
# Run the Tauri 2 desktop app (build frontend first, then launch Rust shell)
cd apps/desktop && npm install && npm run build && cd ../..
cargo run -p living-legends-desktop

# Or play the terminal MVP
cargo run -p game-cli

# Build & test the whole Rust workspace
cargo test --workspace

# Build release profile (LTO + stripped symbols)
cargo build --release
```

Prerequisites: a recent stable Rust toolchain (validated with `rustc 1.100.1` MSVC on Windows).

---

## Current status

- **Validated on Windows** (MSVC) and **CI (Windows + Ubuntu)**: `cargo test --workspace` passes —
  65 tests across `game-core` (21 unit), `game-storage` (5 unit + 26 integration), `game-cloud`
  (2 unit), `game-cli` (8 integration), and `living-legends-desktop` (3 unit). Integration tests
  cover save/load round-trip, appearance & attribute persistence, deterministic RNG continuation,
  multiple save slots, overwrite/delete, foreign-key enforcement, transaction rollback, reopen,
  backup, WAL mode, a 100-year simulation with autosave, and full terminal gameplay loops.
- **Android:** targeted but **not yet validated** on this machine (no Android SDK/NDK installed).
  See `docs/CROSS_PLATFORM_COMPATIBILITY.md` for the exact validation procedure.
- **Cloud save:** **deferred.** Only the provider-independent interface exists; no backend, no
  credentials. See `docs/CLOUD_SAVE_ROADMAP.md`.
- **Infrastructure:** zero servers, zero cost. See `docs/INFRASTRUCTURE_ARCHITECTURE.md` and
  `docs/INFRASTRUCTURE_COST_ESTIMATE.md`.

---

## Documentation

| Doc | Covers |
|---|---|
| `docs/CLOUD_SYNC_ARCHITECTURE.md` | The trait interface, offline-first model, revisions, conflict detection, `SyncStatus`, retry/recovery, auth, provider-independence |
| `docs/CROSS_PLATFORM_COMPATIBILITY.md` | Windows vs Android status, Android validation procedure, bundled SQLite rationale, path/sandbox guidance |
| `docs/INFRASTRUCTURE_ARCHITECTURE.md` | 100-player / zero-server architecture, component diagram |
| `docs/INFRASTRUCTURE_COST_ESTIMATE.md` | Cost table (IDR 0 dev, Supabase estimates), the IDR 100k/month ceiling |
| `docs/CLOUD_SAVE_ROADMAP.md` | Phased plan (milestones, no dates), keeping Supabase replaceable |
| `docs/SCALING_PLAN.md` | Scaling 1 device → 100 players without a server, and what a cloud backend would change |

---

## Repository

<https://github.com/Dajumba199/living-legends> (private)
