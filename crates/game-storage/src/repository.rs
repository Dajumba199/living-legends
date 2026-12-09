//! Save/load repository: maps `game_core::GameState` to the relational schema.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use uuid::Uuid;

use game_core::{
    Appearance, Character, GameCalendar, GameState, InventoryItem, LifeEvent, RngState, World,
};

use crate::error::{Result, StorageError};

/// Current on-disk save format version. Bumped when the format/schema changes
/// in a way that requires a conversion pass to keep old saves readable.
pub const SAVE_VERSION: i64 = 1;

/// A save slot's persisted metadata (no character/world contents).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveMetadata {
    pub id: Uuid,
    pub name: String,
    pub save_version: i64,
    pub created_at: String,
    pub updated_at: String,
    pub last_played_at: String,
}

/// A save slot's metadata joined with a character/calendar preview for UI lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveSlotSummary {
    pub id: Uuid,
    pub name: String,
    pub save_version: i64,
    pub created_at: String,
    pub updated_at: String,
    pub last_played_at: String,
    pub character_name: String,
    pub species: String,
    pub age_years: u32,
    pub health: i64,
    pub gold: i64,
    pub is_alive: bool,
    pub profession: Option<String>,
    pub year: u32,
    pub fame: i64,
    pub appearance: Appearance,
}

pub struct SaveRepository<'a> {
    conn: &'a Connection,
}

