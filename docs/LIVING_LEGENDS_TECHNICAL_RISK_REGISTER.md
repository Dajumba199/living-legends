# Living Legends — Technical Risk Register

Status: proposed risks and controls for the Godot/full-life-simulation program
Risk states: `OPEN`, `MITIGATING`, `ACCEPTED`, `CLOSED`
Severity reflects potential impact, not probability

## 1. Highest-priority exposure

The largest risk is not rendering or UI. It is building years of content on top of an unproven native/mobile/persistence boundary and a nondeterministic world scheduler. Android native integration, legacy save safety, deterministic batching, and transaction recovery must be proven before broad migration.

No risk below is marked closed by this documentation assignment.

## 2. Register

| ID | Risk and evidence | Severity / likelihood | Control and required evidence | Trigger / stop condition | Owner / phase | State |
|---|---|---|---|---|---|---|
| R01 | No Godot project, runtime, or native bridge exists. Treating design as migration would overstate progress. | Critical / certain if unmanaged | Keep docs/prototype separate; only disposable saves; explicit phase approval. | Any request to delete/replace legacy before gates pass. | Tech lead / 0–2 | `OPEN` |
| R02 | Rust GDExtension, bundled SQLite, and Android ABI/NDK packaging may fail or require platform-specific changes. | Critical / medium | Phase 1 physical-device proof for debug/release, all supported ABIs, app-private DB reopen. | Native load fails outside editor or requires unapproved engine fork. | Native+Android / 1 | `OPEN` |
| R03 | Godot/Rust binding compatibility and version upgrades can break native loading. | High / medium | Pin Godot/binding versions; compatibility matrix; clean-install tests; avoid automatic upgrades. | Update without bridge fixture/package tests. | Native / 1,12 | `OPEN` |
| R04 | Legacy v1 import may overwrite or semantically alter saves. | Critical / medium | Copy-on-write, original hash, backup, read-only importer, incomplete-target marker, restore drill. | Any in-place production migration or original hash mismatch. | Persistence / 3 | `OPEN` |
| R05 | Unknown spouse/heir history may be fabricated during migration, corrupting genealogy/chronicle. | High / high if unmanaged | `imported_limited_history`; preserve unknowns; fixture review of every mapped field. | Import requires guessed parents, jobs, dates, or detailed events. | Domain+persistence / 3 | `OPEN` |
| R06 | Annual-to-monthly migration may duplicate wages/costs or change legacy outcomes. | Critical / medium | Legacy compatibility commands; opening balances; no replay of annual obligations as twelve new ones; golden traces. | Legacy fixture net worth/chronicle differs without documented mapping. | Simulation / 3–4 | `OPEN` |
| R07 | Hash iteration, parallelism, or content ordering may make NPC outcomes irreproducible. | Critical / high | Canonical sorting, named RNG streams, pure functions, tick hashes, first-divergence diagnostics. | Same fixture/commands produce different canonical hash. | Simulation / 4–5 | `OPEN` |
| R08 | Work budgets may skip or reorder due NPC transitions under load. | Critical / medium | Budgets only yield/resume at canonical keys; batch/chunk equivalence tests; no time-based outcome cutoff. | Slow device changes world results or marks undone work complete. | Simulation / 5,12 | `OPEN` |
| R09 | Background tier promotion/demotion may reroll identity, job, partner, or health. | High / medium | Canonical compact state; tier round-trip fixtures; provenance for derived detail. | Canonical field changes solely because tier changed. | NPC domain / 5 | `OPEN` |
| R10 | NPC schedules, relationships, chronicle, and historical records may grow without bound. | High / high | Normalized/paged storage, retention tiers, indexes, growth soak reports, soft ambient population caps. | Growth remains linear in low-value detail after retention policy or exceeds approved budget. | Persistence+performance / 5,12 | `OPEN` |
| R11 | Full-state snapshots and full event-log rewrites already exist and will not scale to dynasties. | High / high | Paged DTOs, incremental writes, append/chunked chronicle, measured bridge/save costs. | Ordinary action serializes/rewrites the whole world or misses latency budget. | Architecture / 3,12 | `OPEN` |
| R12 | Godot and Rust DTOs may drift and silently misread commands/results. | High / medium | Versioned protocol, contract fixtures, stable error codes, generated bindings where justified, unknown-field policy. | Bridge accepts incompatible protocol without explicit version negotiation. | Native / 1–4 | `OPEN` |
| R13 | Double taps, lifecycle retries, or cloud retries may apply commands twice. | Critical / medium | Command IDs, expected revisions, idempotency records, one writer, transactional result lookup. | Duplicate wage/purchase/birth/inheritance under retry test. | Application / 2–4 | `OPEN` |
| R14 | App death after DB commit but before UI acknowledgement may confuse or duplicate actions. | Critical / medium | Recover by command ID/revision; committed tick boundaries; forced-termination matrix. | Last committed action disappears or reapplies after restart. | Android+persistence / 1–3 | `OPEN` |
| R15 | Pending decisions may reroll or lose participants after save/reload. | High / medium | Persist exact instance, definition version, participants, choices, and drawn context. | Reload changes offered choices/outcome context without a defined cancellation. | Events / 2–4 | `OPEN` |
| R16 | Current direct core boundaries can panic or permit invalid succession if callers bypass desktop validation. | High / medium | Core-level checked choice lookup and lifecycle preconditions before multi-frontend exposure. | Invalid direct command panics or commits illegal state. | Core / 2 | `OPEN` |
| R17 | The browser localStorage simulation diverges from Rust; another frontend could deepen rule drift. | High / certain if reused | Rust remains sole authority; label legacy preview; no port of preview rules into Godot. | New UI calculates outcomes or uses localStorage as production authority. | Product+frontend / 0–2 | `OPEN` |
| R18 | Relationship and family graphs may contain duplicate pairs, ancestry cycles, or contradictory states. | High / medium | Canonical keys, typed temporal edges, transaction invariants, property tests. | Cycle/duplicate/contradictory edge commits. | Social domain / 6 | `OPEN` |
| R19 | Ledger mistakes may create money, duplicate inheritance, or mix personal/business funds. | Critical / medium | Balanced postings, checked integers, reversing entries, account ownership, estate/property tests. | Unbalanced transaction or unreconciled balance reaches commit. | Finance / 8–10 | `OPEN` |
| R20 | Estate settlement may be partial, repeated, or continue macro-time without heir decision. | Critical / medium | Atomic estate state machine, idempotent transfers, mandatory macro interruption, no-heir/debt fixtures. | Death auto-continues, duplicate transfer, or estate remains half-active. | Generations / 9 | `OPEN` |
| R21 | Event/effect content may create cycles, unreachable content, invalid references, or repetitive crises. | High / high | Registry validation, effect depth/count limits, cooldowns, original-content fixtures, repetition telemetry. | Invalid pack loads silently or soak shows runaway effect recursion. | Content+tools / 4,11 | `OPEN` |
| R22 | Many disconnected menus could satisfy feature names without coherent play. | High / high | Cross-domain vertical slices and consequence acceptance tests before content volume. | New screen has no shared commands/effects or only edits isolated stats. | Product+design / all | `OPEN` |
| R23 | Mobile memory, thermal throttling, and low storage may make long saves unusable. | High / medium | Early physical-device tests, compact NPC state, paging, archive policy, low-storage recovery, thermal soak. | OOM, unrecoverable full DB, or sustained device-specific divergence. | Android+performance / 1,12 | `OPEN` |
| R24 | SQLite dependency advisory and old native dependencies may be carried into Godot. | High / medium | Separate approved dependency upgrade and audit; lockfile/advisory evidence before release. | Release build contains unresolved known vulnerable dependency without accepted rationale. | Dependencies / 0,12 | `OPEN` |
| R25 | Windows Godot packaging may omit DLLs, write to incorrect paths, or fail under restricted permissions. | High / medium | Clean-machine packaged tests, correct app-data paths, backup restore, limited-user test, diagnostics. | Editor works but packaged build cannot load/write/restore. | Windows / 1,12 | `OPEN` |
| R26 | Desktop tests remain unexecuted in the prior audit environment, leaving Tauri fallback gaps. | Medium / medium | GTK-provisioned test run and packaged launch/restart/backup checks. | Fallback is claimed verified without those results. | Desktop / 0 | `OPEN` |
| R27 | Cloud sync may overwrite newer local lives or become mandatory for offline play. | Critical if enabled / medium | Optional outbox/revisions, explicit conflict policy, local-first commit, offline equivalence tests. | Network/login required for core command or silent last-write-wins data loss. | Cloud / 13 | `OPEN` |
| R28 | IAP entitlement/network failure may block saves, succession, or alter simulation outcomes. | High if enabled / medium | Cosmetic-only optional entitlements, safe cache/fallback, simulation hashes exclude purchases. | Paid content changes stats/RNG/time or offline core differs. | Platform+product / 13 | `OPEN` |
| R29 | Secrets or provider payloads may leak into logs, saves, Godot resources, or diagnostics. | Critical / medium | Secret-free DTOs/logs, platform credential storage, redaction tests, no credential files in repo. | Token/credential material appears in artifact or diagnostic output. | Security / 1–13 | `OPEN` |
| R30 | Save/content imports may exploit unsafe deserialization or excessive sizes. | High / medium | Size/depth/reference limits, typed schemas, no executable content, transactional import, fuzz tests. | Import executes script/SQL or exhausts memory before validation. | Security+persistence / 3 | `OPEN` |
| R31 | Godot UI may show stale revision or allow conflicting commands during long work. | High / medium | Revision-bound views, command state machine, pending-decision coordinator, busy/progress states. | UI confirms stale costs or submits concurrent writers. | Godot / 2–5 | `OPEN` |
| R32 | Accessibility/touch omission can make the Android port technically functional but unusable. | Medium / medium | Shared responsive theme, scalable text, touch/keyboard tests, reduced motion, safe areas. | Critical action requires hover, tiny target, or animation completion. | UX / 2,11–12 | `OPEN` |
| R33 | Performance assumptions may drive premature Rust rewrites or excessive native complexity. | Medium / medium | Profile same scenarios across boundary; keep core pure; optimize scheduling/query/DTO first. | Optimization lacks before/after trace and correctness replay. | Architecture / all | `OPEN` |
| R34 | Proprietary reference material could create legal/content risk. | High / low if controlled | Original writing/code/assets/database, license records, genre-level comparisons only. | Copied text/assets/event tables or confidential reverse-engineered data proposed. | Content+legal / 11 | `OPEN` |
| R35 | Feature breadth may exceed team capacity and prevent any coherent release. | High / high | Phase gates, businesses/cloud/IAP deferrable, complexity review, vertical slices. | Core loop remains unstable while later-phase features are started. | Product+tech lead / all | `OPEN` |

