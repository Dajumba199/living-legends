# Living Legends — NPC and World Simulation Specification

Status: proposed; persistent autonomous NPC simulation is absent from the current repository
Objective: a large, coherent population without per-frame or naïve per-month full-world processing

## 1. Principles

1. Every meaningful NPC has a stable identity, age/lifecycle state, family references, and history origin.
2. NPCs continue their lives without player interaction, but detail varies by relevance tier.
3. Tier changes alter representation and scheduling, not identity or canonical history.
4. No NPC behavior runs in `_process` or depends on rendered frames.
5. Background simplification is deterministic and declared; it is not random deletion of life events.
6. Stable scheduling order and named RNG streams make batching and save/reload equivalent.
7. The world continues after player death and succession.
8. Population caps control generation, not the survival of existing important people.

## 2. NPC record layers

### Canonical identity record

Present for every living and historical NPC:

- `person_id`, names/display key, birth/death dates;
- origin and history-confidence marker;
- current lifecycle state and simulation tier;
- household/location references where known;
- immediate family edge references;
- next scheduled lifecycle tick;
- deterministic stream key/state or reproducible stream position;
- compact immutable summary for historical people.

### Materialized life record

Loaded for active and relevant NPCs, and for background NPCs when needed:

- attributes, personality, traits, skills;
- relationships and directed opinions;
- education/employment records;
- health and lifestyle;
- accounts, assets, and obligations where relevant;
- commitments, upcoming events, and recent chronicle cursor.

### Background compact record

Background NPCs retain canonical identity and essential state, but may store aggregate education/career/health/relationship state instead of every transient modifier. Detailed history is sampled only when a rule marks an event significant or when the NPC becomes relevant; unseen detail is never retroactively presented as if it had been fully simulated.

## 3. Simulation tiers

| Tier | Typical membership | Update model | Required fidelity |
|---|---|---|---|
| `ACTIVE` | Player, household, current event participants, heirs under direct interaction | Every due monthly phase with full domain state | Full activities, relationships, commitments, health, finance |
| `RELEVANT` | Close family/friends, colleagues, local institution actors, recently contacted NPCs | Monthly or scheduled multi-month phases with full materialization on interaction | Full canonical outcomes; low-importance detail may be summarized |
| `BACKGROUND` | Distant population with no current direct interaction | Deterministic scheduled cohort/lifecycle transitions | Stable identity, family, lifecycle, major events, compact state |
| `HISTORICAL` | Deceased or permanently archived people | No autonomous updates | Immutable ancestry, death, estate, achievements, and retained chronicle |

Tier assignment is computed after each tick and when the player interacts. A protection flag prevents demotion of pending-decision participants, current household members, estate parties, or anyone whose delayed update would violate an obligation.

## 4. Promotion, demotion, and catch-up

### Promotion

1. Resolve the NPC's due transitions up to the current tick using its background rules.
2. Materialize compact state into full domain records with explicit defaults derived from stored facts.
3. Load family, relevant relationships, commitments, and accounts.
4. Validate references and assign `RELEVANT` or `ACTIVE`.
5. Only then accept the player command or generate a detailed event.

Promotion must not reroll age, existing partner, children, qualifications, job, or death. Missing detail receives an `unknown` or rule-derived value with provenance, not a claim that it was previously simulated in full fidelity.

### Demotion

1. Settle all due active/relevant transitions and committed obligations.
2. Remove transient modifiers that cannot be represented, folding them into explicit compact outcomes where rules allow.
3. Store canonical state, next due tick, and significant history cursor.
4. Verify no pending player decision or protected commitment references the NPC.
5. Mark `BACKGROUND` without deleting identity or genealogy.

### Equivalence requirement

For every supported compact rule, tests compare uninterrupted detailed simulation, detailed → background → detailed transitions, and background processing in different chunk sizes. Where exact equivalence is intentionally not guaranteed, the tier rule itself must be deterministic and the difference documented as a fidelity boundary; it cannot depend on frame timing or available wall-clock budget.

## 5. Deterministic scheduler

Use a durable priority queue ordered by:

```text
(next_due_tick, phase_priority, person_id, schedule_entry_id)
```

Each `ScheduleEntry` contains owner, domain, due tick, recurrence rule, payload/version, and status. Examples include birthdays/life-stage review, tuition, wages, debt interest, health follow-up, relationship maintenance, education progression, and background cohort review.

