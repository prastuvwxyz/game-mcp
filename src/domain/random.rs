//! Random numbers that are the same on every machine.

/// SplitMix64.
pub fn mix(n: u64) -> u64 {
    let n = n.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

/// The top bits as a number from 0 to 1.
pub fn share(n: u64) -> f32 {
    (n >> 40) as f32 / (1 << 24) as f32
}

pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64, part: u64) -> Self {
        Self(mix(seed ^ mix(part.wrapping_add(1))))
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        self.0 = mix(self.0);
        low + share(self.0) * (high - low)
    }

    pub fn below(&mut self, count: usize) -> usize {
        ((self.between(0.0, 1.0) * count as f32) as usize).min(count.saturating_sub(1))
    }
}
