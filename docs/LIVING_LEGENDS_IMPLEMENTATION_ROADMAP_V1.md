# Living Legends Implementation Roadmap V1

**Planning baseline:** `a289b3380b73846870898c4244dd634dd4c8da1b`  
**Planning date:** 2026-12-10  
**Companion document:** `docs/LIVING_LEGENDS_ARCHITECTURE_BLUEPRINT_V1.md`  
**Scope:** Engineering sequence only. This roadmap does not authorize mass implementation, a Godot migration, cloud provisioning, or use of proprietary BitLife material.

## 1. Delivery strategy

The product already contains most of the minimal lifecycle. The immediate goal is not to add the most systems; it is to prove one authoritative lifecycle on the real desktop stack, close the highest-risk correctness/security gaps, and only then expand the simulation.

The required milestone order is:

```text
Create Character
  -> View Profile
  -> Advance Year
  -> Evaluate Event
  -> Choose Action
  -> Apply Consequences
  -> Save
  -> Reload
```

### Guardrails

- Keep `game-core` free of SQLite, UI, network, and async-runtime dependencies.
- Use the existing React + Tauri 2 shell for these milestones.
- Make one small, reviewable change set at a time; run tests after each change.
- Preserve saves through explicit migrations and rollback-safe tests.
- Treat the browser preview as approximate until it executes the same authoritative rules.
- Measure performance before replacing simple storage or event lookup code.
- Do not copy BitLife code, art, writing, databases, or other proprietary content.

## 2. Current readiness against the first playable loop

| Loop step | Status | Current evidence | Remaining gate |
|---|---|---|---|
| Create Character | VERIFIED | `GameState::new`, `Character::new`, `DesktopService::create_life`, `NewLifeModal`. | Validate packaged desktop input/error behavior. |
| View Profile | VERIFIED | `CharacterDossier`, full `SessionSnapshot`, character attributes/skills/traits/inventory/family. | Add UI integration coverage and clarify empty/unused attributes. |
| Advance Year | VERIFIED | `age_one_year`, `DesktopService::advance_year`, CLI lifecycle. | Execute desktop tests and long-run runtime checks. |
| Evaluate Event | VERIFIED | 28 Rust events, eligibility, cooldown, persisted pending event. | Add content validation before expanding the catalog. |
| Choose Action | VERIFIED | Desktop bounds/affordability validation and `apply_choice`. | Make direct core API failure-safe and test invalid commands. |
| Apply Consequences | VERIFIED | Health, gold, skills, traits, profession, marriage, birth, death, and chronicle effects. | Add structured outcome/check support only in a later content milestone. |
| Save | VERIFIED | Transactional `SaveRepository::save_state`, WAL, full state persistence. | Upgrade SQLite dependency and add crash/fault validation. |
| Reload | VERIFIED | Full load including RNG and pending event; 26 storage integration tests pass. | Verify packaged app restart, backup restoration, and long-save behavior. |

**Conclusion:** The first playable milestone is a validation and hardening milestone, not a redesign.

## 3. Milestone 0 — Baseline, security, and truthful status

**Priority:** P0  
**Goal:** Establish a reproducible and safe engineering baseline before gameplay expansion.

### Work items

1. **Upgrade the SQLite dependency chain in isolation.**
   - Current evidence: `rusqlite 0.32.1` locks `libsqlite3-sys 0.30.1`, affected by `RUSTSEC-2026-0459`.
   - Select a compatible release that resolves to patched `libsqlite3-sys >=0.39.0`.
   - Run migration, round-trip, corruption, backup, CLI, desktop, and release tests.
   - Review bundled SQLite behavior on every supported target before merging.

2. **Reproduce desktop validation in a provisioned environment.**
   - Run `desktop_service_full_lifecycle` and `desktop_service_rejects_unaffordable_choice` with the required Linux GTK/WebKit dependencies.
   - Run the complete workspace test suite in debug and release modes on CI.
   - Produce and launch a Windows package after deliberately enabling and validating bundling.

3. **Resolve browser/Rust identity.**
   - Short term: label the localStorage path “approximate browser preview” wherever it is offered.
   - Preferred target: use an authoritative core-driven preview, such as a separately approved WASM adapter, or remove gameplay duplication.
   - Until then, prohibit preview outcomes from being cited as Rust desktop test evidence.

4. **Reconcile documentation.**
   - Update event/test counts and platform status from executed evidence.
   - Mark historical documents with their original date/commit instead of letting them read as current status.
   - Keep cloud and Android descriptions distinct from shipped capabilities.

