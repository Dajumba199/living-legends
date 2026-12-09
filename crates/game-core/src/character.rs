//! Character identity and scalar state. MVP models a single player character;
//! NPCs, families and dynasties reuse these types later.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryItem {
    pub item_id: String,
    pub name: String,
    pub quantity: i64,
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
    pub attributes: BTreeMap<String, i64>,
    pub skills: BTreeMap<String, i64>,
    pub traits: BTreeSet<String>,
    pub inventory: Vec<InventoryItem>,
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
        }
    }
}
