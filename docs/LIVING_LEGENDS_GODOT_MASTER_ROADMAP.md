# Living Legends — Godot Master Roadmap

Status: proposed implementation sequence; this assignment creates documentation only
Complexity scale: S = small, M = moderate, L = large, XL = cross-cutting/high-risk

## 1. Delivery strategy

Use narrow vertical slices and retain the legacy application until replacement gates pass. Do not implement every domain table before proving one command end to end. Do not write hundreds of events before activities, consequences, and persistence work. Do not wait until the end to test Android.

Every phase requires:

- isolated branch and explicit implementation approval;
- schema/rules/content version review;
- unit, integration, recovery, and migration tests appropriate to scope;
- no direct `main` modification or force push;
- disposable test saves until migration is approved;
- documented evidence for any `UNVERIFIED` item promoted to `IMPLEMENTED`.

## 2. Phase summary

| Phase | Deliverable | Depends on | Complexity | Release gate |
|---|---|---|---|---|
| 0 | Reproducible legacy safety baseline | Existing audit | M | Fixtures, dependencies, backups, actual tests recorded |
| 1 | Godot + Rust native bridge spike | 0 | L | Windows/Android load and command proof |
| 2 | Legacy parity vertical slice | 1 | L | Create/age/choose/save/reload parity |
| 3 | v2 persistence and copy-on-write importer | 2 | XL | Original v1 unchanged; rollback/recovery pass |
| 4 | Monthly time + activities + effect pipeline | 3 | XL | Month/year equivalence and atomic actions |
| 5 | Persistent NPC identity + scheduler | 4 | XL | Deterministic tier/batch/save tests |
| 6 | Relationships + family/genealogy | 5 | XL | Social/family vertical slice and invariants |
| 7 | Education + careers | 5, 6 | XL | Study-to-job-to-wage loop |
| 8 | Health + complete basic finance | 4, 5, 7 | XL | Treatment/debt/ledger invariants |
| 9 | Assets + locations + inheritance + generations | 6–8 | XL | Multi-generation estate continuation |
| 10 | Businesses + advanced economy | 7–9 | XL | Separate business ledger and succession |
| 11 | Content expansion + full Godot UX | 4–9 | L | Original validated content, accessible devices |
| 12 | Performance + Windows/Android release hardening | all core phases | XL | Soak, crash, memory, packaging, restore gates |
| 13 | Optional cloud + IAP | stable offline release | L | Offline equivalence, restore/conflict/entitlement safety |

Phases 10 and 13 must not delay a coherent core release unless the product decision explicitly requires them.

## 3. Phase 0 — Legacy safety baseline

**Objective:** make the current behavior and dependencies reproducible before adding a second shell.

**Modules/data:** workspace packages, CI, golden CLI fixtures, save v1 samples, backup/restore tooling, dependency inventory.

**Schema changes:** none. Fixture databases are copied, never modified in place.

**Work:**

- record current commit, test counts, frontend build, and unexecuted desktop tests;
- create sanitized v1 fixtures covering pending event, marriage, heirs, inventory, death/succession, and chronicle;
- capture legacy command traces and canonical comparison rules excluding UUID/timestamp metadata;
- resolve the known SQLite dependency advisory in a separate approved change;
- add Windows GTK/desktop test environment and packaged-app checks;
- decide how to label/retire the divergent browser preview without changing gameplay in this roadmap phase.

**Tests:** repeat 76-test baseline; CLI replay; v1 backup/restore; original fixture hashes; packaged Windows launch where environment permits.

**Acceptance:** another engineer can reproduce the baseline and identify exactly which checks remain unrun.

**Main risks:** false confidence from stale test claims; accidental fixture mutation; schema-only Windows changes still unavailable.

## 4. Phase 1 — Native bridge spike

**Objective:** prove the riskiest assumption first: Godot can call the Rust core and open SQLite on both targets.