5. **Keep narrow repository hygiene.**
   - Ignore `.env` and `*.exe` without ignoring intentional environment templates or required binary assets by broad accident.
   - Do not modify generated schemas or normalize line endings until the Windows working-copy difference is inspected.

### Exit gate

- Dependency audit no longer reports the identified SQLite advisory on the locked graph.
- All workspace tests, including desktop tests, pass in a suitable environment.
- Windows packaged launch and restart are demonstrated.
- Browser preview is unmistakably non-authoritative or no longer duplicates the rules.
- Current documentation agrees with source and executed checks.

## 4. Milestone 1 — Verified first playable desktop slice

**Priority:** P0  
**Goal:** Make the required eight-step lifecycle robust, testable, and releasable without adding new life systems.

### Engineering tasks

1. **Harden domain command boundaries.**
   - Change direct invalid-choice handling from indexing panic to a structured core error or a checked API while preserving valid behavior.
   - Enforce death/no-heir preconditions for succession in the domain or a single authoritative application service.
   - Define whether stale or unknown pending event IDs are recoverable and test that policy.
   - Keep adapter-level validation, but do not rely on it as the only protection.

2. **Add command-level integration coverage.**
   - Create, advance, resolve, save, reload, and continue from the same pending event.
   - Verify rejected choices do not mutate state, chronicle, RNG, or save metadata unexpectedly.
   - Verify death blocks aging and purchases; verify succession only under the chosen legal state.
   - Verify deterministic normalized state across save/reload using the same seed and commands.

3. **Add frontend lifecycle tests.**
   - Exercise new-life validation, profile rendering, year/event transitions, choice errors, save selection, deletion confirmation, memorial, and succession presentation.
   - Mock only the platform boundary for component tests; keep real `DesktopService` integration tests in Rust.
   - Add contract fixtures for Tauri DTO field names and optional/null behavior.

4. **Validate persistence failure behavior.**
   - Test interrupted/failed writes at the repository boundary and confirm prior committed state survives.
   - Add backup restoration into a clean data directory.
   - Add locked-database/busy-timeout coverage where practical.
   - Treat real power-loss testing as a later platform release gate if it cannot be automated reliably now.

5. **Define first-playable observability.**
   - Return useful structured errors at boundaries; avoid exposing database internals to players.
   - Record enough local diagnostic context to reproduce seed, command sequence, content version, and failure without collecting personal data.

### First playable acceptance test

On a packaged Windows build, a tester must be able to:

1. Create a named character with a known seed.
2. See the correct profile and initial state.
3. Advance a year and receive the same pending event after an immediate reload.
4. Choose an affordable action and see its health/gold/skill/trait/profession/chronicle effects.
5. Close and reopen the application, reload the same save, and continue with the same deterministic rules.
6. Create and restore a backup in a separate test data directory.
7. Repeat the core scenario in the CLI or Rust integration suite to prove that UI and core results agree.

### Explicitly excluded from this milestone

No Godot migration, cloud account system, Android release, real-estate model, large event catalog, relationship graph, career tree, or education overhaul.

## 5. Milestone 2 — Content foundation and meaningful actions

**Priority:** P1  
**Goal:** Reduce repetitive play without building a fragile second engine.

### Engineering tasks

1. **Introduce validated content definitions incrementally.**
   - Preserve stable event IDs and pending-event compatibility.
   - Separate mechanics from localization.
   - Validate IDs, age ranges, prerequisites, choices, effects, weights, cooldowns, and references at load/test time.
   - Begin with a small migrated slice and prove parity before moving the full catalog.

2. **Add non-event activities through the same command pipeline.**
   - Examples: rest, study, train, socialize, work, or visit a cafe.
   - Each activity needs eligibility, cost/time, deterministic consequences, cooldown where appropriate, chronicle output, save/reload behavior, and tests.
   - Do not create a separate activity RNG or browser-only activity implementation.

3. **Make existing attributes and skills meaningful before adding more of them.**
   - Use current attributes in a small number of eligibility/modifier rules, or remove them from player-facing promises until they matter.
   - Add deterministic checks only after the roll breakdown and replay semantics are specified.
   - If D&D-style checks are enabled, one core dice service must use `RngState` and expose ability, skill, difficulty, modifiers, roll, total, and outcome.

