//! The six D&D ability scores.
//!
//! Scores live in `Character::attributes` under the short keys returned by
//! [`Ability::key`] ("str", "dex", ...), so they persist through the existing
//! key-value storage without any schema change. A score of 10 is perfectly
//! average; player characters roll 3d6 in place (3..18) at birth.

use serde::{Deserialize, Serialize};

/// The six classic D&D abilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Ability {
    Str,
    Dex,
    Con,
    Int,
    Wis,
    Cha,
}

impl Ability {
    /// Iteration order used when rolling a newborn's scores.
    pub const ALL: [Ability; 6] = [
        Ability::Str,
        Ability::Dex,
        Ability::Con,
        Ability::Int,
        Ability::Wis,
        Ability::Cha,
    ];

    /// The canonical lowercase key stored in `Character::attributes`.
    pub const fn key(self) -> &'static str {
        match self {
            Ability::Str => "str",
            Ability::Dex => "dex",
            Ability::Con => "con",
            Ability::Int => "int",
            Ability::Wis => "wis",
            Ability::Cha => "cha",
        }
    }

    /// Full display name.
    pub const fn name(self) -> &'static str {
        match self {
            Ability::Str => "Strength",
            Ability::Dex => "Dexterity",
            Ability::Con => "Constitution",
            Ability::Int => "Intelligence",
            Ability::Wis => "Wisdom",
            Ability::Cha => "Charisma",
        }
    }
}

/// The D&D ability modifier: `(score - 10) / 2`, rounded toward negative
/// infinity so a 9 is a `-1`, exactly as at the table.
pub fn ability_modifier(score: i64) -> i64 {
    (score - 10).div_euclid(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_follow_the_dnd_table() {
        let cases = [
            (3, -4),
            (8, -1),
            (9, -1),
            (10, 0),
            (11, 0),
            (12, 1),
            (15, 2),
            (16, 3),
            (18, 4),
            (20, 5),
        ];
        for (score, expected) in cases {
            assert_eq!(
                ability_modifier(score),
                expected,
                "modifier for score {score}"
            );
        }
    }

    #[test]
    fn keys_are_short_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for ability in Ability::ALL {
            let key = ability.key();
            assert!(key.chars().all(|c| c.is_ascii_lowercase()));
            assert!(seen.insert(key), "duplicate key {key}");
        }
        assert_eq!(Ability::ALL.len(), 6);
    }
}
