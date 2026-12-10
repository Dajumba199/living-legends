# Living Legends — Full Life Simulation Specification

Status: proposed domain model; current repository implements only the subset identified in the migration audit
Design goal: persistent lives whose decisions propagate across time, people, institutions, money, health, and generations

## 1. Simulation scope

The player controls one active character at a time inside a persistent world. Other people study, work, age, form relationships, have children, become ill, and die according to deterministic rules and their simulation tier. The player acts through activities and decisions, not by directly editing stats.

The canonical gameplay unit is a **month**. Ordinary activities consume monthly time slots and may cost money or create obligations. “Advance year” is a convenience macro over twelve monthly ticks, with mandatory interruption points. This preserves deliberate play while avoiding twelve repetitive taps.

## 2. Common data rules

| Concept | Rule |
|---|---|
| Entity IDs | Stable opaque IDs, never array positions, display names, or Godot node IDs. |
| Time | Existing fixed 30-day month/360-day year retained initially for migration simplicity; `world_tick` counts committed months. |
| Age | Derived from birth date and current date; not incremented independently in several modules. |
| Money | Signed 64-bit minor units with checked arithmetic and explicit currency. Legacy gold maps one-to-one through a documented opening balance. |
| Attributes | Bounded integers with rule-versioned ranges; temporary modifiers are separate from base values. |
| Dates and timestamps | Simulation dates drive rules. Wall-clock timestamps are metadata only. |
| Content references | Stable IDs plus content/rules version, not localized display text. |
| Collections | Canonical ordering by stable ID or explicit priority before simulation iteration. |
| Unknown history | Explicit unknown/imported-limited markers; never fabricate detailed backstory during migration. |
| Death | Terminal for ordinary personal actions, but records remain queryable for genealogy and history. |

## 3. Identity and life stage

### `PersonIdentity`

- `person_id`
- `given_name`, `family_name`, optional chosen/display name
- `birth_date`, optional `death_date`
- `birth_location_id`, current `household_id` and `location_id`
- pronouns/gender fields as product content requires, separated from biological-parent rules
- `generation_index` relative to dynasty founder where applicable
- `origin`: player-created, generated, imported, or descendant
- `history_confidence`: complete or imported-limited

Life stage is derived from age and rule configuration: infant, child, adolescent, young adult, adult, older adult. Life stage gates activities and responsibilities but does not by itself determine personality, relationship consent, or career competence.

### Tests and failures

- Age and life stage agree at month boundaries.
- Dead people cannot perform ordinary activities.
- Renaming does not change genealogy, debts, or relationship IDs.
- Missing location/household references block the affected action and surface a recoverable validation error.

## 4. Character attributes, personality, talents, and history

### Core attributes

Initial attribute set: health, happiness, energy, intelligence, charisma, discipline, empathy, ambition, creativity, and stress. Skills are separate learned competencies. The exact range is rule-versioned; UI must not hard-code 0–100 assumptions.

### Personality

Personality uses stable traits and measured tendencies rather than a single alignment label. Examples include cautious/bold, reserved/outgoing, patient/impulsive, and cooperative/competitive. Personality influences preferences, event weights, NPC compatibility, and optional checks; it does not remove player agency.

### Traits and modifiers

- `TraitDefinition`: stable ID, category, conflicts, eligibility, display key.
- `TraitInstance`: acquisition tick, source, optional expiry, severity.
- `Modifier`: target, operation, value, duration, source, stacking key.

Traits may represent talents, strengths, weaknesses, habits, achievements, or social reputation, but these categories remain distinct for UI and rules. Achievements are records of accomplishment and must not silently become permanent stat bonuses unless explicitly designed.

### History

`LifeHistoryEntry` references the originating command/event, participants, tick, structured facts, and localized narrative key. History is append-oriented and survives succession. Sensitive or lengthy entries can be filtered in UI without deleting authoritative records.

### Tests and failures

- Base and temporary modifiers cannot stack beyond their declared policy.
- Conflicting traits are rejected or resolved by explicit replacement rules.
- Removing a content pack never invalidates a save; unknown definitions display a safe fallback.
- Attribute overflow/underflow uses checked arithmetic and declared clamping only at the final effect handler.

## 5. Time, activities, and commitments

### Time slots

Each month provides a rule-defined number of personal action slots, initially four. Work, education, caregiving, and illness may reserve slots. Activities declare slot cost, money cost, eligibility, cooldown, risk, targets, and effects. Unused ordinary slots expire at month end; they are not a currency and cannot be purchased.

