# Living Legends — Godot Migration Audit

Status: audited current implementation; proposed target architecture
Audit baseline: `a289b3380b73846870898c4244dd634dd4c8da1b`
Documentation baseline: `56e57982ebd1837c748fa433054fdff1d3ad9e6c`
Targets: Windows and Android
Product model: free-to-play, optional IAP, offline-first

## 1. Executive decision

Godot is now the intended primary game engine because the product target has expanded from an annual text-event application into a persistent, multi-generational life simulation with many connected screens and a touch-friendly Android target.

The recommended target is **Godot UI/game shell + Rust GDExtension for authoritative simulation and persistence**. This is a migration hypothesis with explicit validation gates, not permission for a rewrite. The current React/Tauri application, Rust workspace, SQLite schema, tests, and saves must remain recoverable until the Godot path proves parity and migration safety.

A pure GDScript rewrite has the smallest engine-integration surface but discards working Rust behavior and creates a second implementation to validate. A separate simulation service adds process/network lifecycle and is unnecessary for offline-first play. Neither is the default recommendation.

No Godot project or native extension currently exists in the repository. No Godot runtime, Android export, GDExtension ABI, mobile SQLite, performance, or save-migration claim is treated as verified.

## 2. Scope and stopping point

This assignment covers audit, target architecture, domain specifications, migration strategy, roadmap, and risks. It does not authorize:

- deleting or replacing React/Tauri;
- rewriting the Rust workspace;
- creating production Godot saves;
- changing gameplay behavior;
- altering production save data;
- modifying `main`;
- pushing a branch or opening a release;
- beginning the full gameplay implementation.

## 3. Evidence and limitations

### Verified repository evidence

- Rust 2021 workspace: `game-core`, `game-storage`, `game-cloud`, `game-cli`, and `living-legends-desktop`.
- `game-core` has no SQLite, UI, network, or async-runtime dependency.
- React 19, TypeScript, Vite 6, and Tauri 2 form the current desktop shell.
- SQLite uses `rusqlite` with bundled SQLite, WAL, foreign keys, `synchronous=FULL`, migrations, transactions, and `VACUUM INTO` backups.
- `GameState` contains one active character, heirs, world/calendar state, RNG state, chronicle, and at most one pending event.
- Twenty-eight static Rust events, eight shop items, annual aging/economy, death, and succession are present.
- SplitMix64 state is persisted; UUID generation and wall-clock timestamps are outside byte-level replay determinism.
- Browser preview contains a separate localStorage simulation and is not evidence of Rust parity.
- Cloud contracts exist without a cloud synchronization implementation.
- No `project.godot`, `.gd`, `.tscn`, or `.gdextension` files were found.

### Test evidence

At the audited code baseline, 76 release tests passed across `game-core`, `game-storage`, `game-cloud`, and `game-cli`. Formatting and Clippy checks passed for those packages. Frontend build and `tsc --noEmit` passed from a hash-verified source copy. Two desktop tests remain unexecuted because GTK development libraries were unavailable; they are not classified as passed or failed.

The earlier claim of 78 passing tests was not reproduced. Documentation-only changes in this branch do not increase behavioral coverage.

### Analysis tools and skills

- Direct source inspection and Git evidence were authoritative.
- The existing Graphify output supplied navigation context: 606 nodes, 1,348 edges, and 29 communities. Its 69 dangling-endpoint edges, 23 collapsed edges, SQL parser limitation, and absent image semantic extraction mean it was not treated as proof of completeness.
- Ponytail constrained the recommendation to the smallest complete migration path.
- Caveman affected chat style only, not these repository documents.
- GitHub tooling was used in the earlier audit; no remote write is part of this assignment.
- No Godot MCP or Godot runtime is connected in this environment. Godot execution is therefore `UNVERIFIED`.

### External platform evidence

Godot's official documentation describes GDExtension as native shared-library integration and documents Android plugin/export paths, including the requirement to provide native Android binaries. This supports feasibility, not project-specific compatibility. Rust binding, `rusqlite`, Android ABI, save-directory, and lifecycle behavior still require a repository prototype.

