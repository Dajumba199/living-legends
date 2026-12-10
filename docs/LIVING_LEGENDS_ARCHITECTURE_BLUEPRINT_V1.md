# Living Legends Architecture Blueprint V1

**Audit date:** 2026-12-10  
**Audited baseline:** `a289b3380b73846870898c4244dd634dd4c8da1b` (`main`)  
**Audit branch:** `feature/phase3-architecture-audit`  
**Product direction:** 2D, single-player life simulation with deterministic saves and future generational play  
**Document purpose:** Separate the verified repository architecture from the proposed target architecture. This document does not authorize a Godot migration or a large feature implementation.

## 1. Evidence and status rules

Every current-state finding uses one of these classifications:

- **VERIFIED** — confirmed directly in source, configuration, Git state, or an executed check.
- **INFERRED** — a reasoned architectural conclusion that still requires runtime or product validation.
- **UNKNOWN** — evidence is unavailable in this environment.
- **NOT IMPLEMENTED** — the audited tree contains no implementation of the stated capability.
- **NEEDS VALIDATION** — an implementation or configuration exists, but the required runtime, platform, scale, or failure-mode check has not passed.

Source references identify the baseline under audit. Later commits must revalidate line numbers and conclusions. Existing design documents were treated as secondary evidence when they conflicted with source.

### Scope limits

- **VERIFIED:** A fresh clone was clean at the baseline. Remote `main` and `backup/pre-phase3-sync-2026-12-10` both pointed to the baseline when checked.
- **UNKNOWN:** The Windows working copy at `E:\living-legends`, including unpushed commits and two reportedly modified generated schema files, was not accessible. No local Windows change was discarded or incorporated.
- **VERIFIED:** In the fresh clone, `desktop-schema.json` and `windows-schema.json` are byte-identical, with SHA-256 `22a59fe7bec70a30c0c1f20bd5bf5f0bf0ad48ab8b9d69247284fa3ec2b0b106`. No `.gitattributes` exists at the baseline.
- **UNKNOWN:** A Windows-only line-ending difference cannot be confirmed or refuted by the fresh Linux clone. No schema content or line-ending policy is changed by this audit.
- **NOT IMPLEMENTED:** No dedicated BitLife reverse-engineering or research artifact exists in the audited `main` tree. `README.md` contains only a high-level inspiration statement. BitLife mapping in this blueprint is therefore an original architectural comparison, not an analysis of proprietary materials.

## 2. Executive architecture verdict

**VERIFIED:** Living Legends already has a sound dependency direction for a small offline life simulator. `game-core` is a deterministic Rust simulation library; `game-storage` owns SQLite; `game-cli` and the Tauri desktop package compose those libraries; `game-cloud` contains provider-neutral contracts only. The workspace declaration is in `Cargo.toml:1-17`, and the purity boundary is explicit in `crates/game-core/src/lib.rs:1-26`.

**VERIFIED:** The repository contains a real playable core loop, not only a visual mock-up. Character creation, profile state, annual advancement, event selection, choice consequences, saving, loading, purchases, death, and basic succession are implemented across `game-core`, `game-storage`, `game-cli`, and `DesktopService`.

**INFERRED:** The best near-term strategy is to harden this vertical slice before adding broad life-simulation systems. The main architectural risks are not a lack of crates; they are divergent browser behavior, unverified desktop/platform paths, stale documentation, a vulnerable SQLite dependency, shallow domain mechanics, and save/IPC costs that will grow with long histories.

**Proposed design:** Retain React + Tauri 2 for the current text/UI-heavy 2D product. Keep Godot 4 as a later presentation option only if animated scenes, camera work, or engine tooling become central enough to justify a new UI stack and Rust boundary.

## 3. Verified current architecture

### 3.1 Workspace and dependency boundaries

```text
React 19 + TypeScript + Vite 6
              | Tauri commands / DTO snapshots
              v
living-legends-desktop ----> game-core
              |                  ^
              v                  |
         game-storage -----------+
              |
              v
       bundled SQLite

game-cli ----------------> game-core + game-storage
game-cloud: independent provider/auth contracts; no live provider
```

