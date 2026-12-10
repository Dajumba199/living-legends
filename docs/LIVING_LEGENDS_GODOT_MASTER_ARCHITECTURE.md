# Living Legends — Godot Master Architecture

Status: proposed; no runtime implementation exists
Decision: Godot presentation + Rust GDExtension authority + SQLite local persistence
Platforms: Windows and Android

## 1. Architectural objective

Build one coherent living simulation in which identity, time, activities, relationships, education, work, health, money, assets, events, death, and inheritance affect the same persistent world. Godot owns presentation and input. Rust owns rules and authoritative state. SQLite owns durable local records. No UI screen is allowed to maintain a second rule set.

## 2. Non-negotiable invariants

1. One authoritative simulation command path exists for every frontend.
2. Godot nodes never mutate authoritative character, NPC, finance, relationship, or time state directly.
3. A command is atomic: all its effects commit, or none do.
4. A pending decision survives save, restart, and platform migration without rerolling.
5. Money is integer minor units; financial postings balance.
6. Stable entity IDs and deterministic ordering govern simulation outcomes.
7. Cosmetic animation never consumes simulation RNG.
8. No authoritative rule depends on frame rate, network availability, locale, wall clock, or hash-map iteration.
9. Every mutation carries a save revision and idempotency identity.
10. Legacy saves are imported copy-on-write; originals remain recoverable.
11. NPC work budgets may split execution, never skip due authoritative transitions.
12. Offline play, death, succession, and core progression never require IAP or cloud login.

## 3. System context

```mermaid
flowchart LR
    subgraph Godot[Godot application]
        Screens[Screens and components]
        Nav[Navigation and accessibility]
        Bridge[SimulationBridge GDScript]
        Presenter[Snapshot presenters]
        Platform[Platform adapters]
        Screens --> Nav --> Bridge
        Presenter --> Screens
        Platform --> Bridge
    end

    subgraph Native[Rust GDExtension]
        API[Versioned command API]
        App[Application services]
        Core[Deterministic domain core]
        Repo[Repository and migrations]
        API --> App --> Core
        App --> Repo
    end

    DB[(App-private SQLite)]
    Backup[Portable encrypted/exportable backup]
    Optional[Optional cloud and IAP services]
    Repo --> DB
    Repo --> Backup
    Platform -. asynchronous optional .-> Optional
```

Cloud and IAP are adapters, not simulation dependencies. A network failure cannot invalidate a committed local life.

## 4. Domain dependency direction

```mermaid
flowchart TD
    Identity[Identity and stable IDs] --> Time[Calendar and scheduling]
    Identity --> Character[Character and NPC aggregates]
    Time --> Character
    Character --> Relations[Relationships and genealogy]
    Character --> Education[Education]
    Character --> Career[Career and business]
    Character --> Health[Health]
    Finance[Finance and ledger] --> Education
    Finance --> Career
    Finance --> Assets[Assets]
    Character --> Finance
    Relations --> Events[Event and activity engine]
    Education --> Events
    Career --> Events
    Health --> Events
    Finance --> Events
    Assets --> Events
    Time --> Events
    Events --> Effects[Validated effect pipeline]
    Effects --> Character
    Effects --> Relations
    Effects --> Education
    Effects --> Career
    Effects --> Health
    Effects --> Finance
    Effects --> Assets
    Effects --> Chronicle[Chronicle and dynasty history]
    Death[Death and estate settlement] --> Finance
    Death --> Assets
    Death --> Relations
    Death --> Chronicle
```

The arrows represent permitted application-service coordination, not permission for every module to call every other module recursively. Cross-domain changes pass through the effect pipeline and explicit service orchestration.

## 5. Proposed repository structure