### Commitments

`Commitment` represents ongoing employment, enrollment, treatment, caregiving, or business duty. It defines reserved time, start/end conditions, missed-commitment consequences, and interruption behavior. The dashboard shows available time before an activity is confirmed.

### Monthly order

1. Validate no unresolved blocking decision and acquire the turn.
2. Advance calendar and materialize due NPC records.
3. Run due commitments and scheduled obligations in stable priority order.
4. Apply income, expenses, debt interest, tuition, and maintenance.
5. Advance active/relevant NPC lives and deterministic background cohorts.
6. Update education, career, health, and relationship progress.
7. Generate/select world and personal events.
8. Persist any pending decision at a committed boundary.
9. Apply recovery, drift, cooldowns, and scheduled follow-ups.
10. Resolve deaths and estates; validate invariants and commit.

No effect may depend on whether the player used the month or year button.

## 6. Relationships and social bonds

### Separate mutual and directed state

`RelationshipBond` stores shared state between two people: relationship type, affection, trust, commitment, conflict, relationship start/end dates, and shared history. `Opinion` stores directed attitudes such as admiration, resentment, fear, or obligation. This allows one person to trust more than the other without corrupting a mutual friendship score.

Supported bond categories include friend, romantic partner, spouse, ex-partner, rival, mentor, caregiver, and colleague. Types may coexist only under explicit compatibility rules. Romance and marriage are not the same field.

### Social actions

Talk, spend time, give a gift, apologize, support, ask out, reconcile, argue, end relationship, propose, marry, divorce, and maintain contact. Costs and eligibility depend on age/life stage, existing bonds, location, time, money, health, and prior history.

### Autonomous change

NPCs can initiate contact, deepen or end relationships, and respond to neglect, compatibility, conflict, distance, and major events. Player-facing decisions are persisted when input is required. Background relationships use deterministic transitions and create meaningful chronicle entries rather than arbitrary random breakups every tick.

### Tests and failures

- No self-relationship or duplicate canonical pair key.
- Ending a marriage preserves ex-spouse history and existing children.
- Reconciliation creates new state/history; it does not erase conflict records.
- Death closes active commitments while preserving the historical bond.

## 7. Family and genealogy

### Typed family edges

- biological parent/child;
- adoptive parent/child;
- legal guardian/ward;
- step-parent/step-child, derived from partnership plus explicit legal/social record where needed;
- sibling, half-sibling, and step-sibling, preferably derived from parent edges rather than duplicated manually;
- household membership and caregiving responsibility, which are not ancestry.

Partnership/marriage records are temporal and separate from parentage. Genealogy traversal supports ancestors, descendants, grandparents, grandchildren, siblings, cousins, in-laws, and dynasty heirs without treating household membership as blood relation.

### Reproduction, birth, and adoption

Birth and adoption commands/events validate participants, timing, eligibility, and content rules. A newborn receives a stable ID, exact birth date, family edges, household, genetics/personality inputs only as the original rule set defines, and an initial simulation tier. Adoption creates legal/family history without falsifying biological edges.

### Invariants

- Biological ancestry cannot contain cycles.
- A person cannot be born after their recorded death or before an impossible parent date under configured rules.
- Every parent/child edge references existing persistent identities.
- Sibling derivation is consistent after adoption, divorce, remarriage, and death.
- Family-tree pagination cannot change authoritative edges.

## 8. Education

### Records

`Institution`, `ProgramDefinition`, `CourseDefinition`, `Enrollment`, `Qualification`, and `EducationHistory`. Programs define duration, tuition, prerequisites, time commitment, performance rules, and resulting qualifications.

### Lifecycle

Explore → apply → accept/decision → pay or finance → enroll → allocate time → periodic assessment → progress/probation → graduate, withdraw, or fail. Scholarships, loans, work-study, interruptions, and returning to education connect finance, employment, stress, health, and family responsibilities.

Education affects career eligibility and performance; it is not a cosmetic badge. Career success must not require every character to follow one educational path where vocational alternatives are defined.

### Tests and failures

- Tuition and enrollment are atomic.
- Insufficient time/money prevents activation or produces an explicit financing decision.
- Qualification is awarded once and persists after institution closure.
- Dropping out preserves completed coursework and debt.

## 9. Career and employment

### Records

