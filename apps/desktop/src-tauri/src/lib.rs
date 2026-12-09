//! Living Legends Tauri 2 desktop backend.
//!
//! All simulation logic lives in `game-core` and persistence in `game-storage`.
//! `DesktopService` exposes pure, testable operations on a `&Connection`; the
//! `#[tauri::command]` handlers are thin wrappers around a mutex-guarded
//! connection.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use game_core::{
    age_one_year, apply_choice_detailed, can_choose, check_success_chance, event_by_id,
    list_activities, perform_activity, profession_annual_wage, use_inventory_item, ActivityView,
    Appearance, GameState, PendingEvent,
};
use game_storage::{backup_database, open_database, SaveRepository, SaveSlotSummary};
use rusqlite::Connection;
use serde::Serialize;
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct SaveSlotDto {
    pub id: String,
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

impl From<SaveSlotSummary> for SaveSlotDto {
    fn from(s: SaveSlotSummary) -> Self {
        Self {
            id: s.id.to_string(),
            name: s.name,
            save_version: s.save_version,
            created_at: s.created_at,
            updated_at: s.updated_at,
            last_played_at: s.last_played_at,
            character_name: s.character_name,
            species: s.species,
            age_years: s.age_years,
            health: s.health,
            gold: s.gold,
            is_alive: s.is_alive,
            profession: s.profession,
            year: s.year,
            fame: s.fame,
            appearance: s.appearance,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ChoiceView {
    pub index: usize,
    pub label: String,
    pub gold_delta: i64,
    pub health_delta: i64,
    pub affordable: bool,
    pub check_stat: Option<String>,
    pub success_chance: Option<u8>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EventView {
    pub id: String,
    pub title: String,
    pub text: String,
    pub choices: Vec<ChoiceView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SkillDelta {
    pub skill: String,
    pub delta: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TurnDelta {
    pub aged_from: u32,
    pub aged_to: u32,
    pub health_delta: i64,
    pub gold_delta: i64,
    pub mood_delta: i64,
    pub fame_delta: i64,
    pub annual_wage: i64,
    pub check_succeeded: Option<bool>,
    pub new_traits: Vec<String>,
    pub removed_traits: Vec<String>,
    pub skill_deltas: Vec<SkillDelta>,
    pub new_profession: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionSnapshot {
    pub save_id: String,
    pub save_name: String,
    pub state: GameState,
    pub pending_event: Option<EventView>,
    pub available_activities: Vec<ActivityView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TurnResult {
    pub snapshot: SessionSnapshot,
    pub delta: Option<TurnDelta>,
}

pub struct AppState {
    conn: Mutex<Connection>,
    data_dir: PathBuf,
}

pub struct DesktopService<'a> {
    conn: &'a Connection,
}

impl<'a> DesktopService<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn list_saves(&self) -> Result<Vec<SaveSlotDto>, String> {
        let repo = SaveRepository::new(self.conn);
        let list = repo.list_save_summaries().map_err(|e| e.to_string())?;
        Ok(list.into_iter().map(SaveSlotDto::from).collect())
    }

    pub fn create_life(
        &self,
        name: &str,
        species: &str,
        seed: Option<u64>,
        appearance: Option<Appearance>,
    ) -> Result<SessionSnapshot, String> {
        let name = name.trim();
        let species = species.trim();
        if name.is_empty() {
            return Err("Character name cannot be empty.".into());
        }
        if species.is_empty() {
            return Err("Species cannot be empty.".into());
        }
        let chosen_seed = seed.unwrap_or_else(seed_from_time);
        let state = GameState::new_with_appearance(
            name,
            species,
            chosen_seed,
            appearance.unwrap_or_default(),
        );
        let save_name = format!("{name} ({species})");
        let repo = SaveRepository::new(self.conn);
        let meta = repo
            .create_save(&save_name, &state)
            .map_err(|e| e.to_string())?;
        Ok(build_snapshot(meta.id, meta.name, state))
    }

    pub fn load_life(&self, save_id: &str) -> Result<SessionSnapshot, String> {
        let id = Uuid::parse_str(save_id).map_err(|e| format!("Invalid save id: {e}"))?;
        let repo = SaveRepository::new(self.conn);
        let meta = repo
            .metadata(&id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Save not found: {save_id}"))?;
        let state = repo.load_save(&id).map_err(|e| e.to_string())?;
        Ok(build_snapshot(meta.id, meta.name, state))
    }

    pub fn advance_year(&self, save_id: &str) -> Result<TurnResult, String> {
        let id = Uuid::parse_str(save_id).map_err(|e| format!("Invalid save id: {e}"))?;
        let repo = SaveRepository::new(self.conn);
        let meta = repo
            .metadata(&id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Save not found: {save_id}"))?;
        let mut state = repo.load_save(&id).map_err(|e| e.to_string())?;
        if !state.character.is_alive || state.pending_event_id.is_some() {
            return Ok(TurnResult {
                snapshot: build_snapshot(meta.id, meta.name, state),
                delta: None,
            });
        }

        let before = state.clone();
        let wage = profession_annual_wage(&state);
        let _pending = age_one_year(&mut state);
        repo.save_state(&id, &state).map_err(|e| e.to_string())?;
        let delta = compute_delta(&before, &state, None, wage);
        Ok(TurnResult {
            snapshot: build_snapshot(meta.id, meta.name, state),
            delta: Some(delta),
        })
    }

    pub fn choose_option(&self, save_id: &str, choice_index: usize) -> Result<TurnResult, String> {
        let id = Uuid::parse_str(save_id).map_err(|e| format!("Invalid save id: {e}"))?;
        let repo = SaveRepository::new(self.conn);
        let meta = repo
            .metadata(&id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Save not found: {save_id}"))?;
        let mut state = repo.load_save(&id).map_err(|e| e.to_string())?;
        let pending_id = state
            .pending_event_id
            .clone()
            .ok_or_else(|| "No pending event to resolve.".to_string())?;
        let pending = event_by_id(&pending_id)
            .ok_or_else(|| format!("Unknown pending event: {pending_id}"))?;
        let choice = pending
            .event
            .choices
            .get(choice_index)
            .ok_or_else(|| format!("Invalid choice index: {choice_index}"))?;
        if !can_choose(&state, choice) {
            return Err("Not enough gold for that choice.".into());
        }

        let before = state.clone();
        let res = apply_choice_detailed(&mut state, &pending, choice_index);
        repo.save_state(&id, &state).map_err(|e| e.to_string())?;
        let delta = compute_delta(&before, &state, res.succeeded, 0);
        Ok(TurnResult {
            snapshot: build_snapshot(meta.id, meta.name, state),
            delta: Some(delta),
        })
    }

    pub fn perform_activity(&self, save_id: &str, activity_id: &str) -> Result<TurnResult, String> {
        let id = Uuid::parse_str(save_id).map_err(|e| format!("Invalid save id: {e}"))?;
        let repo = SaveRepository::new(self.conn);
        let meta = repo
            .metadata(&id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Save not found: {save_id}"))?;
        let mut state = repo.load_save(&id).map_err(|e| e.to_string())?;

        let before = state.clone();
        perform_activity(&mut state, activity_id)?;
        repo.save_state(&id, &state).map_err(|e| e.to_string())?;
        let delta = compute_delta(&before, &state, None, 0);
        Ok(TurnResult {
            snapshot: build_snapshot(meta.id, meta.name, state),
            delta: Some(delta),
        })
    }

    pub fn use_item(&self, save_id: &str, item_id: &str) -> Result<TurnResult, String> {
        let id = Uuid::parse_str(save_id).map_err(|e| format!("Invalid save id: {e}"))?;
        let repo = SaveRepository::new(self.conn);
        let meta = repo
            .metadata(&id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Save not found: {save_id}"))?;
        let mut state = repo.load_save(&id).map_err(|e| e.to_string())?;

        let before = state.clone();
        use_inventory_item(&mut state, item_id)?;
        repo.save_state(&id, &state).map_err(|e| e.to_string())?;
        let delta = compute_delta(&before, &state, None, 0);
        Ok(TurnResult {
            snapshot: build_snapshot(meta.id, meta.name, state),
            delta: Some(delta),
        })
    }

    pub fn delete_life(&self, save_id: &str) -> Result<bool, String> {
        let id = Uuid::parse_str(save_id).map_err(|e| format!("Invalid save id: {e}"))?;
        let repo = SaveRepository::new(self.conn);
        repo.delete_save(&id).map_err(|e| e.to_string())
    }

    pub fn backup_saves(&self, data_dir: &Path) -> Result<String, String> {
        let backups_dir = data_dir.join("backups");
        std::fs::create_dir_all(&backups_dir).map_err(|e| e.to_string())?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut dst = backups_dir.join(format!("living_legends_backup_{stamp}.db"));
        let mut suffix = 1u32;
        while dst.exists() {
            dst = backups_dir.join(format!("living_legends_backup_{stamp}_{suffix}.db"));
            suffix += 1;
        }
        backup_database(self.conn, &dst).map_err(|e| e.to_string())?;
        Ok(dst.display().to_string())
    }
}

fn build_snapshot(save_id: Uuid, save_name: String, state: GameState) -> SessionSnapshot {
    let pending_event = state
        .pending_event_id
        .as_deref()
        .and_then(event_by_id)
        .map(|ev| to_event_view(&ev, &state));
    let available_activities = list_activities(&state);
    SessionSnapshot {
        save_id: save_id.to_string(),
        save_name,
        state,
        pending_event,
        available_activities,
    }
}

fn to_event_view(pending: &PendingEvent, state: &GameState) -> EventView {
    let choices = pending
        .event
        .choices
        .iter()
        .enumerate()
        .map(|(index, c)| ChoiceView {
            index,
            label: c.label.to_string(),
            gold_delta: c.outcome.gold_delta,
            health_delta: c.outcome.health_delta,
            affordable: can_choose(state, c),
            check_stat: c.check.map(|ck| ck.stat.to_string()),
            success_chance: c.check.map(|ck| check_success_chance(state, ck)),
        })
        .collect();
    EventView {
        id: pending.event.id.to_string(),
        title: pending.event.title.to_string(),
        text: pending.event.text.to_string(),
        choices,
    }
}

fn compute_delta(
    before: &GameState,
    after: &GameState,
    check_succeeded: Option<bool>,
    annual_wage: i64,
) -> TurnDelta {
    let new_traits = after
        .character
        .traits
        .difference(&before.character.traits)
        .cloned()
        .collect();
    let removed_traits = before
        .character
        .traits
        .difference(&after.character.traits)
        .cloned()
        .collect();
    let mut skill_deltas = Vec::new();
    for (skill, after_val) in &after.character.skills {
        let before_val = before.character.skills.get(skill).copied().unwrap_or(0);
        let diff = after_val - before_val;
        if diff != 0 {
            skill_deltas.push(SkillDelta {
                skill: skill.clone(),
                delta: diff,
            });
        }
    }
    let new_profession = if after.character.profession != before.character.profession {
        after.character.profession.clone()
    } else {
        None
    };
    TurnDelta {
        aged_from: before.character.age_years,
        aged_to: after.character.age_years,
        health_delta: after.character.health - before.character.health,
        gold_delta: after.character.gold - before.character.gold,
        mood_delta: after.character.mood - before.character.mood,
        fame_delta: after.character.fame - before.character.fame,
        annual_wage,
        check_succeeded,
        new_traits,
        removed_traits,
        skill_deltas,
        new_profession,
    }
}

fn seed_from_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("LIVING_LEGENDS_DATA") {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(dir).join("LivingLegends");
    }
    #[cfg(not(windows))]
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(dir).join("living-legends");
    }
    #[cfg(not(windows))]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("living-legends");
    }
    PathBuf::from("saves")
}

#[tauri::command]
fn list_saves(state: State<'_, AppState>) -> Result<Vec<SaveSlotDto>, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).list_saves()
}

#[tauri::command]
fn create_life(
    state: State<'_, AppState>,
    name: String,
    species: String,
    seed: Option<u64>,
    appearance: Option<Appearance>,
) -> Result<SessionSnapshot, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).create_life(&name, &species, seed, appearance)
}

#[tauri::command]
fn load_life(state: State<'_, AppState>, save_id: String) -> Result<SessionSnapshot, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).load_life(&save_id)
}

#[tauri::command]
fn advance_year(state: State<'_, AppState>, save_id: String) -> Result<TurnResult, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).advance_year(&save_id)
}

#[tauri::command]
fn choose_option(
    state: State<'_, AppState>,
    save_id: String,
    choice_index: usize,
) -> Result<TurnResult, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).choose_option(&save_id, choice_index)
}

#[tauri::command]
fn perform_activity_cmd(
    state: State<'_, AppState>,
    save_id: String,
    activity_id: String,
) -> Result<TurnResult, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).perform_activity(&save_id, &activity_id)
}

#[tauri::command]
fn use_item_cmd(
    state: State<'_, AppState>,
    save_id: String,
    item_id: String,
) -> Result<TurnResult, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).use_item(&save_id, &item_id)
}

