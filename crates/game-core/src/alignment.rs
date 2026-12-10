//! Alignment, derived from the traits a life accumulates.
//!
//! Deliberately not stored: alignment is a *reading* of how a life has been
//! lived, recomputed from the trait set whenever it is needed. Old saves
//! therefore gain alignment for free, and a redemption arc changes the
//! alignment the moment the traits do.

use std::fmt;

use serde::{Deserialize, Serialize};

/// The moral axis: Good, Neutral, or Evil.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Morality {
    Good,
    Neutral,
    Evil,
}

/// The ethical axis: Lawful, Neutral, or Chaotic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Attitude {
    Lawful,
    Neutral,
    Chaotic,
}

/// A full D&D alignment, e.g. `Lawful Good`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Alignment {
    pub attitude: Attitude,
    pub morality: Morality,
}

impl fmt::Display for Alignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let attitude = match self.attitude {
            Attitude::Lawful => "Lawful",
            Attitude::Neutral => "Neutral",
            Attitude::Chaotic => "Chaotic",
        };
        let morality = match self.morality {
            Morality::Good => "Good",
            Morality::Neutral => "Neutral",
            Morality::Evil => "Evil",
        };
        // D&D convention: True Neutral is written once.
        if self.attitude == Attitude::Neutral && self.morality == Morality::Neutral {
            write!(f, "True Neutral")
        } else {
            write!(f, "{attitude} {morality}")
        }
    }
}

/// Traits that pull a life toward law and chaos.
const LAWFUL_TRAITS: &[&str] = &["Disciplined", "Prudent", "Diligent"];
const CHAOTIC_TRAITS: &[&str] = &["Carefree", "Independent", "Bold"];

/// Traits that pull a life toward good and evil.
const GOOD_TRAITS: &[&str] = &["Kind", "Generous", "Nurturing", "Brave", "At Peace"];
const EVIL_TRAITS: &[&str] = &["Sneaky", "Greedy", "Jealous", "Miser", "Coward"];

fn count_matches<'a, I>(traits: I, table: &[&str]) -> usize
where
    I: Iterator<Item = &'a str>,
{
    let set: std::collections::HashSet<&str> = table.iter().copied().collect();
    traits.filter(|t| set.contains(t)).count()
}

/// Read a life's alignment from its trait set. The louder side of each axis
/// wins; a tie (or an empty record) reads as Neutral on that axis.
pub fn derive_alignment<'a, I>(traits: I) -> Alignment
where
    I: Iterator<Item = &'a str>,
    I: Clone,
{
    let lawful = count_matches(traits.clone(), LAWFUL_TRAITS);
    let chaotic = count_matches(traits.clone(), CHAOTIC_TRAITS);
    let good = count_matches(traits.clone(), GOOD_TRAITS);
    let evil = count_matches(traits, EVIL_TRAITS);

    let attitude = match lawful.cmp(&chaotic) {
        std::cmp::Ordering::Greater => Attitude::Lawful,
        std::cmp::Ordering::Less => Attitude::Chaotic,
        std::cmp::Ordering::Equal => Attitude::Neutral,
    };
    let morality = match good.cmp(&evil) {
        std::cmp::Ordering::Greater => Morality::Good,
        std::cmp::Ordering::Less => Morality::Evil,
        std::cmp::Ordering::Equal => Morality::Neutral,
    };
    Alignment { attitude, morality }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_life_reads_true_neutral() {
        let alignment = derive_alignment(std::iter::empty::<&str>());
        assert_eq!(alignment.attitude, Attitude::Neutral);
        assert_eq!(alignment.morality, Morality::Neutral);
        assert_eq!(alignment.to_string(), "True Neutral");
    }

    #[test]
    fn kind_disciplined_life_is_lawful_good() {
        let traits = ["Kind", "Disciplined"];
        let alignment = derive_alignment(traits.into_iter());
        assert_eq!(alignment.to_string(), "Lawful Good");
    }

    #[test]
    fn sneaky_carefree_life_is_chaotic_evil() {
        let traits = ["Sneaky", "Carefree", "Greedy"];
        let alignment = derive_alignment(traits.into_iter());
        assert_eq!(alignment.to_string(), "Chaotic Evil");
    }

    #[test]
    fn ties_read_neutral_on_that_axis() {
        // One lawful, one chaotic trait -> Neutral attitude; no moral pulls.
        let traits = ["Prudent", "Bold"];
        let alignment = derive_alignment(traits.into_iter());
        assert_eq!(alignment.attitude, Attitude::Neutral);
        assert_eq!(alignment.morality, Morality::Neutral);
        assert_eq!(alignment.to_string(), "True Neutral");
    }

    #[test]
    fn brave_outweighs_coward() {
        let traits = ["Brave", "Coward"];
        let alignment = derive_alignment(traits.into_iter());
        assert_eq!(alignment.morality, Morality::Good);
    }

    #[test]
    fn redemption_moves_the_reading() {
        let old_traits = ["Sneaky", "Greedy", "Miser"];
        assert_eq!(
            derive_alignment(old_traits.into_iter()).to_string(),
            "Neutral Evil"
        );
        let redeemed = ["Sneaky", "Generous", "Kind", "At Peace"];
        assert_eq!(
            derive_alignment(redeemed.into_iter()).to_string(),
            "Neutral Good"
        );
    }
}