4. **Add content regression fixtures.**
   - Golden tests for representative ages, traits, professions, and choices.
   - Ensure rejected content cannot reach runtime.
   - Test that a pending event saved under a supported rules version can still resolve after upgrade.

### Exit gate

The player has at least one repeatable, meaningful action beyond waiting for random annual events; all outcomes remain deterministic and persistent, and the same command fixtures pass through core and desktop integration tests.

## 6. Milestone 3 — Life-system depth in vertical slices

**Priority:** P1/P2  
**Goal:** Add depth in small end-to-end slices rather than creating many disconnected data tables.

### 6.1 Relationships and family

- Replace spouse-as-name with stable NPC identity only when relationship actions require it.
- Add a minimal relationship record: participant IDs, relationship type, value/state, and relevant history.
- Implement one complete loop first: meet -> interact -> relationship change -> save/reload -> event consequence.
- Extend to marriage, parenting, separation, and death only after NPC lifecycle ownership is defined.

### 6.2 Career and education

- Model institutions/jobs with stable IDs, prerequisites, progression, costs/rewards, and exit states.
- Start with one education path and one career path that interact: study -> credential -> eligibility -> employment -> income -> event.
- Keep annual wage compatibility until the new path is tested; avoid two competing income systems.
- Add promotion, performance, firing, and graduation only after the basic loop works.

### 6.3 Health and mortality

- Separate temporary conditions, chronic conditions, treatment, and annual health drift.
- Ensure health effects remain bounded and mortality remains deterministic under replay.
- Add treatment choices with cost, eligibility, outcome, and chronicle tests before expanding medical content.

### 6.4 Economy and assets

- Define a transaction ledger before adding debt, interest, taxes, or complex property cash flows.
- Convert a house from inventory/trait to an asset only when sale, maintenance, or occupancy mechanics require it.
- Preserve gold non-negativity unless debt is deliberately introduced with explicit limits and repayment rules.
- Test succession and migration semantics for every new asset/liability type.

### Exit gate for each vertical slice

Each slice must include UI, core rules, persistence/migration, deterministic fixtures, desktop integration, and a player-visible consequence. A table or DTO without that full path is not a completed system.

## 7. Milestone 4 — Generational play and long-run performance

**Priority:** P2  
**Goal:** Make succession coherent over multiple generations and prove that save cost remains acceptable.

1. Define which history belongs to a person, family, world, and save slot.
2. Specify inheritance for NPCs, relationships, credentials, assets, debts, inventory, traits, and skills.
3. Test eldest-heir ordering, no-heir death, living-parent rejection, repeated succession, and generation identity.
4. Benchmark save/load time, chronicle IPC size, database growth, memory, and UI rendering over long dynasties.
5. Add append-only chronicle storage, paged history, or event indexes only when measurements show a requirement.
6. Validate old-save migration and backup restoration for every schema change.

## 8. Milestone 5 — Android readiness

**Priority:** P2, after the desktop slice is stable  
**Current status:** NOT IMPLEMENTED beyond a mobile entry-point attribute and portability-oriented core boundaries.

1. Create the actual Tauri Android project and repeatable SDK/NDK toolchain configuration.
2. Supply the application sandbox path from the platform layer; do not reuse Windows/Linux path assumptions.
3. Validate bundled SQLite and migrations on ARM targets and real devices.
4. Adapt layouts, touch targets, keyboard behavior, back navigation, lifecycle pause/resume, and accessibility.
5. Validate process death/restart, storage permission boundaries, backup/restore, APK signing, and upgrade preservation.
6. Run core/storage tests for target architectures and full UI smoke tests on representative devices.

**Exit gate:** A signed test APK completes the first playable acceptance flow on a real device, survives restart, and restores a backup without exposing files outside the app sandbox.

## 9. Milestone 6 — Optional cloud synchronization

**Priority:** P3; independent of the offline first playable  
**Current status:** Interfaces only.

1. Persist local revision and define payload/content versioning.
2. Select and implement one provider behind `CloudSaveProvider` after current capability, pricing, and policy validation.
3. Implement authentication separately from simulation and storage transactions.
4. Define conflict behavior that preserves both versions; never silently overwrite newer state.
5. Test offline-to-online transitions, retries, stale devices, duplicate uploads, deletion, corrupted payloads, and account changes.
6. Complete a separate security/privacy review before personal save data leaves the device.

Cloud work must not delay or destabilize offline play.

## 10. BitLife-inspired systems mapping

This mapping uses general life-simulation product concepts only. The audited repository contains no dedicated BitLife research artifact beyond the README inspiration statement, so no claim is made about BitLife’s internal implementation.

