# Scaling Plan

How Living Legends goes from **1 device (the MVP)** to **~100 players**, without a server — and
what changes if/when a cloud backend is added later.

> **Honest framing:** the MVP has **no server at all**. "Scaling to 100 players" therefore does not
> mean "scaling a backend" — it means distributing a self-contained app to 100 devices, none of
> which talks to any of the others. This is a property of the game's single-player design, not a
> claim about server capacity.

---

## 1. From 1 device to 100 players (no server)

| Stage | What is running | Infrastructure |
|---|---|---|
| 1 device (MVP) | `game-core` + `game-storage` on the developer's PC; SQLite save file | none |
| 10 players (early test) | The same app on 10 devices; 10 independent SQLite files | none |
| 100 players (initial target) | The same app on 100 devices; 100 independent SQLite files | none |

**Why this works:** each install is fully self-contained. The engine runs locally, saves go to a
local SQLite file, and no two players share state. Adding a player costs **nothing** operationally —
no CPU, no bandwidth, no database row we host. The "scale" work is product/distribution work
(build a Windows installer, build an APK, get the app onto devices), not infrastructure work.

**Per-player footprint (a single player's data on their own device):**

- One SQLite database file (WAL mode), on the order of tens of KB to a few hundred KB for a long
  save with a large event log.
- No network traffic during normal play.

Since each device carries only its own data, there is no size at which a single player's data
strains anything — the only limit is local disk, which is effectively irrelevant.

---

## 2. The constraints that make no-server viable

These are locked decisions, restated here because they are *why* scaling is trivial:

1. **Single-player.** No cross-player interaction, no shared world, no server-authoritative economy.
2. **Offline-first.** Local SQLite is the system of record; the game never blocks on a network call.
3. **No game server.** The simulation is deterministic on-device (SplitMix64 RNG, persisted
   calendar/RNG state), so there is no server-side simulation to scale.
4. **SQLite primary.** PostgreSQL is a *future* cloud backend only, never required for play.

The moment any of these changes (e.g. a multiplayer mode, a shared economy, server-side
anti-cheat), the no-server scaling story no longer applies — see §4.

---

## 3. What "100 players" does *not* require

- ❌ A load balancer, autoscaling, or any web tier.
- ❌ A hosted database per player or a shared game database.
- ❌ A permanent VPS or any always-on instance.
- ❌ A CDN (the app is distributed via normal channels, not streamed).
- ❌ An uptime SLA — a player who is offline is simply playing offline.

These are all consequences of there being nothing to serve.

---

## 4. What changes when a cloud backend is added later

If/when cloud save ships (see `CLOUD_SAVE_ROADMAP.md`), the architecture gains **one** new
component — a save-sync backplane — and the scaling question changes from "devices" to "save
syncs". The simulation still runs on-device; the cloud only stores opaque save payloads.

### What changes

| Aspect | No-cloud (MVP) | With optional cloud save |
|---|---|---|
| System of record | local SQLite | local SQLite (cloud is a secondary copy) |
| Network traffic | none during play | small, background, per-save upload/download only |
| New backend | none | save-sync backend (Supabase candidate: Postgres + storage) |
| Player count impact | none | cloud load ∝ number of syncing players × saves, not gameplay |
| Failure mode | nothing to fail | cloud outage = cloud save temporarily unavailable; **play is unaffected** |

### Load at 100 players with cloud save (estimate)

- 100 players, a handful of save slots each, syncing sporadically (a save on exit, a pull on login,
  plus the occasional manual sync) = a tiny number of small upload/download requests per day.
- A single-`SaveId` payload is small (tens of KB); total cloud storage and bandwidth for 100
  players is negligible against any provider's free tier (see
  `INFRASTRUCTURE_COST_ESTIMATE.md` §3).

The binding constraint is **not** load — it is cost/availability trade-offs (Free-tier pausing
caveat vs. the Pro tier exceeding the IDR 100,000 ceiling). That is a *cost* decision, not a
*scaling* decision.

### What still does *not* change

- The cloud never runs the simulation. It stores and returns bytes.
- `game-core` still has no dependency on the cloud.
- The provider stays replaceable (trait-based), so the backplane can be swapped without touching
  the engine or storage.

---

## 5. When the no-server story genuinely breaks

Be explicit about the thresholds that would force a real backend (and a real cost review):

1. **Any multiplayer / shared-world feature.** The moment two players interact, you need a shared
   source of truth (a server), and "100 independent devices" no longer scales for free.
2. **Server-side persistence as the primary DB.** If saves move to the cloud as the system of
   record (e.g. cross-device as the default, not an option), the cloud becomes load-bearing and
   availability/cost become real.
3. **Growth well beyond 100 players with cloud save as a *paid* feature** — still likely fine on a
   single managed backend, but it must be re-costed against `INFRASTRUCTURE_COST_ESTIMATE.md`.

None of these are on the MVP path. Until one is committed to, the plan is: **ship the offline
game, keep cloud optional and replaceable, and only add real infrastructure when a feature actually
requires it.**
