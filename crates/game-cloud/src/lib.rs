//! Provider-independent cloud save abstraction. Interfaces and types only — no
//! live provider is implemented or shipped in MVP v0.1.
//!
//! The simulation core never depends on this crate. It exists so a future sync
//! layer can be added without touching `game-core` or `game-storage`.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type SaveId = Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncStatus {
    InSync,
    LocalOnly,
    CloudOnly,
    Conflict,
    PendingUpload,
    PendingDownload,
}

/// A save plus its sync metadata, as it would travel to/from a provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSave {
    pub save_id: SaveId,
    /// Monotonic local revision, incremented on every local write.
    pub local_revision: u64,
    /// Revision recorded on the cloud for this save, if any.
    pub cloud_revision: Option<u64>,
    pub updated_at: String,
    pub sync_status: SyncStatus,
    /// Serialized save payload (opaque to the provider).
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSaveMetadata {
    pub save_id: SaveId,
    pub revision: u64,
    pub updated_at: String,
    pub content_hash: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CloudError {
    #[error("authentication required")]
    AuthenticationRequired,
    #[error("network error: {0}")]
    Network(String),
    #[error("conflict: local revision {local} vs cloud revision {cloud}")]
    Conflict { local: u64, cloud: u64 },
    #[error("save not found on cloud: {0}")]
    NotFound(SaveId),
    #[error("provider error: {0}")]
    Provider(String),
}

#[async_trait::async_trait]
pub trait CloudSaveProvider: Send + Sync {
    async fn upload_save(&self, save: CloudSave) -> Result<CloudSaveMetadata, CloudError>;
    async fn download_save(&self, save_id: SaveId) -> Result<CloudSave, CloudError>;
    async fn get_metadata(&self, save_id: SaveId) -> Result<CloudSaveMetadata, CloudError>;
    async fn delete_save(&self, save_id: SaveId) -> Result<(), CloudError>;
}

/// Authentication abstraction for the future sync layer. MVP ships no
/// implementation; offline play needs nothing.
#[async_trait::async_trait]
pub trait AuthProvider: Send + Sync {
    async fn user_id(&self) -> Result<Option<String>, CloudError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_save_and_metadata_roundtrip_serde() {
        let id = Uuid::new_v4();
        let save = CloudSave {
            save_id: id,
            local_revision: 3,
            cloud_revision: Some(2),
            updated_at: "2026-12-09T00:00:00Z".into(),
            sync_status: SyncStatus::PendingUpload,
            payload: vec![1, 2, 3, 4],
        };
        let json = serde_json::to_string(&save).unwrap();
        let decoded: CloudSave = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, save);

        let meta = CloudSaveMetadata {
            save_id: id,
            revision: 3,
            updated_at: "2026-12-09T00:00:00Z".into(),
            content_hash: "abc123".into(),
        };
        let meta_json = serde_json::to_string(&meta).unwrap();
        let meta_decoded: CloudSaveMetadata = serde_json::from_str(&meta_json).unwrap();
        assert_eq!(meta_decoded, meta);
    }

    #[test]
    fn cloud_error_display_messages() {
        let id = Uuid::nil();
        assert_eq!(
            CloudError::AuthenticationRequired.to_string(),
            "authentication required"
        );
        assert_eq!(
            CloudError::Conflict { local: 2, cloud: 5 }.to_string(),
            "conflict: local revision 2 vs cloud revision 5"
        );
        assert_eq!(
            CloudError::NotFound(id).to_string(),
            format!("save not found on cloud: {id}")
        );
    }
}