`JobDefinition`, `Employer`, `Employment`, `PerformanceReview`, `Promotion`, `CareerHistory`, and `ProfessionalReputation`. Jobs define qualifications, skills, location, schedule, pay, progression, risk, and demand.

### Lifecycle

Discover opening → apply → deterministic evaluation → offer decision → employment → scheduled wage and time commitment → performance/promotion/discipline → resignation, termination, retirement, or employer closure.

Unemployment is a real state with expenses, job-search activities, stress, and available support. Professional reputation follows verified history and events rather than a global arbitrary multiplier.

### Tests and failures

- No overlapping full-time commitments unless rules permit.
- Required qualifications are checked at application and validated again at hiring.
- Wages stop after termination/retirement, with final-period settlement defined.
- Employer closure preserves career history and creates unemployment rather than deleting employment records.

## 10. Health and lifestyle

### Model

Physical and mental health include base wellbeing, energy, fitness, stress, lifestyle habits, acute conditions, chronic conditions, injuries, treatment plans, and recovery progress. Conditions define eligibility, severity, symptoms, duration, contagion only if explicitly designed, treatment options, costs, mortality influence, and follow-up schedules.

### Actions and progression

Exercise, sleep/recovery, diet/lifestyle choices, social support, overwork, substance-related content where appropriate, checkups, treatment, therapy, medication adherence, and caregiving all use the shared activity/time/finance systems. Health affects available time, work, education, relationships, and mortality; those systems also affect health.

Treatment is not guaranteed instant recovery. It may reserve time/money over several months and modify probabilities deterministically. A fatal outcome enters the death/estate pipeline, not a UI-only game-over overlay.

### Tests and failures

- Treatment cannot target a dead/nonexistent person.
- Recovery and condition expiry are stable across save/reload.
- Inability to pay creates an explicit alternative/consequence, not negative money by accident.
- Mortality respects guaranteed boundary rules and never double-settles an estate.

## 11. Finance, debt, tax, and investment

### Ledger

Use accounts and balanced postings. Every transaction has at least two postings whose minor-unit debits and credits balance per currency. Accounts belong to people, households, businesses, estates, institutions, or system categories. UI balances are derived from committed postings.

Core accounts include cash/bank, income categories, living costs, tuition, healthcare, tax, interest, asset purchases/sales, business equity, debt principal, and inheritance. Ledger entries are append-oriented; corrections use reversing entries.

### Obligations

`DebtAgreement` stores principal, rate rule, payment schedule, collateral/lien, delinquency state, and creditor. Interest and payments run at scheduled ticks. Tax rules are versioned by jurisdiction/location and calculated through the same ledger. Bankruptcy is a legal/financial state that restructures obligations and assets according to explicit rules; it is not simply setting money to zero.

### Investment

Investments are asset positions with valuation rules and risk events, not a free money button. Returns, losses, fees, and liquidity are posted through the ledger. Deterministic market state belongs to the world simulation.

### Invariants

- Every transaction balances; account balances use checked arithmetic.
- Debt payment separates principal, interest, and fees.
- An asset sale cannot spend proceeds before ownership/lien settlement.
- Estate transfers preserve creditor and ownership history.
- Replaying the same command cannot duplicate a posting.

## 12. Assets and property

`Asset` has a stable ID, type, owner/account, acquisition date, condition, location, valuation, maintenance schedule, attached debt/lien, and status. Types include homes, vehicles, valuables, and investment positions where appropriate.

Actions include buy, sell, maintain, repair, move in/out, rent, insure if designed, and bequeath. Assets affect living costs, happiness, health, location, family household, and net worth. Valuation changes are unrealized until a defined transaction/event realizes them.

Failures such as missing funds, existing lien, occupied property, or dead owner reject the command atomically. Tests cover depreciation, missed maintenance, forced sale, co-ownership policy, and inheritance.

## 13. Businesses

`Business` is a separate legal/financial entity with owners, employees, cash accounts, products/services, reputation, expenses, assets, and operating status. Personal and business accounts must not be interchangeable without an explicit owner investment, wage, dividend, or loan transaction.

Operations consume monthly time and process employee wages, demand, revenue, costs, maintenance, and profit/loss. Employees are persistent NPCs when relevant. Failure can produce debt, layoffs, closure, sale, or bankruptcy. Ownership transfers through sale, death, will, or succession rules.

Business is classified `LATER` relative to the first coherent life loop because it depends on stable career, NPC, asset, and finance systems.

## 14. Locations and institutions