| Area | Status | Repository evidence | Responsibility and boundary |
|---|---|---|---|
| `game-core` | VERIFIED | `crates/game-core/src/lib.rs`, `Cargo.toml` | Owns serializable simulation state and rules. Depends on Serde and UUID, not SQLite, UI, networking, or an async runtime. |
| `game-storage` | VERIFIED | `crates/game-storage/src/connection.rs`, `repository.rs`, `migrations.rs` | Owns SQLite configuration, schema migrations, relational mapping, saves, and backup. |
| `game-cloud` | VERIFIED | `crates/game-cloud/src/lib.rs:1-71` | Defines cloud/auth DTOs, errors, sync states, and async traits. It does not implement a provider. |
| `game-cli` | VERIFIED | `crates/game-cli/src/lib.rs`, `tests/cli.rs` | A real terminal consumer of core and storage with testable `BufRead`/`Write` loops. |
| Desktop backend | VERIFIED | `apps/desktop/src-tauri/src/lib.rs:118-301` | `DesktopService` composes repository and core operations; Tauri handlers serialize access through `Mutex<Connection>`. |
| Desktop frontend | VERIFIED | `apps/desktop/src/App.tsx`, `api/gameApi.ts`, `types/game.ts`, `components/` | React screen orchestration, DTO duplication, command invocation, localization, and a separate browser preview. |
| CI | VERIFIED | `.github/workflows/ci.yml:1-59` | Ubuntu/Windows matrix for frontend checks, formatting, Clippy, debug tests, and release tests. Feature-branch pushes alone do not trigger it; `main` pushes and pull requests do. |

**INFERRED:** The reported module “import cycles” in the Graphify report are mostly Rust module/re-export relationships, not evidence of workspace dependency cycles. The workspace dependency direction remains acyclic at package level.

### 3.2 Current simulation unit

**VERIFIED:** `GameState` in `crates/game-core/src/state.rs:23-44` is the complete persisted unit for one save: one `Character`, one small `World`, `GameCalendar`, `RngState`, an ordered `Vec<LifeEvent>`, and an optional pending event ID. This is single-character simulation, not a multi-NPC world.

**VERIFIED:** `World` in `crates/game-core/src/world.rs` stores only a name, seed, and generation version. `GameCalendar` in `calendar.rs:1-55` uses 30-day months and 360-day years with saturating year arithmetic.

### 3.3 Current lifecycle and command flow

**VERIFIED:** The implemented annual flow is:

1. A UI or CLI creates `GameState::new`; `Character::new` assigns a random UUID while the simulation RNG receives the supplied or time-derived world seed.
2. `SaveRepository::create_save` writes the full state in one SQLite transaction.
3. A load reconstructs the full `GameState`, including pending event and RNG state.
4. `age_one_year` refuses to advance a dead character or bypass a valid pending event.
5. A normal year advances calendar and age, changes health, applies annual economy, ages heirs, evaluates mortality, and selects at most one eligible event.
6. The desktop service saves the advanced state before returning a full snapshot and delta.
7. `choose_option` validates the pending event, choice bounds, and affordability, then `apply_choice` applies deterministic outcomes and appends chronicle entries.
8. The desktop service saves again and returns the new snapshot.

Primary evidence: `crates/game-core/src/life.rs:1325-1640`, `crates/game-storage/src/repository.rs:52-133`, and `apps/desktop/src-tauri/src/lib.rs:132-300`.

**VERIFIED:** `apply_choice` indexes the choice array directly at `life.rs:1419-1426`. The desktop boundary checks bounds first, but direct core callers can panic on an invalid index. This is a core API robustness gap, not evidence that the current desktop path is vulnerable to the same panic.

**VERIFIED:** `succeed` itself does not require the parent to be dead (`dynasty.rs:53-87`). The current UI exposes succession from the memorial flow, but the domain invariant is not enforced by the core function or desktop service.

## 4. Domain audit