**Modules/data:** proposed `apps/godot`, thin `game-godot`, command envelope, one read-only DTO, platform build scripts.

**Schema changes:** none; use new disposable databases only.

**Work:**

- create minimal Godot scene and GDScript `SimulationBridge`;
- expose version/ping, create/open disposable save, and dashboard query;
- package Windows DLL and required Android native libraries/ABIs;
- validate Godot/Rust DTO errors and native crash diagnostics;
- test app background/process termination before and after a trivial committed command;
- record build versions, device hardware, timings, and memory.

**Tests:** bridge contract, native load, invalid payload, unsupported version, save/open/reopen, forced termination.

**Acceptance:** exact native builds work outside the editor on Windows and a physical Android device; no editor-only dependency or silent GDScript gameplay fallback.

**Main risks:** Android NDK/Rust/SQLite linkage, ABI packaging, lifecycle and app-private storage.

**Stop condition:** if this fails, do not begin mass Godot UI or domain work. Evaluate a bounded pure-GDScript technical spike only with explicit approval.

## 5. Phase 2 — Legacy parity vertical slice

**Objective:** replicate the narrow existing playable loop through Godot without changing rules.

**Modules/data:** create character, dashboard, annual advance, pending event choice, chronicle, save/restart/load, backup.

**Schema changes:** none to v1; bridge protocol may evolve with versioned fixtures.

**Work:**

- connect existing core commands through the bridge;
- add authoritative validation at the core boundary for invalid choices and succession preconditions;
- render stats/gold/event/chronicle from Rust DTOs;
- implement idempotent command retry and revision checking;
- compare Godot bridge and CLI behavior using golden fixtures.

**Tests:** equivalent legacy commands, invalid input, double tap, pending-event reload, death boundary, backup restore.

**Acceptance:** Create → View → Advance Year → Choose → Save → Restart → Reload works on both targets with documented parity.

**Main risks:** accidentally “improving” rules during migration; DTO drift; comparing random IDs rather than semantic state.

## 6. Phase 3 — v2 persistence and safe import

**Objective:** establish a scalable schema and non-destructive v1 migration before new domains multiply.

**Modules/data:** v2 metadata, normalized identity/state, revision/idempotency, migration manifest, portable export, diagnostic invariant runner.

**Schema changes:** initial v2 tables for world metadata, people, legacy character state, pending decisions, schedules, chronicle, migration history, and opening ledger mapping.

**Work:**

- write explicit migrations and downgrade/rollback policy (normally restore backup, not reverse live writes);
- map legacy spouse/heirs/items/gold/event history without inventing unknown history;
- create copy-on-write importer and original-hash verification;
- add paged read models to avoid full-world IPC;
- test interrupted/full/locked/corrupt database cases.

**Tests:** every v1 fixture, repeated import, failed migration, process death, save revision, backup/restore, idempotency cleanup.

**Acceptance:** imported v2 state is valid; v1 remains byte-identical; incomplete v2 never appears valid; Tauri can still open the original.

**Main risks:** semantic loss hidden by successful SQL, migration version drift, full-snapshot habits retained too long.

## 7. Phase 4 — Monthly time, activities, and consequences

**Objective:** make more than aging meaningful through one shared action/consequence pipeline.

**Modules/data:** monthly clock, four action slots, commitments, activity registry, typed effects, weighted decisions, consequence report, year macro.

**Schema changes:** `world_clock`, `commitments`, `activity_history`, `event_instances`, `pending_decisions`, typed schedule additions.

**Work:**

- preserve annual legacy commands as compatibility operations;
- implement monthly order and macro interruption;
- add initial original activities for self-care, study, social contact, and work;
- implement optional authoritative checks and cosmetic-result separation;
- add content validation and deterministic replay hashes.

**Tests:** no-cost ineligible action, time/money atomicity, cooldowns, pending decision reload, check replay, twelve-month/macro equivalence, effect-cycle limits.

