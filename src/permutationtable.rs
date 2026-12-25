use core::fmt;
use rand::{
    distr::{Distribution, StandardUniform},
    seq::SliceRandom,
    Rng, SeedableRng,
};
use rand_xorshift::XorShiftRng;

const TABLE_SIZE: usize = 256;

pub trait NoiseHasher: Send + Sync {
    fn hash_u8(&self, to_hash: &[i64]) -> u8;
    fn hash_u16(&self, to_hash: &[i64]) -> u16;
    fn hash_u32(&self, to_hash: &[i64]) -> u32;
    fn hash_u64(&self, to_hash: &[i64]) -> u64;
}

/// A seed table, required by all noise functions.
///
/// Table creation is expensive, so in most circumstances you'll only want to
/// create one of these per generator.
#[derive(Copy, Clone)]
pub struct PermutationTable {
    values: [u8; TABLE_SIZE],
}

impl Distribution<PermutationTable> for StandardUniform {
    /// Generates a PermutationTable using a random seed.
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> PermutationTable {
        let mut perm_table = PermutationTable {
            values: core::array::from_fn(|x| x as u8),
        };
        perm_table.values.shuffle(rng);

        perm_table
    }
}

impl PermutationTable {
    /// Deterministically generates a new permutation table based on a `u32` seed value.
    ///
    /// Internally this uses a `XorShiftRng`, but we don't really need to worry
    /// about cryptographic security when working with procedural noise.
    pub fn new(seed: u32) -> Self {
        let mut real = [0; 16];
        real[0] = 1;
        for i in 1..4 {
            real[i * 4] = seed as u8;
            real[(i * 4) + 1] = (seed >> 8) as u8;
            real[(i * 4) + 2] = (seed >> 16) as u8;
            real[(i * 4) + 3] = (seed >> 24) as u8;
        }
        let mut rng: XorShiftRng = SeedableRng::from_seed(real);
        rng.random()
    }
}

impl NoiseHasher for PermutationTable {
    fn hash_u8(&self, to_hash: &[i64]) -> u8 {
        let index = to_hash
            .iter()
            .flat_map(|&a| a.to_be_bytes())
            .fold(0, |a, b| self.values[a as usize].wrapping_add(b));
        self.values[index as usize]
    }

    fn hash_u16(&self, to_hash: &[i64]) -> u16 {
        let [a, ..] = to_hash.first().unwrap_or(&0).to_be_bytes();
        let first = self.hash_u8(to_hash);
        let second = first.wrapping_add(a);
        u16::from_be_bytes([first, second])
    }

    fn hash_u32(&self, to_hash: &[i64]) -> u32 {
        let [a, b, c, ..] = to_hash.first().unwrap_or(&0).to_be_bytes();
        let first = self.hash_u8(to_hash);
        let second = first.wrapping_add(a);
        let third = self.values[first as usize].wrapping_add(b);
        let fourth = self.values[first as usize].wrapping_add(c);
        u32::from_be_bytes([first, second, third, fourth])
    }

    fn hash_u64(&self, to_hash: &[i64]) -> u64 {
        let [a, b, c, d, e, f, g, ..] = to_hash.first().unwrap_or(&0).to_be_bytes();
        let first = self.hash_u8(to_hash);
        let second = first.wrapping_add(a);
        let third = self.values[first as usize].wrapping_add(b);
        let fourth = self.values[first as usize].wrapping_add(c);
        let fifth = self.values[first as usize].wrapping_add(d);
        let sixth = self.values[first as usize].wrapping_add(e);
        let seventh = self.values[first as usize].wrapping_add(f);
        let eighth = self.values[first as usize].wrapping_add(g);
        u64::from_be_bytes([first, second, third, fourth, fifth, sixth, seventh, eighth])
    }
}

impl fmt::Debug for PermutationTable {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "PermutationTable {{ .. }}")
    }
}

#[cfg(test)]
mod tests {
    use crate::{NoiseFn, Perlin, Seedable};
    use rand::random;

    #[test]
    fn test_random_seed() {
        let perlin = Perlin::default().set_seed(random());
        let _ = perlin.get([1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_negative_params() {
        let perlin = Perlin::default();
        let _ = perlin.get([-1.0, 2.0, 3.0]);
    }
}