| Domain | Status | Verified current implementation | Missing or constrained behavior |
|---|---|---|---|
| Character and progression | VERIFIED | `Character` stores identity, species, age, health, gold, alive state, profession, attributes, skills, traits, inventory, spouse, and children (`character.rs:25-65`). | **NOT IMPLEMENTED:** XP, levels, classes, ability-score checks, and a general progression system. Attributes are persisted but do not materially drive current event mechanics. |
| Events and decisions | VERIFIED | `life.rs` contains 28 static `GameEvent` entries. Eligibility covers age, alive state, required/excluded traits, repeatability, history, and cooldown. | **NOT IMPLEMENTED:** External content packs, weighted tags, conditional effect graphs, skill/attribute checks, authored activity scheduling, and content schema validation. |
| Relationships and family | VERIFIED | Spouse is a name; children are lightweight heirs; marriage, birth, aging, and succession are implemented (`character.rs`, `dynasty.rs`, selected life events). | **NOT IMPLEMENTED:** NPC identity/state, relationship values, breakup/divorce, parenting actions, siblings, extended family, friend networks, and family AI. |
| Career | VERIFIED | A profession string can be set by outcomes; annual wages use a five-profession table plus odd jobs and pension (`life.rs:1535-1566`). | **NOT IMPLEMENTED:** Job applications, qualifications, promotions, performance, firing, unemployment, workplaces, and career-specific activity loops. |
| Education | VERIFIED | Some events grant knowledge or other skills. | **NOT IMPLEMENTED:** Schools, enrollment, tuition, courses, grades, graduation, credentials, and education prerequisites. |
| Health and mortality | VERIFIED | Annual drift/recovery/jitter, event health deltas, fatal outcomes, old-age mortality, and guaranteed death at 120 exist (`life.rs:1351-1443`, `1521-1533`, `1621-1627`). | **NOT IMPLEMENTED:** Diagnoses, chronic conditions, treatment plans, doctors, hospitals, insurance, disability, and detailed causes of death. |
| Economy | VERIFIED | Annual wages, living costs, hardship health loss, event gold deltas, and purchases mutate gold with saturation/clamping where implemented. | **NOT IMPLEMENTED:** Debt, interest, taxes, banking, rent agreements, salaries by career progression, business ownership, and transaction ledger. |
| Assets and shop | VERIFIED | Eight static items have price, age, repeatability, health, skill, and trait effects (`shop.rs:48-200`). A small house is inventory plus a `Landowner` trait. | **NOT IMPLEMENTED:** Asset valuation, maintenance, mortgages, sale, rental income, depreciation, property location, and a real-estate market. |
| Generational play | VERIFIED | Eldest-heir succession transfers half the gold, one-third of positive skills, traits except `Married`, inventory, and remaining siblings (`dynasty.rs`). | **NEEDS VALIDATION:** Multi-generation balance, identity/history semantics, inheritance legality, long-run performance, and enforcement of death before succession. |
| Save/load | VERIFIED | Three embedded migrations, `SAVE_VERSION = 1`, checked conversions, transactional create/save/load, pending-event persistence, and `VACUUM INTO` backup. | **NEEDS VALIDATION:** Automated crash/power-loss fault injection, concurrent writer behavior, restore drills on release packages, and very long dynasty saves. |
| Cloud | NOT IMPLEMENTED | Contracts and DTOs exist in `game-cloud`. | No provider, authentication service, sync runtime, backend, persisted revision counter, conflict resolver, encryption protocol, or cloud integration test. |
| Windows | NEEDS VALIDATION | Windows data directory uses `LOCALAPPDATA/LivingLegends`; override is `LIVING_LEGENDS_DATA` (`apps/desktop/src-tauri/src/lib.rs:387-407`). CI includes Windows. | No fresh Windows launch, installer, packaged binary, signing, upgrade, or uninstall test was performed in this audit. Bundling is disabled. |
| Android | NOT IMPLEMENTED | `run` has `#[cfg_attr(mobile, tauri::mobile_entry_point)]` at `lib.rs:482`. | No Android project, Gradle configuration, manifest, SDK/NDK validation, APK, sandbox-path integration, device test, or mobile UI validation was found. |
| Frontend integration | VERIFIED | Ten Tauri commands wrap `DesktopService`; DTO snapshots cross the IPC boundary. | **NEEDS VALIDATION:** Frontend has no automated test script or checked-in `*.test.*`/`*.spec.*` files; command contract and UI lifecycle tests are absent. |
| Browser preview | VERIFIED | `api/gameApi.ts:95-744` implements a localStorage fallback. | It is not the Rust engine: 11 preview events, a 32-bit LCG, no annual economy/recovery/heir aging/cooldowns, incomplete item effects, and simplified succession. Browser success cannot prove desktop parity. |