```text
apps/
  desktop/                         # preserved legacy React/Tauri application
  godot/                           # new primary shell, after approval
    project.godot
    scenes/
      app/
      screens/
      components/
      dialogs/
    scripts/
      app/
      bridge/
      presenters/
      platform/
      navigation/
    content/
      localization/
      themes/
    tests/
      unit/
      integration/
      ui/
    export/
crates/
  game-core/                       # retained pure deterministic domain logic
  game-storage/                    # retained SQLite repositories/migrations
  game-cloud/                      # optional cloud contracts
  game-cli/                        # replay, migration, and soak harness
  game-godot/                      # new thin GDExtension adapter only
docs/
```

`game-godot` must not become a second business-logic layer. It translates versioned commands/results, reports native errors, and owns no independent gameplay rules.

## 6. Godot composition

### Autoloads

| Autoload | Responsibility | Must not do |
|---|---|---|
| `AppSession` | Current save metadata, navigation state, lifecycle status | Store a mutable duplicate simulation |
| `SimulationBridge` | Serialize commands, receive results, serialize access to native service | Calculate outcomes or choose random results |
| `ContentRegistry` | Load validated display/content manifests | Override core eligibility/effects |
| `NavigationService` | Screen stack, modal decisions, back behavior | Discard a pending decision |
| `PlatformService` | Android/Windows lifecycle, purchase and cloud adapters | Block offline commands |
| `TelemetryLocal` | Opt-in/local performance markers and diagnostics | Require remote analytics |

### Scene pattern

Each screen consists of a scene, a thin GDScript controller, and a presenter. Controllers translate input into commands and render result DTOs. Presenters format values and select view models without changing them. Shared components include stat chips, money text, entity cards, relationship badges, cost/risk rows, consequence lists, chronicle entries, confirmation dialogs, and loading/error states.

A global pending-decision coordinator takes precedence over ordinary navigation. The player may inspect other screens, but cannot advance time or issue conflicting commands until the decision is resolved.

## 7. Native command contract

Illustrative contract, not implemented code:

```json
{
  "protocol_version": 1,
  "command_id": "01...",
  "save_id": "01...",
  "expected_revision": 42,
  "command_type": "activity.perform",
  "payload": {
    "activity_id": "activity.study.course",
    "actor_id": "01...",
    "target_id": "01..."
  }
}
```

```json
{
  "protocol_version": 1,
  "command_id": "01...",
  "save_id": "01...",
  "revision": 43,
  "rules_version": 2,
  "status": "applied",
  "deltas": [],
  "chronicle_entries": [],
  "pending_decisions": [],
  "view_snapshot": {},
  "diagnostics": {
    "simulation_tick": 120,
    "duration_microseconds": 0
  }
}
```

`duration_microseconds` is diagnostic and excluded from replay hashes. A retry with the same `command_id` returns the original committed result rather than applying effects twice. A stale `expected_revision` is rejected and refreshed; it is never blindly merged.

### Minimum API families

- `session.create`, `session.open`, `session.close`, `session.export_backup`;
- `save.migrate_preview`, `save.migrate_commit`, `save.verify`;
- `snapshot.dashboard`, `snapshot.character`, `snapshot.relationships`, `snapshot.finance`;
- `activity.catalog`, `activity.perform`;
- `time.advance_month`, `time.advance_year`;
- `decision.get`, `decision.choose`;
- `education.enroll`, `education.leave`;
- `career.apply`, `career.resign`;
- `health.seek_treatment`;
- `finance.transfer`, `finance.borrow`, `finance.repay`;
- `asset.buy`, `asset.sell`, `asset.maintain`;
- `business.create`, `business.operate`;
- `succession.choose_heir`;
- `replay.verify`, `diagnostics.invariants`.

List APIs use pagination and stable cursors. The dashboard receives a small view model, not every NPC and chronicle entry.

## 8. Execution and threading model

