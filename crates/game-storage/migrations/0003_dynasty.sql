-- Dynasty: the spouse a character married, and the children waiting to
-- continue the line once this life ends.

ALTER TABLE characters ADD COLUMN spouse TEXT;

CREATE TABLE character_heirs (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    save_id      TEXT NOT NULL,
    character_id TEXT NOT NULL,
    position     INTEGER NOT NULL,          -- 0 = eldest, the first heir
    name         TEXT NOT NULL,
    age_years    INTEGER NOT NULL DEFAULT 0,
    -- shortcut: traits joined with '|'; traits are single words today. Upgrade
    -- to a heir_traits table if they ever carry structure or commas.
    traits       TEXT NOT NULL DEFAULT '',
    FOREIGN KEY (save_id, character_id) REFERENCES characters(save_id, id) ON DELETE CASCADE,
    UNIQUE (save_id, character_id, position)
);

CREATE INDEX idx_character_heirs_owner ON character_heirs (save_id, character_id);