References:

- <https://docs.godotengine.org/en/stable/classes/class_gdextension.html>
- <https://docs.godotengine.org/en/stable/tutorials/platform/android/android_plugin.html>
- <https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html>

## 4. Status definitions

| Status | Meaning |
|---|---|
| `IMPLEMENTED` | Working code and direct evidence exist at the baseline. |
| `PARTIAL` | A useful subset exists, but important target behavior is absent or simplified. |
| `PLACEHOLDER` | Contracts, stubs, previews, or descriptive material exist without the target working behavior. |
| `MISSING` | No implementation for the required target capability was found. |
| `UNVERIFIED` | Code may exist, but the required runtime, device, migration, or quality property was not demonstrated. |

`IMPLEMENTED` does not mean complete for the expanded product. Every target design in the companion documents remains proposed until implemented and tested.

## 5. Current system and gap matrix

| Domain | Current status | Verified current capability | Gap against target |
|---|---|---|---|
| Godot project/runtime | `MISSING` | No Godot files found. | Entire shell, scenes, navigation, export presets, native bridge. |
| Core deterministic simulation | `PARTIAL` | Pure Rust commands, persisted SplitMix64, annual event loop. | Monthly time, bounded autonomous worlds, broader replay guarantees, stable content IDs. |
| Player identity | `PARTIAL` | Name, age, gender, traits, skills, stats, dynasty data. | Birth date, persistent identity history, personality model, talents, achievements, richer life stages. |
| NPC identities | `MISSING` | Heirs and spouse names are not autonomous NPC records. | Persistent NPC records, lifecycle, relevance tiers, independent decisions. |
| Relationships | `PLACEHOLDER` | Marriage flag/spouse name; lightweight heirs. | Directed opinions, mutual bonds, breakup, conflict, reconciliation, ex-partners, social graph. |
| Family/genealogy | `PARTIAL` | Children can become heirs and remaining siblings transfer. | Parents, half/step/adoptive relations, grandparents, descendants, family-tree invariants. |
| Time progression | `PARTIAL` | One-year command; fixed 360-day calendar; pending event blocks aging. | Monthly authoritative ticks, activity time costs, macro-year interruption, scheduling. |
| Activities | `PLACEHOLDER` | Annual choices and shop purchases only. | Repeatable work/study/social/health/leisure activities with costs, risks, and consequences. |
| Events | `PARTIAL` | Twenty-eight static events with eligibility, cooldown, history, and deterministic outcomes. | Data-driven content pipeline, context weighting, structured effects, NPC/world participation, validation. |
| Education | `MISSING` | Skills exist but no institutions, enrollment, or qualifications. | Schools, courses, costs, progress, completion, dropout, career gating. |
| Career/employment | `MISSING` | Annual wages exist as simplified income. | Jobs, applications, hours, performance, promotion, termination, unemployment, reputation. |
| Health | `PARTIAL` | Health/happiness drift, recovery, fatal events, old-age mortality. | Conditions, mental health, treatment, lifestyle, chronic illness, care costs. |
| Finance | `PARTIAL` | Gold, wages, costs, pension, hardship, shop transactions. | Append-only ledger, bank balances, debt, interest, tax, investments, bankruptcy, audits. |
| Assets | `PARTIAL` | Eight inventory items with simple effects. | Property, vehicles, valuables, valuation, maintenance, mortgages, sale, inheritance. |
| Businesses | `MISSING` | None found. | Ownership, employees, cash flow, profit/loss, risk, succession. |
| Locations/institutions | `MISSING` | No persistent world locations. | Homes, schools, employers, hospitals, venues, regional costs/opportunities. |
| Death/inheritance/succession | `PARTIAL` | Death, eldest-heir succession, fixed asset/skill transfer. | Estate settlement, debts, wills, multiple asset types, business succession, genealogy continuity. |
| Chronicle | `PARTIAL` | Event text/history and full event-log persistence. | Stable structured references, filtering, family history, generated summaries, retention controls. |
| Persistence | `PARTIAL` | Transactional SQLite save/load and backups; save version 1. | Versioned v2 schema, NPC scale, legacy migration, recovery drills, retention and indexing. |
| Cloud sync | `PLACEHOLDER` | Provider-neutral contracts only. | Revision protocol, conflict handling, authentication, entitlement independence. |
| React/Tauri UI | `PARTIAL` | Existing desktop flow and commands. | Not the new primary shell; preserve for fallback and comparison. |
| Browser preview | `UNVERIFIED` | Separate localStorage simulation. | Divergent rules; must be explicitly labeled, removed from parity claims, or ported through the same core later. |
| Windows packaging | `UNVERIFIED` | Tauri configuration exists; embedding commit exists. | Packaged launch/restart/restore and future Godot native-library packaging need device proof. |
| Android | `MISSING` | No Android application/export. | Godot export, native ABIs, touch UI, process death, storage, thermal/memory tests. |
| IAP/monetization | `MISSING` | None found. | Optional ethical purchases, offline entitlement cache, restore flow, no pay-to-win progression. |
| Accessibility/localization | `MISSING` | No systematic implementation found. | Scalable text, contrast, input alternatives, content keys, locale-safe formatting. |