**Acceptance:** at least four activity families produce visible cross-domain consequences and no action bypasses the core pipeline.

**Main risks:** mixing legacy annual effects with monthly obligations; effect ordering; content-authored cycles.

## 8. Phase 5 — Persistent NPCs and world scheduler

**Objective:** introduce stable autonomous people without full-world per-frame simulation.

**Modules/data:** NPC canonical/compact records, tiers, durable schedule queue, utility choices, named RNG streams, locations/institutions seed model.

**Schema changes:** `persons` expansion, compact state, tiers, schedules, stream states, locations, institutions, opportunities, major lifecycle chronicle.

**Work:**

- generate a small deterministic population;
- implement active/relevant/background/historical lifecycle;
- add promotion/demotion/catch-up and protected references;
- process births, education/work transitions, social opportunities, illness, and death at appropriate fidelity;
- add bounded worker progress with canonical resume keys.

**Tests:** tier round trips, chunk equivalence, schedule restart, population cap behavior, death cleanup, 100-year batch soak.

**Acceptance:** NPCs major in life transitions without player contact; same fixture/commands produce identical canonical hashes across chunk sizes and reloads.

**Main risks:** scheduler order, background fidelity disputes, database growth, hidden O(N) scans.

## 9. Phase 6 — Relationships, family, and genealogy

**Objective:** replace spouse/heir placeholders with a persistent social and family graph.

**Modules/data:** bonds, directed opinions, partnerships, family edges, households, caregiving, family-tree projections.

**Schema changes:** `relationships`, `opinions`, `partnerships`, `family_edges`, `household_memberships`, related chronicle indexes.

**Work:**

- implement social activities and autonomous NPC relationship transitions;
- support romance/marriage/divorce/reconciliation and friendship/rivalry;
- support biological/adoptive/guardian/step/half relationships through typed edges/derivations;
- integrate births, households, and family events;
- build focused responsive relationship/family UI.

**Tests:** canonical pairs, no ancestry cycles, divorce history, adoption, blended family, death, graph pagination, save/reload decisions.

**Acceptance:** a relationship formed through play can become a family, change household/care commitments, and remain coherent across generations.

**Main risks:** duplicate pair records, confusing household with ancestry, graph explosion in UI.

## 10. Phase 7 — Education and careers

**Objective:** establish a consequential study → qualification → employment → income loop.

**Modules/data:** institutions, programs/courses, enrollments, qualifications, employers/jobs, applications, employment, performance, reputation.

**Schema changes:** education and career tables, job openings/capacity, commitments and payroll schedules, qualification history.

**Work:**

- implement applications, tuition/financing hook, time reservations, progress/assessment, graduation/dropout;
- implement job discovery/application/offer, employment, wages, promotion, resignation/termination, unemployment;
- connect NPCs to the same institutions and career states;
- add education/career screens and decision handling.

**Tests:** atomic tuition, qualification gate, capacity, overlapping commitments, final wage, employer closure, NPC tier transitions.

**Acceptance:** study choices change time/stress/money; earned qualification unlocks work; employment changes scheduled income and life options.

**Main risks:** content combinatorics, duplicated payroll after retry, excessive mandatory menus.

## 11. Phase 8 — Health and complete basic finance

**Objective:** connect physical/mental wellbeing to a trustworthy financial system.

**Modules/data:** conditions, treatments, lifestyle, accounts/transactions/postings, debts, scheduled interest/payments, basic tax rules.

**Schema changes:** health tables, balanced ledger, debt agreements/payments, tax records, financial chronicle references.

**Work:**

- migrate opening gold into auditable ledger accounts;
- implement exercise/rest/checkup/treatment and ongoing care;
- implement income/expense categories, debt, interest, payment/delinquency, and basic tax;
- connect work/Study/relationships/stress/health;
- build cash-flow, debt, health, and treatment views.