## 5. Character model: current and target

### Current implementation

**VERIFIED:** The character model is a single aggregate with string-keyed attributes and skills, a trait set, inventory rows, an optional spouse name, and lightweight heirs. This is easy to serialize and sufficient for the current static events. It does not provide stable typed domains for ability scores, relationships, institutions, assets, or NPC references.

### Proposed target design

Keep `GameState` as the deterministic root, but divide new mechanics into explicit subdomains rather than adding more string-keyed fields indiscriminately:

- `CharacterIdentity`: stable ID, name, species, birth data, generation, and predecessor ID.
- `VitalState`: age, alive state, health, conditions, and mortality modifiers.
- `Progression`: typed ability scores, skills, XP, level, class/profession, and education credentials.
- `SocialState`: stable NPC IDs and relationship records; spouse and children become references, with lightweight projections retained for UI if useful.
- `EconomicState`: liquid gold, accounts, debts, income sources, expenses, and owned asset IDs.
- `LifeTimeline`: append-only domain events with stable sequence, year, type, and structured payload references.

Introduce these only when a roadmap milestone needs them. Do not rewrite the working `Character` aggregate speculatively. Each migration must preserve current saves or explicitly reject unsupported versions with a recoverable error.

## 6. Event, decision, and content engine

### Current implementation

**VERIFIED:** Events and choices are Rust static data. `pick_event` scans all events, filters with `is_eligible`, then selects uniformly through the persisted RNG. Choices have fixed outcomes; there is no dice check. A pending event ID is persisted so a save cannot skip a decision by reloading.

**INFERRED:** Linear scans are appropriate for 28 events and the current chronicle sizes. They should be measured, not “optimized,” before content volume justifies indexing.

### Proposed target pipeline

```text
Command requested
  -> validate state and command
  -> gather eligible content
  -> consume deterministic RNG only when required
  -> materialize pending decision
  -> persist decision before presenting it
  -> validate selected option
  -> resolve optional deterministic check
  -> apply an ordered consequence list
  -> append domain/chronicle records
  -> save atomically
  -> return a UI projection plus a structured delta
```

The target content definition should separate stable IDs and mechanics from localized prose. It should support age/trait/relationship/career/education prerequisites, weights, cooldowns, once-per-life flags, and ordered effects. A loader must reject duplicate IDs, missing references, invalid ranges, impossible choices, and unknown effect types before content reaches play.

For the approved D&D direction, add a `CheckSpec` only as a later content feature: ability/skill reference, difficulty, modifiers, and success/failure effect branches. A single core dice service must consume `RngState`, return the full roll breakdown, and persist the resulting decision. The browser must never substitute another random algorithm for an authoritative check.

## 7. Deterministic RNG and replay contract

**VERIFIED:** `RngState` implements SplitMix64 with one `u64` state and a diagnostic step counter (`rng.rs:11-81`). The state and steps are persisted. Storage tests cover deterministic continuation after reload.

**VERIFIED:** Same seed does not imply byte-identical new saves: `Character::new` uses `Uuid::new_v4`, and save IDs/timestamps are also generated outside the simulation RNG. This does not invalidate deterministic event continuation, but it prevents naive whole-save byte comparison.

**VERIFIED:** The browser preview uses `(state * 1664525 + 1013904223) >>> 0`, not SplitMix64 (`gameApi.ts:408-413`). Preview outcomes therefore cannot serve as deterministic desktop fixtures.

