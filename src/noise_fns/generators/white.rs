use crate::{
    core::white::{white_2d, white_3d, white_4d},
    noise_fns::{NoiseFn, Seedable},
    permutationtable::PermutationTable,
};

/// Noise function that outputs White noise.
#[derive(Clone, Copy, Debug)]
pub struct White {
    seed: u32,
    perm_table: PermutationTable,
}

impl White {
    pub const DEFAULT_SEED: u32 = 0;

    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            perm_table: PermutationTable::new(seed),
        }
    }
}

impl Default for White {
    fn default() -> Self {
        Self::new(Self::DEFAULT_SEED)
    }
}

impl Seedable for White {
    /// Sets the seed value for White noise
    fn set_seed(self, seed: u32) -> Self {
        // If the new seed is the same as the current seed, just return self.
        if self.seed == seed {
            return self;
        }

        // Otherwise, regenerate the permutation table based on the new seed.
        Self {
            seed,
            perm_table: PermutationTable::new(seed),
        }
    }

    fn seed(&self) -> u32 {
        self.seed
    }
}

/// 2-dimensional white noise
impl NoiseFn<f64, 2> for White {
    fn get(&self, point: [f64; 2]) -> f64 {
        white_2d(point.into(), &self.perm_table)
    }
}

/// 3-dimensional white noise
impl NoiseFn<f64, 3> for White {
    fn get(&self, point: [f64; 3]) -> f64 {
        white_3d(point.into(), &self.perm_table)
    }
}

/// 4-dimensional white noise
impl NoiseFn<f64, 4> for White {
    fn get(&self, point: [f64; 4]) -> f64 {
        white_4d(point.into(), &self.perm_table)
    }
}