**Tests:** balanced postings, checked arithmetic, reversing corrections, interest schedules, inability to pay, recovery, death with debt, idempotent wages.

**Acceptance:** every balance reconciles; treatment consumes time/money and affects capacity; no command creates accidental unbounded negative money.

**Main risks:** ledger migration mistakes, confusing asset valuation with cash, health content causing excessive complexity.

## 12. Phase 9 — Assets, locations, estates, and generations

**Objective:** make property, death, inheritance, and succession continue one coherent world.

**Modules/data:** typed assets, valuation/maintenance/liens, moving/households, wills/estates, inheritance transfers, heir selection.

**Schema changes:** assets, ownership history, valuations, maintenance schedules, estates, wills, inheritance transfers, succession records.

**Work:**

- implement home/vehicle/valuable purchase, sale, upkeep, and location effects;
- implement death freeze, estate assembly, debt settlement, asset/business-ready transfer model;
- replace automatic eldest-heir-only target behavior with configured eligible heir decisions while retaining legacy compatibility;
- preserve surviving NPCs, institutions, chronology, and family history across succession;
- add dynasty/family chronicle UI.

**Tests:** no heir, minor heir where supported, indebted estate, illiquid assets, multiple heirs policy, forced termination during settlement, five-generation soak.

**Acceptance:** player death stops macro advancement; estate settles exactly once; chosen heir continues the same world without duplicated or erased obligations.

**Main risks:** estate atomicity, inherited debt/lien consistency, old succession assumptions leaking into new UI.

## 13. Phase 10 — Businesses and advanced economy

**Objective:** add optional entrepreneurship only after dependencies are stable.

**Modules/data:** businesses, ownership shares, business accounts/assets, employees, demand, payroll, profit/loss, closure/sale/succession.

**Schema changes:** business/ownership/employee/operations tables and business ledger accounts.

**Work:** create/operate/hire/pay/close/sell businesses; connect NPC employment and reputation; enforce personal/business transaction separation; add investment/advanced valuation only with tests.

**Tests:** payroll insufficiency, owner death, employee tier changes, bankruptcy/closure, dividend/loan transactions, profit/loss reconciliation.

**Acceptance:** businesses can profit or lose money without violating ledger/employment invariants and transfer through succession coherently.

**Main risks:** scope explosion, business/personal money mixing, employee/NPC performance cost.

## 14. Phase 11 — Content and complete Godot UX

**Objective:** broaden original content only after systems can carry it.

**Modules/data:** validated content packs, localization, full screen set, accessible components, monthly digests, chronicle filters, original cosmetics.

**Schema changes:** preferably none for content-only additions; content version/manifest updates required.

**Work:** author interconnected event chains, activities, jobs/programs/conditions/locations; add Android responsive layouts and Windows navigation; conduct repetition/balance review.

**Tests:** registry validation, localization fallback, every effect handler, accessibility, touch/keyboard, save compatibility across content versions.

**Acceptance:** content increases meaningful decisions rather than menu count; repeated events remain bounded; every action resolves through shared systems.

**Main risks:** text quantity masking shallow consequences, localization/rule coupling, UI stale state.

## 15. Phase 12 — Performance and release hardening

**Objective:** prove capacity, recovery, and packaging on reference hardware.

**Modules/data:** benchmarks, replay/soak harness, query/index tuning, archive policy, crash diagnostics, Windows/Android export pipelines.

**Schema changes:** indexes and measured retention/archive migrations only, with rollback fixtures.

**Tests:**

- 100 years, at least five generations, 1,000 living NPC target scenario;
- 10,000 canonical NPC stress scenario with reported limitations;
- save/reload at every decision/death/estate boundary;
- Windows versus Android canonical replay hashes;
- low storage, database lock/corruption, forced process death, backup restore;
- memory/thermal/startup/year-advance/save-latency measurements;
- clean install and upgrade packages on both platforms.

