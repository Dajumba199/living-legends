-- 0003_appearance_and_depth:
-- 1. Persist character mood, fame, and 7-field portrait Appearance.
-- 2. Persist annual actions_remaining in simulation_state.

ALTER TABLE characters ADD COLUMN mood INTEGER NOT NULL DEFAULT 75;
ALTER TABLE characters ADD COLUMN fame INTEGER NOT NULL DEFAULT 0;
ALTER TABLE characters ADD COLUMN skin_tone INTEGER NOT NULL DEFAULT 1;
ALTER TABLE characters ADD COLUMN hair_style INTEGER NOT NULL DEFAULT 1;
ALTER TABLE characters ADD COLUMN hair_color INTEGER NOT NULL DEFAULT 1;
ALTER TABLE characters ADD COLUMN eye_style INTEGER NOT NULL DEFAULT 0;
ALTER TABLE characters ADD COLUMN eye_color INTEGER NOT NULL DEFAULT 0;
ALTER TABLE characters ADD COLUMN facial_hair INTEGER NOT NULL DEFAULT 0;
ALTER TABLE characters ADD COLUMN accessory INTEGER NOT NULL DEFAULT 0;

ALTER TABLE simulation_state ADD COLUMN actions_remaining INTEGER NOT NULL DEFAULT 2;