### Monthly processing

1. Query all due entries in canonical order.
2. Materialize protected/active/relevant owners.
3. Process phase-specific domain transitions.
4. Insert newly created due entries before their phase if the rule permits; otherwise next tick.
5. Process background cohorts using stable membership and stream positions.
6. Resolve births, deaths, relationship changes, and institutional changes.
7. Recompute affected tiers and next due ticks.
8. Validate invariants and commit the tick.

The queue is persisted so restart does not skip or repeat scheduled work. Completing an entry and writing its result are transactional.

## 6. Work budgets without nondeterminism

A work budget limits how much is processed before yielding to Godot, not how much authoritative work is allowed to exist. If a tick exceeds the budget:

- persist only at defined transaction/savepoint boundaries;
- return deterministic progress (`tick`, phase, last schedule key);
- resume from the canonical next key;
- never reorder remaining entries based on processing speed;
- never mark an unprocessed NPC as updated;
- never select a different outcome because the app was backgrounded.

For a single atomic month, partial internal state must not become a user-loadable revision. If crash recovery cannot safely resume internal savepoints, roll back to the prior committed month and replay the entire tick.

## 7. NPC lifecycle

### Birth and childhood

Birth establishes identity, parent edges, household, location, and scheduled development milestones. Children age, attend education where available, form family/social bonds, and acquire development history. Guardianship and caregiving are commitments; they do not rely only on biological parentage.

### Education and entry into work

At rule-defined stages, NPCs evaluate available programs and opportunities using deterministic utility scores: aptitude, personality, family resources, local institutions, existing commitments, and stable random variation. Outcomes include enrollment, work, vocational path, unemployment, or caregiving. Major transitions create chronicle entries.

### Employment and mobility

NPCs apply for jobs, earn wages, change performance/reputation, seek promotion, resign, lose jobs, retire, and sometimes relocate. Background employment can use compact job-state transitions, but current employer, employment status, and major career changes remain canonical.

### Relationships and family formation

NPCs meet through household, education, work, location, and existing social ties. Compatibility, opinions, life stage, commitments, and events influence friendship/romance. Relationship creation requires canonical pair keys and compatible existing bonds. Marriage, separation, birth, adoption, and blended families use the same family invariants as player actions.

### Health and death

Health/lifestyle state changes through deterministic schedules and events. Background mortality uses declared rule tables with individual stream positions; active/relevant mortality can include full conditions/treatment. Death triggers the same canonical cleanup: close employment/commitments, update bonds, schedule estate/family effects, retain genealogy, and mark historical.

## 8. Utility-based NPC decisions

NPC choices use a pure scoring function:

```text
score(option) = base_weight
              + trait_modifier
              + relationship_modifier
              + resource_modifier
              + institution_modifier
              + deterministic_variation
```

Eligibility is evaluated before scoring. Options are sorted by stable option ID before selection. Scores and chosen option IDs are recorded in diagnostics for important events. No runtime LLM or network call is needed, and generated narrative cannot change authoritative outcomes.

## 9. Relationship graph model

- Canonical mutual bond key: ordered pair of person IDs plus bond category/rules.
- Directed opinion key: `(subject_id, object_id, opinion_type)`.
- Temporal partnership records preserve start/end and legal status.
- Social acquaintance edges can be lightweight and expire from active memory without deleting significant history.
- Family edges are separate and never inferred merely from a high relationship score.

Graph projections for Godot are paginated and centered on a person. The UI should not request the whole social graph. Cycle detection applies to ancestry, not ordinary social relationships.

## 10. World locations and institutions

### Location record

`location_id`, parent region, name key, population parameters, living-cost profile, service/institution IDs, opportunity modifiers, and stable generation seed. Locations are gameplay data; no 3D geometry is required.

### Institution record

`institution_id`, type, location, ownership, reputation, capacity, operating state, programs/jobs/services, and NPC role assignments. Institutions can open, close, change reputation, and generate opportunities at scheduled intervals.

### Opportunity generation

School places, job openings, treatments, and social venues are generated from stable world state and content definitions. Each opportunity has an ID and validity window. Saving/reloading cannot reroll an offer. Player/NPC acceptance consumes capacity atomically.

## 11. Population generation and limits