```mermaid
sequenceDiagram
    participant UI as Godot main thread
    participant B as SimulationBridge
    participant N as Rust application service
    participant D as SQLite

    UI->>B: User command + expected revision
    B->>N: Serialized command
    N->>N: Validate lifecycle, eligibility, revision, idempotency
    N->>D: BEGIN IMMEDIATE
    N->>N: Apply deterministic domain/effect pipeline
    N->>D: Persist mutations, chronicle, outbox, new revision
    N->>D: COMMIT
    N-->>B: Result DTO
    B-->>UI: Update views / present pending decision
```

Ordinary short commands may execute synchronously if measured within frame budgets. Long year advancement and background catch-up use one bounded worker with main-thread progress updates. The worker never touches Godot scene objects. SQLite has one authoritative writer; read snapshots are revision-bound. UI double taps, lifecycle retries, and cloud retries cannot create parallel writers.

If the app backgrounds during work, the transaction either commits and the result is recoverable by command ID, or rolls back and may be explicitly retried. Godot signals are acknowledgements, not durability.

## 9. Authoritative time flow

```mermaid
flowchart TD
    Start[Advance month requested] --> Check{Blocking decision?}
    Check -- yes --> Stop[Return decision required]
    Check -- no --> Lock[Validate revision and acquire simulation turn]
    Lock --> Due[Run due schedules in stable order]
    Due --> Obligations[Income, expenses, interest, maintenance]
    Obligations --> NPC[Active and relevant NPC transitions]
    NPC --> Background[Deterministic background transitions]
    Background --> Events[Build eligible event set and select]
    Events --> Decision{Decision required?}
    Decision -- yes --> Pending[Persist pending decision and committed tick boundary]
    Decision -- no --> Drift[Recovery, progression, cooldowns, chronicle]
    Drift --> Death[Resolve deaths and estate work]
    Death --> Commit[Validate invariants and commit revision]
    Pending --> Commit
    Commit --> Next{Year macro and safe to continue?}
    Next -- yes --> Start
    Next -- no --> Return[Return view delta and stop reason]
```

A year macro stops on pending player decision, player death, succession choice, invalid state, or another configured critical interruption. It never auto-picks a choice to finish twelve ticks.

## 10. Domain ownership matrix

| Domain | Authoritative service and key records | Dependencies | Persistence | Failure handling | Essential tests |
|---|---|---|---|---|---|
| Identity | `IdentityService`; `Entity`, `PersonIdentity` | None beyond ID generator | `entities`, `person_identities` | Reject duplicate/missing IDs; quarantine broken references | ID stability, import identity, missing-target errors |
| Time | `TimeService`; `WorldClock`, `ScheduleEntry` | Identity | `world_clock`, `schedule_entries` | Recover at committed tick; no partial month | chunk equivalence, leap-free calendar, interruption |
| Character/NPC | `PersonService`; `Character`, `NpcState`, traits | Identity, Time | `persons`, `person_attributes`, `person_traits` | Reject invalid life stage/dead actor | bounds, aging, death, materialization |
| Relationships | `RelationshipService`; `Bond`, `Opinion` | Person | `relationships`, `opinions` | Reject self/duplicate/conflicting edges | symmetry where required, breakup, reconciliation |
| Genealogy | `FamilyService`; typed parent/partner/child links | Person, Relationship | `family_edges`, `households` | Reject parent cycles and impossible references | half/step/adoption, ancestors, succession |
| Activities | `ActivityService`; definitions and history | Time, Person, Finance, domains | content registry, `activity_history` | Atomic rejection; no cost without effect | eligibility, costs, cooldowns, retry idempotency |
| Events/decisions | `EventService`; `EventInstance`, `Choice` | All read models, RNG | `event_instances`, `pending_decisions` | Persist exact instance; reject stale/unknown choice | save/reload pending, weighting, no duplicate draw |
| Education | `EducationService`; enrollment/course/qualification | Person, Time, Finance | `enrollments`, `qualifications` | Atomic payment/enrollment; deterministic progress | completion, dropout, career gate |
| Career | `CareerService`; job/employment/performance | Person, Education, Time, Finance | `jobs`, `employment`, `career_history` | Preserve history on firing; no wage after termination | hiring, promotion, unemployment, final pay |
| Health | `HealthService`; conditions/treatment/lifestyle | Person, Time, Finance | `health_conditions`, `treatments` | No treatment on dead person; explicit inability to pay | recovery, chronic disease, mortality boundaries |
| Finance | `LedgerService`; accounts/transactions/postings/debt | Person, Time | balanced ledger tables, `debts` | Roll back unbalanced/overflow transactions | double entry, interest, bankruptcy, inheritance |
| Assets | `AssetService`; typed owned assets/loans | Person, Finance, Time | `assets`, `asset_valuations` | Transfer only after funds/lien validation | purchase/sale, depreciation, maintenance, estate |
| Business | `BusinessService`; firm/employees/cash flow | Career, Finance, Assets, NPC | `businesses`, `business_employees` | Isolate business and personal accounts | profit/loss, payroll failure, succession |
| World | `WorldService`; locations/institutions | Identity, Time | `locations`, `institutions` | Missing institution blocks action, not save load | opportunity availability, regional cost |
| Death/estate | `EstateService`; estate/heir/will | Person, Family, Finance, Assets | `estates`, `inheritance_transfers` | Atomic settlement or explicit pending legal decision | debts, no heir, business heir, generation continuity |
| Chronicle | `ChronicleService`; structured entries | All domains through effects | append-oriented `chronicle_entries` | Never lose committed event; paginate retention | ordering, references, legacy import |
| Save/cloud | `SaveService`; revisions/migration/outbox | All repositories | SQLite metadata and migration tables | Backup before migration; conflict requires policy | crash recovery, rollback, hash preservation |

