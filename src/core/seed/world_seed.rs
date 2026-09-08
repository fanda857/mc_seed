use super::StructureSeed;
use crate::{rand::JavaRandom, utils::bitmask};
use rayon::prelude::*;
use sha2::{Digest, Sha256};

pub struct WorldSeed {}

impl WorldSeed {
    pub const fn to_structure_seed(world_seed: i64) -> i64 {
        world_seed & bitmask(48) as i64
    }

    pub const fn to_pillar_seed(world_seed: i64) -> i32 {
        StructureSeed::to_pillar_seed(world_seed)
    }

    pub fn get_sister_seeds(world_seed: i64) -> impl Iterator<Item = i64> {
        StructureSeed::to_worldseeds(world_seed & bitmask(48) as i64)
    }

    pub const fn is_random(world_seed: i64) -> bool {
        let upper = ((world_seed as u64) >> 32) as i64;
        let lower = ((world_seed as u64) & bitmask(32)) as i64;
        let a = (24667315i64.wrapping_mul(upper))
            .wrapping_add(18218081i64.wrapping_mul(lower))
            .wrapping_add(67552711i64)
            >> 32;

        let b = (-4824621i64.wrapping_mul(upper))
            .wrapping_add(7847617i64.wrapping_mul(lower))
            .wrapping_add(7847617i64)
            >> 32;

        let seed = 7847617i64
            .wrapping_mul(a)
            .wrapping_sub(18218081i64.wrapping_mul(b));

        let mut rand = JavaRandom::with_raw_seed(seed as u64);
        rand.previous();
        rand.next_long() == world_seed
    }

    pub const fn is_text(world_seed: i64) -> bool {
        (world_seed as i32 as i64) == world_seed
    }

    pub fn hash_seed(world_seed: i64) -> i64 {
        let bytes = world_seed.to_le_bytes();

        let mut hasher = Sha256::new();
        hasher.update(bytes);
        let result = hasher.finalize();

        let mut hash_bytes = [0u8; 8];
        hash_bytes.copy_from_slice(&result[..8]);

        i64::from_le_bytes(hash_bytes)
    }

    pub fn from_hashed(structure_seed: i64, hashed_seed: i64) -> Option<i64> {
        StructureSeed::to_worldseeds(structure_seed)
            .find(|&world_seed| Self::hash_seed(world_seed) == hashed_seed)
    }

    pub fn from_text(text: &str) -> i32 {
        let mut out = 0i32;
        for c in text.chars() {
            let c_val = c as i32;
            out = out.wrapping_mul(31).wrapping_add(c_val);
        }
        out
    }

    pub fn from_hashes_text(hashed_seed: i64) -> Option<i32> {
        (i32::MIN..=i32::MAX).find(|&candidate| Self::hash_seed(candidate as i64) == hashed_seed)
    }

    pub fn from_hashes_text_par(hashed_seed: i64) -> Option<i32> {
        (i32::MIN..=i32::MAX)
            .into_par_iter()
            .find_any(|&candidate| Self::hash_seed(candidate as i64) == hashed_seed)
    }
}
