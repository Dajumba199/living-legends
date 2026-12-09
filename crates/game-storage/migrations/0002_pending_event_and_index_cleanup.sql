-- 0002_pending_event_and_index_cleanup:
-- 1. Persist unresolved pending event across save/resume.
-- 2. Drop redundant indexes already covered by UNIQUE constraints.

ALTER TABLE simulation_state ADD COLUMN pending_event_id TEXT;

DROP INDEX IF EXISTS idx_attributes_character;
DROP INDEX IF EXISTS idx_skills_character;
DROP INDEX IF EXISTS idx_traits_character;
DROP INDEX IF EXISTS idx_life_events_save;
