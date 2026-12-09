# Database Schema

The MVP schema lives in `crates/game-storage/migrations/0001_initial.sql`. It
defines nine domain tables; a tenth table, `schema_migrations`, is created by the
migration runner (see `DATABASE_MIGRATIONS.md`) and is not part of the migration
SQL file itself.

## 1. Entity-relationship diagram

```mermaid
erDiagram
    saves ||--o{ characters : "1:N (ON DELETE CASCADE)"
    saves ||--|| world_state : "1:1 (save_id PK/FK)"
    saves ||--|| simulation_state : "1:1 (save_id PK/FK)"
    saves ||--o{ life_events : "1:N (ON DELETE CASCADE)"

    characters ||--o{ character_attributes : "1:N (CASCADE)"
    characters ||--o{ character_skills : "1:N (CASCADE)"
    characters ||--o{ character_traits : "1:N (CASCADE)"
    characters ||--o{ character_inventory : "1:N (CASCADE)"

    saves {
        text id PK "UUID v4"
        text name
        integer save_version
        text created_at
        text updated_at
        text last_played_at
    }
    characters {
        text id PK "UUID v4"
        text save_id FK
        text name
        text species
        integer age_years
        integer health
        integer gold
        integer is_alive
        text profession
    }
    world_state {
        text save_id PK_FK
        text world_name
        integer seed
        integer generation_version
    }
    simulation_state {
        text save_id PK_FK
        integer calendar_year
        integer calendar_month
        integer calendar_day
        integer rng_state
        integer rng_steps
    }
    life_events {
        integer id PK
        text save_id FK
        integer sequence
        text event_type
        text title
        text description
        integer year
        integer month
        integer day
    }
```

(For brevity the four `character_*` child tables are shown as relationships
above; their full definitions are in the DDL below.)

## 2. Primary-key strategy

| Table | Primary key | Notes |
| --- | --- | --- |
| `saves` | `TEXT` (UUID v4) | Client-generated UUID; never exposed to the user as a sortable/guessable integer. |
| `characters` | `TEXT` (UUID v4) | Same rationale; a character may eventually be referenced across saves. |
| `character_attributes` | `INTEGER AUTOINCREMENT` | Synthetic key; identity is `(character_id, key)` via `UNIQUE`. |
| `character_skills` | `INTEGER AUTOINCREMENT` | Same; `UNIQUE (character_id, key)`. |
| `character_traits` | `INTEGER AUTOINCREMENT` | Same; `UNIQUE (character_id, trait)`. |
| `character_inventory` | `INTEGER AUTOINCREMENT` | Same; rows are item instances (stack by `quantity`). |
| `world_state` | `TEXT` `save_id` | 1:1 with a save — the save id *is* the key. |
| `simulation_state` | `TEXT` `save_id` | 1:1 with a save. |
| `life_events` | `INTEGER AUTOINCREMENT` | Append-only log; ordered by `(save_id, sequence)` with a `UNIQUE` constraint. |
| `schema_migrations` | `TEXT` `version` | Managed by the runner, not the migration SQL. |

Why UUID v4 for entity identity: saves and characters are created in-game and
may outlive a single machine (future cloud sync, import/export). A random UUID
collision is negligible, and IDs need no central allocator — important when the
same save may later be reconciled against a cloud copy.

## 3. Foreign-key relationships

All FKs are declared `ON DELETE CASCADE` so deleting a save removes every
dependent row in one statement, with no orphan cleanup in application code:

- `characters.save_id → saves.id` (CASCADE)
- `character_attributes.character_id → characters.id` (CASCADE)
- `character_skills.character_id → characters.id` (CASCADE)
- `character_traits.character_id → characters.id` (CASCADE)
- `character_inventory.character_id → characters.id` (CASCADE)
- `world_state.save_id → saves.id` (CASCADE, 1:1)
- `simulation_state.save_id → saves.id` (CASCADE, 1:1)
- `life_events.save_id → saves.id` (CASCADE, 1:N)

FKs are enforced because `open_database` runs `PRAGMA foreign_keys = ON`
(SQLite defaults this OFF). Integration tests assert both that orphan inserts
are rejected and that deletes cascade.

## 4. Index strategy

Indexes exist only where queries filter or order by a foreign key:

- `idx_characters_save` on `characters(save_id)` — look up the character(s) of a save.
- `idx_attributes_character` on `character_attributes(character_id)`.
- `idx_skills_character` on `character_skills(character_id)`.
- `idx_traits_character` on `character_traits(character_id)`.
- `idx_inventory_character` on `character_inventory(character_id)`.
- `idx_life_events_save` on `life_events(save_id, sequence)` — the event log is
  always read ordered by `sequence` within a save, so the index also serves as
  the sort.

`world_state` and `simulation_state` need no extra index: their `save_id`
primary key is already a covering key for the 1:1 lookup. The `UNIQUE`
constraints on the `character_*` child tables (`(character_id, key)`, etc.) are
backed by implicit indexes, which doubles as the lookup path.

## 5. Normalization rationale

The schema is in third normal form for its current scope:

- Key/value pairs that are inherently a map (`attributes`, `skills`) are stored
  as `(character_id, key, value)` rows rather than hard-coded columns, so adding
  a new attribute or skill never requires a migration.
