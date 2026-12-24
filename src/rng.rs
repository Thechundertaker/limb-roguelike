//! A tiny seeded random number generator (xorshift64*).
//!
//! The design doc asks for seeded randomness from day one so any run can be
//! replayed for debugging, and keeping it in-house means game logic does not
//! depend on the window library.

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        // Zero would get stuck, so mix the seed first.
        let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
        if state == 0 {
            state = 0x2545_F491_4F6C_DD1D;
        }
        Rng { state }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform integer in `lo..=hi`.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as i32
    }

    /// A random index below `n`: where to look in a list of `n` things
    /// (0 without rolling if `n` is 0 or 1).
    pub fn index(&mut self, n: usize) -> usize {
        self.range(0, n as i32 - 1) as usize
    }

    /// Roll a percentage: true with `chance` percent probability.
    pub fn percent(&mut self, chance: i32) -> bool {
        self.range(1, 100) <= chance
    }
}