impl<'a> SaveRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Creates a new save slot and writes the full state in one transaction.
    pub fn create_save(&self, name: &str, state: &GameState) -> Result<SaveMetadata> {
        let id = Uuid::new_v4();
        let sid = id.to_string();
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO saves (id, name, save_version, created_at, updated_at, last_played_at)
             VALUES (?1, ?2, ?3, datetime('now'), datetime('now'), datetime('now'))",
            params![sid, name, SAVE_VERSION],
        )?;
        write_state_tables(&tx, &sid, state)?;
        tx.commit()?;
        self.metadata(&id)?
            .ok_or_else(|| StorageError::Integrity("save not written".into()))
    }

    /// Overwrites the state of an existing save (manual save / autosave) in one
    /// transaction. The save keeps its id; child rows are replaced atomically.
    pub fn save_state(&self, save_id: &Uuid, state: &GameState) -> Result<SaveMetadata> {
        let sid = save_id.to_string();
        let tx = self.conn.unchecked_transaction()?;
        let version: i64 = tx
            .query_row(
                "SELECT save_version FROM saves WHERE id = ?1",
                [&sid],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| StorageError::SaveNotFound(sid.clone()))?;
        if version > SAVE_VERSION {
            return Err(StorageError::SaveVersionTooNew {
                found: version,
                supported: SAVE_VERSION,
            });
        }
        tx.execute(
            "UPDATE saves SET updated_at = datetime('now'), last_played_at = datetime('now') WHERE id = ?1",
            [&sid],
        )?;
        // Character delete cascades to attributes/skills/traits/inventory.
        tx.execute("DELETE FROM characters WHERE save_id = ?1", [&sid])?;
        tx.execute("DELETE FROM world_state WHERE save_id = ?1", [&sid])?;
        tx.execute("DELETE FROM simulation_state WHERE save_id = ?1", [&sid])?;
        tx.execute("DELETE FROM life_events WHERE save_id = ?1", [&sid])?;
        write_state_tables(&tx, &sid, state)?;
        tx.commit()?;
        self.metadata(save_id)?
            .ok_or_else(|| StorageError::Integrity("save not written".into()))
    }

    /// Loads the full state for a save. Touches `last_played_at`.
    pub fn load_save(&self, save_id: &Uuid) -> Result<GameState> {
        let sid = save_id.to_string();
        let tx = self.conn.unchecked_transaction()?;
        // Reject a save written by a newer build than this one understands.
        let version: i64 = tx
            .query_row(
                "SELECT save_version FROM saves WHERE id = ?1",
                [&sid],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| StorageError::SaveNotFound(sid.clone()))?;
        if version > SAVE_VERSION {
            return Err(StorageError::SaveVersionTooNew {
                found: version,
                supported: SAVE_VERSION,
            });
        }
        let state = read_state(&tx, &sid)?;
        tx.execute(
            "UPDATE saves SET last_played_at = datetime('now') WHERE id = ?1",
            [&sid],
        )?;
        tx.commit()?;
        Ok(state)
    }

    pub fn list_saves(&self) -> Result<Vec<SaveMetadata>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, save_version, created_at, updated_at, last_played_at
             FROM saves ORDER BY last_played_at DESC, updated_at DESC, rowid DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, name, ver, created, updated, last_played) = row?;
            out.push(SaveMetadata {
                id: parse_uuid(&id)?,
                name,
                save_version: ver,
                created_at: created,
                updated_at: updated,
                last_played_at: last_played,
            });
        }
        Ok(out)
    }

    pub fn list_save_summaries(&self) -> Result<Vec<SaveSlotSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.id, s.name, s.save_version, s.created_at, s.updated_at, s.last_played_at,
                    c.name, c.species, c.age_years, c.health, c.gold, c.is_alive, c.profession,
                    sim.calendar_year, c.fame,
                    c.skin_tone, c.hair_style, c.hair_color, c.eye_style, c.eye_color, c.facial_hair, c.accessory
             FROM saves s
             JOIN characters c ON c.save_id = s.id AND c.rowid = (
                 SELECT MIN(c2.rowid) FROM characters c2 WHERE c2.save_id = s.id
             )
             JOIN simulation_state sim ON sim.save_id = s.id
             ORDER BY s.last_played_at DESC, s.updated_at DESC, s.rowid DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                (
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ),
                (
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, i64>(8)?,
                    r.get::<_, i64>(9)?,
                    r.get::<_, i64>(10)?,
                    r.get::<_, i64>(11)?,
                    r.get::<_, Option<String>>(12)?,
                    r.get::<_, i64>(13)?,
                    r.get::<_, i64>(14)?,
                ),
                (
                    r.get::<_, i64>(15)?,
                    r.get::<_, i64>(16)?,
                    r.get::<_, i64>(17)?,
                    r.get::<_, i64>(18)?,
                    r.get::<_, i64>(19)?,
                    r.get::<_, i64>(20)?,
                    r.get::<_, i64>(21)?,
                ),
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (
                (id, name, ver, created, updated, last_played),
                (char_name, species, age_years, health, gold, is_alive, profession, year, fame),
                (skin, h_style, h_col, e_style, e_col, facial, acc),
            ) = row?;
            let appearance = Appearance {
                skin_tone: to_u8(skin, "characters.skin_tone")?,
                hair_style: to_u8(h_style, "characters.hair_style")?,
                hair_color: to_u8(h_col, "characters.hair_color")?,
                eye_style: to_u8(e_style, "characters.eye_style")?,
                eye_color: to_u8(e_col, "characters.eye_color")?,
                facial_hair: to_u8(facial, "characters.facial_hair")?,
                accessory: to_u8(acc, "characters.accessory")?,
            }
            .clamped();
            out.push(SaveSlotSummary {
                id: parse_uuid(&id)?,
                name,
                save_version: ver,
                created_at: created,
                updated_at: updated,
                last_played_at: last_played,
                character_name: char_name,
                species,
                age_years: to_u32(age_years, "characters.age_years")?,
                health,
                gold,
                is_alive: to_bool(is_alive, "characters.is_alive")?,
                profession,
                year: to_u32(year, "simulation_state.calendar_year")?,
                fame,
                appearance,
            });
        }
        Ok(out)
    }

    pub fn metadata(&self, save_id: &Uuid) -> Result<Option<SaveMetadata>> {
        let row = self
            .conn
            .query_row(
                "SELECT id, name, save_version, created_at, updated_at, last_played_at
                 FROM saves WHERE id = ?1",
                [save_id.to_string()],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                    ))
                },
            )
            .optional()?;
        match row {
            Some((id, name, ver, created, updated, last_played)) => Ok(Some(SaveMetadata {
                id: parse_uuid(&id)?,
                name,
                save_version: ver,
                created_at: created,
                updated_at: updated,
                last_played_at: last_played,
            })),
            None => Ok(None),
        }
    }

    pub fn save_exists(&self, save_id: &Uuid) -> Result<bool> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM saves WHERE id = ?1",
            [save_id.to_string()],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    /// Deletes a save and all its rows (cascade). Returns true if it existed.
    pub fn delete_save(&self, save_id: &Uuid) -> Result<bool> {
        let n = self
            .conn
            .execute("DELETE FROM saves WHERE id = ?1", [save_id.to_string()])?;
        Ok(n > 0)
    }
}

fn parse_uuid(s: &str) -> Result<Uuid> {
    Uuid::parse_str(s).map_err(|_| StorageError::Integrity(format!("bad uuid in db: {s}")))
}

fn to_u8(v: i64, field: &str) -> Result<u8> {
    u8::try_from(v).map_err(|_| StorageError::Integrity(format!("{field} out of range: {v}")))
}

fn to_calendar_month(v: i64, field: &str) -> Result<u8> {
    let m = to_u8(v, field)?;
    if !(1..=GameCalendar::MONTHS_PER_YEAR).contains(&m) {
        return Err(StorageError::Integrity(format!(
            "{field} out of range: {v}"
        )));
    }
    Ok(m)
}

