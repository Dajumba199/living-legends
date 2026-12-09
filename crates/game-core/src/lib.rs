//! Living Legends game core: pure simulation state and logic.
//!
//! This crate must stay free of SQLite, async runtimes, and UI concerns so the
//! same core runs on Windows desktop and Android. Persistence lives in
//! `game-storage`; cloud sync interfaces live in `game-cloud`.

pub mod calendar;
pub mod character;
pub mod life;
pub mod rng;
pub mod state;
pub mod world;

pub use calendar::GameCalendar;
pub use character::{Appearance, Character, InventoryItem};
pub use life::{
    age_one_year, apply_choice, apply_choice_detailed, can_choose, check_success_chance,
    event_by_id, list_activities, perform_activity, profession_annual_wage, use_inventory_item,
    ActivityView, Choice, ChoiceResolution, GameEvent, Outcome, PendingEvent, SkillCheck,
};
pub use rng::RngState;
pub use state::{GameState, LifeEvent};
pub use world::World;