## 11. Effect pipeline

All domain mutations use typed commands and typed effects. Effects are data, not arbitrary script execution:

```text
Command → validate → reserve time/money → domain effects
        → derived effects → chronicle → scheduled follow-ups
        → pending decisions → invariant checks → transaction commit
```

Effect handlers must be deterministic, idempotent within the command, and ordered by a documented priority. Examples include attribute adjustment, ledger posting, relationship adjustment, enrollment progress, condition application, asset transfer, and chronicle append. Content cannot call SQL, file APIs, network APIs, or Godot nodes.

## 12. Persistence architecture

### Metadata

Every v2 save records:

- save ID and monotonically increasing revision;
- schema, rules, content, and bridge protocol versions;
- world tick and deterministic RNG stream states;
- creation source and legacy source version/hash where available;
- last committed command IDs in a bounded idempotency table;
- invariant-check summary and migration history.

### Data categories

- **Normalized authoritative records:** people, relationships, education, jobs, health, finance, assets, schedules.
- **Append-oriented records:** ledger postings, chronicle, estate history, migration history.
- **Derived/read models:** dashboard summaries and family-tree projections; rebuildable and never authoritative.
- **Portable export:** versioned snapshot plus content manifest and integrity checksum, imported as a new save.

### Transaction policy

One command and all its effects commit in one transaction. Long NPC batches use internal deterministic savepoints/chunk processing but expose only committed tick boundaries. Backup occurs before migrations and on a configurable safe schedule, never on every frame. `VACUUM INTO` remains a candidate for legacy/desktop backups; Android alternatives must be validated.

## 13. Save migration

```mermaid
flowchart LR
    V1[Read-only legacy v1 copy] --> Inspect[Verify schema and invariants]
    Inspect --> Map[Map character, spouse, heirs, gold, items, chronicle, RNG]
    Map --> V2[New v2 database]
    V2 --> Validate[Validate balances, references, age, pending event]
    Validate -- fail --> Reject[Delete only incomplete new copy; retain v1]
    Validate -- pass --> Commit[Mark migration complete and retain original]
```