## 6. Reusable Rust assessment

| Component | Decision | Reason and required work |
|---|---|---|
| `game-core` state and rules | **Reuse selectively; extend behind new commands** | Pure boundary is valuable. Existing state is too small for the target and must evolve through explicit versions rather than implicit field additions. |
| SplitMix64 RNG | **Reuse with stream/version rules** | Persisted state is useful. Define named streams and stable iteration so adding one NPC system does not perturb every unrelated result. |
| Event eligibility/history/cooldown | **Reuse concepts; migrate content to stable data definitions** | Keep deterministic validation, but replace direct static coupling with validated content IDs and structured effects. |
| Annual economy | **Retain only as legacy v1 behavior** | New monthly ledger must not silently reinterpret old annual transactions. Migration records an opening balance and preserves legacy chronicle entries. |
| Dynasty/succession | **Reuse as fallback rule only** | Target estate/family behavior is broader. Existing fixed transfer rules remain the legacy path for un-migrated v1 saves. |
| `game-storage` | **Recommended reuse through the native bridge** | Transactions, migrations, WAL, and backups are proven on desktop. Android build/runtime and new schema scale remain gates. |
| `game-cloud` | **Keep optional and outside the core** | Do not make offline startup or progression depend on authentication or network availability. |
| `game-cli` | **Reuse for regression and soak testing** | Add deterministic replay, migration verification, and long-run simulation commands later. |
| Tauri `DesktopService` | **Preserve as legacy adapter** | Its load → command → atomic save pattern is useful, but Godot must use a versioned bridge rather than Tauri commands. |
| React `gameApi.ts` preview simulation | **Do not migrate as authoritative logic** | It differs from Rust and would perpetuate dual-rule drift. |
| React UI content/components | **Preserve as UX reference** | Do not attempt automatic React-to-Godot conversion. Rebuild navigation with shared content and design tokens where useful. |

## 7. Candidate architecture comparison

| Criterion | A. Pure Godot/GDScript | B. Godot + Rust GDExtension | C. Godot + separate simulation layer/service |
|---|---|---|---|
| Preserves working Rust rules/tests | Poor; rewrite required | Strong; selective reuse | Strong; selective reuse |
| Offline-first fit | Strong | Strong if Android native gate passes | Weak to moderate; local process/service lifecycle is extra complexity |
| Windows/Android build simplicity | Strongest | Moderate; per-platform native binaries | Weakest; app plus runtime/service packaging |
| Simulation performance headroom | Unknown; prototype required | Strongest likely option, but unmeasured here | Strong, with IPC overhead |
| Godot integration effort | Lowest | Moderate; DTO/FFI boundary and binding maintenance | Moderate to high; protocol/process management |
| Deterministic replay | Achievable, requires rewrite validation | Best reuse path, still needs stream discipline | Achievable, protocol must preserve ordering |
| Team/maintenance burden | GDScript only, but duplicate legacy behavior | GDScript + Rust + native build matrix | GDScript + Rust + deployment/IPC operations |
| Save compatibility | New importer required | Best chance to reuse schema/repository | Same schema possible, more deployment complexity |
| Failure isolation | Simple deployment | Native crash can terminate game; needs guard tests | Process crash can be isolated, but recovery is more complex |
| Fit for this repository | Fallback only | **Recommended with gates** | Not recommended for current offline product |