- Traits are a set (`(character_id, trait)` with a `UNIQUE` constraint).
- Inventory items are rows with a stack `quantity`, not a serialized blob, so a
  single item can be queried or summed.
- World generation parameters (`world_state`) and simulation progress
  (`simulation_state`) are split 1:1 off `saves` so they can evolve
  independently of the save-slot header.

### MVP cut — deferred domain (documented as future)

The following domain concepts are **deliberately not modeled yet**. They are
documented here so future migrations have a clear home and are not guessed at:

- **World regions, locations, and factions** — the MVP persists only the world
  name, seed, and generation version; the world is regenerated deterministically
  from the seed.
- **NPCs** — `characters` models the single player character today; the table's
  `species`/`profession` columns are generic enough that NPCs can reuse the type
  later (the source comments note this).
- **Dynasties and families** — no relationship model exists yet; the player
  character has no parents, children, or lineage links.
- **Economy** — `gold` is a scalar on `characters`; there is no market, price,
  or trade table.

None of these are "missing features" in the schema sense — they are future
systems that will each arrive with their own migration when their game design is
settled.

## 6. Exact DDL (verbatim from `0001_initial.sql`)

```sql
-- 0001_initial: MVP persistence schema.
-- Never edit this file after it ships; add a new migration instead.

-- Save slots (metadata + header).
CREATE TABLE saves (
    id              TEXT PRIMARY KEY,          -- UUID v4
    name            TEXT NOT NULL,
    save_version    INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    last_played_at  TEXT NOT NULL
);

-- Player/NPC character identity and scalar state.
-- MVP writes one player character per save; the table allows more later.
CREATE TABLE characters (
    id          TEXT PRIMARY KEY,               -- UUID v4
    save_id     TEXT NOT NULL REFERENCES saves(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    species     TEXT NOT NULL,
    age_years   INTEGER NOT NULL DEFAULT 0,
    health      INTEGER NOT NULL DEFAULT 100,
    gold        INTEGER NOT NULL DEFAULT 0,
    is_alive    INTEGER NOT NULL DEFAULT 1,     -- SQLite BOOLEAN
    profession  TEXT
);
CREATE INDEX idx_characters_save ON characters(save_id);

CREATE TABLE character_attributes (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    character_id TEXT NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    key          TEXT NOT NULL,
    value        INTEGER NOT NULL,
    UNIQUE (character_id, key)
);
CREATE INDEX idx_attributes_character ON character_attributes(character_id);

CREATE TABLE character_skills (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    character_id TEXT NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    key          TEXT NOT NULL,
    value        INTEGER NOT NULL,
    UNIQUE (character_id, key)
);
CREATE INDEX idx_skills_character ON character_skills(character_id);

CREATE TABLE character_traits (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    character_id TEXT NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    trait        TEXT NOT NULL,
    UNIQUE (character_id, trait)
);
CREATE INDEX idx_traits_character ON character_traits(character_id);

CREATE TABLE character_inventory (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    character_id TEXT NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    item_id      TEXT NOT NULL,
    name         TEXT NOT NULL,
    quantity     INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX idx_inventory_character ON character_inventory(character_id);

-- World identity + generation parameters (one row per save for MVP).
CREATE TABLE world_state (
    save_id             TEXT PRIMARY KEY REFERENCES saves(id) ON DELETE CASCADE,
    world_name          TEXT NOT NULL,
    seed                INTEGER NOT NULL,
    generation_version  INTEGER NOT NULL DEFAULT 1
);

-- Simulation state: calendar + RNG + step counter.
CREATE TABLE simulation_state (
    save_id         TEXT PRIMARY KEY REFERENCES saves(id) ON DELETE CASCADE,
    calendar_year   INTEGER NOT NULL,
    calendar_month  INTEGER NOT NULL,
    calendar_day    INTEGER NOT NULL,
    rng_state       INTEGER NOT NULL,           -- SplitMix64 u64 (bit-preserving cast)
    rng_steps       INTEGER NOT NULL
);

-- Append-only life event log.
CREATE TABLE life_events (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    save_id      TEXT NOT NULL REFERENCES saves(id) ON DELETE CASCADE,
    sequence     INTEGER NOT NULL,
    event_type   TEXT NOT NULL,
    title        TEXT NOT NULL,
    description  TEXT NOT NULL DEFAULT '',
    year         INTEGER NOT NULL,
    month        INTEGER NOT NULL,
    day          INTEGER NOT NULL,
    UNIQUE (save_id, sequence)
);
CREATE INDEX idx_life_events_save ON life_events(save_id, sequence);
```

### Notes on the DDL

- `saves.save_version` records the save-format version (`SAVE_VERSION`, currently
  `1`) so old saves can be migrated when the format changes.
- `characters.is_alive` is an `INTEGER` used as a SQLite boolean (`1`/`0`),
  mapped to Rust `bool` at the repository boundary.
- `simulation_state.rng_state` and `.rng_steps` store the full SplitMix64 state
  (a `u64` word and a `u64` step counter). They are cast to/from `INTEGER`
  bit-preserving, so the exact RNG position round-trips (see `SAVE_SYSTEM.md`).
- `world_state.seed` likewise stores a `u64` seed via a bit-preserving cast.
- `life_events.description` defaults to `''` and is `NOT NULL`, matching the
  Rust `LifeEvent` model where description is a `String` (never `Option`).