**Acceptance:** agreed budgets pass or are consciously revised with device evidence; no correctness gate is waived for speed. Tauri remains until this phase and product approval complete.

**Main risks:** late discovery of full-log/full-snapshot growth, mobile memory pressure, platform-specific floating/iteration divergence.

## 16. Phase 13 — Optional cloud and IAP

**Objective:** add optional services without compromising offline determinism or progression.

**Modules/data:** authenticated cloud adapter, revision/outbox/conflict metadata, platform purchase adapter, signed entitlement cache, restore UI.

**Schema changes:** sync metadata/outbox and entitlement references separated from authoritative life outcomes.

**Work:** define backup synchronization and conflict choices; add cosmetic/supporter purchases and restore flows; ensure entitlement content is excluded from simulation hashes.

**Tests:** offline startup/play/succession, purchase restore, expired cache, duplicate webhook/callback, cloud revision conflict, corrupted remote copy, no pay-to-win equivalence.

**Acceptance:** disabling network/IAP leaves all core commands and outcomes unchanged; remote failures never overwrite a newer local life silently.

**Main risks:** conflict data loss, entitlement coupling, secret leakage, platform policy issues.

## 17. Legacy-to-target migration map

| Legacy element | First compatible representation | Final target | Validation |
|---|---|---|---|
| Annual `age_one_year` | Legacy bridge command | Twelve monthly ticks/year macro | Golden legacy replay plus monthly equivalence |
| One `Character` | Player `Person` record | Full person aggregate | ID, age, stats, traits, chronology |
| Spouse name | Imported limited NPC + partnership | Persistent social/family graph | Pair and partnership references |
| Heirs | Imported limited NPCs + parent edges | Autonomous descendants/genealogy | Ages, inheritance, sibling derivation |
| Gold | Opening balance | Balanced ledger accounts | Exact amount and transaction balance |
| Inventory | Legacy typed assets | Condition/value/maintenance/liens | Ownership and legacy IDs |
| Static events | Compatibility content pack | Versioned registry/effects | Eligibility, choices, pending reload |
| Pending event | Frozen compatibility instance | Durable pending decision | No reroll, valid choices |
| RNG `u64` | Legacy stream state | Named versioned streams | Legacy replay; new-stream isolation |
| Chronicle strings | Immutable imported entries | Structured paginated history | Text preserved, references valid |
| Full save rewrite | Transitional repository | Incremental normalized writes + export | Crash/recovery and growth benchmarks |
| React/Tauri UI | Legacy comparison shell | Godot responsive UI | Parity then product deprecation decision |

## 18. Test pyramid and required fixtures

### Unit

Domain predicates, age/calendar, modifiers, relationships, genealogy, checks, weights, effects, ledger, estate calculations, scheduler ordering.

### Integration

Core → repository transactions; bridge contract; migrations; command idempotency; pending decisions; backup/restore; content registry.

### Golden/replay

Legacy v1 traces, monthly/year macros, NPC batches, five-generation command traces, cross-platform hashes.

### Property/fuzz

Checked numeric ranges, malformed saves/content, duplicate commands, random but valid activity sequences, relationship/family operations, ledger balanced postings.

### UI/device

Responsive layout, accessibility, back/lifecycle, process death, double taps, stale revisions, offline behavior, package installation.

### Soak

100 years minimum, five generations, growing historical population, repeated save/load, chronicle growth, memory and database trend reports.

## 19. Release decision checklist

- Godot native and SQLite builds pass on physical Windows/Android targets.
- Original v1 fixtures remain unchanged and recoverable.
- Deterministic replay and cross-platform hashes pass.
- No known ledger/genealogy/estate invariant failures.
- Pending decisions and command retries survive lifecycle interruptions.
- Performance/capacity evidence is attached to named devices/builds.
- Original content and licenses are documented.
- Offline core works without cloud/IAP.
- Tauri deprecation is a separate explicit decision, never an automatic roadmap step.
