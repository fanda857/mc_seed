use crate::utils::bitmask;

use super::PillarSeed;
use java_random::Random;
use next_long_reverser::get_next_long;

pub struct StructureSeed {}

impl StructureSeed {
    pub const fn to_pillar_seed(structure_seed: i64) -> i32 {
        PillarSeed::from_structure_seed(structure_seed)
    }

    pub fn to_random_worldseeds(structure_seed: i64) -> impl Iterator<Item = i64> {
        get_next_long(structure_seed as u64)
            .into_iter()
            .map(|s| Random::with_raw_seed(s).next_long())
    }

    pub fn to_worldseeds(structure_seed: i64) -> impl Iterator<Item = i64> {
        (0..65536i64).map(move |i| (i << 48) | structure_seed)
    }

    pub const fn to_text_seed(structure_seed: i64) -> Option<i32> {
        let text_seed = structure_seed as i32;
        if (text_seed as i64) & (bitmask(48) as i64) == structure_seed {
            Some(text_seed)
        } else {
            None
        }
    }
}
