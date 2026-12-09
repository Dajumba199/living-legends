//! Living Legends game core: pure simulation state and logic.
//!
//! This crate must stay free of SQLite, async runtimes, and UI concerns so the
//! same core runs on Windows desktop and Android. Persistence lives in
//! `game-storage`; cloud sync interfaces live in `game-cloud`.

pub mod calendar;
pub mod character;
pub mod rng;
pub mod state;
pub mod world;

pub use calendar::GameCalendar;
pub use character::{Character, InventoryItem};
pub use rng::RngState;
pub use state::{GameState, LifeEvent};
pub use world::World;
