use crate::{
    core::pos::CPos,
    rand::JavaRandom,
    utils::{Mask, hensel_inner},
};

const fn get_carver(seed: i64, cpos: &CPos) -> i64 {
    let mut rand = JavaRandom::with_seed(seed as u64);
    let a = rand.next_long();
    let b = rand.next_long();
    (cpos.x as i64).wrapping_mul(a) ^ (cpos.z as i64).wrapping_mul(b) ^ seed
}

pub fn reverse_carverseed(carverseed: i64, cpos: &CPos) -> Vec<i64> {
    let mut results = Vec::new();
    let hash = |x: i64| get_carver(x, cpos);

    let free_bits = (cpos.x | cpos.z).trailing_zeros() as usize;
    let c = carverseed.mask(free_bits);

    if free_bits >= 16 {
        hensel_inner(&hash, c, free_bits - 16, 32, 16, &mut results, carverseed);
    } else {
        let increment = 1 << free_bits;
        let mut lower = c;
        while lower < (1 << 16) {
            hensel_inner(&hash, lower, 0, 32, 16, &mut results, carverseed);
            lower += increment;
        }
    }

    results
}
