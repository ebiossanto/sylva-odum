//! Sylva P0 — Deterministic Pseudo-Random Number Generator
//!
//! Seeded PRNG for reproducible simulation. Uses a simple LCG for determinism.

/// A deterministic pseudo-random number generator.
#[derive(Debug, Clone)]
pub struct SylvaRng {
    state: u64,
}

impl SylvaRng {
    /// Create a new RNG from a seed.
    pub fn new(seed: u64) -> Self {
        // Avoid zero state
        Self { state: seed.wrapping_add(0x9E3779B97F4A7C15) }
    }

    /// Generate next u64 using LCG.
    pub fn next_u64(&mut self) -> u64 {
        // LCG parameters (Numerical Recipes)
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state
    }

    /// Generate a random u32 in range [0, max).
    pub fn next_u32_below(&mut self, max: u32) -> u32 {
        if max == 0 { return 0; }
        (self.next_u64() % max as u64) as u32
    }

    /// Generate a random u64 in range [0, max).
    pub fn next_u64_below(&mut self, max: u64) -> u64 {
        if max == 0 { return 0; }
        self.next_u64() % max
    }

    /// Generate a random f64 in range [0.0, 1.0).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Generate a random f64 in range [min, max).
    pub fn next_f64_range(&mut self, min: f64, max: f64) -> f64 {
        min + self.next_f64() * (max - min)
    }

    /// Generate a random bool with given probability.
    pub fn next_bool(&mut self, probability: f64) -> bool {
        self.next_f64() < probability
    }

    /// Pick a random element from a slice.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() { return None; }
        let idx = self.next_u64_below(items.len() as u64) as usize;
        Some(&items[idx])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut r1 = SylvaRng::new(42);
        let mut r2 = SylvaRng::new(42);
        for _ in 0..100 {
            assert_eq!(r1.next_u64(), r2.next_u64());
        }
    }

    #[test]
    fn different_seeds_different_sequences() {
        let mut r1 = SylvaRng::new(1);
        let mut r2 = SylvaRng::new(2);
        let v1: Vec<u64> = (0..10).map(|_| r1.next_u64()).collect();
        let v2: Vec<u64> = (0..10).map(|_| r2.next_u64()).collect();
        assert_ne!(v1, v2);
    }

    #[test]
    fn f64_in_range() {
        let mut r = SylvaRng::new(100);
        for _ in 0..1000 {
            let v = r.next_f64();
            assert!(v >= 0.0 && v < 1.0);
        }
    }

    #[test]
    fn pick_from_slice() {
        let mut r = SylvaRng::new(7);
        let items = vec![1, 2, 3, 4, 5];
        for _ in 0..100 {
            let picked = r.pick(&items).unwrap();
            assert!(items.contains(picked));
        }
    }

    #[test]
    fn bool_respects_probability() {
        let mut r = SylvaRng::new(99);
        let mut true_count = 0;
        let trials = 10_000;
        for _ in 0..trials {
            if r.next_bool(0.5) { true_count += 1; }
        }
        // Should be roughly 50%
        let ratio = true_count as f64 / trials as f64;
        assert!(ratio > 0.45 && ratio < 0.55);
    }
}