## 3. Required stop conditions

Stop expansion and return to the owning phase if any of these occurs:

1. Original legacy save bytes change during import.
2. Identical commands produce different canonical outcomes across supported platforms or chunk sizes.
3. A command commits twice under retry.
4. A pending decision rerolls or loses valid choices after reload.
5. An unbalanced financial transaction commits.
6. Death/estate/succession continues with partial or duplicated transfers.
7. A native/Godot editor-only success is presented as packaged-device proof.
8. A work/performance budget changes authoritative outcomes.
9. Cloud or IAP becomes necessary for core offline progression.
10. The legacy application is deleted or made unrecoverable before explicit replacement approval.

## 4. Validation register

| Claim | Current evidence | Classification | Next proof |
|---|---|---|---|
| Rust non-Tauri tests | 76 release tests passed at audited baseline | `IMPLEMENTED` at baseline | Repeat after any code/schema change |
| Frontend TypeScript/build | Passed from hash-verified identical tracked source | `IMPLEMENTED` at baseline | CI/package rerun when changed |
| Desktop GTK tests | Environment lacked GTK development libraries | `UNVERIFIED` | Run two tests in provisioned environment |
| Packaged Windows Tauri behavior | Configuration/source inspected; full packaged lifecycle not proven | `UNVERIFIED` | Clean-machine launch/restart/restore |
| Godot runtime integration | No project/files or runtime session | `MISSING` | Phase 1 bridge spike |
| Godot Windows native package | Not attempted | `UNVERIFIED` | Debug/release clean-machine package |
| Godot Android native package | Not attempted | `UNVERIFIED` | Physical-device ABI/database/lifecycle tests |
| SQLite at dynasty scale | Current small-save transactions verified only | `UNVERIFIED` | 100-year/five-generation growth and latency soak |
| NPC determinism | No NPC scheduler exists | `MISSING` | Batch/chunk/platform canonical hash suite |
| Save v1 → v2 migration | No v2 importer exists | `MISSING` | Read-only/copy-on-write fixture matrix |
| Browser/Rust parity | Source demonstrates divergent rules | `UNVERIFIED` / known divergence | Remove parity claim or use shared authority |
| Cloud synchronization | Contracts only | `PLACEHOLDER` | Later revision/conflict/offline suite |
| IAP | None found | `MISSING` | Later platform/entitlement/offline suite |
| Performance budgets | Proposed targets only | `UNVERIFIED` | Named-device measurements with build metadata |

