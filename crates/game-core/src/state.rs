//! The complete in-memory simulation state for a single save. This is the unit
//! the storage layer persists and restores. `game-core` has no SQLite
//! dependency: it only knows how to construct and serialize this struct.

use serde::{Deserialize, Serialize};

use crate::ability::Ability;
use crate::calendar::GameCalendar;
use crate::character::Character;
use crate::dice;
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    pub character: Character,
    pub world: World,
    pub calendar: GameCalendar,
    pub rng: RngState,
    pub event_log: Vec<LifeEvent>,
    #[serde(default)]
    pub pending_event_id: Option<String>,
}

impl GameState {
    pub fn new(character_name: &str, species: &str, world_seed: u64) -> Self {
        let mut rng = RngState::seed(world_seed);
        // Roll the newborn's ability scores in place, D&D tradition: 3d6 per
        // ability. These draws come from the same deterministic stream as
        // every later roll, so a seed still pins the entire life, dice and
        // all, byte for byte.
        let mut character = Character::new(character_name, species);
        for ability in Ability::ALL {
            let score = dice::roll_3d6(&mut rng);
            character.set_ability(ability, score);
        }
        Self {
            character,
            world: World::new("Living Legends", world_seed),
            calendar: GameCalendar::default(),
            rng,
            event_log: Vec::new(),
            pending_event_id: None,
        }
    }

    /// The total XP needed for the next level, or `None` at the level cap.
    pub fn xp_to_next_level(&self) -> Option<i64> {
        let next = self.character.level + 1;
        if next > crate::class::MAX_LEVEL {
            return None;
        }
        Some(crate::class::xp_for_level(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_life_rolls_six_ability_scores() {
        let state = GameState::new("Born", "Human", 42);
        for ability in Ability::ALL {
            let score = state.character.ability(ability);
            assert!(
                (3..=18).contains(&score),
                "ability {:?} rolled out of range: {score}",
                ability
            );
        }
        assert_eq!(state.character.attributes.len(), 6);
    }

    #[test]
    fn same_seed_rolls_the_same_abilities() {
        let a = GameState::new("Twin", "Human", 7);
        let b = GameState::new("Twin", "Human", 7);
        assert_eq!(a.character.attributes, b.character.attributes);
    }

    #[test]
    fn different_seeds_usually_roll_different_abilities() {
        let a = GameState::new("A", "Human", 1);
        let b = GameState::new("B", "Human", 2);
        // Not a hard guarantee for any single pair, but two fixed seeds
        // differing everywhere is a strong determinism regression canary.
        assert_ne!(a.character.attributes, b.character.attributes);
    }

    #[test]
    fn xp_to_next_level_tracks_the_curve() {
        let mut state = GameState::new("Climber", "Human", 5);
        assert_eq!(state.xp_to_next_level(), Some(300));
        state.character.level = 4;
        assert_eq!(state.xp_to_next_level(), Some(3000));
        state.character.level = crate::class::MAX_LEVEL;
        assert_eq!(state.xp_to_next_level(), None);
    }
}
