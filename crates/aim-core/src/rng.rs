//! A small, dependency-free random number generator (splitmix64).
//! Seedable, so tests are repeatable. `below` is free of modulo bias: every option is equally likely.

pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    /// Seed from the clock and process id. Good enough for choosing targets.
    pub fn from_entropy() -> Rng {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678_9abc_def0);
        let pid = std::process::id() as u64;
        let mut rng = Rng::new(nanos ^ (pid << 32));
        rng.next_u64(); // mix once
        rng
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform number in `0..n` (n must be > 0).
    pub fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "below(0) is not possible");
        let n = n as u64;
        let zone = u64::MAX - (u64::MAX % n);
        loop {
            let x = self.next_u64();
            if x < zone {
                return (x % n) as u32;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn below_stays_in_range() {
        let mut r = Rng::new(7);
        for n in 1..50u32 {
            for _ in 0..200 {
                assert!(r.below(n) < n);
            }
        }
    }

    #[test]
    fn below_is_uniform() {
        let mut r = Rng::new(2024);
        let mut counts = [0u32; 24];
        for _ in 0..240_000 {
            counts[r.below(24) as usize] += 1;
        }
        for c in counts {
            // expected 10_000 per bucket, standard deviation about 98
            assert!((c as i64 - 10_000).abs() < 500, "bucket count {c} is too far from 10000");
        }
    }
}
