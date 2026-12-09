//! The market: the only place gold leaves the character.
//!
//! Pure functions over `&mut GameState` — deterministic, no I/O, no randomness.
//! Items are a static table: price, age gate, one-shot or consumable, and the
//! effect they apply. Purchases land in the chronicle like any other event.

use crate::life::record_event;
use crate::state::GameState;

/// One purchasable good. `name` is the canonical English name stored in the
/// inventory row; the interface translates by `id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub price: i64,
    pub min_age: u32,
    /// Consumables can be bought again; gear cannot.
    pub repeatable: bool,
    pub health_delta: i64,
    pub skill_deltas: &'static [(&'static str, i64)],
    pub add_traits: &'static [&'static str],
}

/// Why a purchase was refused. `key()` is the token the interface maps to a
/// localised message, so the backend never ships prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopError {
    UnknownItem,
    CharacterDead,
    TooYoung,
    AlreadyOwned,
    NotEnoughGold,
}

impl ShopError {
    pub const fn key(self) -> &'static str {
        match self {
            ShopError::UnknownItem => "unknown_item",
            ShopError::CharacterDead => "character_dead",
            ShopError::TooYoung => "too_young",
            ShopError::AlreadyOwned => "already_owned",
            ShopError::NotEnoughGold => "not_enough_gold",
        }
    }
}

static ITEMS: &[Item] = &[
    Item {
        id: "herb_bundle",
        name: "Herb Bundle",
        price: 8,
        min_age: 6,
        repeatable: true,
        health_delta: 8,
        skill_deltas: &[],
        add_traits: &[],
    },
    Item {
        id: "warm_cloak",
        name: "Warm Cloak",
        price: 14,
        min_age: 6,
        repeatable: false,
        health_delta: 5,
        skill_deltas: &[],
        add_traits: &[],
    },
    Item {
        id: "hand_tools",
        name: "Hand Tools",
        price: 18,
        min_age: 8,
        repeatable: false,
        health_delta: 0,
        skill_deltas: &[("craft", 2)],
        add_traits: &[],
    },
    Item {
        id: "old_book",
        name: "Old Book",
        price: 26,
        min_age: 9,
        repeatable: false,
        health_delta: 0,
        skill_deltas: &[("knowledge", 3)],
        add_traits: &[],
    },
    Item {
        id: "short_sword",
        name: "Short Sword",
        price: 40,
        min_age: 14,
        repeatable: false,
        health_delta: 0,
        skill_deltas: &[("combat", 3)],
        add_traits: &["Armed"],
    },
    Item {
        id: "horse",
        name: "Horse",
        price: 70,
        min_age: 12,
        repeatable: false,
        health_delta: 0,
        skill_deltas: &[("mobility", 3)],
        add_traits: &["Mounted"],
    },
    Item {
        id: "cart",
        name: "Trade Cart",
        price: 110,
        min_age: 16,
        repeatable: false,
        health_delta: 0,
        skill_deltas: &[("craft", 2), ("charm", 1)],
        add_traits: &["Trader"],
    },
    Item {
        id: "small_house",
        name: "Small House",
        price: 180,
        min_age: 20,
        repeatable: false,
        health_delta: 10,
        skill_deltas: &[],
        add_traits: &["Landowner"],
    },
];

pub fn items() -> &'static [Item] {
    ITEMS
}

pub fn item_by_id(id: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.id == id)
}

pub fn owned(state: &GameState, item_id: &str) -> bool {
    state
        .character
        .inventory
        .iter()
        .any(|row| row.item_id == item_id && row.quantity > 0)
}

pub fn can_afford(state: &GameState, item: &Item) -> bool {
    state.character.gold >= item.price
}

/// Buys `item_id` for the character. Returns the item on success.
pub fn buy(state: &mut GameState, item_id: &str) -> Result<&'static Item, ShopError> {
    let item = item_by_id(item_id).ok_or(ShopError::UnknownItem)?;
    if !state.character.is_alive {
        return Err(ShopError::CharacterDead);
    }
    if state.character.age_years < item.min_age {
        return Err(ShopError::TooYoung);
    }
    if !item.repeatable && owned(state, item.id) {
        return Err(ShopError::AlreadyOwned);
    }
    if !can_afford(state, item) {
        return Err(ShopError::NotEnoughGold);
    }

    state.character.gold -= item.price;
    state.character.health = state
        .character
        .health
        .saturating_add(item.health_delta)
        .clamp(0, 100);
    for &(skill, delta) in item.skill_deltas {
        let entry = state.character.skills.entry(skill.to_string()).or_insert(0);
        *entry = entry.saturating_add(delta);
    }
    for &trait_name in item.add_traits {
        state.character.traits.insert(trait_name.to_string());
    }

    match state
        .character
        .inventory
        .iter_mut()
        .find(|row| row.item_id == item.id)
    {
        Some(row) => row.quantity = row.quantity.saturating_add(1),
        None => state
            .character
            .inventory
            .push(crate::character::InventoryItem {
                item_id: item.id.to_string(),
                name: item.name.to_string(),
                quantity: 1,
            }),
    }

    let description = format!("Bought a {} for {} gold.", item.name, item.price);
    record_event(state, "purchase", item.name, &description);
    Ok(item)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameState;

    fn rich_state(age: u32, gold: i64) -> GameState {
        let mut state = GameState::new("Buyer", "Human", 77);
        state.character.age_years = age;
        state.character.gold = gold;
        state
    }

    #[test]
    fn buying_deducts_gold_and_records_the_purchase() {
        let mut state = rich_state(20, 100);
        let item = buy(&mut state, "horse").unwrap();
        assert_eq!(item.id, "horse");
        assert_eq!(state.character.gold, 30);
        assert!(owned(&state, "horse"));
        assert_eq!(state.character.skills.get("mobility"), Some(&3));
        assert!(state.character.traits.contains("Mounted"));
        let last = state.event_log.last().unwrap();
        assert_eq!(last.event_type, "purchase");
        assert_eq!(last.title, "Horse");
    }

    #[test]
    fn purchase_is_refused_without_gold_age_or_novelty() {
        let mut poor = rich_state(20, 10);
        assert_eq!(buy(&mut poor, "horse"), Err(ShopError::NotEnoughGold));
        assert!(!owned(&poor, "horse"));

        let mut young = rich_state(8, 500);
        assert_eq!(buy(&mut young, "horse"), Err(ShopError::TooYoung));

        let mut buyer = rich_state(20, 500);
        buy(&mut buyer, "horse").unwrap();
        assert_eq!(buy(&mut buyer, "horse"), Err(ShopError::AlreadyOwned));

        assert_eq!(buy(&mut buyer, "castle"), Err(ShopError::UnknownItem));
    }

    #[test]
    fn consumables_stack_and_heal() {
        let mut state = rich_state(20, 100);
        state.character.health = 40;
        buy(&mut state, "herb_bundle").unwrap();
        buy(&mut state, "herb_bundle").unwrap();
        let herbs = state
            .character
            .inventory
            .iter()
            .find(|row| row.item_id == "herb_bundle")
            .unwrap();
        assert_eq!(herbs.quantity, 2);
        assert_eq!(state.character.health, 56);
        assert_eq!(state.character.gold, 84);
    }

    #[test]
    fn every_item_is_reachable_and_sane() {
        for item in items() {
            assert!(item.price > 0, "{} has no price", item.id);
            assert!(item.min_age < 120, "{} never becomes buyable", item.id);
            assert!(!item.name.is_empty());
        }
    }
}
