use crate::rand::*;
pub struct PillarSeed {}

impl PillarSeed {
    pub const fn from_structure_seed(structure_seed: i64) -> i32 {
        (JavaRandom::with_seed(structure_seed as u64).next_long() & 65535) as i32
    }

    #[inline]
    pub fn to_halfseeds(pillar: i32) -> impl Iterator<Item = i64> {
        (0..65536i64).map(move |i| {
            (((pillar as i64) << 16)
                .wrapping_add(i)
                .wrapping_mul(2443584985)
                .wrapping_add(3424815702)
                ^ 3740067437)
                & 0xffffffff
        })
    }

    #[inline]
    pub fn to_structure_seeds(pillar_seed: i32) -> impl Iterator<Item = i64> {
        Self::to_halfseeds(pillar_seed)
            .flat_map(|half| (0..65536i64).map(move |i| (i << 32) | half))
    }

    pub fn get_heights(pillar: i32) -> [i32; 10] {
        let mut rng = JavaRandom::with_seed(pillar as u64);
        let mut heights = [0; 10];

        for (i, h) in heights.iter_mut().enumerate() {
            *h = 76 + 3 * i as i32;
        }

        for i in (1..10).rev() {
            let j = rng.next_int_n(i + 1) as usize;
            heights.swap(i as usize, j);
        }

        heights
    }
}
