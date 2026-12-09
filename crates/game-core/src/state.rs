//! The complete in-memory simulation state for a single save. This is the unit
//! the storage layer persists and restores. `game-core` has no SQLite
//! dependency: it only knows how to construct and serialize this struct.

use serde::{Deserialize, Serialize};

use crate::calendar::GameCalendar;
use crate::character::{Appearance, Character};
use crate::rng::RngState;
use crate::world::World;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifeEvent {
    pub sequence: u64,
    pub event_type: String,
    pub title: String,
    pub description: String,
    pub year: u32,
    pub month: u8,
    pub day: u8,
}

fn default_actions_remaining() -> u8 {
    2
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    pub character: Character,
    pub world: World,
    pub calendar: GameCalendar,
    pub rng: RngState,
    pub event_log: Vec<LifeEvent>,
    #[serde(default)]
    pub pending_event_id: Option<String>,
    #[serde(default = "default_actions_remaining")]
    pub actions_remaining: u8,
}

impl GameState {
    pub fn new(character_name: &str, species: &str, world_seed: u64) -> Self {
        Self::new_with_appearance(character_name, species, world_seed, Appearance::default())
    }

    pub fn new_with_appearance(
        character_name: &str,
        species: &str,
        world_seed: u64,
        appearance: Appearance,
    ) -> Self {
        Self {
            character: Character::with_appearance(character_name, species, appearance),
            world: World::new("Living Legends", world_seed),
            calendar: GameCalendar::default(),
            rng: RngState::seed(world_seed),
            event_log: Vec::new(),
            pending_event_id: None,
            actions_remaining: 2,
        }
    }
}
