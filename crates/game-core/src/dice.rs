//! Dice and ability checks — the D&D heart of the simulation.
//!
//! Every roll goes through [`RngState`], the same deterministic stream the
//! rest of the simulation draws from. Same seed + same choices = same dice,
//! byte for byte, so saves and replays stay reproducible.

use serde::{Deserialize, Serialize};

use crate::ability::{ability_modifier, Ability};
use crate::rng::RngState;

/// One d20 ability check, D&D 5e style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub ability: Ability,
    /// Difficulty Class: the total that must be met or beaten.
    pub dc: i64,
    /// Roll twice, keep the higher die (advantage).
    pub advantage: bool,
}

impl Check {
    pub const fn new(ability: Ability, dc: i64) -> Self {
        Self {
            ability,
            dc,
            advantage: false,
        }
    }

    pub const fn with_advantage(mut self) -> Self {
        self.advantage = true;
        self
    }
}

/// The result of a single check. `critical` marks a natural 20 or 1, which
/// always succeed or fail respectively, whatever the modifier says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckResult {
    /// The (possibly advantaged) d20 die, before modifiers.
    pub die: i64,
    pub modifier: i64,
    pub total: i64,
    pub success: bool,
    pub critical: bool,
}

/// One d20.
pub fn roll_d20(rng: &mut RngState) -> i64 {
    rng.range_i64(1, 20)
}

/// Classic 3d6, used to roll a newborn's ability scores in place.
pub fn roll_3d6(rng: &mut RngState) -> i64 {
    rng.range_i64(1, 6) + rng.range_i64(1, 6) + rng.range_i64(1, 6)
}

/// Roll `check` for a character with `ability_score`. Natural 20 always
/// succeeds, natural 1 always fails — house rules of every table.
pub fn roll_check(rng: &mut RngState, ability_score: i64, check: &Check) -> CheckResult {
    let mut die = roll_d20(rng);
    if check.advantage {
        die = die.max(roll_d20(rng));
    }
    let modifier = ability_modifier(ability_score);
    let total = die + modifier;
    let critical = die == 20 || die == 1;
    let success = if die == 20 {
        true
    } else if die == 1 {
        false
    } else {
        total >= check.dc
    };
    CheckResult {
        die,
        modifier,
        total,
        success,
        critical,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d20_stays_on_the_die() {
        let mut rng = RngState::seed(7);
        for _ in 0..2000 {
            let roll = roll_d20(&mut rng);
            assert!((1..=20).contains(&roll));
        }
    }

    #[test]
    fn three_d_six_stays_in_place() {
        let mut rng = RngState::seed(11);
        let mut sum = 0i64;
        let mut n = 0;
        for _ in 0..2000 {
            let roll = roll_3d6(&mut rng);
            assert!((3..=18).contains(&roll));
            sum += roll;
            n += 1;
        }
        let mean = sum as f64 / n as f64;
        assert!(
            (9.0..=12.0).contains(&mean),
            "3d6 mean should hover near 10.5, got {mean}"
        );
    }

    #[test]
    fn natural_20_always_succeeds_and_natural_1_always_fails() {
        // Scan seeds to hit the die extremes with modifiers that would
        // otherwise decide the check: score 20 (+5) still fails on a nat 1,
        // score 3 (-4) still succeeds on a nat 20.
        let mut saw_crit_success = false;
        let mut saw_crit_failure = false;
        for seed in 0..500u64 {
            let mut rng = RngState::seed(seed);
            let r = roll_check(&mut rng, 3, &Check::new(Ability::Str, 20));
            if r.die == 20 {
                assert!(r.success && r.critical);
                saw_crit_success = true;
            }
            let mut rng = RngState::seed(seed);
            let r = roll_check(&mut rng, 20, &Check::new(Ability::Str, 20));
            if r.die == 1 {
                assert!(!r.success && r.critical);
                saw_crit_failure = true;
            }
            if saw_crit_success && saw_crit_failure {
                break;
            }
        }
        assert!(saw_crit_success, "never observed a natural 20");
        assert!(saw_crit_failure, "never observed a natural 1");
    }

    #[test]
    fn same_seed_same_check() {
        let check = Check::new(Ability::Dex, 13);
        let mut a = RngState::seed(99);
        let mut b = RngState::seed(99);
        assert_eq!(
            roll_check(&mut a, 14, &check),
            roll_check(&mut b, 14, &check)
        );
    }

    #[test]
    fn advantage_draws_two_dice_and_keeps_the_higher() {
        let check = Check::new(Ability::Wis, 15).with_advantage();
        for seed in 0..200u64 {
            let mut rng = RngState::seed(seed);
            let first = roll_d20(&mut rng);
            let mut plain = RngState::seed(seed);
            let result = roll_check(&mut plain, 10, &check);
            let second = first.max(roll_d20(&mut rng));
            assert_eq!(result.die, second, "advantage must keep the higher die");
        }
    }
}