Initial population generation is seeded and reproducible. It creates canonical identities in dependency order: locations/institutions, people, households/family links, careers/education, social links, schedules. Validation runs before the world becomes playable.

Population limits apply to new background births/generation and ambient acquaintances, not to player descendants or protected NPCs. When a soft cap is reached, the world reduces creation of irrelevant new characters and reuses existing social pools rather than deleting living records.

Recommended initial test populations:

- vertical slice: 50–100 NPCs to expose identity/reference bugs;
- gameplay soak: 1,000 living NPCs plus historical records;
- stress test: 10,000 canonical NPCs with explicit memory/time reporting, not necessarily interactive target performance.

These are test sizes, not claims of current capacity.

## 12. Event participation and relevance

An event may promote an NPC only after eligibility is established from canonical state. Participant selection follows stable candidate order and a named stream. Once selected, all participants and the exact event instance are persisted before presenting it to the player.

If an NPC dies or becomes ineligible before a non-blocking event resolves, explicit cancellation rules apply. A blocking player decision freezes required context or defines deterministic cancellation; it cannot silently substitute another person after reload.

## 13. Chronicle policy

Record all major lifecycle transitions and player-relevant events. Low-importance background transitions may be aggregated into periodic summaries. Retention tiers:

- permanent: ancestry, birth/death, partnership legal history, inheritance, qualifications, major achievements;
- long-lived: career changes, significant relationships, major illness, relocation, business events;
- archivable: routine background summaries and low-value social detail;
- derived: UI summaries that can be rebuilt from permanent records.

Archiving must preserve every fact needed by current authoritative state and future family/estate rules.

## 14. Persistence tables and indexes

Proposed minimum records:

- `persons`, `person_compact_states`, `person_simulation_tiers`;
- `schedule_entries` indexed by `(next_due_tick, phase_priority, person_id)`;
- `relationships`, `opinions`, `family_edges`, `households`;
- `education_states`, `employment_states`, `health_states` for materialized/compact projections;
- `locations`, `institutions`, `opportunities`;
- `chronicle_entries` indexed by person/date/importance;
- `npc_stream_states` and `world_generation_metadata`.

Exact normalization is an implementation decision. The critical boundary is that canonical identity and compact state survive independently of Godot resources and UI projections.

## 15. Failure cases

| Failure | Required response |
|---|---|
| Schedule references missing person | Stop affected tick, retain diagnostics, do not silently delete history. |
| Parent cycle detected | Reject mutation before commit. |
| NPC promoted after canonical death | Return historical state; prohibit ordinary interaction. |
| Opportunity capacity exhausted | Reject acceptance atomically and offer valid alternatives. |
| Duplicate birth/partnership event | Idempotency key prevents duplicate records. |
| Background queue grows faster than processing | Defer new ambient generation, preserve due canonical work, surface diagnostics; do not skip. |
| Save occurs during long batch | Save last committed boundary and deterministic resume metadata only. |
| Content definition removed | Use versioned compatibility definition or safe unknown state; never reroll. |
| Database growth exceeds target | Archive allowed chronicle, optimize indexes/payloads; never erase required ancestry/ledger state. |

## 16. Acceptance scenarios

### Deterministic batching

Run the same 1,000-NPC fixture for 100 years using uninterrupted processing and varied work budgets. Compare canonical tick hashes, family graphs, living/dead counts, schedules, and ledger totals.

### Tier round trip

Promote and demote representative students, workers, parents, business employees, ill NPCs, and deceased ancestors. Verify identity, relationships, qualifications, debts, and significant history remain stable.

### Save/reload matrix

Save before scheduling, after NPC selection, at pending decision, after death, during estate settlement, and after succession. Reload each point and compare results to an uninterrupted control run.

### Multi-generational soak

Run at least 100 in-game years and five player generations. Validate no ancestry cycles, orphaned required references, duplicate wages/inheritance, immortal scheduled obligations, or unbounded active-tier growth.

### Platform equivalence

Run the same replay on Windows and Android. Compare authoritative hashes at every year boundary and investigate the first divergence by domain and schedule key.

## 17. Out of scope

- simulating every NPC every rendered frame;
- a mandatory 3D city or pathfinding world;
- unrestricted runtime generative-AI biographies as authoritative facts;
- deleting distant/deceased identities merely to reduce save size;
- remote shared-world synchronization as a prerequisite for offline NPC lives.
