use crate::core::pos::{CPos, RPos};

const M: u64 = 0x5DEECE66D;
const A: u64 = 0xB;
const INV_A: u64 = 0xdfe05bcb1365;
const MASK: u64 = (1 << 48) - 1;

const fn combined_random(mut skip_value: u64, multiplier: bool) -> u64 {
    skip_value &= MASK;

    let mut im: u64 = M;
    let mut ia: u64 = A;
    let mut mult: u64 = 1;
    let mut add: u64 = 0;

    while skip_value > 0 {
        if (skip_value & 1) != 0 {
            add = (im.wrapping_mul(add).wrapping_add(ia)) & MASK;
            mult = (mult.wrapping_mul(im)) & MASK;
        }

        ia = (im.wrapping_mul(ia).wrapping_add(ia)) & MASK;
        im = (im.wrapping_mul(im)) & MASK;

        skip_value >>= 1;
    }

    if multiplier { mult } else { add }
}

pub struct JavaRandom {
    pub state: u64,
}

impl JavaRandom {
    pub const fn with_seed(seed: u64) -> Self {
        Self {
            state: (seed ^ M) & MASK,
        }
    }

    pub const fn with_raw_seed(seed: u64) -> Self {
        Self { state: seed & MASK }
    }

    pub const fn set_seed(&mut self, seed: u64) {
        self.state = (seed ^ M) & MASK;
    }

    pub const fn advance(&mut self) {
        self.state = (self.state.wrapping_mul(M).wrapping_add(A)) & MASK;
    }

    pub const fn previous(&mut self) {
        self.state = ((self.state.wrapping_sub(A)).wrapping_mul(INV_A)) & MASK;
    }

    #[inline]
    pub const fn skip<const N: i64>(&mut self) {
        const fn mult<const N: i64>() -> u64 {
            combined_random(N.rem_euclid(1_i64 << 48) as u64, true)
        }
        const fn add<const N: i64>() -> u64 {
            combined_random(N.rem_euclid(1_i64 << 48) as u64, false)
        }

        self.state = (self
            .state
            .wrapping_mul(mult::<N>())
            .wrapping_add(add::<N>()))
            & MASK;
    }

    pub const fn skip_n(&mut self, n: i32) {
        let n = n as i64;
        let mult = combined_random(n.rem_euclid(1_i64 << 48) as u64, true);
        let add = combined_random(n.rem_euclid(1_i64 << 48) as u64, false);

        self.state = (self.state.wrapping_mul(mult).wrapping_add(add)) & MASK;
    }

    pub const fn next_bits(&mut self, bits: u32) -> i32 {
        self.advance();
        (self.state >> (48 - bits)) as i32
    }

    pub const fn next_long(&mut self) -> i64 {
        let high = self.next_int() as i64;
        let low = self.next_int() as i64;
        (high << 32) + low
    }

    pub const fn next_int(&mut self) -> i32 {
        self.next_bits(32)
    }

    pub const fn next_int_n(&mut self, n: i32) -> i32 {
        if n <= 0 {
            panic!("n must be positive");
        }
        if n & (n - 1) == 0 {
            return ((n as i64 * self.next_bits(31) as i64) >> 31) as i32;
        }
        let mut bits;
        let mut val;
        loop {
            bits = self.next_bits(31);
            val = bits % n;
            if bits - val + (n - 1) >= 0 {
                break;
            }
        }
        val
    }

    pub const fn next_boolean(&mut self) -> bool {
        self.next_bits(1) != 0
    }

    pub const fn next_float(&mut self) -> f32 {
        self.next_bits(24) as f32 / (1 << 24) as f32
    }

    pub const fn next_double(&mut self) -> f64 {
        let high = self.next_bits(26) as u64;
        let low = self.next_bits(27) as u64;
        ((high << 27 | low) as f64) / (1u64 << 53) as f64
    }

    pub fn shuffle<T>(&mut self, list: &mut [T]) {
        let len = list.len();
        if len < 2 {
            return;
        }
        for i in (1..len).rev() {
            let j = self.next_int_n(i as i32 + 1) as usize;
            list.swap(i, j);
        }
    }

    #[inline]
    pub const fn set_carver_seed(&mut self, structure_seed: i64, cpos: &CPos) -> i64 {
        self.set_seed(structure_seed as u64);
        let a = self.next_long();
        let b = self.next_long();
        let seed =
            (cpos.x as i64).wrapping_mul(a) ^ (cpos.z as i64).wrapping_mul(b) ^ structure_seed;
        self.set_seed(seed as u64);
        seed
    }

    #[inline]
    pub const fn set_decor_seed(&mut self, worldseed: i64, cpos: &CPos, salt: i32) -> i64 {
        let pop_seed = self.set_pop_seed(worldseed, cpos);
        let seed = pop_seed.wrapping_add(salt as i64);
        self.set_seed(seed as u64);
        seed
    }

    #[inline]
    pub const fn set_pop_seed(&mut self, worldseed: i64, cpos: &CPos) -> i64 {
        let bpos = cpos.to_bpos();
        self.set_seed(worldseed as u64);
        let a = self.next_long() | 1;
        let b = self.next_long() | 1;
        let seed = (bpos.x as i64)
            .wrapping_mul(a)
            .wrapping_add((bpos.z as i64).wrapping_mul(b))
            ^ worldseed;
        self.set_seed(seed as u64);
        seed
    }

    #[inline]
    pub const fn set_region_seed(&mut self, structure_seed: i64, rpos: &RPos, salt: i32) -> i64 {
        let seed = (rpos.x as i64)
            .wrapping_mul(341873128712)
            .wrapping_add((rpos.z as i64).wrapping_mul(132897987541))
            .wrapping_add(structure_seed)
            .wrapping_add(salt as i64);

        self.set_seed(seed as u64);
        seed & MASK as i64
    }
}

impl Default for JavaRandom {
    #[inline]
    fn default() -> Self {
        Self::with_seed(0)
    }
}

#[cfg(test)]
mod tests {
    use super::JavaRandom;
    use crate::core::pos::{CPos, RPos};

    #[test]
    fn test_skip_capability() {
        let mut rand_slow = JavaRandom::with_seed(42);
        let mut rand_fast = JavaRandom::with_seed(42);

        for _ in 0..10 {
            rand_slow.advance();
        }

        rand_fast.skip::<10>();

        assert_eq!(rand_slow.state, rand_fast.state);
    }

    #[test]
    fn test_previous() {
        let mut rand = JavaRandom::with_seed(42);
        let original_state = rand.state;

        rand.advance();
        rand.advance();

        rand.previous();

        rand.skip::<-1>();
        assert_eq!(rand.state, original_state);
    }

    #[test]
    fn region_seed() {
        let mut rand = JavaRandom::with_seed(0);
        rand.set_region_seed(12345, &RPos::new(60, -50, 32), 54321);
        assert_eq!(rand.next_long(), 9124521855513792923);
    }

    #[test]
    fn pop_seed() {
        let mut rand = JavaRandom::with_seed(0);
        rand.set_pop_seed(12345, &CPos::new(60, -50));
        assert_eq!(rand.next_long(), -5045326665193182968);
    }

    #[test]
    fn decor_seed() {
        let mut rand = JavaRandom::with_seed(0);
        rand.set_decor_seed(12345, &CPos::new(60, -50), 54321);
        assert_eq!(rand.next_long(), 4289160230045938609);
    }

    #[test]
    fn carver_seed() {
        let mut rand = JavaRandom::with_seed(0);
        rand.set_carver_seed(12345, &CPos::new(60, -50));
        assert_eq!(rand.next_long(), -7033376493728205675);
    }
}
