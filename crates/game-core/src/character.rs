//! Character identity, appearance, attributes, and scalar state.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryItem {
    pub item_id: String,
    pub name: String,
    pub quantity: i64,
}

/// Visual portrait parameters for a character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appearance {
    /// 0..=5
    pub skin_tone: u8,
    /// 0..=7
    pub hair_style: u8,
    /// 0..=7
    pub hair_color: u8,
    /// 0..=4
    pub eye_style: u8,
    /// 0..=5
    pub eye_color: u8,
    /// 0..=4
    pub facial_hair: u8,
    /// 0..=5
    pub accessory: u8,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            skin_tone: 1,
            hair_style: 1,
            hair_color: 1,
            eye_style: 0,
            eye_color: 0,
            facial_hair: 0,
            accessory: 0,
        }
    }
}

impl Appearance {
    pub const MAX_SKIN_TONE: u8 = 5;
    pub const MAX_HAIR_STYLE: u8 = 7;
    pub const MAX_HAIR_COLOR: u8 = 7;
    pub const MAX_EYE_STYLE: u8 = 4;
    pub const MAX_EYE_COLOR: u8 = 5;
    pub const MAX_FACIAL_HAIR: u8 = 4;
    pub const MAX_ACCESSORY: u8 = 5;

    pub fn clamped(self) -> Self {
        Self {
            skin_tone: self.skin_tone.min(Self::MAX_SKIN_TONE),
            hair_style: self.hair_style.min(Self::MAX_HAIR_STYLE),
            hair_color: self.hair_color.min(Self::MAX_HAIR_COLOR),
            eye_style: self.eye_style.min(Self::MAX_EYE_STYLE),
            eye_color: self.eye_color.min(Self::MAX_EYE_COLOR),
            facial_hair: self.facial_hair.min(Self::MAX_FACIAL_HAIR),
            accessory: self.accessory.min(Self::MAX_ACCESSORY),
        }
    }
}

fn default_mood() -> i64 {
    75
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Character {
    pub id: Uuid,
    pub name: String,
    pub species: String,
    pub age_years: u32,
    pub health: i64,
    pub gold: i64,
    #[serde(default = "default_mood")]
    pub mood: i64,
    #[serde(default)]
    pub fame: i64,
    pub is_alive: bool,
    pub profession: Option<String>,
    pub attributes: BTreeMap<String, i64>,
    pub skills: BTreeMap<String, i64>,
    pub traits: BTreeSet<String>,
    pub inventory: Vec<InventoryItem>,
    #[serde(default)]
    pub appearance: Appearance,
}

impl Character {
    pub fn new(name: impl Into<String>, species: impl Into<String>) -> Self {
        Self::with_appearance(name, species, Appearance::default())
    }

    pub fn with_appearance(
        name: impl Into<String>,
        species: impl Into<String>,
        appearance: Appearance,
    ) -> Self {
        let species_str = species.into();
        let (str_v, int_v, cha_v, end_v, starting_trait) =
            match species_str.trim().to_lowercase().as_str() {
                "elf" => (4, 7, 6, 4, Some("Long-Lived")),
                "dwarf" => (7, 4, 3, 8, Some("Stout")),
                "halfling" => (3, 5, 7, 6, Some("Lucky")),
                "human" => (5, 5, 5, 5, Some("Adaptable")),
                _ => (5, 5, 5, 5, None),
            };

        let mut attributes = BTreeMap::new();
        attributes.insert("strength".to_string(), str_v);
        attributes.insert("intellect".to_string(), int_v);
        attributes.insert("charisma".to_string(), cha_v);
        attributes.insert("endurance".to_string(), end_v);

        let mut traits = BTreeSet::new();
        if let Some(t) = starting_trait {
            traits.insert(t.to_string());
        }

        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            species: species_str,
            age_years: 0,
            health: 100,
            gold: 0,
            mood: 75,
            fame: 0,
            is_alive: true,
            profession: None,
            attributes,
            skills: BTreeMap::new(),
            traits,
            inventory: Vec::new(),
            appearance: appearance.clamped(),
        }
    }

    pub fn max_lifespan(&self) -> u32 {
        match self.species.trim().to_lowercase().as_str() {
            "elf" => 180,
            "dwarf" => 140,
            "halfling" => 115,
            "human" => 105,
            _ => 120,
        }
    }

    pub fn legend_rank(&self) -> &'static str {
        if self.fame >= 140 {
            "Living Legend"
        } else if self.fame >= 80 {
            "Hero of the Realm"
        } else if self.fame >= 40 {
            "Renowned"
        } else if self.fame >= 15 {
            "Local Name"
        } else {
            "Unknown"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_clamps_out_of_range_fields() {
        let a = Appearance {
            skin_tone: 99,
            hair_style: 99,
            hair_color: 99,
            eye_style: 99,
            eye_color: 99,
            facial_hair: 99,
            accessory: 99,
        }
        .clamped();
        assert_eq!(a.skin_tone, Appearance::MAX_SKIN_TONE);
        assert_eq!(a.hair_style, Appearance::MAX_HAIR_STYLE);
        assert_eq!(a.hair_color, Appearance::MAX_HAIR_COLOR);
        assert_eq!(a.eye_style, Appearance::MAX_EYE_STYLE);
        assert_eq!(a.eye_color, Appearance::MAX_EYE_COLOR);
        assert_eq!(a.facial_hair, Appearance::MAX_FACIAL_HAIR);
        assert_eq!(a.accessory, Appearance::MAX_ACCESSORY);
    }

    #[test]
    fn species_set_distinct_attributes_and_lifespans() {
        let elf = Character::new("Lyra", "Elf");
        let dwarf = Character::new("Borin", "Dwarf");
        let human = Character::new("Alden", "Human");
        assert!(elf.max_lifespan() > dwarf.max_lifespan());
        assert!(dwarf.max_lifespan() > human.max_lifespan());
        assert_eq!(elf.attributes.get("intellect"), Some(&7));
        assert_eq!(dwarf.attributes.get("endurance"), Some(&8));
        assert!(elf.traits.contains("Long-Lived"));
    }
}
