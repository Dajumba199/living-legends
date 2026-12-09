//! Storage error type. One error enum for the whole storage layer.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("migration error: {0}")]
    Migration(String),
    #[error("save not found: {0}")]
    SaveNotFound(String),
    #[error("save version {found} is newer than this build supports ({supported})")]
    SaveVersionTooNew { found: i64, supported: i64 },
    #[error("integrity error: {0}")]
    Integrity(String),
}

pub type Result<T> = std::result::Result<T, StorageError>;
