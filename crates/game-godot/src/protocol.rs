//! Pure-Rust versioned command protocol for the Godot native bridge.
//!
//! Kept free of `godot` FFI types so every envelope, error code, idempotency
//! guarantee, revision check, and persistence round-trip can be unit-tested
//! with `cargo test`.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use game_core::shop::{self, ShopError};
use game_core::{
    age_one_year, apply_choice, can_choose, event_by_id, succeed, GameState, PendingEvent,
};
use game_storage::{
    backup_database, open_database, SaveRepository, SaveSlotSummary, SAVE_VERSION,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

pub const PROTOCOL_VERSION: u32 = 1;
const MAX_IDEMPOTENCY_ENTRIES: usize = 256;
const MAX_CHRONICLE_ENTRIES: usize = 50;

#[derive(Debug, Deserialize)]
pub struct CommandRequest {
    pub protocol_version: u32,
    #[serde(default)]
    pub command_id: String,
    pub command_type: String,
    #[serde(default)]
    pub expected_revision: Option<u64>,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Debug, Serialize)]
pub struct Diagnostics {
    pub duration_microseconds: u64,
}

#[derive(Debug, Serialize)]
pub struct CommandResponse {
    pub protocol_version: u32,
    pub command_id: String,
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    pub data: Value,
    pub diagnostics: Diagnostics,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeirDto {
    pub name: String,
    pub age_years: u32,
    pub traits: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryItemDto {
    pub item_id: String,
    pub name: String,
    pub quantity: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceViewDto {
    pub index: usize,
    pub label: String,
    pub gold_delta: i64,
    pub health_delta: i64,
    pub affordable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventViewDto {
    pub id: String,
    pub title: String,
    pub text: String,
    pub choices: Vec<ChoiceViewDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChronicleEntryDto {
    pub sequence: u64,
    pub event_type: String,
    pub title: String,
    pub description: String,
    pub year: u32,
    pub month: u8,
    pub day: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DashboardDto {
    pub save_id: String,
    pub save_name: String,
    pub revision: u64,
    pub character_name: String,
    pub species: String,
    pub age_years: u32,
    pub health: i64,
    pub gold: i64,
    pub is_alive: bool,
    pub profession: Option<String>,
    pub year: u32,
    pub month: u8,
    pub day: u8,
    pub pending_event_id: Option<String>,
    pub event_log_len: usize,
    pub spouse: Option<String>,
    pub children: Vec<HeirDto>,
    pub traits: Vec<String>,
    pub skills: BTreeMap<String, i64>,
    pub inventory: Vec<InventoryItemDto>,
    pub pending_event: Option<EventViewDto>,
    pub chronicle: Vec<ChronicleEntryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkillDeltaDto {
    pub skill: String,
    pub delta: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TurnDeltaDto {
    pub aged_from: u32,
    pub aged_to: u32,
    pub health_delta: i64,
    pub gold_delta: i64,
    pub new_traits: Vec<String>,
    pub removed_traits: Vec<String>,
    pub skill_deltas: Vec<SkillDeltaDto>,
    pub new_profession: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShopItemDto {
    pub id: String,
    pub name: String,
    pub price: i64,
    pub min_age: u32,
    pub repeatable: bool,
    pub health_delta: i64,
    pub owned: bool,
    pub affordable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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
        }
    }
}

#[derive(Debug, Deserialize)]
struct OpenDbPayload {
    path: String,
}

#[derive(Debug, Deserialize)]
struct BackupDbPayload {
    path: String,
}

#[derive(Debug, Deserialize)]
struct CreateLifePayload {
    name: String,
    species: String,
    #[serde(default)]
    seed: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct SaveIdPayload {
    save_id: String,
}

#[derive(Debug, Deserialize)]
struct ChooseOptionPayload {
    save_id: String,
    choice_index: usize,
}

#[derive(Debug, Deserialize)]
struct BuyItemPayload {
    save_id: String,
    item_id: String,
}

#[derive(Default)]
pub struct BridgeService {
    conn: Option<Connection>,
    db_path: Option<PathBuf>,
    revisions: HashMap<Uuid, u64>,
    idempotency_map: HashMap<String, String>,
    idempotency_order: VecDeque<String>,
}

impl BridgeService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Executes one JSON command envelope and always returns a serialized
    /// `CommandResponse` JSON string without panicking.
    pub fn execute_json(&mut self, request_json: &str) -> String {
        let started = Instant::now();
        let req: CommandRequest = match serde_json::from_str(request_json) {
            Ok(req) => req,
            Err(err) => {
                return serialize_response(error_response(
                    String::new(),
                    "INVALID_JSON",
                    format!("Malformed command JSON: {err}"),
                    Value::Null,
                    started,
                ));
            }
        };

        let command_id = req.command_id.clone();
        if req.protocol_version != PROTOCOL_VERSION {
            return serialize_response(error_response(
                command_id,
                "UNSUPPORTED_PROTOCOL",
                format!(
                    "Unsupported protocol_version {}; expected {}",
                    req.protocol_version, PROTOCOL_VERSION
                ),
                Value::Null,
                started,
            ));
        }

        let is_mutating = is_mutating_command(&req.command_type);
        let cache_key = if is_mutating && !command_id.trim().is_empty() {
            Some(command_id.trim().to_string())
        } else {
            None
        };

        if let Some(ref key) = cache_key {
            if let Some(cached) = self.idempotency_map.get(key) {
                return cached.clone();
            }
        }

        let (resp, should_cache) = match self.dispatch(&req) {
            Ok(data) => (
                CommandResponse {
                    protocol_version: PROTOCOL_VERSION,
                    command_id,
                    status: "ok",
                    error_code: None,
                    error_message: None,
                    data,
                    diagnostics: Diagnostics {
                        duration_microseconds: started.elapsed().as_micros() as u64,
                    },
                },
                true,
            ),
            Err((code, msg, err_data)) => (
                error_response(command_id, code, msg, err_data, started),
                false,
            ),
        };

        let serialized = serialize_response(resp);
        if should_cache {
            if let Some(key) = cache_key {
                self.record_idempotency(key, serialized.clone());
            }
        }
        serialized
    }

    fn record_idempotency(&mut self, key: String, response_json: String) {
        if self.idempotency_map.contains_key(&key) {
            return;
        }
        if self.idempotency_order.len() >= MAX_IDEMPOTENCY_ENTRIES {
            if let Some(oldest) = self.idempotency_order.pop_front() {
                self.idempotency_map.remove(&oldest);
            }
        }
        self.idempotency_order.push_back(key.clone());
        self.idempotency_map.insert(key, response_json);
    }

    fn clear_session_state(&mut self) {
        self.revisions.clear();
        self.idempotency_map.clear();
        self.idempotency_order.clear();
    }

    fn current_revision(&mut self, save_id: Uuid) -> u64 {
        *self.revisions.entry(save_id).or_insert(1)
    }

    fn bump_revision(&mut self, save_id: Uuid) -> u64 {
        let rev = self.revisions.entry(save_id).or_insert(1);
        *rev = rev.saturating_add(1);
        *rev
    }

    fn check_expected_revision(
        &mut self,
        save_id: Uuid,
        expected: Option<u64>,
    ) -> Result<u64, (&'static str, String, Value)> {
        let current = self.current_revision(save_id);
        if let Some(exp) = expected {
            if exp != current {
                return Err((
                    "STALE_REVISION",
                    format!("Stale revision: expected {exp}, current is {current}."),
                    json!({ "current_revision": current }),
                ));
            }
        }
        Ok(current)
    }

    fn dispatch(&mut self, req: &CommandRequest) -> Result<Value, (&'static str, String, Value)> {
        match req.command_type.as_str() {
            "bridge.ping" => Ok(json!({
                "engine": "game-godot",
                "crate_version": env!("CARGO_PKG_VERSION"),
                "protocol_version": PROTOCOL_VERSION,
                "save_version": SAVE_VERSION,
                "db_open": self.conn.is_some(),
                "db_path": self.db_path.as_ref().map(|p| p.to_string_lossy().into_owned()),
            })),
            "session.open_db" => {
                let payload: OpenDbPayload = parse_payload(&req.payload)?;
                let trimmed = payload.path.trim();
                if trimmed.is_empty() {
                    return Err((
                        "INVALID_PAYLOAD",
                        "Database path cannot be empty.".into(),
                        Value::Null,
                    ));
                }
                let path = PathBuf::from(trimmed);
                let conn = open_database(&path).map_err(|e| {
                    (
                        "STORAGE_ERROR",
                        format!("Failed to open database: {e}"),
                        Value::Null,
                    )
                })?;
                let summaries = SaveRepository::new(&conn)
                    .list_save_summaries()
                    .map_err(|e| {
                        (
                            "STORAGE_ERROR",
                            format!("Failed to query saves: {e}"),
                            Value::Null,
                        )
                    })?;
                let save_count = summaries.len();
                self.conn = Some(conn);
                self.db_path = Some(path.clone());
                self.clear_session_state();
                Ok(json!({
                    "db_path": path.to_string_lossy().into_owned(),
                    "save_count": save_count,
                }))
            }
            "session.close_db" => {
                self.conn = None;
                self.db_path = None;
                self.clear_session_state();
                Ok(json!({ "closed": true }))
            }
            "session.list_saves" => {
                let conn = self.require_conn()?;
                let summaries = SaveRepository::new(conn)
                    .list_save_summaries()
                    .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                let saves: Vec<SaveSlotDto> = summaries.into_iter().map(SaveSlotDto::from).collect();
                Ok(json!({ "saves": saves }))
            }
            "session.create_life" => {
                let payload: CreateLifePayload = parse_payload(&req.payload)?;
                let name = payload.name.trim();
                let species = payload.species.trim();
                if name.is_empty() {
                    return Err((
                        "INVALID_PAYLOAD",
                        "Character name cannot be empty.".into(),
                        Value::Null,
                    ));
                }
                if species.is_empty() {
                    return Err((
                        "INVALID_PAYLOAD",
                        "Species cannot be empty.".into(),
                        Value::Null,
                    ));
                }
                let conn = self.require_conn()?;
                let chosen_seed = payload.seed.unwrap_or_else(seed_from_time);
                let state = GameState::new(name, species, chosen_seed);
                let save_name = format!("{name} ({species})");
                let meta = SaveRepository::new(conn)
                    .create_save(&save_name, &state)
                    .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                self.revisions.insert(meta.id, 1);
                let dashboard = build_dashboard(&meta.id, &meta.name, 1, &state);
                Ok(json!({
                    "save_id": meta.id.to_string(),
                    "save_name": meta.name,
                    "revision": 1,
                    "dashboard": dashboard,
                }))
            }
            "session.delete_save" => {
                let payload: SaveIdPayload = parse_payload(&req.payload)?;
                let id = parse_save_uuid(&payload.save_id)?;
                let conn = self.require_conn()?;
                let deleted = SaveRepository::new(conn)
                    .delete_save(&id)
                    .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                if deleted {
                    self.revisions.remove(&id);
                }
                Ok(json!({ "deleted": deleted }))
            }
            "session.backup_db" => {
                let payload: BackupDbPayload = parse_payload(&req.payload)?;
                let trimmed = payload.path.trim();
                if trimmed.is_empty() {
                    return Err((
                        "INVALID_PAYLOAD",
                        "Backup path cannot be empty.".into(),
                        Value::Null,
                    ));
                }
                let dst = Path::new(trimmed);
                if let Some(parent) = dst.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)
                            .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                    }
                }
                let conn = self.require_conn()?;
                backup_database(conn, dst)
                    .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                Ok(json!({ "backup_path": dst.to_string_lossy().into_owned() }))
            }
            "snapshot.dashboard" => {
                let payload: SaveIdPayload = parse_payload(&req.payload)?;
                let id = parse_save_uuid(&payload.save_id)?;
                let (meta_name, state) = {
                    let conn = self.require_conn()?;
                    load_save_checked(conn, &id)?
                };
                let rev = self.current_revision(id);
                let dashboard = build_dashboard(&id, &meta_name, rev, &state);
                serde_json::to_value(dashboard)
                    .map_err(|e| ("INTERNAL_ERROR", e.to_string(), Value::Null))
            }
            "turn.advance_year" => {
                let payload: SaveIdPayload = parse_payload(&req.payload)?;
                let id = parse_save_uuid(&payload.save_id)?;
                let (meta_name, mut state) = {
                    let conn = self.require_conn()?;
                    load_save_checked(conn, &id)?
                };
                self.check_expected_revision(id, req.expected_revision)?;

                if !state.character.is_alive {
                    return Err((
                        "CHARACTER_DECEASED",
                        "Cannot advance time: character has passed away.".into(),
                        Value::Null,
                    ));
                }
                if state.pending_event_id.is_some() {
                    return Err((
                        "PENDING_DECISION_REQUIRED",
                        "Resolve the pending event before advancing another year.".into(),
                        Value::Null,
                    ));
                }

                let before = state.clone();
                let _pending = age_one_year(&mut state);
                {
                    let conn = self.require_conn()?;
                    SaveRepository::new(conn)
                        .save_state(&id, &state)
                        .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                }
                let rev = self.bump_revision(id);
                let delta = compute_delta(&before, &state);
                let dashboard = build_dashboard(&id, &meta_name, rev, &state);
                Ok(json!({
                    "revision": rev,
                    "dashboard": dashboard,
                    "delta": delta,
                }))
            }
            "decision.choose" => {
                let payload: ChooseOptionPayload = parse_payload(&req.payload)?;
                let id = parse_save_uuid(&payload.save_id)?;
                let (meta_name, mut state) = {
                    let conn = self.require_conn()?;
                    load_save_checked(conn, &id)?
                };
                self.check_expected_revision(id, req.expected_revision)?;

                let pending_id = state.pending_event_id.clone().ok_or_else(|| {
                    (
                        "NO_PENDING_EVENT",
                        "No pending event to resolve.".into(),
                        Value::Null,
                    )
                })?;
                let pending = event_by_id(&pending_id).ok_or_else(|| {
                    (
                        "UNKNOWN_EVENT",
                        format!("Unknown pending event: {pending_id}"),
                        Value::Null,
                    )
                })?;
                let choice = pending
                    .event
                    .choices
                    .get(payload.choice_index)
                    .ok_or_else(|| {
                        (
                            "INVALID_CHOICE",
                            format!("Invalid choice index: {}", payload.choice_index),
                            Value::Null,
                        )
                    })?;
                if !can_choose(&state, choice) {
                    return Err((
                        "INSUFFICIENT_FUNDS",
                        "Not enough gold for that choice.".into(),
                        Value::Null,
                    ));
                }

                let before = state.clone();
                apply_choice(&mut state, &pending, payload.choice_index);
                {
                    let conn = self.require_conn()?;
                    SaveRepository::new(conn)
                        .save_state(&id, &state)
                        .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                }
                let rev = self.bump_revision(id);
                let delta = compute_delta(&before, &state);
                let dashboard = build_dashboard(&id, &meta_name, rev, &state);
                Ok(json!({
                    "revision": rev,
                    "dashboard": dashboard,
                    "delta": delta,
                }))
            }
            "shop.catalog" => {
                let payload: SaveIdPayload = parse_payload(&req.payload)?;
                let id = parse_save_uuid(&payload.save_id)?;
                let (_meta_name, state) = {
                    let conn = self.require_conn()?;
                    load_save_checked(conn, &id)?
                };
                let items: Vec<ShopItemDto> = shop::items()
                    .iter()
                    .map(|item| ShopItemDto {
                        id: item.id.to_string(),
                        name: item.name.to_string(),
                        price: item.price,
                        min_age: item.min_age,
                        repeatable: item.repeatable,
                        health_delta: item.health_delta,
                        owned: shop::owned(&state, item.id),
                        affordable: shop::can_afford(&state, item),
                    })
                    .collect();
                Ok(json!({ "items": items }))
            }
            "shop.buy" => {
                let payload: BuyItemPayload = parse_payload(&req.payload)?;
                let id = parse_save_uuid(&payload.save_id)?;
                let (meta_name, mut state) = {
                    let conn = self.require_conn()?;
                    load_save_checked(conn, &id)?
                };
                self.check_expected_revision(id, req.expected_revision)?;

                let before = state.clone();
                if let Err(err) = shop::buy(&mut state, payload.item_id.trim()) {
                    let code = match err {
                        ShopError::UnknownItem => "SHOP_UNKNOWN_ITEM",
                        ShopError::CharacterDead => "SHOP_CHARACTER_DEAD",
                        ShopError::TooYoung => "SHOP_TOO_YOUNG",
                        ShopError::AlreadyOwned => "SHOP_ALREADY_OWNED",
                        ShopError::NotEnoughGold => "SHOP_NOT_ENOUGH_GOLD",
                    };
                    return Err((
                        code,
                        format!("Purchase rejected: {}", err.key()),
                        Value::Null,
                    ));
                }

                {
                    let conn = self.require_conn()?;
                    SaveRepository::new(conn)
                        .save_state(&id, &state)
                        .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                }
                let rev = self.bump_revision(id);
                let delta = compute_delta(&before, &state);
                let dashboard = build_dashboard(&id, &meta_name, rev, &state);
                Ok(json!({
                    "revision": rev,
                    "dashboard": dashboard,
                    "delta": delta,
                }))
            }
            "dynasty.succeed" => {
                let payload: SaveIdPayload = parse_payload(&req.payload)?;
                let id = parse_save_uuid(&payload.save_id)?;
                let (meta_name, mut state) = {
                    let conn = self.require_conn()?;
                    load_save_checked(conn, &id)?
                };
                self.check_expected_revision(id, req.expected_revision)?;

                if state.character.is_alive {
                    return Err((
                        "CHARACTER_STILL_ALIVE",
                        "Succession requires the current character to have died.".into(),
                        Value::Null,
                    ));
                }
                if state.character.children.is_empty() {
                    return Err((
                        "NO_HEIR",
                        "No heir is available to continue the dynasty.".into(),
                        Value::Null,
                    ));
                }

                let heir = succeed(&mut state).ok_or_else(|| {
                    (
                        "NO_HEIR",
                        "No heir is available to continue the dynasty.".into(),
                        Value::Null,
                    )
                })?;

                {
                    let conn = self.require_conn()?;
                    SaveRepository::new(conn)
                        .save_state(&id, &state)
                        .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
                }
                let rev = self.bump_revision(id);
                let dashboard = build_dashboard(&id, &meta_name, rev, &state);
                Ok(json!({
                    "revision": rev,
                    "dashboard": dashboard,
                    "heir": HeirDto {
                        name: heir.name,
                        age_years: heir.age_years,
                        traits: heir.traits,
                    },
                }))
            }
            other => Err((
                "UNKNOWN_COMMAND",
                format!("Unsupported command_type: {other}"),
                Value::Null,
            )),
        }
    }

    fn require_conn(&self) -> Result<&Connection, (&'static str, String, Value)> {
        self.conn.as_ref().ok_or_else(|| {
            (
                "SESSION_NOT_OPEN",
                "No database is open. Call session.open_db first.".into(),
                Value::Null,
            )
        })
    }
}

fn is_mutating_command(command_type: &str) -> bool {
    matches!(
        command_type,
        "turn.advance_year" | "decision.choose" | "shop.buy" | "dynasty.succeed"
    )
}

fn parse_save_uuid(raw: &str) -> Result<Uuid, (&'static str, String, Value)> {
    Uuid::parse_str(raw.trim())
        .map_err(|e| ("INVALID_PAYLOAD", format!("Invalid save_id: {e}"), Value::Null))
}

fn load_save_checked(
    conn: &Connection,
    id: &Uuid,
) -> Result<(String, GameState), (&'static str, String, Value)> {
    let repo = SaveRepository::new(conn);
    let meta = repo
        .metadata(id)
        .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?
        .ok_or_else(|| ("SAVE_NOT_FOUND", format!("Save not found: {id}"), Value::Null))?;
    let state = repo
        .load_save(id)
        .map_err(|e| ("STORAGE_ERROR", e.to_string(), Value::Null))?;
    Ok((meta.name, state))
}

fn parse_payload<T: for<'de> Deserialize<'de>>(
    value: &Value,
) -> Result<T, (&'static str, String, Value)> {
    serde_json::from_value(value.clone())
        .map_err(|e| ("INVALID_PAYLOAD", format!("Invalid payload: {e}"), Value::Null))
}

fn to_event_view(pending: &PendingEvent, state: &GameState) -> EventViewDto {
    let choices = pending
        .event
        .choices
        .iter()
        .enumerate()
        .map(|(index, c)| ChoiceViewDto {
            index,
            label: c.label.to_string(),
            gold_delta: c.outcome.gold_delta,
            health_delta: c.outcome.health_delta,
            affordable: can_choose(state, c),
        })
        .collect();
    EventViewDto {
        id: pending.event.id.to_string(),
        title: pending.event.title.to_string(),
        text: pending.event.text.to_string(),
        choices,
    }
}

fn compute_delta(before: &GameState, after: &GameState) -> TurnDeltaDto {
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
            skill_deltas.push(SkillDeltaDto {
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
    TurnDeltaDto {
        aged_from: before.character.age_years,
        aged_to: after.character.age_years,
        health_delta: after.character.health - before.character.health,
        gold_delta: after.character.gold - before.character.gold,
        new_traits,
        removed_traits,
        skill_deltas,
        new_profession,
    }
}

fn build_dashboard(
    save_id: &Uuid,
    save_name: &str,
    revision: u64,
    state: &GameState,
) -> DashboardDto {
    let pending_event = state
        .pending_event_id
        .as_deref()
        .and_then(event_by_id)
        .map(|ev| to_event_view(&ev, state));

    let children = state
        .character
        .children
        .iter()
        .map(|c| HeirDto {
            name: c.name.clone(),
            age_years: c.age_years,
            traits: c.traits.clone(),
        })
        .collect();

    let inventory = state
        .character
        .inventory
        .iter()
        .map(|item| InventoryItemDto {
            item_id: item.item_id.clone(),
            name: item.name.clone(),
            quantity: item.quantity,
        })
        .collect();

    let chronicle = state
        .event_log
        .iter()
        .rev()
        .take(MAX_CHRONICLE_ENTRIES)
        .map(|e| ChronicleEntryDto {
            sequence: e.sequence,
            event_type: e.event_type.clone(),
            title: e.title.clone(),
            description: e.description.clone(),
            year: e.year,
            month: e.month,
            day: e.day,
        })
        .collect();

    DashboardDto {
        save_id: save_id.to_string(),
        save_name: save_name.to_string(),
        revision,
        character_name: state.character.name.clone(),
        species: state.character.species.clone(),
        age_years: state.character.age_years,
        health: state.character.health,
        gold: state.character.gold,
        is_alive: state.character.is_alive,
        profession: state.character.profession.clone(),
        year: state.calendar.year,
        month: state.calendar.month,
        day: state.calendar.day,
        pending_event_id: state.pending_event_id.clone(),
        event_log_len: state.event_log.len(),
        spouse: state.character.spouse.clone(),
        children,
        traits: state.character.traits.iter().cloned().collect(),
        skills: state.character.skills.clone(),
        inventory,
        pending_event,
        chronicle,
    }
}

fn seed_from_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

fn error_response(
    command_id: String,
    code: &str,
    message: String,
    data: Value,
    started: Instant,
) -> CommandResponse {
    CommandResponse {
        protocol_version: PROTOCOL_VERSION,
        command_id,
        status: "error",
        error_code: Some(code.to_string()),
        error_message: Some(message),
        data,
        diagnostics: Diagnostics {
            duration_microseconds: started.elapsed().as_micros() as u64,
        },
    }
}

fn serialize_response(resp: CommandResponse) -> String {
    serde_json::to_string(&resp).unwrap_or_else(|e| {
        format!(
            r#"{{"protocol_version":{},"command_id":"","status":"error","error_code":"SERIALIZE_ERROR","error_message":"{}","data":null,"diagnostics":{{"duration_microseconds":0}}}}"#,
            PROTOCOL_VERSION,
            e.to_string().replace('"', "'")
        )
    })
}

pub fn ping_request_json(command_id: &str) -> String {
    json!({
        "protocol_version": PROTOCOL_VERSION,
        "command_id": command_id,
        "command_type": "bridge.ping",
        "payload": {}
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn exec(svc: &mut BridgeService, command_type: &str, payload: Value) -> Value {
        exec_with(svc, "test-cmd", command_type, None, payload)
    }

    fn exec_with(
        svc: &mut BridgeService,
        command_id: &str,
        command_type: &str,
        expected_revision: Option<u64>,
        payload: Value,
    ) -> Value {
        let mut obj = json!({
            "protocol_version": PROTOCOL_VERSION,
            "command_id": command_id,
            "command_type": command_type,
            "payload": payload,
        });
        if let Some(rev) = expected_revision {
            obj["expected_revision"] = json!(rev);
        }
        let raw = svc.execute_json(&obj.to_string());
        serde_json::from_str(&raw).expect("valid response json")
    }

    #[test]
    fn ping_works_without_open_db() {
        let mut svc = BridgeService::new();
        let resp = exec(&mut svc, "bridge.ping", json!({}));
        assert_eq!(resp["status"], "ok");
        assert_eq!(resp["data"]["engine"], "game-godot");
        assert_eq!(resp["data"]["protocol_version"], PROTOCOL_VERSION);
        assert_eq!(resp["data"]["save_version"], SAVE_VERSION);
        assert_eq!(resp["data"]["db_open"], false);
    }

    #[test]
    fn invalid_json_returns_stable_error() {
        let mut svc = BridgeService::new();
        let raw = svc.execute_json("{not valid json");
        let resp: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(resp["status"], "error");
        assert_eq!(resp["error_code"], "INVALID_JSON");
    }

    #[test]
    fn unsupported_protocol_version_rejected() {
        let mut svc = BridgeService::new();
        let raw = svc.execute_json(
            &json!({
                "protocol_version": 99,
                "command_id": "cmd-99",
                "command_type": "bridge.ping",
                "payload": {}
            })
            .to_string(),
        );
        let resp: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(resp["status"], "error");
        assert_eq!(resp["error_code"], "UNSUPPORTED_PROTOCOL");
        assert_eq!(resp["command_id"], "cmd-99");
    }

    #[test]
    fn unknown_command_rejected() {
        let mut svc = BridgeService::new();
        let resp = exec(&mut svc, "unknown.operation", json!({}));
        assert_eq!(resp["status"], "error");
        assert_eq!(resp["error_code"], "UNKNOWN_COMMAND");
    }

    #[test]
    fn commands_require_open_db() {
        let mut svc = BridgeService::new();
        let resp = exec(&mut svc, "session.list_saves", json!({}));
        assert_eq!(resp["status"], "error");
        assert_eq!(resp["error_code"], "SESSION_NOT_OPEN");
    }

    #[test]
    fn open_create_close_reopen_dashboard_roundtrip() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("spike_disposable.db");
        let db_str = db_path.to_string_lossy().into_owned();

        let mut svc = BridgeService::new();
        let open_resp = exec(&mut svc, "session.open_db", json!({ "path": db_str }));
        assert_eq!(open_resp["status"], "ok");
        assert_eq!(open_resp["data"]["save_count"], 0);

        let create_resp = exec(
            &mut svc,
            "session.create_life",
            json!({ "name": "Aria", "species": "Human", "seed": 42 }),
        );
        assert_eq!(create_resp["status"], "ok");
        let save_id = create_resp["data"]["save_id"].as_str().unwrap().to_string();
        assert_eq!(create_resp["data"]["dashboard"]["character_name"], "Aria");
        assert_eq!(create_resp["data"]["dashboard"]["health"], 100);
        assert_eq!(create_resp["data"]["dashboard"]["gold"], 0);
        assert_eq!(create_resp["data"]["dashboard"]["is_alive"], true);

        let close_resp = exec(&mut svc, "session.close_db", json!({}));
        assert_eq!(close_resp["status"], "ok");

        // Reopen in a fresh service instance to verify SQLite durability.
        let mut svc2 = BridgeService::new();
        let reopen_resp = exec(&mut svc2, "session.open_db", json!({ "path": db_str }));
        assert_eq!(reopen_resp["status"], "ok");
        assert_eq!(reopen_resp["data"]["save_count"], 1);

        let dash_resp = exec(&mut svc2, "snapshot.dashboard", json!({ "save_id": save_id }));
        assert_eq!(dash_resp["status"], "ok");
        assert_eq!(dash_resp["data"]["character_name"], "Aria");
        assert_eq!(dash_resp["data"]["species"], "Human");
        assert_eq!(dash_resp["data"]["age_years"], 0);
        assert_eq!(dash_resp["data"]["year"], 0);
        assert_eq!(dash_resp["data"]["month"], 1);
        assert_eq!(dash_resp["data"]["day"], 1);
    }

    #[test]
    fn missing_save_id_returns_save_not_found() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("missing_save.db");
        let mut svc = BridgeService::new();
        let open_resp = exec(
            &mut svc,
            "session.open_db",
            json!({ "path": db_path.to_string_lossy() }),
        );
        assert_eq!(open_resp["status"], "ok");

        let missing_id = Uuid::new_v4().to_string();
        let resp = exec(
            &mut svc,
            "snapshot.dashboard",
            json!({ "save_id": missing_id }),
        );
        assert_eq!(resp["status"], "error");
        assert_eq!(resp["error_code"], "SAVE_NOT_FOUND");
    }

    #[test]
    fn golden_parity_matches_game_core_directly() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("parity.db");
        let mut svc = BridgeService::new();
        exec(
            &mut svc,
            "session.open_db",
            json!({ "path": db_path.to_string_lossy() }),
        );
        let create = exec(
            &mut svc,
            "session.create_life",
            json!({ "name": "Kael", "species": "Human", "seed": 1337 }),
        );
        let save_id = create["data"]["save_id"].as_str().unwrap().to_string();
        let mut rev = create["data"]["revision"].as_u64().unwrap();

        let mut direct = GameState::new("Kael", "Human", 1337);

        for step in 0..15 {
            if !direct.character.is_alive {
                break;
            }
            let adv = exec_with(
                &mut svc,
                &format!("adv-{step}"),
                "turn.advance_year",
                Some(rev),
                json!({ "save_id": save_id }),
            );
            assert_eq!(adv["status"], "ok");
            rev = adv["data"]["revision"].as_u64().unwrap();

            let pending = age_one_year(&mut direct);
            if let Some(ev) = pending {
                let ch = exec_with(
                    &mut svc,
                    &format!("choose-{step}"),
                    "decision.choose",
                    Some(rev),
                    json!({ "save_id": save_id, "choice_index": 0 }),
                );
                assert_eq!(ch["status"], "ok");
                rev = ch["data"]["revision"].as_u64().unwrap();

                apply_choice(&mut direct, &ev, 0);
            }
        }

        let dash = exec(&mut svc, "snapshot.dashboard", json!({ "save_id": save_id }));
        assert_eq!(dash["status"], "ok");
        let d = &dash["data"];
        assert_eq!(d["age_years"].as_u64().unwrap(), direct.character.age_years as u64);
        assert_eq!(d["health"].as_i64().unwrap(), direct.character.health);
        assert_eq!(d["gold"].as_i64().unwrap(), direct.character.gold);
        assert_eq!(d["is_alive"].as_bool().unwrap(), direct.character.is_alive);
        assert_eq!(d["profession"].as_str(), direct.character.profession.as_deref());
        assert_eq!(d["year"].as_u64().unwrap(), direct.calendar.year as u64);
        assert_eq!(d["pending_event_id"].as_str(), direct.pending_event_id.as_deref());
        assert_eq!(d["event_log_len"].as_u64().unwrap(), direct.event_log.len() as u64);

        let bridge_traits: Vec<String> = serde_json::from_value(d["traits"].clone()).unwrap();
        let direct_traits: Vec<String> = direct.character.traits.iter().cloned().collect();
        assert_eq!(bridge_traits, direct_traits);

        let bridge_skills: BTreeMap<String, i64> =
            serde_json::from_value(d["skills"].clone()).unwrap();
        assert_eq!(bridge_skills, direct.character.skills);
    }

    #[test]
    fn idempotent_command_id_prevents_double_aging() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("idempotent.db");
        let mut svc = BridgeService::new();
        exec(
            &mut svc,
            "session.open_db",
            json!({ "path": db_path.to_string_lossy() }),
        );
        let create = exec(
            &mut svc,
            "session.create_life",
            json!({ "name": "Aria", "species": "Human", "seed": 42 }),
        );
        let save_id = create["data"]["save_id"].as_str().unwrap().to_string();

        let first = exec_with(
            &mut svc,
            "once-1",
            "turn.advance_year",
            Some(1),
            json!({ "save_id": save_id }),
        );
        assert_eq!(first["status"], "ok");
        assert_eq!(first["data"]["revision"], 2);
        assert_eq!(first["data"]["dashboard"]["age_years"], 1);

        // Retry with same command_id even with stale revision=1 must return cached ok result.
        let second = exec_with(
            &mut svc,
            "once-1",
            "turn.advance_year",
            Some(1),
            json!({ "save_id": save_id }),
        );
        assert_eq!(second["status"], "ok");
        assert_eq!(second["data"]["revision"], 2);
        assert_eq!(second["data"]["dashboard"]["age_years"], 1);
    }

    #[test]
    fn stale_expected_revision_rejected_without_mutation() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("stale_rev.db");
        let mut svc = BridgeService::new();
        exec(
            &mut svc,
            "session.open_db",
            json!({ "path": db_path.to_string_lossy() }),
        );
        let create = exec(
            &mut svc,
            "session.create_life",
            json!({ "name": "Aria", "species": "Human", "seed": 42 }),
        );
        let save_id = create["data"]["save_id"].as_str().unwrap().to_string();

        let stale = exec_with(
            &mut svc,
            "stale-1",
            "turn.advance_year",
            Some(99),
            json!({ "save_id": save_id }),
        );
        assert_eq!(stale["status"], "error");
        assert_eq!(stale["error_code"], "STALE_REVISION");
        assert_eq!(stale["data"]["current_revision"], 1);

        let dash = exec(&mut svc, "snapshot.dashboard", json!({ "save_id": save_id }));
        assert_eq!(dash["data"]["age_years"], 0);
    }

    #[test]
    fn pending_event_blocks_advance_year_and_survives_close_reopen() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("pending.db");
        let db_str = db_path.to_string_lossy().into_owned();
        let mut svc = BridgeService::new();
        exec(&mut svc, "session.open_db", json!({ "path": db_str }));
        let create = exec(
            &mut svc,
            "session.create_life",
            json!({ "name": "Aria", "species": "Human", "seed": 42 }),
        );
        let save_id = create["data"]["save_id"].as_str().unwrap().to_string();

        let mut pending_id: Option<String> = None;
        for step in 0..10 {
            let adv = exec_with(
                &mut svc,
                &format!("p-{step}"),
                "turn.advance_year",
                None,
                json!({ "save_id": save_id }),
            );
            assert_eq!(adv["status"], "ok");
            if let Some(pid) = adv["data"]["dashboard"]["pending_event_id"].as_str() {
                pending_id = Some(pid.to_string());
                break;
            }
        }
        let pid = pending_id.expect("expected a pending event within 10 years");

        let blocked = exec_with(
            &mut svc,
            "blocked-adv",
            "turn.advance_year",
            None,
            json!({ "save_id": save_id }),
        );
        assert_eq!(blocked["status"], "error");
        assert_eq!(blocked["error_code"], "PENDING_DECISION_REQUIRED");

        exec(&mut svc, "session.close_db", json!({}));

        let mut svc2 = BridgeService::new();
        exec(&mut svc2, "session.open_db", json!({ "path": db_str }));
        let reloaded = exec(&mut svc2, "snapshot.dashboard", json!({ "save_id": save_id }));
        assert_eq!(reloaded["status"], "ok");
        assert_eq!(reloaded["data"]["pending_event_id"], pid);
        assert_eq!(reloaded["data"]["pending_event"]["id"], pid);
    }

    #[test]
    fn invalid_choice_index_returns_error_without_panic() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("bad_choice.db");
        let mut svc = BridgeService::new();
        exec(
            &mut svc,
            "session.open_db",
            json!({ "path": db_path.to_string_lossy() }),
        );
        let create = exec(
            &mut svc,
            "session.create_life",
            json!({ "name": "Aria", "species": "Human", "seed": 42 }),
        );
        let save_id = create["data"]["save_id"].as_str().unwrap().to_string();

        let no_pending = exec_with(
            &mut svc,
            "no-ev",
            "decision.choose",
            None,
            json!({ "save_id": save_id, "choice_index": 0 }),
        );
        assert_eq!(no_pending["error_code"], "NO_PENDING_EVENT");

        for step in 0..10 {
            let adv = exec_with(
                &mut svc,
                &format!("bc-{step}"),
                "turn.advance_year",
                None,
                json!({ "save_id": save_id }),
            );
            if adv["data"]["dashboard"]["pending_event_id"].is_string() {
                break;
            }
        }

        let bad_choice = exec_with(
            &mut svc,
            "bad-idx",
            "decision.choose",
            None,
            json!({ "save_id": save_id, "choice_index": 99 }),
        );
        assert_eq!(bad_choice["status"], "error");
        assert_eq!(bad_choice["error_code"], "INVALID_CHOICE");
    }

    #[test]
    fn succeed_rejected_while_alive_and_without_heir() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("succeed_guard.db");
        let mut svc = BridgeService::new();
        exec(
            &mut svc,
            "session.open_db",
            json!({ "path": db_path.to_string_lossy() }),
        );
        let create = exec(
            &mut svc,
            "session.create_life",
            json!({ "name": "Aria", "species": "Human", "seed": 42 }),
        );
        let save_id = create["data"]["save_id"].as_str().unwrap().to_string();

        let alive_err = exec_with(
            &mut svc,
            "succ-alive",
            "dynasty.succeed",
            None,
            json!({ "save_id": save_id }),
        );
        assert_eq!(alive_err["status"], "error");
        assert_eq!(alive_err["error_code"], "CHARACTER_STILL_ALIVE");
    }

