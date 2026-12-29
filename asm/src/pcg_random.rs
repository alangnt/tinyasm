pub trait RandomGenerator {
    fn next(&self, mask: u8) -> u8;
}

#[derive(Debug)]
pub struct PcgRandom {
    seed: usize,
}

impl PcgRandom {
    pub fn new(seed: usize) -> Self {
        Self { seed }
    }

    pub fn reseed(&mut self, seed: usize) {
        self.seed = seed;
    }
}

impl RandomGenerator for PcgRandom {
    fn next(&self, mask: u8) -> u8 {
        let random_byte: u8 = rand::random();
        random_byte & mask
    }
}
