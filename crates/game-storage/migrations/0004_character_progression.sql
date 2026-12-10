-- D&D progression on the character row: experience, level, and class.
-- Additive with defaults, so every existing save keeps loading: old lives
-- resume at level 1 with 0 xp and no class, exactly where they left off.
ALTER TABLE characters ADD COLUMN xp INTEGER NOT NULL DEFAULT 0;
ALTER TABLE characters ADD COLUMN level INTEGER NOT NULL DEFAULT 1;
ALTER TABLE characters ADD COLUMN class TEXT;