**Proposed design:** Define determinism at the simulation-command level: normalized initial state + ordered commands + content version must produce the same normalized final state and chronicle. Exclude UUIDs, wall-clock metadata, and database row order from that comparison. Record content/rules version alongside saves before mechanics can change underneath an existing pending event. Never consume RNG for rejected commands or presentation-only behavior.

## 8. Persistence and data ownership

### Current implementation

**VERIFIED:** SQLite is bundled through `rusqlite`. Connections use WAL, `foreign_keys=ON`, `synchronous=FULL`, and a five-second busy timeout (`connection.rs:14-35`). Migrations `0001` through `0003` run transactionally and cover the base schema, pending events/index cleanup, and dynasty state.

**VERIFIED:** `save_state` deletes and reinserts character, world, simulation, and all life-event rows in one transaction (`repository.rs:73-105`). `write_state_tables` rewrites the complete event log (`repository.rs:333-448`). `load_save` reconstructs the full state and updates last-played time.

**INFERRED:** Full-snapshot persistence is simple and robust for the current small state, but save work grows with chronicle length. Full snapshots returned through Tauri IPC also grow with history. This is acceptable until measured thresholds are exceeded; append-only event persistence and paged chronicle projections are the likely later optimizations.

### Proposed target design

- Keep `game-storage` as the sole owner of SQLite transactions and schema.
- Add repository-level command integration tests before changing write strategy.
- Add monotonic local revision and content/rules version only when sync or content compatibility requires them.
- Move chronicle writes to append-only storage only after a benchmark demonstrates need; retain atomic state plus event commitment.
- Add paged chronicle DTOs before very long histories make full-snapshot IPC a measured UI problem.
- Keep backup and restore as separate operations and test restoration into a new data directory.

## 9. Cloud architecture

**VERIFIED:** `CloudSaveProvider` and `AuthProvider` define upload, download, metadata, deletion, and user lookup contracts. `CloudSave` includes local/cloud revisions in its DTO.

**NOT IMPLEMENTED:** Those revisions are not persisted by `game-storage`; no runtime invokes the traits; no provider or authentication backend exists. Offline play does not depend on `game-cloud`.

**Proposed design:** Defer cloud until local save correctness and platform releases are stable. A future sync service should sit above storage, use opaque versioned payloads, compare monotonic revisions and content hashes, preserve conflicting copies, and never silently overwrite newer local state. Authentication, encryption, provider selection, cost, and operational ownership require a separate approved design and current provider validation.

## 10. Godot 4 versus React + Tauri 2

No migration is proposed. The comparison below evaluates the existing repository, not a greenfield game.

| Criterion | Existing React + Tauri 2 | Godot 4 + Rust core | Audit conclusion |
|---|---|---|---|
| Windows | **VERIFIED:** Tauri configuration and Windows CI exist; packaging is disabled. | **UNKNOWN:** No Godot export preset or Windows build exists in this repository. | Tauri has the reusable head start; both still need packaged-device validation. |
| Android | **NOT IMPLEMENTED:** Mobile entry attribute exists, but no Android app project or APK exists. | **UNKNOWN:** Godot can target Android generally, but no project/export/signing pipeline exists here. | Neither path is validated. Godot does not remove SDK, signing, sandbox, or device work. |
| Rust integration | **VERIFIED:** Direct native calls to `game-core` and `game-storage`; no FFI serialization layer for rules. | **Proposed design:** Would require GDExtension or another boundary, lifecycle management, data conversion, and new tests. | Tauri is materially simpler for the current Rust workspace. |
| UI development | **VERIFIED:** React screens, modals, localization, DTOs, responsive styles, and frontend build already exist. | **Proposed design:** Menus and forms would be rebuilt as scenes, controls, themes, and view models. | Tauri wins for text-heavy screens and preservation of working UI. |
| 2D rendering and animation | **VERIFIED:** Current product is primarily textual/UI-based; no engine-driven scene requirement is implemented. | **INFERRED:** Godot is stronger when animated characters, particles, cameras, timelines, and interactive scenes become core gameplay. | Godot’s advantage is conditional on a richer visual product, not the approved minimal loop. |
| Runtime performance | **NEEDS VALIDATION:** No comparative runtime profile exists. Current Rust rules are lightweight; DOM/IPC history size is unmeasured. | **NEEDS VALIDATION:** Scene rendering and Rust-boundary overhead are unmeasured. | Do not choose from assumed benchmark results. |
| Application size/memory | **NEEDS VALIDATION:** Bundling is off and no installer/binary measurements exist. | **NEEDS VALIDATION:** No Godot export exists to measure. | No honest size winner can be claimed from this tree. |
| Complexity and maintainability | **VERIFIED:** Existing tests and CI target the current stack. Browser preview is an additional divergent path that should be reduced or clearly isolated. | **INFERRED:** Godot adds scene/tooling expertise plus a second native integration boundary while the current UI is replaced. | Retaining Tauri minimizes avoidable engineering surface. |