The importer preserves legacy event text and IDs where possible. Gold becomes an opening ledger transaction, not a fabricated month of wages. Lightweight heirs become NPCs with an explicit `imported_limited_history` marker; unknown parents, schools, employers, and health histories remain unknown rather than invented. A pending legacy event retains its event ID, eligible choices, and outcome definitions through a compatibility content pack.

## 14. Determinism and replay

Use named RNG streams derived from the persisted world seed and stable domain keys. Candidate streams include `player_event`, `npc_lifecycle`, `world_generation`, and `gameplay_check`. Presentation uses an unrelated local random source.

A replay artifact contains initial save/export, ordered commands, content/rules versions, and expected tick hashes. The hash covers authoritative records in canonical order, not timestamps, diagnostic durations, object addresses, or UI state. Tests compare:

- one year in twelve separate commands versus one uninterrupted macro;
- one background batch versus multiple bounded chunks;
- Windows versus Android exports for the same fixture;
- save/reload at every pending-decision boundary;
- legacy CLI versus Godot bridge for legacy commands.

## 15. Security and local trust boundaries

- Content and save imports are untrusted input; validate sizes, versions, IDs, numeric ranges, and reference counts.
- Do not deserialize arbitrary Godot objects or execute scripts from saves/content packs.
- Keep SQL inside repositories with bound parameters.
- Do not place tokens, provider secrets, or credential material in saves, logs, DTOs, or Godot resources.
- Offline entitlements are signed/platform-verified caches with expiry/grace semantics; failure only disables optional entitlements, never core play.
- Cloud payloads require authentication, revision metadata, and explicit conflict policy; design remains later-phase.
- Local single-player saves cannot be made cheat-proof; prioritize integrity and recovery rather than intrusive DRM.

## 16. Performance strategy

1. Schedule due work rather than iterating every NPC every frame or every month.
2. Use active/relevant/background/historical representations defined in the NPC specification.
3. Maintain indexes for due schedules, household members, relationships, employment, and chronicle pagination.
4. Return selected view models and pages rather than full-world snapshots.
5. Write incremental domain records; avoid full event-log rewrite for every action.
6. Precompute deterministic background cohort parameters without losing stable NPC identity.
7. Pool UI list items and avoid rebuilding large family trees per frame.
8. Yield between deterministic work chunks for responsiveness, preserving identical final results.
9. Record timings, database growth, NPC counts, allocations, and platform/build metadata.
10. Profile before selecting Rust for additional work; the bridge itself can become the bottleneck.

## 17. Failure recovery

| Failure | Required behavior |
|---|---|
| Native library unavailable | Show unsupported-build diagnostic; never silently switch to GDScript rules. |
| Invalid command/choice | Reject with stable error; no costs or RNG advancement unless specified before validation. |
| App killed before commit | Reopen prior committed revision; safe retry with same command ID. |
| App killed after commit before UI result | Recover result/effects by command ID; do not reapply. |
| Corrupt save | Preserve file, attempt read-only diagnostics, offer known-good backup. |
| Migration failure | Leave original untouched; incomplete target cannot be marked valid. |
| Database full/locked | Roll back, preserve state, show actionable storage/retry message. |
| Optional service offline | Continue local play; queue only explicitly supported sync/outbox work. |
| Invariant failure | Stop time advancement, retain forensic copy, do not autosave over last known-good state. |

## 18. Architecture acceptance criteria

The architecture is validated only when a prototype demonstrates:

- one authoritative command path and no GDScript gameplay fallback;
- legacy fixture parity and pending-decision reload;
- idempotent command retry and stale-revision rejection;
- Windows and Android native load/save/reopen;
- deterministic twelve-tick and macro-year equivalence;
- transaction recovery around forced termination;
- copy-on-write v1 import with original hash preservation;
- measured performance on named devices;
- old Tauri application and saves still usable.

Until then, this document is the target design, not a statement of shipped capability.