### Decision

Choose **B** for the vertical slice. Keep A as a contingency only if B fails documented Windows/Android gates and a separate rewrite is explicitly approved. Do not adopt C unless a future requirement genuinely needs a shared remote authoritative world; that is outside the current offline-first scope.

The choice is based on preserving verified behavior and minimizing total implementations, not on an unmeasured claim that Rust is always faster than GDScript. Performance must be measured with the same scenarios on both sides of the bridge.

## 8. Persistence options

| Option | Assessment | Decision |
|---|---|---|
| Rust `game-storage` + SQLite inside GDExtension | Reuses migrations, transactions, backup behavior, and checked conversions. Requires Android NDK/ABI and app-storage validation. | **Primary prototype** |
| Godot SQLite plugin + GDScript repository | Easier engine-local access but creates a second persistence implementation and migration risk. | Contingency after comparative prototype only |
| JSON/binary full-state files in Godot | Simple for tiny saves; weak for large NPC populations, atomic updates, querying, and long dynasties. | Debug/export format, not primary database |
| Remote database/service | Conflicts with offline-first and introduces availability/conflict complexity. | Out of scope for core saves |

Recommended v2 persistence uses normalized NPC, relationship, ledger, asset, and scheduled-work records rather than serializing the entire world into one growing blob. A versioned snapshot envelope may still be used for export and migration verification.

## 9. Non-destructive migration strategy

1. Freeze and record the legacy commit, save schema, fixtures, RNG behavior, and test results.
2. Keep `main`, Tauri, and legacy saves untouched. Develop behind a dedicated feature branch and separate Godot save directory.
3. Add a narrow native bridge that exposes existing read-only/create/age/choice/save/load behavior without changing rules.
4. Prove Windows Godot ↔ Rust ↔ SQLite parity against golden fixtures.
5. Prove Android native loading, database write/reopen, process-death recovery, and touch lifecycle using disposable saves.
6. Build a read-only v1 importer and v2 copy-on-write migrator. Never overwrite the original database during import.
7. Run both shells against the same fixtures where practical; compare authoritative snapshots and chronicle semantics, not random UUIDs or timestamps.
8. Enable new monthly/NPC domains only after their schemas, invariants, and tests exist.
9. Keep Tauri available until multi-generational parity, restore drills, Windows packaging, and Android acceptance pass.
10. Require an explicit release decision before deprecating the legacy shell. No automatic deletion step exists.

## 10. Required Godot vertical slice

The vertical slice is deliberately narrow:

- one new Godot project and one responsive dashboard;
- one existing Rust save opened through the proposed bridge;
- create a disposable character, perform one legacy annual advance, resolve one pending choice, save, restart, and reload;
- display authoritative stats, gold, pending decision, and chronicle;
- execute on Windows and one physical Android device;
- demonstrate original-save preservation and backup restoration;
- measure bridge latency, save size, memory, and command duration.

It excludes autonomous NPC populations, businesses, cloud, IAP, and full content migration. Those features must not be used to excuse a failed bridge or persistence gate.

### Go/no-go gates

| Gate | Required evidence |
|---|---|
| Native integration | Debug/release Windows and Android builds load the exact expected native library without editor-only dependencies. |
| Behavioral parity | Golden legacy commands match the Rust CLI for equivalent inputs, excluding documented random identity/timestamp fields. |
| Persistence | Save → terminate → reopen restores the same revision and pending decision; forced process termination cannot leave a half-applied transaction. |
| Legacy safety | A copied v1 fixture migrates to v2 while the original hash remains unchanged; failed migration leaves no usable-looking partial v2 save. |
| Android lifecycle | Background/foreground and process death do not lose the last committed action or duplicate its effects. |
| Performance | Measured results meet the agreed vertical-slice budgets on named reference devices. |
| Recovery | A corrupt or interrupted v2 attempt can be rejected and the original v1 save reopened. |