fn to_calendar_day(v: i64, field: &str) -> Result<u8> {
    let d = to_u8(v, field)?;
    if !(1..=GameCalendar::DAYS_PER_MONTH).contains(&d) {
        return Err(StorageError::Integrity(format!(
            "{field} out of range: {v}"
        )));
    }
    Ok(d)
}

fn to_bool(v: i64, field: &str) -> Result<bool> {
    match v {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(StorageError::Integrity(format!(
            "{field} invalid boolean: {v}"
        ))),
    }
}

fn to_i64_nonneg(v: u64, field: &str) -> Result<i64> {
    i64::try_from(v).map_err(|_| StorageError::Integrity(format!("{field} out of range: {v}")))
}

fn to_u32(v: i64, field: &str) -> Result<u32> {
    u32::try_from(v).map_err(|_| StorageError::Integrity(format!("{field} out of range: {v}")))
}

fn to_u64(v: i64, field: &str) -> Result<u64> {
    u64::try_from(v).map_err(|_| StorageError::Integrity(format!("{field} out of range: {v}")))
}

fn write_state_tables(tx: &Transaction, save_id: &str, state: &GameState) -> Result<()> {
    let c = &state.character;
    let cid = c.id.to_string();
    let app = c.appearance.clamped();
    tx.execute(
        "INSERT INTO characters (
            id, save_id, name, species, age_years, health, gold, is_alive, profession,
            mood, fame, skin_tone, hair_style, hair_color, eye_style, eye_color, facial_hair, accessory
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
        params![
            cid,
            save_id,
            c.name,
            c.species,
            c.age_years as i64,
            c.health,
            c.gold,
            c.is_alive as i64,
            c.profession,
            c.mood,
            c.fame,
            app.skin_tone,
            app.hair_style,
            app.hair_color,
            app.eye_style,
            app.eye_color,
            app.facial_hair,
            app.accessory,
        ],
    )?;
    {
        let mut stmt = tx.prepare_cached(
            "INSERT INTO character_attributes (save_id, character_id, key, value) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for (k, v) in &c.attributes {
            stmt.execute(params![save_id, cid, k, v])?;
        }
    }
    {
        let mut stmt = tx.prepare_cached(
            "INSERT INTO character_skills (save_id, character_id, key, value) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for (k, v) in &c.skills {
            stmt.execute(params![save_id, cid, k, v])?;
        }
    }
    {
        let mut stmt = tx.prepare_cached(
            "INSERT INTO character_traits (save_id, character_id, trait) VALUES (?1, ?2, ?3)",
        )?;
        for t in &c.traits {
            stmt.execute(params![save_id, cid, t])?;
        }
    }
    {
        let mut stmt = tx.prepare_cached(
            "INSERT INTO character_inventory (save_id, character_id, item_id, name, quantity)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for item in &c.inventory {
            stmt.execute(params![
                save_id,
                cid,
                item.item_id,
                item.name,
                item.quantity
            ])?;
        }
    }
    tx.execute(
        "INSERT INTO world_state (save_id, world_name, seed, generation_version)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            save_id,
            state.world.name,
            state.world.seed as i64, // bit-preserving cast, round-trips exactly
            state.world.generation_version,
        ],
    )?;
    tx.execute(
        "INSERT INTO simulation_state (save_id, calendar_year, calendar_month, calendar_day, rng_state, rng_steps, pending_event_id, actions_remaining)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            save_id,
            state.calendar.year,
            state.calendar.month,
            state.calendar.day,
            state.rng.state() as i64, // bit-preserving cast
            state.rng.steps() as i64,
            state.pending_event_id,
            state.actions_remaining,
        ],
    )?;
    {
        let mut stmt = tx.prepare_cached(
            "INSERT INTO life_events (save_id, sequence, event_type, title, description, year, month, day)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?;
        for ev in &state.event_log {
            stmt.execute(params![
                save_id,
                to_i64_nonneg(ev.sequence, "life_events.sequence")?,
                ev.event_type,
                ev.title,
                ev.description,
                ev.year,
                ev.month,
                ev.day,
            ])?;
        }
    }
    Ok(())
}

