# Living Legends — Gameplay and Consequence Specification

Status: proposed; current gameplay consists primarily of annual choices and shop purchases
Design rule: every meaningful action belongs to the same time, cost, eligibility, effect, and chronology pipeline

## 1. Player loop

1. Review current life, commitments, needs, opportunities, and recent consequences.
2. Choose an activity, relationship action, application, purchase, treatment, or other command.
3. Inspect time cost, money cost, eligibility, meaningful risks, and likely beneficiaries/targets.
4. Confirm the command; resolve a transparent check only when the activity definition requires one.
5. Apply cross-domain effects atomically and show a concise consequence report.
6. Resolve any pending decision created by the action.
7. Advance a month or use the year macro; react to autonomous NPC/world changes.
8. Build education, career, relationships, health, assets, and family over generations.

There is no single optimal stat-maximizing loop. Time, obligations, money, health, and relationships constrain one another.

## 2. Activity definition

Each activity is versioned data with:

- stable `activity_id`, category, display/localization keys, and rules version;
- actor/target/location/institution requirements;
- life-stage, trait, qualification, relationship, health, employment, and cooldown eligibility;
- personal time-slot cost and any commitment reservation;
- ledger cost/reward definition;
- optional deterministic check;
- weighted outcome table and typed effect batches;
- follow-up event/schedule definitions;
- repetition, history, and cooldown policy;
- risk disclosure and accessibility-safe presentation.

Eligibility failure happens before time, money, or RNG is consumed. If an activity has a legitimate entry cost despite later failure, that ordering and cost must be explicit in the definition and UI.

## 3. Initial activity families

| Family | Original activity examples | Primary connections |
|---|---|---|
| Self-development | Read, take a workshop, practice a skill, pursue a hobby | Time, skill, stress, happiness, money |
| Social | Call, visit, spend time, give a gift, apologize, support | Time, money, bond, opinion, stress |
| Romance/family | Ask out, propose, reconcile, divorce, caregiving, family gathering | Family graph, household, finance, health |
| Education | Research programs, apply, study, attend exam, withdraw | Tuition, time, qualifications, stress |
| Career | Search jobs, apply, work extra, request promotion, resign, network | Employer, performance, wage, reputation, health |
| Health | Exercise, rest, checkup, therapy, follow treatment | Time, money, conditions, energy, mortality |
| Finance | Open account, budget, borrow, repay, invest, pay tax | Ledger, debt, credit/legal state, stress |
| Assets | Buy/sell/maintain home or vehicle, move household | Money, debt, location, living costs, family |
| Community/leisure | Volunteer, attend venue, travel, join a club | Location, relationships, happiness, money |
| Business | Plan, register, operate, hire, close | Later-phase finance, NPC, assets, reputation |

These are architectural examples, not copied proprietary text or databases. Final writing and balancing require original content.

## 4. Activity outcome model

An outcome is not merely “success” or “failure.” It may contain:

- immediate typed effects;
- temporary/permanent modifiers;
- new or changed commitments;
- relationship and family transitions;
- scheduled follow-ups;
- event/decision offers;
- chronicle entries;
- explicit side effects even when the primary goal fails.

Example: studying can improve course progress while increasing stress and reducing available social time. A rejected job application can still increase interview experience or create a professional contact, if defined.

## 5. Optional checks and dice

Checks are reserved for uncertain actions where probability adds value. Routine actions should resolve deterministically without unnecessary dice.

`CheckDefinition` contains:

- ability/skill/trait modifiers;
- difficulty or opposed target;
- bounded modifier stacking rules;
- named gameplay RNG stream;
- critical/ordinary outcome table if used;
- preview information permitted to the player.

The core computes and records the authoritative roll, modifiers, and outcome. Godot may animate a die using that result, but animation timing and cosmetic randomness cannot affect it. Reloading cannot reroll. The UI shows enough information to make risk understandable without exposing every hidden narrative variable.

## 6. Event definition and registry

### Definition

- stable `event_id`, version, category, tags, and localization keys;
- participant roles and selection constraints;
- hard eligibility predicates;
- contextual weight modifiers;
- cooldown, repeatability, and mutually exclusive event groups;
- choice definitions and typed effects;
- follow-up schedules/events;
- importance and chronicle policy;
- content-pack ownership and compatibility requirements.

### Registry validation

Before content is accepted:

- IDs and references are unique and resolvable;
- localization keys exist or use an intentional fallback;
- weights are valid and at least one outcome is reachable where required;
- numeric ranges, durations, and money values are bounded;
- effects reference registered handlers and valid targets;
- choices have deterministic IDs and legal follow-ups;
- no content executes code, SQL, file access, or network calls;
- cyclic follow-ups have explicit exits/cooldowns;
- incompatible trait/life-stage combinations are tested.

Invalid content fails the build or disables the pack with a diagnostic; it must not crash a running save silently.

## 7. Weighted selection

Selection occurs only after hard eligibility filters. Weight is not a probability guarantee across the whole game. A candidate weight can be modified by age/life stage, traits, relationships, health, career, location, recent history, and world state.

```text
eligible candidates
→ canonical sort by event_id
→ calculate bounded integer weights
→ exclude zero/negative weights
→ deterministic weighted draw from named stream
→ persist event instance and participants
→ present or schedule
```

History and cooldowns prevent repetitive event chains. A “nothing major happens” outcome is valid and often necessary. Dynamic complexity must not mean a crisis every month.

## 8. Pending decisions

`PendingDecision` stores:

- decision/event instance ID and definition version;
- actor and participant IDs;
- exact offered choice IDs and relevant display context;
- authoritative roll/context already drawn, if any;
- creation tick and expiry/cancellation rule;
- blocking scope: time only, domain, or specific action;
- original RNG/stream positions needed for deterministic resolution.

Saving, closing, upgrading presentation, or changing screens cannot discard or reroll it. Unknown/stale choices return a stable error without applying costs. If cancellation is allowed, it is a rule-defined choice with its own effects and chronicle, not silent deletion.

## 9. Typed effect schema

Illustrative effect families:

| Effect | Required operands | Validation |
|---|---|---|
| `attribute.adjust` | person, attribute, delta, source, stacking policy | bounds, alive/eligible actor |
| `modifier.apply` | person, modifier, duration, stacking key | conflicts, duration, source |
| `relationship.adjust` | canonical bond, dimension, delta | pair/type compatibility |
| `relationship.transition` | pair, from/to state, effective date | legal transition and existing state |
| `family.add_edge` | parent/child or guardian relation, type | ancestry and date invariants |
| `ledger.post` | balanced transaction template, accounts | currency, funds/credit policy, overflow |
| `employment.transition` | person, employer/job, transition | qualification/capacity/current state |
| `education.progress` | enrollment, amount/assessment | active enrollment, time/result |
| `health.condition.apply` | person, condition, severity, source | alive person, clinical rule bounds |
| `asset.transfer` | asset, from/to owner, settlement | ownership, lien, estate state |
| `schedule.add` | owner, due tick, payload/version | no duplicate, valid future rule |
| `chronicle.append` | participants, narrative key, facts | stable references, importance |
| `decision.offer` | event/choice set, blocking scope | no incompatible existing blocker |

Handlers run in a documented order. Derived effects are queued with a strict depth/count limit and cycle diagnostics. The entire effect batch passes invariants before commit.

## 10. Consequence propagation examples

### Accept a demanding job

- employment becomes active and reserves time;
- wage schedule and tax accounts are created;
- commute/location and living costs may change;
- stress/health and relationship maintenance are affected;
- new colleagues/events become available;
- chronicle records employer, role, and origin command.

### Support a friend through illness

- time and possibly money are committed;
- friend receives treatment/support modifiers;
- mutual trust and directed gratitude may change;
- player's work/study availability and stress can change;
- follow-up decisions are scheduled;
- both histories reference the same event instance.

### Buy a home with debt

- funds, loan principal, fees, and property ownership post atomically;
- household/location and living costs update;
- maintenance and payment schedules begin;
- family happiness/space effects apply if defined;
- future estate includes both property and lien.

### Divorce with children

- marriage becomes historical and ex-spouse bond remains;
- household, expenses, assets, and caregiving commitments update through explicit decisions;
- children retain both ancestry and relationships;
- stress/opinion changes apply to affected people;
- future reconciliation does not erase the divorce record.

## 11. Consequence feedback UX

After each command, show:

- primary outcome and authoritative roll details where relevant;
- time and money spent;
- stat/condition changes with old/new values;
- relationship/family changes;
- new qualifications, job, asset, debt, or schedule;
- newly pending decisions and why they block;
- a link to the corresponding chronicle entry.

