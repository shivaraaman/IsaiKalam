//! Seeded shuffling that gives the same order on every platform.
//!
//! [`SplitMix64`] is a tiny, well-known 64-bit generator. All arithmetic is
//! wrapping `u64`, so one seed yields the same numbers on Android, Windows and
//! Linux, in debug and release builds, on 32- and 64-bit targets.

/// SplitMix64 pseudo-random generator (the reference `splitmix64.c` algorithm).
///
/// Not cryptographic: it only makes shuffles reproducible from a seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// A generator whose whole sequence is determined by `seed`.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next 64 pseudo-random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A uniform value in `0..n` without modulo bias; returns 0 when `n` is 0.
    ///
    /// Rejection sampling: draws until the value is at least `2^64 mod n`,
    /// then returns it modulo `n`.
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        // (2^64 - n) mod n == 2^64 mod n: the size of the biased low zone.
        let threshold = n.wrapping_neg() % n;
        loop {
            let x = self.next_u64();
            if x >= threshold {
                return x % n;
            }
        }
    }
}

/// A seeded permutation of `0..len`; the same `len` and `seed` give the same
/// order on every platform.
///
/// Fisher–Yates (Durstenfeld) on `[0, 1, .., len - 1]` with
/// `SplitMix64::new(seed)`: for `i` from `len - 1` down to 1, swap positions
/// `i` and `below(i + 1)`. To shuffle a list, take `list[indices[k]]` for each
/// `k` in order.
pub fn shuffled_indices(len: usize, seed: u64) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..len).collect();
    shuffle_slice(&mut indices, &mut SplitMix64::new(seed));
    indices
}

/// Shuffles `items` in place with Fisher–Yates (Durstenfeld) driven by `rng`.
pub(crate) fn shuffle_slice<T>(items: &mut [T], rng: &mut SplitMix64) {
    for i in (1..items.len()).rev() {
        // `below(i + 1)` is at most `i`, so the cast back to usize is lossless.
        let j = rng.below(i as u64 + 1) as usize;
        items.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_matches_the_reference_sequence() {
        // Published outputs of the reference C implementation.
        let mut rng = SplitMix64::new(0);
        for expected in [
            0xE220_A839_7B1D_CDAF,
            0x6E78_9E6A_A1B9_65F4,
            0x06C4_5D18_8009_454F,
            0xF88B_B8A8_724C_81EC,
            0x1B39_896A_51A8_749B,
        ] {
            assert_eq!(rng.next_u64(), expected);
        }
        let mut rng = SplitMix64::new(1_234_567);
        for expected in [
            6_457_827_717_110_365_317,
            3_203_168_211_198_807_973,
            9_817_491_932_198_370_423,
            4_593_380_528_125_082_431,
            16_408_922_859_458_223_821,
        ] {
            assert_eq!(rng.next_u64(), expected);
        }
    }

    #[test]
    fn below_stays_in_range_and_handles_edge_bounds() {
        let mut rng = SplitMix64::new(7);
        assert_eq!(rng.below(0), 0);
        assert_eq!(rng.below(1), 0);
        let mut seen = [false; 6];
        for _ in 0..600 {
            let value = rng.below(6);
            assert!(value < 6);
            seen[value as usize] = true;
        }
        assert!(seen.iter().all(|&hit| hit), "every value in 0..6 appears");
        // A bound just above 2^63 rejects about half the draws; it must still finish.
        let big = (1u64 << 63) + 1;
        for _ in 0..100 {
            assert!(rng.below(big) < big);
            assert!(rng.below(u64::MAX) < u64::MAX);
        }
    }

    #[test]
    fn below_is_deterministic_for_a_seed() {
        let draws = |seed: u64| {
            let mut rng = SplitMix64::new(seed);
            (0..32).map(|_| rng.below(10)).collect::<Vec<_>>()
        };
        assert_eq!(draws(5), draws(5));
        assert_ne!(draws(5), draws(6));
    }

    #[test]
    fn shuffled_indices_is_a_deterministic_permutation() {
        for len in [0, 1, 2, 3, 10, 100] {
            for seed in [0, 1, 42, u64::MAX] {
                let indices = shuffled_indices(len, seed);
                let mut sorted = indices.clone();
                sorted.sort_unstable();
                assert_eq!(sorted, (0..len).collect::<Vec<_>>());
                assert_eq!(indices, shuffled_indices(len, seed));
            }
        }
        assert!(shuffled_indices(0, 9).is_empty());
        assert_eq!(shuffled_indices(1, 9), [0]);
    }

    #[test]
    fn shuffled_indices_differ_between_seeds() {
        assert_ne!(shuffled_indices(20, 1), shuffled_indices(20, 2));
    }

    #[test]
    fn shuffled_indices_match_golden_values() {
        // Computed with an independent big-integer reference implementation;
        // a change here breaks saved shuffle orders on every platform.
        assert_eq!(shuffled_indices(10, 42), [0, 9, 5, 8, 6, 4, 7, 2, 1, 3]);
        assert_eq!(shuffled_indices(5, 0), [2, 3, 1, 4, 0]);
        assert_eq!(
            shuffled_indices(20, 2024),
            [2, 18, 0, 13, 19, 6, 7, 3, 17, 5, 12, 14, 15, 16, 4, 10, 11, 9, 8, 1]
        );
    }
}