fn read_state(conn: &Connection, save_id: &str) -> Result<GameState> {
    let (
        (cid, name, species, age_years, health, gold, is_alive, profession, mood, fame),
        (skin, h_style, h_col, e_style, e_col, facial, acc),
    ) = conn
        .query_row(
            "SELECT id, name, species, age_years, health, gold, is_alive, profession,
                    mood, fame, skin_tone, hair_style, hair_color, eye_style, eye_color, facial_hair, accessory
             FROM characters WHERE save_id = ?1 ORDER BY rowid ASC LIMIT 1",
            [save_id],
            |r| {
                Ok((
                    (
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, i64>(4)?,
                        r.get::<_, i64>(5)?,
                        r.get::<_, i64>(6)?,
                        r.get::<_, Option<String>>(7)?,
                        r.get::<_, i64>(8)?,
                        r.get::<_, i64>(9)?,
                    ),
                    (
                        r.get::<_, i64>(10)?,
                        r.get::<_, i64>(11)?,
                        r.get::<_, i64>(12)?,
                        r.get::<_, i64>(13)?,
                        r.get::<_, i64>(14)?,
                        r.get::<_, i64>(15)?,
                        r.get::<_, i64>(16)?,
                    ),
                ))
            },
        )
        .optional()?
        .ok_or_else(|| StorageError::Integrity(format!("save {save_id} missing character row")))?;

    let appearance = Appearance {
        skin_tone: to_u8(skin, "characters.skin_tone")?,
        hair_style: to_u8(h_style, "characters.hair_style")?,
        hair_color: to_u8(h_col, "characters.hair_color")?,
        eye_style: to_u8(e_style, "characters.eye_style")?,
        eye_color: to_u8(e_col, "characters.eye_color")?,
        facial_hair: to_u8(facial, "characters.facial_hair")?,
        accessory: to_u8(acc, "characters.accessory")?,
    }
    .clamped();

    let mut attributes = BTreeMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT key, value FROM character_attributes WHERE save_id = ?1 AND character_id = ?2",
        )?;
        for row in stmt.query_map([save_id, &cid], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })? {
            let (k, v) = row?;
            attributes.insert(k, v);
        }
    }
    let mut skills = BTreeMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT key, value FROM character_skills WHERE save_id = ?1 AND character_id = ?2",
        )?;
        for row in stmt.query_map([save_id, &cid], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })? {
            let (k, v) = row?;
            skills.insert(k, v);
        }
    }
    let mut traits = BTreeSet::new();
    {
        let mut stmt = conn.prepare(
            "SELECT trait FROM character_traits WHERE save_id = ?1 AND character_id = ?2",
        )?;
        for row in stmt.query_map([save_id, &cid], |r| r.get::<_, String>(0))? {
            traits.insert(row?);
        }
    }
    let mut inventory = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT item_id, name, quantity FROM character_inventory
             WHERE save_id = ?1 AND character_id = ?2 ORDER BY id",
        )?;
        for row in stmt.query_map([save_id, &cid], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })? {
            let (item_id, item_name, quantity) = row?;
            inventory.push(InventoryItem {
                item_id,
                name: item_name,
                quantity,
            });
        }
    }

    let (world_name, seed, generation_version) = conn
        .query_row(
            "SELECT world_name, seed, generation_version FROM world_state WHERE save_id = ?1",
            [save_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| {
            StorageError::Integrity(format!("save {save_id} missing world_state row"))
        })?;

    let (cy, cm, cd, rng_state, rng_steps, pending_event_id, actions_remaining) = conn
        .query_row(
            "SELECT calendar_year, calendar_month, calendar_day, rng_state, rng_steps, pending_event_id, actions_remaining
             FROM simulation_state WHERE save_id = ?1",
            [save_id],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, i64>(6)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| {
            StorageError::Integrity(format!("save {save_id} missing simulation_state row"))
        })?;

    let mut event_log = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT sequence, event_type, title, description, year, month, day
             FROM life_events WHERE save_id = ?1 ORDER BY sequence",
        )?;
        for row in stmt.query_map([save_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, i64>(6)?,
            ))
        })? {
            let (seq, etype, title, description, ey, em, ed) = row?;
            event_log.push(LifeEvent {
                sequence: to_u64(seq, "life_events.sequence")?,
                event_type: etype,
                title,
                description,
                year: to_u32(ey, "life_events.year")?,
                month: to_calendar_month(em, "life_events.month")?,
                day: to_calendar_day(ed, "life_events.day")?,
            });
        }
    }

    Ok(GameState {
        character: Character {
            id: parse_uuid(&cid)?,
            name,
            species,
            age_years: to_u32(age_years, "characters.age_years")?,
            health,
            gold,
            mood,
            fame,
            is_alive: to_bool(is_alive, "characters.is_alive")?,
            profession,
            attributes,
            skills,
            traits,
            inventory,
            appearance,
        },
        world: World {
            name: world_name,
            seed: seed as u64, // bit-preserving cast
            generation_version: to_u32(generation_version, "world_state.generation_version")?,
        },
        calendar: GameCalendar {
            year: to_u32(cy, "simulation_state.calendar_year")?,
            month: to_calendar_month(cm, "simulation_state.calendar_month")?,
            day: to_calendar_day(cd, "simulation_state.calendar_day")?,
        },
        rng: RngState::from_parts(rng_state as u64, rng_steps as u64),
        event_log,
        pending_event_id,
        actions_remaining: to_u8(actions_remaining, "simulation_state.actions_remaining")?,
    })
}
