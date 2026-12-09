//! Living Legends game core: pure simulation state and logic.
//!
//! This crate must stay free of SQLite, async runtimes, and UI concerns so the
//! same core runs on Windows desktop and Android. Persistence lives in
//! `game-storage`; cloud sync interfaces live in `game-cloud`.

pub mod calendar;
pub mod character;
pub mod dynasty;
pub mod life;
pub mod rng;
pub mod shop;
pub mod state;
pub mod world;

pub use calendar::GameCalendar;
pub use character::{Character, Heir, InventoryItem};
pub use dynasty::{add_heir, age_heirs, marry, succeed};
pub use life::{
    age_one_year, apply_annual_economy, apply_choice, can_choose, event_by_id, Choice, GameEvent,
    Outcome, PendingEvent,
};
pub use rng::RngState;
pub use shop::{buy, item_by_id, items, Item, ShopError};
pub use state::{GameState, LifeEvent};
pub use world::World;
