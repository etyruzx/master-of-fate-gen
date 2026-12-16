//! Deterministic, seedable randomness for the generation engine.
//!
//! A dedicated wrapper keeps `rand` behind one small surface so the
//! engine stays reproducible under a fixed seed (used by tests and by
//! the "semantic variations" feature).

use rand::{Rng, SeedableRng, rngs::StdRng};

/// The engine's random source. Seedable, cheap to clone, and UI-free.
#[derive(Debug, Clone)]
pub struct FateRng {
    rng: StdRng,
}

impl FateRng {
    /// Creates a source seeded from the system entropy pool.
    pub fn new() -> Self {
        Self {
            rng: StdRng::from_entropy(),
        }
    }

    /// Creates a source with a fixed seed: identical seeds produce
    /// identical sequences of choices.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
        }
    }

    /// A uniform `f32` in `0.0..1.0`. (`Rng::gen` is spelled through its
    /// path because `gen` is a reserved keyword in edition 2024.)
    pub fn next_f32(&mut self) -> f32 {
        rand::Rng::r#gen(&mut self.rng)
    }

    /// Returns `true` with probability `p` (clamped to `0.0..=1.0`).
    pub fn chance(&mut self, p: f32) -> bool {
        self.next_f32() < p.clamp(0.0, 1.0)
    }

    /// A uniform integer in `0..upper` (returns 0 when `upper == 0`).
    pub fn below(&mut self, upper: usize) -> usize {
        if upper == 0 {
            0
        } else {
            self.rng.gen_range(0..upper)
        }
    }

    /// Uniform choice from a slice.
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            Some(&items[self.below(items.len())])
        }
    }

    /// Weighted choice from `(item, weight)` pairs. Weights of zero or
    /// less are ignored; `None` only when every weight is non-positive
    /// or the slice is empty.
    pub fn weighted<'a, T>(&mut self, items: &'a [(T, f32)]) -> Option<&'a T> {
        let total: f32 = items.iter().map(|(_, w)| w.max(0.0)).sum();
        if total <= 0.0 {
            return None;
        }

        let mut threshold = self.next_f32() * total;
        for (item, weight) in items {
            threshold -= weight.max(0.0);
            if threshold <= 0.0 {
                return Some(item);
            }
        }
        items.last().map(|(item, _)| item)
    }

    /// Uniform choice among string literals.
    pub fn choose_str<'a>(&mut self, items: &[&'a str]) -> &'a str {
        self.choose(items).copied().unwrap_or("")
    }
}

impl Default for FateRng {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_seeds_produce_identical_sequences() {
        let mut a = FateRng::with_seed(42);
        let mut b = FateRng::with_seed(42);
        for _ in 0..32 {
            assert_eq!(a.next_f32(), b.next_f32());
        }
    }

    #[test]
    fn weighted_choice_respects_dominant_weights() {
        let mut rng = FateRng::with_seed(7);
        let items = [("common", 100.0), ("rare", 1.0)];
        let mut common = 0;
        for _ in 0..1000 {
            if *rng.weighted(&items).unwrap() == "common" {
                common += 1;
            }
        }
        assert!(common > 900, "dominant weight won only {common}/1000");
    }

    #[test]
    fn all_zero_weights_yield_none() {
        let mut rng = FateRng::with_seed(1);
        assert!(rng.weighted(&[("x", 0.0), ("y", -1.0)]).is_none());
        assert!(rng.weighted::<&str>(&[]).is_none());
    }

    #[test]
    fn chance_is_clamped() {
        let mut rng = FateRng::with_seed(3);
        assert!(rng.chance(2.0));
        assert!(!rng.chance(-1.0));
    }

    #[test]
    fn below_handles_zero() {
        let mut rng = FateRng::with_seed(5);
        assert_eq!(rng.below(0), 0);
        assert!(rng.below(1) == 0);
    }
}