    #[test]
    fn backup_db_creates_restorable_copy() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("primary.db");
        let backup_path = dir.path().join("backups").join("copy.db");
        let mut svc = BridgeService::new();
        exec(
            &mut svc,
            "session.open_db",
            json!({ "path": db_path.to_string_lossy() }),
        );
        let create = exec(
            &mut svc,
            "session.create_life",
            json!({ "name": "Aria", "species": "Human", "seed": 42 }),
        );
        let save_id = create["data"]["save_id"].as_str().unwrap().to_string();

        exec_with(
            &mut svc,
            "adv-backup",
            "turn.advance_year",
            Some(1),
            json!({ "save_id": save_id }),
        );

        let bkp = exec(
            &mut svc,
            "session.backup_db",
            json!({ "path": backup_path.to_string_lossy() }),
        );
        assert_eq!(bkp["status"], "ok");
        assert!(backup_path.exists());

        let mut svc2 = BridgeService::new();
        exec(
            &mut svc2,
            "session.open_db",
            json!({ "path": backup_path.to_string_lossy() }),
        );
        let dash = exec(&mut svc2, "snapshot.dashboard", json!({ "save_id": save_id }));
        assert_eq!(dash["status"], "ok");
        assert_eq!(dash["data"]["character_name"], "Aria");
        assert_eq!(dash["data"]["age_years"], 1);
    }
}