Use grouped, concise summaries with an optional detail view. Do not flood the player with every background NPC update. Important off-screen changes appear in a monthly digest; full details remain in chronicle/history.

## 12. Godot screen architecture

| Screen | Required content and actions |
|---|---|
| Life dashboard | Date/age, active character, available time, money/net cash flow, health/stress, commitments, current decision, recommended opportunities, recent consequences |
| Activities | Filtered catalog, eligibility, costs, targets, risks, cooldowns, original descriptions |
| Character | Identity, attributes, skills, personality, traits, talents, achievements, history |
| Relationships | Bonds and directed context, social actions, household, recent interactions |
| Family tree | Ancestors/descendants, biological/adoptive/step relations, spouses/ex-spouses, heir status |
| Education | Programs, applications, enrollment progress, tuition/debt, qualifications |
| Career | Current job, performance, schedule, opportunities, applications, reputation, history |
| Health | Wellbeing, lifestyle, conditions, treatments, scheduled care, eligible actions |
| Finance | Balances, cash flow, ledger categories, debt, tax, investments, transaction detail |
| Assets/business | Owned property/valuables, maintenance/loans, later-phase companies and employees |
| World | Location, institutions, opportunities, moving/services |
| Chronicle/dynasty | Filterable timeline, life summaries, family legacy, prior generations |
| Save/settings | Save metadata, backup/export/import, accessibility, audio/display, optional platform services |

Every screen uses the same revision-bound session. Returning from a screen cannot reset a decision, duplicate a command, or show stale money/time.

## 13. Responsive Windows/Android requirements

- Phone-first single-column layouts at narrow widths; multi-pane dashboard only when space permits.
- Minimum touch targets and spacing defined in the shared theme; no hover-only information.
- Safe-area, virtual keyboard, back button, and Android lifecycle handling.
- Scalable text, readable contrast, color-independent status indicators, reduced-motion option.
- Dice/consequence animations are skippable and never delay authoritative commit.
- Large lists use paging/virtualization; family trees use focused/paginated projections.
- Controller/keyboard navigation where practical on Windows; focus order is tested.
- Monetary/date formatting uses locale display while underlying values remain stable.

## 14. Monetization boundaries

Acceptable optional IAP candidates:

- cosmetic UI themes and portrait/frame packs;
- supporter packs with original cosmetic content;
- optional convenience services that do not alter outcomes, subject to product review.

Not permitted:

- paid stat boosts, better genes, superior inheritance, or guaranteed job/relationship success;
- paid rerolls of events, checks, death, illness, or NPC outcomes;
- purchasable time slots or skipping core progression;
- paid random loot affecting life outcomes;
- requiring login, ads, or payment to continue generations or open existing local saves.

Purchases are optional adapters around platform services. Entitlement loss cannot remove earned simulation progress. Cosmetic content must have a safe fallback and cannot change deterministic content hashes.

## 15. Content authorship and originality

All narrative events, names, descriptions, UI writing, icons, and databases must be original or appropriately licensed. BitLife/E-Life references define broad genre expectations only. No proprietary code, text, art, event database, or reverse-engineered confidential data enters the repository.

Writers work against the event/effect schema and deterministic fixtures. Narrative variants may provide flavor, but the authoritative outcome remains the typed effect batch. Localization does not create rule differences.

## 16. Gameplay acceptance tests

1. An activity with insufficient time/money is rejected without cost or RNG consumption.
2. A valid activity changes every declared domain exactly once and survives reload.
3. Double tap/retry with one command ID cannot duplicate wages, purchases, gifts, or relationship transitions.
4. A risky check produces the same recorded result after restart and cosmetic animation skip.
5. Event weighting respects hard eligibility, cooldowns, stable order, and reproducible seeds.
6. Every pending choice is valid after save/reload and incompatible choices fail safely.
7. A study-work loop demonstrably connects tuition, time, stress, performance, qualification, and wage.
8. A relationship-family loop survives separation, remarriage, adoption, and generational traversal.
9. Death interrupts macro advancement and enters estate/succession without auto-choosing an heir.
10. Optional IAP/network disabled produces identical core gameplay outcomes.

## 17. Content expansion gate

Do not respond to limited gameplay by adding hundreds of disconnected events. Expand only when:

- the core activity/effect path is stable;
- existing content has cross-domain tests;
- repetition and cooldown telemetry are measurable;
- new domains have persistence and migration support;
- NPC and year-macro performance remain within budgets;
- writers can validate content without modifying engine code.