| Product area | Current Living Legends evidence | Proposed architectural direction | Roadmap position |
|---|---|---|---|
| Life progression | Annual aging and chronicle are implemented. | Preserve annual turns; add activities and staged life goals through the same command pipeline. | Milestones 1-2 |
| Attributes | String-keyed attributes persist but barely affect mechanics. | Typed abilities/skills with explicit consumers, optional deterministic checks, and visible roll explanations. | Milestone 2 |
| Relationships | Spouse name and lightweight heirs only. | Stable NPCs, typed relationships, interactions, history, and lifecycle rules. | Milestone 3 |
| Careers | Profession string and wage lookup. | Jobs with prerequisites, progression, performance, income, and career events. | Milestone 3 |
| Education | Event-driven skill gain. | Enrollment, cost, progression, credentials, and career prerequisites. | Milestone 3 |
| Health | Health scalar, annual drift/recovery, events, mortality. | Conditions, treatment, providers, costs, and deterministic mortality modifiers. | Milestone 3 |
| Economy | Gold, wages, living costs, hardship, shop. | Transaction ledger, richer income/expenses, then debt and banking only if needed. | Milestones 2-3 |
| Assets | Eight inventory items; house as item plus trait. | Stable assets with ownership, maintenance, valuation, and transfer rules. | Milestones 3-4 |
| Events/decisions | 28 static events and deterministic fixed outcomes. | Validated content, richer prerequisites/effects, activities, and optional check branches. | Milestone 2 |
| Generational play | Eldest-heir succession with partial inheritance. | Explicit person/family/world history and complete inheritance semantics. | Milestone 4 |

**Originality requirement:** Use original names, prose, art, balance values, schemas, and code. Any future external research must be separately sourced, legally reviewed where necessary, and cited as research evidence rather than treated as implementation in this repository.

## 11. Test and release matrix

| Layer | Required checks | Current audit status |
|---|---|---|
| Core unit/property | RNG ranges/resume, calendar, event eligibility, outcomes, mortality, invalid commands, shop, dynasty | 36 core tests passed in release mode; invalid direct-choice API remains a hardening task |
| Storage | Migrations, round trips, deterministic resume, corruption, transactions, summaries, backup, long autosave | 30 storage tests passed in release mode; crash/concurrency/scale gaps remain |
| CLI | Scripted create/play/save/load/delete flows | 8 integration tests passed in release mode |
| Cloud contracts | DTO/error behavior | 2 unit tests passed; no provider integration exists |
| Desktop service | Full lifecycle and unaffordable choice | 2 tests exist; execution blocked locally by missing GTK development libraries |
| Frontend | Typecheck/build now; component, command-contract, accessibility, and lifecycle tests required | Typecheck/build passed; no automated frontend test suite found |
| Windows | CI, packaged launch, restart, backup/restore, installer upgrade/uninstall | CI configuration exists; packaged runtime not validated here |
| Android | Target builds, sandbox, real-device lifecycle, signing, upgrade | Not implemented |
| Security | Rust/npm audits, CSP, capabilities, secret scanning, crafted database handling | SQLite advisory confirmed; npm audit clean at audit time; CSP disabled |

No single test count substitutes for this matrix. Coverage percentage should be reported only after a reproducible coverage tool and scope are configured.

## 12. Change sequencing and review policy

Each implementation change should answer five questions in its review:

1. Which current source behavior changes?
2. Which save, content, and deterministic compatibility guarantees change?
3. Which tests prove the required player lifecycle?
4. Which platforms were actually executed, and which remain unvalidated?
5. What was deliberately left out to keep the change small?

Recommended branch sequence after this audit:

1. Dependency/security remediation.
2. Desktop and Windows validation.
3. Core command hardening plus tests.
4. Frontend lifecycle/contract tests and browser-preview decision.
5. Small content/activity slice.
6. One life-system vertical slice at a time.

Do not combine dependency upgrades, persistence redesign, Godot evaluation, and gameplay expansion in one commit. Do not merge audit or remediation branches without explicit approval.

## 13. Definition of the next implementation action

After the audit documentation and narrow `.gitignore` improvement, the next gameplay-independent engineering task should be a dedicated SQLite security-upgrade branch. The next gameplay task should be Milestone 1 command hardening with tests, not a large BitLife feature build.

That order protects the working simulation, makes subsequent changes safer, and preserves the simplest architecture that already implements the required playable loop.