**Recommendation:** Keep Tauri through the first playable and subsequent life-system milestones. Re-evaluate Godot only with a concrete scene/animation requirement and a small technical spike that measures Rust integration, Android export, Windows packaging, UI effort, binary size, and runtime performance. The user’s local Godot installation does not change the repository evidence.

## 11. Security and dependency health

- **VERIFIED:** `Cargo.lock` pins `libsqlite3-sys 0.30.1` through `rusqlite 0.32.1`. Local RustSec audit reported `RUSTSEC-2026-0459` / `CVE-2026-119375`. The advisory concerns opening a crafted database and sibling WAL with mismatched page size, potentially exposing uninitialized process memory in query results. The patched `libsqlite3-sys` line is `>=0.39.0`; upgrade planning should use the compatible current `rusqlite` release and re-run all storage tests.
- **VERIFIED:** The local npm audit reported zero known vulnerabilities at audit time. This is not a permanent guarantee.
- **VERIFIED:** A `chrono 0.4.45` unmaintained advisory warning appeared; the exact workspace dependency chain was not established in this audit.
- **VERIFIED:** Tauri CSP is `null`, bundling is inactive, and the default capability grants only `core:default` to the main window.
- **VERIFIED:** No tracked `.env`, private-key/certificate, or `.exe` file was found. The baseline `.gitignore` lacks `.env` and `*.exe` rules.

**Proposed design:** Prioritize the SQLite upgrade as an isolated dependency change with migration, round-trip, corruption, backup, desktop, Windows, and Android checks as applicable. Establish an explicit CSP before release hardening, then validate every frontend asset and Tauri command under it. Do not weaken the minimal capability grant while doing so.

## 12. Tests, performance, and scalability

### Executed evidence at the baseline

- **VERIFIED:** 76 non-Tauri release tests passed: 30 core unit, 6 core dynasty integration, 4 storage unit, 26 storage integration, 8 CLI integration, and 2 cloud unit tests.
- **VERIFIED:** Formatting and Clippy passed for the four non-Tauri packages. Frontend TypeScript checking and Vite production build passed from an off-mount copy whose 34 tracked desktop files matched the repository.
- **NEEDS VALIDATION:** Two desktop tests, `desktop_service_full_lifecycle` and `desktop_service_rejects_unaffordable_choice`, exist but could not compile here because Linux GTK development libraries are unavailable. This is an environment limitation, not a failed assertion. The earlier “78 passing” claim is therefore not fully reproduced in this environment.
- **NOT IMPLEMENTED:** No honest code-coverage percentage, frontend automated suite, Android test, crash/power-loss harness, concurrency stress test, or long-dynasty performance benchmark is available.

### Performance posture

**INFERRED:** Current static event scans, single-connection desktop access, full-state saves, and full-snapshot IPC are reasonable for the present scale. The storage suite’s long autosave simulation provides useful functional evidence but is not a latency or memory benchmark.

