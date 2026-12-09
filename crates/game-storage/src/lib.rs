//! Living Legends persistence: SQLite-backed save/load for the game core.
//!
//! Uses `rusqlite` with the bundled SQLite C source so the same library links
//! identically on Windows and Android. Synchronous by design: a single-player,
//! offline-first game needs no async runtime in the storage layer.

pub mod backup;
pub mod connection;
pub mod error;
pub mod migrations;
pub mod repository;

pub use connection::open_database;
pub use error::{Result, StorageError};
pub use repository::{SaveMetadata, SaveRepository, SaveSlotSummary, SAVE_VERSION};

// Re-export the backup function under a distinct name (the `backup` module
// already occupies that name in the type namespace).
pub use backup::backup as backup_database;
