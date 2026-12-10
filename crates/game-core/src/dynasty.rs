//! Marriage, children and succession — the dynasty layer.
//!
//! Pure functions over `&mut GameState`: no I/O, no randomness. A life ends,
//! the eldest child picks it up, half the estate goes with them, and a slice of
//! the parent's traits, skills and ability scores carries over.

use crate::character::{Character, Heir};
use crate::life::record_event;
use crate::state::GameState;

/// How much of the parent's gold an heir actually receives.
const ESTATE_SHARE_DIVISOR: i64 = 2;

/// Inherited skills start at a third of the parent's, so a bloodline compounds.
const SKILL_INHERITANCE_DIVISOR: i64 = 3;

/// Inherited ability scores start at half the parent's (minimum 3): talent
/// runs in families, but every generation re-rolls its own potential.
const ABILITY_INHERITANCE_DIVISOR: i64 = 2;
const MIN_INHERITED_ABILITY: i64 = 3;

/// Marries the character to `spouse` (kept as a name; NPCs are not simulated yet).
pub fn marry(state: &mut GameState, spouse: &str) {
    let spouse = spouse.trim();
    if spouse.is_empty() {
        return;
    }
    state.character.spouse = Some(spouse.to_string());
    state.character.traits.insert("Married".to_string());
}

/// Adds a child, keeping the list eldest first.
pub fn add_heir(state: &mut GameState, name: &str, age_years: u32) {
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    state.character.children.push(Heir {
        name: name.to_string(),
        age_years,
        traits: Vec::new(),
    });
    state
        .character
        .children
        .sort_by(|a, b| b.age_years.cmp(&a.age_years).then(a.name.cmp(&b.name)));
}

/// One year passes for the children too.
pub fn age_heirs(state: &mut GameState) {
    for child in &mut state.character.children {
        child.age_years = child.age_years.saturating_add(1);
    }
}

/// The eldest child takes up the life. Returns the heir that continued it, or
/// `None` when there is nobody to carry it on.
pub fn succeed(state: &mut GameState) -> Option<Heir> {
    let heir = state.character.children.first().cloned()?;

    let inherited_gold = state.character.gold / ESTATE_SHARE_DIVISOR;
    // Traits that describe the marriage itself do not pass to a child.
    let mut traits = state.character.traits.clone();
    traits.remove("Married");
    for trait_name in &heir.traits {
        traits.insert(trait_name.clone());
    }
    let skills = state
        .character
        .skills
        .iter()
        .map(|(skill, value)| (skill.clone(), value / SKILL_INHERITANCE_DIVISOR))
        .filter(|(_, value)| *value > 0)
        .collect();
    let attributes = state
        .character
        .attributes
        .iter()
        .map(|(key, value)| {
            (
                key.clone(),
                (*value / ABILITY_INHERITANCE_DIVISOR).max(MIN_INHERITED_ABILITY),
            )
        })
        .collect();

    let mut successor = Character::new(heir.name.clone(), state.character.species.clone());
    successor.age_years = heir.age_years;
    successor.gold = inherited_gold;
    successor.traits = traits;
    successor.skills = skills;
    successor.attributes = attributes;
    successor.inventory = state.character.inventory.clone();
    successor.children = state.character.children[1..].to_vec();

    state.character = successor;
    state.pending_event_id = None;

    let description = format!(
        "{} took up the family name at age {}, inheriting {} gold.",
        heir.name, heir.age_years, inherited_gold
    );
    record_event(state, "succession", "The Line Continues", &description);
    Some(heir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ability::Ability;
    use crate::class::Class;

    #[test]
    fn successor_inherits_half_ability_scores_with_a_floor() {
        let mut state = GameState::new("Parent", "Human", 5);
        state.character.attributes.insert("str".to_string(), 18);
        state.character.attributes.insert("wis".to_string(), 4);
        state.character.attributes.insert("cha".to_string(), 15);
        state.character.attributes.insert("int".to_string(), 9);
        crate::dynasty::add_heir(&mut state, "Kid", 20);

        let heir = crate::dynasty::succeed(&mut state).expect("an heir continues the line");
        assert_eq!(heir.name, "Kid");

        // 18 -> 9, 4 -> 2 then floored to 3, 15 -> 7, 9 -> 4.
        assert_eq!(state.character.ability(Ability::Str), 9);
        assert_eq!(state.character.ability(Ability::Wis), 3);
        assert_eq!(state.character.ability(Ability::Cha), 7);
        assert_eq!(state.character.ability(Ability::Int), 4);
        // A successor starts fresh: level 1, no class, no xp.
        assert_eq!(state.character.level, 1);
        assert_eq!(state.character.xp, 0);
        assert!(state.character.class.is_none());
    }

    #[test]
    fn successor_does_not_inherit_class_or_level() {
        let mut state = GameState::new("Legend", "Human", 7);
        state.character.class = Some(Class::Fighter);
        state.character.level = 9;
        state.character.xp = 5000;
        crate::dynasty::add_heir(&mut state, "Heir", 30);

        crate::dynasty::succeed(&mut state);
        assert!(state.character.class.is_none());
        assert_eq!(state.character.level, 1);
        assert_eq!(state.character.xp, 0);
    }
}