#[tauri::command]
fn delete_life(state: State<'_, AppState>, save_id: String) -> Result<bool, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).delete_life(&save_id)
}

#[tauri::command]
fn backup_saves(state: State<'_, AppState>) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|_| "Database lock poisoned")?;
    DesktopService::new(&conn).backup_saves(&state.data_dir)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).expect("create Living Legends data directory");
    let conn = open_database(&dir.join("living_legends.db")).expect("open Living Legends database");

    tauri::Builder::default()
        .manage(AppState {
            conn: Mutex::new(conn),
            data_dir: dir,
        })
        .invoke_handler(tauri::generate_handler![
            list_saves,
            create_life,
            load_life,
            advance_year,
            choose_option,
            perform_activity_cmd,
            use_item_cmd,
            delete_life,
            backup_saves,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Living Legends");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_service_full_lifecycle_with_appearance_and_activities() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
        let svc = DesktopService::new(&conn);

        let custom_look = Appearance {
            skin_tone: 3,
            hair_style: 5,
            hair_color: 4,
            eye_style: 2,
            eye_color: 3,
            facial_hair: 1,
            accessory: 2,
        };
        let snap = svc
            .create_life("Alaric", "Elf", Some(42), Some(custom_look))
            .unwrap();
        assert_eq!(snap.state.character.name, "Alaric");
        assert_eq!(snap.state.character.appearance, custom_look);
        assert_eq!(svc.list_saves().unwrap()[0].appearance, custom_look);

        // Perform annual activity before aging.
        let act = svc.perform_activity(&snap.save_id, "work_shift").unwrap();
        assert_eq!(act.snapshot.state.character.gold, 18);
        assert_eq!(act.snapshot.state.actions_remaining, 1);

        let turn = svc.advance_year(&snap.save_id).unwrap();
        assert_eq!(turn.snapshot.state.character.age_years, 1);
        let event = turn
            .snapshot
            .pending_event
            .expect("year 1 triggers First Steps");
        assert_eq!(event.id, "first_steps");

        let resolved = svc.choose_option(&snap.save_id, 0).unwrap();
        assert!(resolved.snapshot.pending_event.is_none());
        assert_eq!(
            resolved.snapshot.state.character.skills.get("mobility"),
            Some(&2)
        );

        let backup_path = svc.backup_saves(dir.path()).unwrap();
        assert!(Path::new(&backup_path).exists());

        assert!(svc.delete_life(&snap.save_id).unwrap());
        assert!(svc.list_saves().unwrap().is_empty());
    }

    #[test]
    fn desktop_service_rejects_unaffordable_choice() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
        let svc = DesktopService::new(&conn);

        let snap = svc.create_life("Pauper", "Human", Some(7), None).unwrap();
        let id = Uuid::parse_str(&snap.save_id).unwrap();
        let repo = SaveRepository::new(&conn);
        let mut st = repo.load_save(&id).unwrap();
        st.character.age_years = 5;
        st.character.gold = 0;
        st.pending_event_id = Some("childhood_fever".to_string());
        repo.save_state(&id, &st).unwrap();

        let err = svc.choose_option(&snap.save_id, 2).unwrap_err();
        assert!(err.contains("gold"));
    }

    #[test]
    fn desktop_service_uses_healing_draught() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
        let svc = DesktopService::new(&conn);

        let snap = svc.create_life("Healer", "Human", Some(8), None).unwrap();
        let id = Uuid::parse_str(&snap.save_id).unwrap();
        let repo = SaveRepository::new(&conn);
        let mut st = repo.load_save(&id).unwrap();
        st.character.gold = 50;
        st.character.health = 50;
        repo.save_state(&id, &st).unwrap();

        svc.perform_activity(&snap.save_id, "buy_draught").unwrap();
        let healed = svc.use_item(&snap.save_id, "healing_draught").unwrap();
        assert_eq!(healed.snapshot.state.character.health, 75);
        assert!(healed.snapshot.state.character.inventory.is_empty());
    }
}