**Proposed design:** Measure before optimizing. Record save/load latency, IPC payload size, UI render time, database size, and memory across increasingly long chronicles and generations. Set budgets from actual target devices. Add event/chronicle indexes or pagination only when those measurements justify added complexity.

## 13. Documentation and technical debt register

| Priority | Status | Debt or risk | Required response |
|---|---|---|---|
| P0 | VERIFIED | Vulnerable `libsqlite3-sys` in the locked dependency graph. | Isolated compatible upgrade; full persistence and platform regression gate. |
| P0 | VERIFIED | Browser preview diverges from Rust behavior while presenting a similar lifecycle. | Mark it explicitly as approximate or replace it with an authoritative core-driven path; never use it for parity certification. |
| P0 | NEEDS VALIDATION | Two desktop tests and packaged Windows execution were not reproduced locally. | Run desktop tests in a provisioned environment and validate a packaged Windows build before release claims. |
| P1 | VERIFIED | Documentation is stale: examples include 25 events in `IMPLEMENTATION_STATUS.md`, older 22-test reports, and older platform/schema statements. | Reconcile documentation after code changes; label historical reports with date and commit. |
| P1 | VERIFIED | Direct `apply_choice` callers can supply an invalid index; succession death invariant is outside core. | Return structured errors at the domain boundary and test invalid commands without breaking existing adapters. |
| P1 | VERIFIED | Full event-log rewrite and full-snapshot IPC grow with history. | Benchmark long saves; introduce append/pagination only at measured need. |
| P1 | VERIFIED | No frontend automated tests or DTO generation. | Add lifecycle/contract tests; consider generated shared types only when duplication causes proven drift. |
| P1 | NOT IMPLEMENTED | Android has no actual app/build/device pipeline. | Treat Android as a separate milestone with sandbox storage, UI, signing, backup, and device gates. |
| P2 | NEEDS VALIDATION | CSP disabled and packaging disabled. | Harden and measure as part of release readiness, not as a speculative architecture rewrite. |
| P2 | VERIFIED | `.env` and `*.exe` are absent from `.gitignore`. | Add the two narrow ignore rules; do not broaden to `.env.*` without reviewing intentional templates. |

## 14. Graphify evidence and limitations

**VERIFIED:** The architecture graph scanned 76 files (approximately 64,720 detected words) and produced 606 nodes, 1,348 edges, and 29 labeled communities. Its principal hubs were `open_database()` (47 edges), `App()` (26), `apply_choice()` (23), `age_one_year()` (22), `make_state()` (22), and `SaveRepository` (16). These hubs agree with the source-level finding that simulation commands and persistence are the system’s main coordination points.

**VERIFIED:** Graph integrity diagnostics reported 69 dangling-endpoint edges, 23 same-endpoint collapsed edges, one exact duplicate, and no missing endpoints or self-loops. SQL extraction lacked the SQL parser, image semantic extraction was not performed, and the callers command could not perform its ripgrep cross-check. Twenty-eight symbol nodes were isolated and seven thin communities were omitted from the readable report.

**INFERRED:** Graphify is useful for navigation and community discovery here, but its inferred edges and extraction gaps are not proof. All material findings in this blueprint were checked against real source files and symbols. The benchmark reported approximately 25.1 times fewer tokens per sample query; that measures query retrieval efficiency, not correctness.

## 15. Target priorities and architectural guardrails

1. Preserve `game-core` independence from storage, UI, network, and async runtimes.
2. Make the Rust engine the only authoritative simulation path for a given product surface.
3. Finish and validate the existing vertical slice before adding broad relationship, career, education, or asset systems.
4. Keep commands deterministic, validated, transactional, and replayable; separate wall-clock identity metadata from simulation outcomes.
5. Add mechanics through small, versioned content and state migrations with round-trip tests.
6. Keep cloud and Android out of the critical path until their own acceptance gates are funded and scheduled.
7. Do not migrate to Godot, introduce a content database, or redesign persistence without a measured requirement and a separate implementation request.

The implementation sequence and acceptance criteria are defined in `docs/LIVING_LEGENDS_IMPLEMENTATION_ROADMAP_V1.md`.