## 5. Risk review cadence

Review the register at every phase gate and whenever a schema, Godot version, Rust binding, SQLite dependency, target ABI, content format, or platform service changes. A risk can close only with reproducible evidence, not because its phase ended.

Each closed risk should link to:

- commit/build and exact platform versions;
- test/fixture identifiers and results;
- reference device/hardware where relevant;
- residual limitation and rollback path;
- explicit approver for any accepted residual risk.

## 6. Architecture decision reversal criteria

The Godot + Rust GDExtension recommendation must be reconsidered if Phase 1 cannot meet native/package/persistence gates after a bounded, documented investigation. Reconsideration compares:

- pure GDScript using the same command fixtures;
- revised native packaging/binding versions;
- retained Tauri as the supported shell;
- any other option explicitly approved at that time.

It must not automatically trigger a separate simulation service, mass rewrite, deletion of Rust, or production-save migration. Those are new decisions requiring their own evidence and approval.

## 7. Residual design risks accepted by the specification

The following are intentional boundaries, provided tests confirm them:

- fixed 360-day calendar initially, for migration simplicity;
- monthly canonical ticks and four action slots, rather than real-time NPC simulation;
- compact deterministic background simulation rather than full detail for every distant NPC;
- no mandatory 3D world;
- local single-player saves prioritized for integrity/recovery rather than cheat-proofing;
- businesses, cloud, and IAP deferred behind the coherent core;
- old Tauri code retained during migration even though it increases short-term maintenance surface.

These boundaries reduce risk only while they remain explicit and tested. They must not become hidden feature claims.
