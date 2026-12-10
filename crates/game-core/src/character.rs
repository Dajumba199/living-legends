//! Character identity and scalar state. MVP models a single player character;
//! NPCs, families and dynasties reuse these types later.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ability::Ability;
use crate::alignment::{derive_alignment, Alignment};
use crate::class::{Class, STARTING_LEVEL};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryItem {
    pub item_id: String,
    pub name: String,
    pub quantity: i64,
}

/// A child of the current character. Heirs are kept deliberately small: they
/// only need to carry a name, an age and what they picked up from a parent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heir {
    pub name: String,
    pub age_years: u32,
    pub traits: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Character {
    pub id: Uuid,
    pub name: String,
    pub species: String,
    pub age_years: u32,
    pub health: i64,
    pub gold: i64,
    pub is_alive: bool,
    pub profession: Option<String>,
    /// Free-form attribute map; the six D&D ability scores live here under
    /// the short keys `str`/`dex`/`con`/`int`/`wis`/`cha` (see [`Ability`]).
    pub attributes: BTreeMap<String, i64>,
    pub skills: BTreeMap<String, i64>,
    pub traits: BTreeSet<String>,
    pub inventory: Vec<InventoryItem>,
    /// Name of the spouse, once married. Absent for the unmarried.
    #[serde(default)]
    pub spouse: Option<String>,
    /// Children, eldest first by `age_years`.
    #[serde(default)]
    pub children: Vec<Heir>,
    /// Lifetime experience. Awarded by event outcomes; crossing a threshold
    /// raises `level` (see `class::xp_for_level`).
    #[serde(default)]
    pub xp: i64,
    /// D&D character level, 1 by default, capped at `class::MAX_LEVEL`.
    #[serde(default = "starting_level")]
    pub level: u32,
    /// The chosen adventuring class, once the life has taken up its calling.
    #[serde(default)]
    pub class: Option<Class>,
}

const fn starting_level() -> u32 {
    STARTING_LEVEL
}

impl Character {
    pub fn new(name: impl Into<String>, species: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            species: species.into(),
            age_years: 0,
            health: 100,
            gold: 0,
            is_alive: true,
            profession: None,
            attributes: BTreeMap::new(),
            skills: BTreeMap::new(),
            traits: BTreeSet::new(),
            inventory: Vec::new(),
            spouse: None,
            children: Vec::new(),
            xp: 0,
            level: STARTING_LEVEL,
            class: None,
        }
    }

    /// One of the six ability scores; an unrolled score reads as the human
    /// average of 10, so characters from pre-D&D saves play normally.
    pub fn ability(&self, ability: Ability) -> i64 {
        self.attributes
            .get(ability.key())
            .copied()
            .unwrap_or(10)
    }

    /// Record an ability score, clamped to the 3..=20 range.
    pub fn set_ability(&mut self, ability: Ability, score: i64) {
        self.attributes
            .insert(ability.key().to_string(), score.clamp(3, 20));
    }

    /// The D&D modifier for one ability: (score - 10) / 2.
    pub fn ability_modifier(&self, ability: Ability) -> i64 {
        crate::ability::ability_modifier(self.ability(ability))
    }

    /// Alignment read from the trait set — never stored, always current.
    pub fn alignment(&self) -> Alignment {
        derive_alignment(self.traits.iter().map(String::as_str))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_character_is_level_one_with_average_abilities() {
        let character = Character::new("Test", "Human");
        assert_eq!(character.level, 1);
        assert_eq!(character.xp, 0);
        assert!(character.class.is_none());
        for ability in Ability::ALL {
            assert_eq!(character.ability(ability), 10);
            assert_eq!(character.ability_modifier(ability), 0);
        }
        assert_eq!(character.alignment().to_string(), "True Neutral");
    }

    #[test]
    fn set_ability_clamps_to_the_valid_range() {
        let mut character = Character::new("Test", "Human");
        character.set_ability(Ability::Str, 99);
        assert_eq!(character.ability(Ability::Str), 20);
        character.set_ability(Ability::Str, -5);
        assert_eq!(character.ability(Ability::Str), 3);
        assert_eq!(character.ability_modifier(Ability::Str), -4);
    }

    #[test]
    fn ability_scores_round_trip_through_the_map() {
        let mut character = Character::new("Test", "Elf");
        for (i, ability) in Ability::ALL.iter().enumerate() {
            character.set_ability(*ability, 8 + i as i64);
        }
        for ability in Ability::ALL {
            let key = ability.key();
            assert!(character.attributes.contains_key(key));
        }
    }
}
