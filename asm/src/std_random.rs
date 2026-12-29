use rand::{RngExt, SeedableRng, rngs::StdRng};

pub trait RandomGenerator {
    fn next(&mut self, mask: u8) -> u8;
}

#[derive(Debug)]
pub struct StdRandom {
    engine: StdRng,
}

impl StdRandom {
    pub fn new(seed: u64) -> Self {
        Self {
            engine: StdRng::seed_from_u64(seed),
        }
    }

    pub fn from_random_seed() -> Self {
        Self::new(rand::random())
    }

    pub fn reseed(&mut self, seed: u64) {
        // Replaces the whole struct
        *self = Self::new(seed);
    }
}

impl RandomGenerator for StdRandom {
    fn next(&mut self, mask: u8) -> u8 {
        self.engine.random::<u8>() & mask
    }
}
