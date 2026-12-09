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
-- Keyed by (save_id, id): the same character may live in several save slots.
CREATE TABLE characters (
    id          TEXT NOT NULL,                  -- UUID v4
    save_id     TEXT NOT NULL REFERENCES saves(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    species     TEXT NOT NULL,
    age_years   INTEGER NOT NULL DEFAULT 0,
    health      INTEGER NOT NULL DEFAULT 100,
    gold        INTEGER NOT NULL DEFAULT 0,
    is_alive    INTEGER NOT NULL DEFAULT 1,     -- SQLite BOOLEAN
    profession  TEXT,
    PRIMARY KEY (save_id, id)
);

CREATE TABLE character_attributes (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    save_id      TEXT NOT NULL,
    character_id TEXT NOT NULL,
    key          TEXT NOT NULL,
    value        INTEGER NOT NULL,
    FOREIGN KEY (save_id, character_id) REFERENCES characters(save_id, id) ON DELETE CASCADE,
    UNIQUE (save_id, character_id, key)
);
CREATE INDEX idx_attributes_character ON character_attributes(save_id, character_id);

CREATE TABLE character_skills (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    save_id      TEXT NOT NULL,
    character_id TEXT NOT NULL,
    key          TEXT NOT NULL,
    value        INTEGER NOT NULL,
    FOREIGN KEY (save_id, character_id) REFERENCES characters(save_id, id) ON DELETE CASCADE,
    UNIQUE (save_id, character_id, key)
);
CREATE INDEX idx_skills_character ON character_skills(save_id, character_id);

CREATE TABLE character_traits (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    save_id      TEXT NOT NULL,
    character_id TEXT NOT NULL,
    trait        TEXT NOT NULL,
    FOREIGN KEY (save_id, character_id) REFERENCES characters(save_id, id) ON DELETE CASCADE,
    UNIQUE (save_id, character_id, trait)
);
CREATE INDEX idx_traits_character ON character_traits(save_id, character_id);

CREATE TABLE character_inventory (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    save_id      TEXT NOT NULL,
    character_id TEXT NOT NULL,
    item_id      TEXT NOT NULL,
    name         TEXT NOT NULL,
    quantity     INTEGER NOT NULL DEFAULT 1,
    FOREIGN KEY (save_id, character_id) REFERENCES characters(save_id, id) ON DELETE CASCADE
);
CREATE INDEX idx_inventory_character ON character_inventory(save_id, character_id);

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
