//! Pure-Rust versioned command protocol for the Godot native bridge.
//!
//! Kept free of `godot` FFI types so every envelope, error code, and
//! persistence round-trip can be unit-tested with `cargo test`.

use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use game_core::GameState;
use game_storage::{open_database, SaveRepository, SaveSlotSummary, SAVE_VERSION};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
pub struct CommandRequest {
    pub protocol_version: u32,
    #[serde(default)]
    pub command_id: String,
    pub command_type: String,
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
pub struct DashboardDto {
    pub save_id: String,
    pub save_name: String,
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

#[derive(Default)]
pub struct BridgeService {
    conn: Option<Connection>,
    db_path: Option<PathBuf>,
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
                started,
            ));
        }

        let resp = match self.dispatch(&req) {
            Ok(data) => CommandResponse {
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
            Err((code, msg)) => error_response(command_id, code, msg, started),
        };

        serialize_response(resp)
    }

    fn dispatch(&mut self, req: &CommandRequest) -> Result<Value, (&'static str, String)> {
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
                    return Err(("INVALID_PAYLOAD", "Database path cannot be empty.".into()));
                }
                let path = PathBuf::from(trimmed);
                let conn = open_database(&path)
                    .map_err(|e| ("STORAGE_ERROR", format!("Failed to open database: {e}")))?;
                let summaries = SaveRepository::new(&conn)
                    .list_save_summaries()
                    .map_err(|e| ("STORAGE_ERROR", format!("Failed to query saves: {e}")))?;
                let save_count = summaries.len();
                self.conn = Some(conn);
                self.db_path = Some(path.clone());
                Ok(json!({
                    "db_path": path.to_string_lossy().into_owned(),
                    "save_count": save_count,
                }))
            }
            "session.close_db" => {
                self.conn = None;
                self.db_path = None;
                Ok(json!({ "closed": true }))
            }
            "session.list_saves" => {
                let conn = self.require_conn()?;
                let summaries = SaveRepository::new(conn)
                    .list_save_summaries()
                    .map_err(|e| ("STORAGE_ERROR", e.to_string()))?;
                let saves: Vec<SaveSlotDto> = summaries.into_iter().map(SaveSlotDto::from).collect();
                Ok(json!({ "saves": saves }))
            }
            "session.create_life" => {
                let payload: CreateLifePayload = parse_payload(&req.payload)?;
                let name = payload.name.trim();
                let species = payload.species.trim();
                if name.is_empty() {
                    return Err(("INVALID_PAYLOAD", "Character name cannot be empty.".into()));
                }
                if species.is_empty() {
                    return Err(("INVALID_PAYLOAD", "Species cannot be empty.".into()));
                }
                let conn = self.require_conn()?;
                let chosen_seed = payload.seed.unwrap_or_else(seed_from_time);
                let state = GameState::new(name, species, chosen_seed);
                let save_name = format!("{name} ({species})");
                let meta = SaveRepository::new(conn)
                    .create_save(&save_name, &state)
                    .map_err(|e| ("STORAGE_ERROR", e.to_string()))?;
                let dashboard = build_dashboard(&meta.id, &meta.name, &state);
                Ok(json!({
                    "save_id": meta.id.to_string(),
                    "save_name": meta.name,
                    "dashboard": dashboard,
                }))
            }
            "snapshot.dashboard" => {
                let payload: SaveIdPayload = parse_payload(&req.payload)?;
                let id = Uuid::parse_str(payload.save_id.trim())
                    .map_err(|e| ("INVALID_PAYLOAD", format!("Invalid save_id: {e}")))?;
                let conn = self.require_conn()?;
                let repo = SaveRepository::new(conn);
                let meta = repo
                    .metadata(&id)
                    .map_err(|e| ("STORAGE_ERROR", e.to_string()))?
                    .ok_or_else(|| ("SAVE_NOT_FOUND", format!("Save not found: {id}")))?;
                let state = repo
                    .load_save(&id)
                    .map_err(|e| ("STORAGE_ERROR", e.to_string()))?;
                let dashboard = build_dashboard(&meta.id, &meta.name, &state);
                Ok(serde_json::to_value(dashboard).map_err(|e| ("INTERNAL_ERROR", e.to_string()))?)
            }
            other => Err((
                "UNKNOWN_COMMAND",
                format!("Unsupported command_type: {other}"),
            )),
        }
    }

    fn require_conn(&self) -> Result<&Connection, (&'static str, String)> {
        self.conn.as_ref().ok_or_else(|| {
            (
                "SESSION_NOT_OPEN",
                "No database is open. Call session.open_db first.".into(),
            )
        })
    }
}

fn parse_payload<T: for<'de> Deserialize<'de>>(
    value: &Value,
) -> Result<T, (&'static str, String)> {
    serde_json::from_value(value.clone())
        .map_err(|e| ("INVALID_PAYLOAD", format!("Invalid payload: {e}")))
}

fn build_dashboard(save_id: &Uuid, save_name: &str, state: &GameState) -> DashboardDto {
    DashboardDto {
        save_id: save_id.to_string(),
        save_name: save_name.to_string(),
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
    started: Instant,
) -> CommandResponse {
    CommandResponse {
        protocol_version: PROTOCOL_VERSION,
        command_id,
        status: "error",
        error_code: Some(code.to_string()),
        error_message: Some(message),
        data: Value::Null,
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
        let req = json!({
            "protocol_version": PROTOCOL_VERSION,
            "command_id": "test-cmd",
            "command_type": command_type,
            "payload": payload,
        })
        .to_string();
        let raw = svc.execute_json(&req);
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
}