Failure of a gate keeps the project in audit/prototype state. It does not trigger a silent rewrite or deletion of the old application.

## 11. Godot/Rust API gaps

The bridge needs an explicit versioned contract rather than exposing arbitrary Rust structs:

- command envelope: protocol version, command ID, save ID, expected revision, command type, payload;
- result envelope: resulting revision, authoritative snapshot or selected DTO, structured deltas, chronicle additions, pending decisions, and domain warnings;
- stable error codes for stale revision, invalid choice, insufficient funds, missing entity, ineligible action, busy simulation, corrupt save, and unsupported version;
- no Godot `Variant`, scene node, wall-clock read, or rendering dependency inside `game-core`;
- no direct database access from UI scripts;
- command IDs and revision checks to prevent double application after retries;
- serializable DTOs with explicit integer money, IDs, dates, and enum representations;
- bounded payloads for large NPC lists, chronicle pages, and family trees.

The current direct `apply_choice` indexing and desktop-only validation must be hardened before the same core becomes a multi-frontend public boundary. `succeed` also needs an authoritative lifecycle precondition rather than relying on UI behavior.

## 12. Determinism gaps

Persisting one RNG state is insufficient for the expanded simulation:

- hash-map iteration and parallel completion order must not affect outcomes;
- content IDs, ordering, and rule versions must be stable;
- named RNG streams should isolate player events, NPC backgrounds, and cosmetic presentation;
- cosmetic dice or UI animation must never consume simulation RNG;
- wall-clock time and UUID generation must be injected or excluded from replay comparisons;
- floating-point money and cross-platform accumulations must be avoided;
- background catch-up must produce the same result whether run in one batch or several chunks;
- saves must record schema, rules, content, and protocol versions;
- a replay report must identify the first divergent tick and domain.

## 13. UI and gameplay gaps

The current annual event screen cannot represent the target coherently. Godot needs a shared authoritative dashboard and domain views for:

- current objectives, time, pending decisions, and recent consequences;
- character identity, attributes, health, personality, talents, and achievements;
- relationships and genealogy;
- education and employment;
- finance, debt, assets, and businesses;
- activities and their time/money/eligibility costs;
- locations and institutions;
- chronicle, dynasty history, saves, settings, and accessibility.

A navigation menu alone is not a simulation. Every screen must read and command the same state, and actions must produce visible cross-domain consequences.

## 14. Windows and Android gaps

### Windows

- Native DLL naming, architecture, packaging, and crash logging are unverified.
- Godot export must include the correct extension and SQLite runtime dependencies.
- Save paths, backup/restore, limited-permission installs, and antivirus interference need testing.
- Existing Tauri package success cannot be inherited as Godot evidence.

### Android

- Required ABIs, minimum SDK, NDK/Rust target linkage, and bundled SQLite behavior are unverified.
- App-private storage, backup rules, low-storage errors, and external save export need testing.
- Process death, backgrounding, interrupted writes, and duplicate lifecycle commands need tests.
- Memory/thermal limits make full-world naïve monthly iteration unsafe.
- Touch targets, text scaling, virtual keyboard, safe areas, and accessibility need device validation.
- Optional IAP requires a platform adapter while core play remains available offline.

## 15. Performance and capacity gaps

No defensible large-dynasty budget can be derived from the current one-character save. The following are **proposed acceptance targets**, not measured facts:

| Scenario | Initial target |
|---|---|
| Single ordinary player activity | p95 under 100 ms on reference Windows; under 200 ms on reference Android, excluding deliberate animation |
| Advance one year, 1,000 persistent NPCs | p95 under 2 s Windows; under 5 s Android |
| Load 100-year dynasty, 1,000 living plus historical NPCs | under 3 s Windows; under 6 s Android |
| Peak memory for that scenario | under 500 MB Windows; under 350 MB Android |
| Primary v2 database | under 50 MB before chronicle pruning/export policy, with measured growth reports |
| Save transaction after ordinary action | under 150 ms Windows; under 300 ms Android |
| Long soak | 100 in-game years and at least five generations without invariant failure, deadlock, or unbounded growth |

Reference hardware, build type, NPC distribution, event density, and chronicle retention must accompany every measurement. If targets are missed, profiling determines whether to optimize scheduling, queries, DTO pagination, or storage. A budget must never cause skipped authoritative NPC transitions.

## 16. Priority risks

| Priority | Risk | Required response |
|---|---|---|
| Critical | Treating Godot absence as a migration task already underway | Keep this as design until the vertical slice passes. |
| Critical | Android native/SQLite integration fails late | Test Android in the first engineering phase, not after desktop content work. |
| Critical | Legacy saves are overwritten or semantically changed | Copy-on-write migration, original hashes, backups, rollback fixtures. |
| Critical | NPC scheduler produces order-dependent or irreproducible worlds | Stable IDs/order, named RNG streams, replay hashes, chunked-vs-batch equivalence tests. |
| High | Godot and Rust DTOs drift | Versioned schema, generated or contract-tested bindings, compatibility fixtures. |
| High | Full snapshots and chronicle rewrite collapse at scale | Paginated DTOs, normalized persistence, append-only/chunked logs, benchmarks. |
| High | Two frontends diverge | One authoritative core; no new browser rules; explicit legacy support window. |
| High | Feature breadth produces disconnected menus | Cross-domain consequence tests and vertical slices before content expansion. |
| High | SQLite advisory/dependency risk is carried into new shell | Resolve approved dependency upgrades separately before production migration. |
| Medium | Cloud/IAP compromises offline play | Keep both optional; local committed state and progression never require network entitlement. |

The complete register, triggers, owners, and stop conditions are in `LIVING_LEGENDS_TECHNICAL_RISK_REGISTER.md`.

## 17. Migration map by subsystem

| Current | Transitional step | Target | Old-system disposition |
|---|---|---|---|
| Tauri commands | Versioned native command adapter | Godot `SimulationBridge` → Rust application service | Preserve legacy adapter during parity |
| React dashboard | Read-only Godot dashboard using existing DTOs | Responsive Godot screen library and navigation | UX reference, no automatic conversion |
| `GameState` single blob concept | Versioned DTO/import envelope | Normalized v2 world with aggregate snapshots | v1 importer retained |
| Annual aging | Legacy annual command behind bridge | Monthly tick with year macro and interruption | Kept for v1 replay/fixtures |
| Static events | Stable IDs and fixture snapshots | Validated content registry + structured effect pipeline | Original text remains legacy content only |
| Spouse/heirs | Import into explicit NPC/family records | Persistent NPC and genealogy graph | Lightweight records become migration source |
| Gold | Opening ledger balance | Integer minor-unit accounts and transactions | Preserve exact legacy amount |
| Inventory | Asset mapping table | Typed assets with valuation/maintenance | Preserve legacy item IDs |
| Chronicle strings | Immutable imported entries | Structured, paginated family/life history | Never rewrite imported text silently |
| Full save rewrite | Measure and introduce normalized repositories | Transactional incremental writes and export snapshots | Retain full snapshot for portable export |
| Browser localStorage rules | Label non-authoritative | Shared core or retired preview | No parity claim |

## 18. Audit conclusion

The repository has a useful deterministic Rust seed and disciplined desktop persistence, but it does not yet contain the persistent world described by the new product target. Most advanced systems are `MISSING`, not hidden completed features. Godot is a reasonable primary shell for the expanded Windows/Android game, while Rust remains valuable as the single simulation authority.

The safest path is therefore **retain and evolve**, not **rewrite and replace**. The next permissible engineering artifact is a disposable vertical slice behind the gates above. Full migration remains blocked until native Android, persistence, determinism, and recovery evidence exists.
