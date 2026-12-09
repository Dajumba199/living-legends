//! Deterministic simulation RNG.
//!
//! SplitMix64 is the reference seeding algorithm for the xoshiro family and is
//! a solid, fast generator for game simulation. The full generator state is the
//! single `state` word, so persisting `state` (plus `steps` for diagnostics) is
//! sufficient to resume the exact random sequence. This is a simulation RNG,
//! not a cryptographic RNG — never use it for secrets.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RngState {
    state: u64,
    /// Number of words drawn so far. Tracked for diagnostics and determinism
    /// tests; not required to resume the sequence.
    steps: u64,
}

impl RngState {
    pub const fn seed(seed: u64) -> Self {
        Self {
            state: seed,
            steps: 0,
        }
    }

    /// Rebuild an RNG from its full persisted state.
    pub const fn from_parts(state: u64, steps: u64) -> Self {
        Self { state, steps }
    }

    pub const fn state(&self) -> u64 {
        self.state
    }

    pub const fn steps(&self) -> u64 {
        self.steps
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        self.steps = self.steps.wrapping_add(1);
        z ^ (z >> 31)
    }

    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Uniform integer in `[lo, hi]` inclusive. Uses modulo; the bias is
    /// negligible for simulation use.
    pub fn range_i64(&mut self, lo: i64, hi: i64) -> i64 {
        assert!(lo <= hi, "range_i64: lo > hi");
        // Wrapping math: the span of e.g. [i64::MIN, i64::MAX] overflows i64.
        let span = hi.wrapping_sub(lo) as u64;
        let draw = self.next_u64();
        if span == u64::MAX {
            return draw as i64;
        }
        lo.wrapping_add((draw % (span + 1)) as i64)
    }

    pub fn range_i32(&mut self, lo: i32, hi: i32) -> i32 {
        assert!(lo <= hi, "range_i32: lo > hi");
        let span = hi.wrapping_sub(lo) as u32;
        let draw = self.next_u64() as u32;
        if span == u32::MAX {
            return draw as i32;
        }
        lo.wrapping_add((draw % (span + 1)) as i32)
    }

    /// Returns `true` with probability `p` in `[0.0, 1.0]`.
    pub fn chance(&mut self, p: f64) -> bool {
        debug_assert!((0.0..=1.0).contains(&p));
        let frac = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        frac < p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_handle_extreme_bounds() {
        let mut r = RngState::seed(5);
        for _ in 0..1000 {
            r.range_i64(i64::MIN, i64::MAX);
            r.range_i32(i32::MIN, i32::MAX);
            let v = r.range_i64(-10, i64::MAX);
            assert!(v >= -10);
            let w = r.range_i32(i32::MIN, 3);
            assert!(w <= 3);
        }
        assert_eq!(r.range_i64(7, 7), 7);
        assert_eq!(r.range_i32(-4, -4), -4);
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut a = RngState::seed(1234);
        let mut b = RngState::seed(1234);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seed_differs() {
        let mut a = RngState::seed(1);
        let mut b = RngState::seed(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn resume_from_persisted_state() {
        let mut a = RngState::seed(42);
        for _ in 0..50 {
            a.next_u64();
        }
        let snapshot = a; // persisted state
        let mut expected = Vec::with_capacity(500);
        for _ in 0..500 {
            expected.push(a.next_u64());
        }
        let mut resumed = snapshot;
        for e in expected {
            assert_eq!(resumed.next_u64(), e);
        }
    }

    #[test]
    fn state_survives_serialization() {
        let mut a = RngState::seed(99);
        for _ in 0..10 {
            a.next_u64();
        }
        let json = serde_json::to_string(&a).unwrap();
        let b: RngState = serde_json::from_str(&json).unwrap();
        assert_eq!(a, b);
    }
}