The world is a persistent graph of locations and institutions, not a required 3D open world. `Location` stores region, living-cost modifiers, services, opportunities, and connected locations. `Institution` stores type, ownership, reputation, capacity, programs/jobs/services, and operating state.

Homes, schools, employers, hospitals/clinics, government services, banks, and social venues provide activities and event context. Moving changes household, costs, available opportunities, relationships/distance, and scheduled commitments through one effect batch.

## 15. Events and consequences

Events are selected from eligible definitions using current context, stable weights, history, cooldowns, and deterministic RNG. An event instance freezes its definition version, participants, seed/result context, and offered choices. Saving and reloading cannot reroll it.

Choices emit typed effects and follow-ups. One choice may change stress, a relationship, career performance, money, health, and chronicle together. No event directly edits the database or invokes UI.

Detailed event/activity rules are in `LIVING_LEGENDS_GAMEPLAY_AND_CONSEQUENCE_SPEC.md`.

## 16. Death, estates, and succession

Death records cause/context where known, date, age, surviving relationships, and chronicle. The estate pipeline then:

1. freezes new personal commands;
2. identifies assets, accounts, debts, businesses, and obligations;
3. validates will/heir rules and legal decisions;
4. settles required expenses, creditors, and transfers in stable order;
5. records every transfer and preserves historical ownership;
6. offers eligible heir/succession choice if dynasty play continues;
7. activates the heir at the correct date with inherited consequences, not a reset world.

No-heir, contested-estate, minor-heir, and insufficient-liquidity cases require explicit rules. The world, surviving NPCs, institutions, and chronology continue after the player character dies.

## 17. Chronicle and generational history

Chronicle entries are structured references plus narrative keys. They support filters for person, family, domain, location, year, and importance. Generational summaries aggregate verified entries; they do not invent unseen events. Historical NPCs and deceased ancestors remain searchable within retention limits.

A retention policy may archive detailed low-importance background entries, but cannot delete ledger integrity, ancestry, death, inheritance, or achievement records required by current state.

## 18. Cross-system examples

### Study while working

Enrollment reserves time and tuition → less time remains for overtime/social activities → stress may rise and work performance may fall → qualification unlocks a job → higher wage changes tax, housing options, and family opportunities → all steps enter one chronology.

### Neglected relationship

Work commitment consumes shared time → bond maintenance falls and directed opinion changes → NPC initiates a reconciliation decision → player apology consumes time and may restore trust → ignored decision can lead to separation, household change, expenses, and child caregiving schedules.

### Illness with debt

A health condition reduces energy/work capacity → income and performance change → treatment requires time and money → borrowing adds scheduled interest → missed payment affects assets and stress → death or recovery propagates to estate, employment, family, and chronicle.

### Inheritance

Death creates estate → debts and business payroll remain obligations → heir receives specific assets and liabilities → household/location may change → surviving relationships persist → next generation continues the same world tick and history.

## 19. Feature classification

| Feature | Classification |
|---|---|
| Monthly time, activities, player attributes, pending decisions | `CORE` |
| Persistent identity, NPC lifecycle, relationships, basic family | `CORE` |
| Education, employment, health, basic finance | `CORE` |
| Chronicle, death, inheritance, generational continuation | `CORE` |
| Locations and institutions as data-driven opportunities | `CORE` |
| Extended personality/talents/achievements | `CORE`, introduced incrementally |
| Debt, tax, investments, property | `OPTIONAL` after basic ledger, required before full finance claim |
| Businesses and employees | `LATER` |
| Rich genealogy views and historical search | `OPTIONAL`, underlying genealogy is `CORE` |
| Cloud sync and optional IAP | `LATER` |
| Remote shared world/service | `OUT OF SCOPE` |
| Mandatory 3D open world | `OUT OF SCOPE` |
| Runtime dependence on generative AI | `OUT OF SCOPE` |

## 20. Domain acceptance suite

- Create, save, reload, and replay a character without identity drift.
- Perform activities that consume time/money exactly once and affect at least two domains.
- Advance twelve individual months and one macro-year to the same authoritative state.
- Preserve a pending decision across restart without reroll or duplicate effects.
- Maintain consistent family and relationship graphs through marriage, divorce, adoption, remarriage, and death.
- Complete education and use its qualification in a career application.
- Reconcile wages, expenses, debt, and asset transfers against the ledger.
- Recover from illness/treatment without losing scheduled follow-ups.
- Continue through at least five generations with stable world chronology.
- Validate all invariants after every soak tick and at every save boundary.
