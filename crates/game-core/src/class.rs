//! Character class, experience and levels — D&D progression on top of the
//! life simulation. Class is chosen in play (see the `adventurers_calling`
//! event); levels grow from XP awarded by event outcomes.

use serde::{Deserialize, Serialize};

use crate::ability::Ability;

/// The twelve D&D 5e classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Class {
    Barbarian,
    Bard,
    Cleric,
    Druid,
    Fighter,
    Monk,
    Paladin,
    Ranger,
    Rogue,
    Sorcerer,
    Warlock,
    Wizard,
}

impl Class {
    pub const ALL: [Class; 12] = [
        Class::Barbarian,
        Class::Bard,
        Class::Cleric,
        Class::Druid,
        Class::Fighter,
        Class::Monk,
        Class::Paladin,
        Class::Ranger,
        Class::Rogue,
        Class::Sorcerer,
        Class::Warlock,
        Class::Wizard,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Class::Barbarian => "Barbarian",
            Class::Bard => "Bard",
            Class::Cleric => "Cleric",
            Class::Druid => "Druid",
            Class::Fighter => "Fighter",
            Class::Monk => "Monk",
            Class::Paladin => "Paladin",
            Class::Ranger => "Ranger",
            Class::Rogue => "Rogue",
            Class::Sorcerer => "Sorcerer",
            Class::Warlock => "Warlock",
            Class::Wizard => "Wizard",
        }
    }

    /// The class hit die: maximum HP gained per level at the table.
    pub const fn hit_die(self) -> i64 {
        match self {
            Class::Barbarian => 12,
            Class::Fighter | Class::Paladin | Class::Ranger => 10,
            Class::Bard
            | Class::Cleric
            | Class::Druid
            | Class::Monk
            | Class::Rogue
            | Class::Warlock => 8,
            Class::Sorcerer | Class::Wizard => 6,
        }
    }

    /// The ability the class leans on most, for future class-skill design.
    pub const fn primary_ability(self) -> Ability {
        match self {
            Class::Barbarian => Ability::Str,
            Class::Bard => Ability::Cha,
            Class::Cleric => Ability::Wis,
            Class::Druid => Ability::Wis,
            Class::Fighter => Ability::Str,
            Class::Monk => Ability::Dex,
            Class::Paladin => Ability::Str,
            Class::Ranger => Ability::Dex,
            Class::Rogue => Ability::Dex,
            Class::Sorcerer => Ability::Cha,
            Class::Warlock => Ability::Cha,
            Class::Wizard => Ability::Int,
        }
    }

    /// Case-insensitive lookup by display name (used when rehydrating from the
    /// save database, where the class is stored as text).
    pub fn from_name(name: &str) -> Option<Class> {
        let lowered = name.trim().to_ascii_lowercase();
        Class::ALL
            .iter()
            .copied()
            .find(|class| class.name().eq_ignore_ascii_case(&lowered))
    }
}

/// A fresh character starts at level 1 with no XP.
pub const STARTING_LEVEL: u32 = 1;

/// Total XP required to *be* at `level` (level >= 1). A D&D-flavoured
/// triangular curve: level 2 at 300, level 3 at 900, level 4 at 1800,
/// level 5 at 3000 — slow early growth, then steady legend.
pub fn xp_for_level(level: u32) -> i64 {
    if level <= 1 {
        return 0;
    }
    let l = level as i64;
    300 * (l - 1) * l / 2
}

/// Proficiency bonus by level: +2 at levels 1–4, +3 at 5–8, and so on.
pub fn proficiency_bonus(level: u32) -> i64 {
    2 + (level.saturating_sub(1) / 4) as i64
}

/// Fixed HP gained on level up: the hit die's average roll (die/2 + 1), the
/// same "average HP" rule many tables use to keep levelling deterministic.
pub fn level_up_hp_gain(class: Option<Class>) -> i64 {
    let die = class.map(Class::hit_die).unwrap_or(6);
    die / 2 + 1
}

/// The highest level a life can reach; immortality stays out of reach.
pub const MAX_LEVEL: u32 = 20;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_curve_is_monotonic_and_dnd_flavoured() {
        let mut prev = -1;
        for level in 1..=20u32 {
            let xp = xp_for_level(level);
            assert!(xp > prev, "curve must grow at level {level}");
            prev = xp;
        }
        assert_eq!(xp_for_level(2), 300);
        assert_eq!(xp_for_level(3), 900);
        assert_eq!(xp_for_level(4), 1800);
        assert_eq!(xp_for_level(5), 3000);
        assert_eq!(xp_for_level(1), 0);
    }

    #[test]
    fn proficiency_scales_every_four_levels() {
        assert_eq!(proficiency_bonus(1), 2);
        assert_eq!(proficiency_bonus(4), 2);
        assert_eq!(proficiency_bonus(5), 3);
        assert_eq!(proficiency_bonus(8), 3);
        assert_eq!(proficiency_bonus(9), 4);
        assert_eq!(proficiency_bonus(20), 6);
    }

    #[test]
    fn hit_dies_match_the_table() {
        assert_eq!(Class::Barbarian.hit_die(), 12);
        assert_eq!(Class::Fighter.hit_die(), 10);
        assert_eq!(Class::Wizard.hit_die(), 6);
        assert_eq!(Class::Rogue.hit_die(), 8);
        // Average-HP level gain: d12 -> 7, d10 -> 6, d8 -> 5, d6 -> 4.
        assert_eq!(level_up_hp_gain(Some(Class::Barbarian)), 7);
        assert_eq!(level_up_hp_gain(Some(Class::Fighter)), 6);
        assert_eq!(level_up_hp_gain(Some(Class::Rogue)), 5);
        assert_eq!(level_up_hp_gain(Some(Class::Wizard)), 4);
        // A classless life still grows on the commoner's d6.
        assert_eq!(level_up_hp_gain(None), 4);
    }

    #[test]
    fn from_name_round_trips_every_class() {
        for class in Class::ALL {
            assert_eq!(Class::from_name(class.name()), Some(class));
        }
        assert_eq!(Class::from_name("fighter"), Some(Class::Fighter));
        assert_eq!(Class::from_name("  Wizard "), Some(Class::Wizard));
        assert_eq!(Class::from_name("dragon"), None);
    }

    #[test]
    fn all_classes_have_distinct_names() {
        let mut names = std::collections::HashSet::new();
        for class in Class::ALL {
            assert!(names.insert(class.name()));
        }
        assert_eq!(Class::ALL.len(), 12);
    }
}
