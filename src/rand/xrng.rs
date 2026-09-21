use std::ops::{Bound, RangeBounds};

use md5::{Digest, Md5};

use crate::core::pos::{BPos, CPos};

const GOLDEN_RATIO: u64 = 11400714819323198485;
const SILVER_RATIO: u64 = 7640891576956012809;

#[derive(Debug, Clone, Copy)]
pub struct Xrng {
    pub lo: u64,
    pub hi: u64,
}

const fn mix_stafford_13(seed: u64) -> u64 {
    let mut seed = (seed ^ (seed >> 30)).wrapping_mul(13787848793156543929);
    seed = (seed ^ (seed >> 27)).wrapping_mul(10723151780598845931);
    seed ^ (seed >> 31)
}

impl Xrng {
    pub const fn new(lo: u64, hi: u64) -> Self {
        if lo | hi == 0 {
            Self {
                lo: GOLDEN_RATIO,
                hi: SILVER_RATIO,
            }
        } else {
            Self { lo, hi }
        }
    }

    pub const fn with_seed(seed: u64) -> Self {
        let unmixed_lo = seed ^ SILVER_RATIO;
        let unmixed_hi = unmixed_lo.wrapping_add(GOLDEN_RATIO);
        Self {
            lo: mix_stafford_13(unmixed_lo),
            hi: mix_stafford_13(unmixed_hi),
        }
    }

    pub const fn next_bits(&mut self) -> u64 {
        let mut hi = self.hi;
        let n = self
            .lo
            .wrapping_add(self.hi)
            .rotate_left(17)
            .wrapping_add(self.lo);
        hi ^= self.lo;
        self.lo = self.lo.rotate_left(49) ^ hi ^ (hi << 21);
        self.hi = hi.rotate_left(28);
        n
    }

    pub const fn next_bits_n(&mut self, n: u32) -> u64 {
        self.next_bits() >> (64 - n)
    }

    pub const fn j_next_long(&mut self) -> i64 {
        let high = self.next_bits_n(32) as i32 as i64;
        let low = self.next_bits_n(32) as i32 as i64;
        (high << 32) + low
    }

    pub const fn next_long(&mut self) -> i64 {
        let mut hi = self.hi;
        let n = self
            .lo
            .wrapping_add(hi)
            .rotate_left(17)
            .wrapping_add(self.lo);
        hi ^= self.lo;
        self.lo = self.lo.rotate_left(49) ^ hi ^ (hi << 21);
        self.hi = hi.rotate_left(28);
        n as i64
    }

    pub const fn next_int(&mut self) -> i32 {
        self.next_bits() as i32
    }

    pub fn next_int_n(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            panic!("bound must be positive");
        }
        let l = self.next_int() as u32 as u64;
        let m = l.wrapping_mul(bound as u64);
        let mut n = m & 0xFFFFFFFF;
        if n < bound as u64 {
            let i = ((!bound).wrapping_add(1)) % bound;
            while n < i as u64 {
                let l = self.next_int() as u32 as u64;
                let m = l.wrapping_mul(bound as u64);
                n = m & 0xFFFFFFFF;
            }
        }
        (m >> 32) as i32
    }

    pub fn j_next_int_n(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            panic!("bound must be positive");
        }
        if (bound & (bound - 1)) == 0 {
            let bits = self.next_bits_n(31) as i32;
            return ((bound as i64 * bits as i64) >> 31) as i32;
        }
        let mut sample;
        let mut modulo;
        loop {
            sample = self.next_bits_n(31) as i32;
            modulo = sample % bound;
            if sample - modulo + (bound - 1) >= 0 {
                break;
            }
        }
        modulo
    }

    pub const fn next_bool(&mut self) -> bool {
        (self.next_bits() & 1) != 0
    }

    pub fn next_double(&mut self) -> f64 {
        (self.next_bits_n(53) as f64) * 1.1102230246251565E-16
    }

    pub fn next_float(&mut self) -> f32 {
        (self.next_bits_n(24) as f32) * 5.9604645E-8
    }

    pub fn from_string(seed: u64, s: &str) -> Self {
        let unmixed_low = seed ^ 7640891576956012809;
        let unmixed_high = unmixed_low.wrapping_sub(7046029254386353131);
        let mut hasher = Md5::new();
        hasher.update(s.as_bytes());
        let result = hasher.finalize();
        let identifier_low = u64::from_be_bytes([
            result[0], result[1], result[2], result[3], result[4], result[5], result[6], result[7],
        ]);
        let identifier_high = u64::from_be_bytes([
            result[8], result[9], result[10], result[11], result[12], result[13], result[14],
            result[15],
        ]);
        let split_low = unmixed_low ^ identifier_low;
        let split_high = unmixed_high ^ identifier_high;

        Self {
            hi: split_high,
            lo: split_low,
        }
    }

    pub fn from_string_mixed(seed: u64, s: &str) -> Self {
        let unmixed_low = seed ^ 7640891576956012809;
        let unmixed_high = unmixed_low.wrapping_sub(7046029254386353131);
        let mut hasher = Md5::new();
        hasher.update(s.as_bytes());
        let result = hasher.finalize();
        let identifier_low = u64::from_be_bytes([
            result[0], result[1], result[2], result[3], result[4], result[5], result[6], result[7],
        ]);
        let identifier_high = u64::from_be_bytes([
            result[8], result[9], result[10], result[11], result[12], result[13], result[14],
            result[15],
        ]);
        let split_low = unmixed_low ^ identifier_low;
        let split_high = unmixed_high ^ identifier_high;

        let mixed_low = mix_stafford_13(split_low);
        let mixed_high = mix_stafford_13(split_high);

        Self {
            hi: mixed_high,
            lo: mixed_low,
        }
    }

    pub const fn set_seed(&mut self, seed: u64) {
        let unmixed_lo = seed ^ SILVER_RATIO;
        let unmixed_hi = unmixed_lo.wrapping_add(GOLDEN_RATIO);
        self.lo = mix_stafford_13(unmixed_lo);
        self.hi = mix_stafford_13(unmixed_hi);
    }

    pub const fn set_pop_seed(&mut self, worldseed: i64, cpos: &CPos) -> i64 {
        let bpos = cpos.to_bpos();
        self.set_seed(worldseed as u64);
        let a = self.j_next_long() | 1;
        let b = self.j_next_long() | 1;
        let seed = (bpos.x as i64)
            .wrapping_mul(a)
            .wrapping_add((bpos.z as i64).wrapping_mul(b))
            ^ worldseed;
        self.set_seed(seed as u64);
        seed
    }

    pub const fn set_decor_seed(&mut self, worldseed: i64, cpos: &CPos, salt: i32) -> i64 {
        let pop_seed = self.set_pop_seed(worldseed, cpos);
        let seed = pop_seed.wrapping_add(salt as i64);
        self.set_seed(seed as u64);
        seed
    }

    const fn coords_seed(x: i32, y: i32, z: i32) -> u64 {
        let y = y as u64;
        let z = z as u64;
        let mut seed = (x.wrapping_mul(3129871) as u64) ^ z.wrapping_mul(116129781) ^ y;
        seed = seed
            .wrapping_mul(seed)
            .wrapping_mul(42317861)
            .wrapping_add(seed.wrapping_mul(11));
        seed >> 16
    }

    pub const fn set_position_seed(&mut self, bpos: BPos) {
        let seed = Self::coords_seed(bpos.x, bpos.y, bpos.z);
        let lo = seed ^ self.lo;
        self.lo = lo;
    }

    pub fn skip(&mut self, n: i32) {
        for _ in 0..n {
            self.next_bits();
        }
    }

    pub fn sample_from_list<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        let index = self.next_int_n(list.len() as i32) as usize;
        &list[index]
    }

    pub fn sample_range<R: RangeBounds<i32>>(&mut self, range: R) -> i32 {
        let start = match range.start_bound() {
            Bound::Included(&s) => s,
            Bound::Excluded(&s) => s.saturating_add(1),
            Bound::Unbounded => i32::MIN,
        };

        let end = match range.end_bound() {
            Bound::Included(&e) => e,
            Bound::Excluded(&e) => e.saturating_sub(1),
            Bound::Unbounded => i32::MAX,
        };

        if start > end {
            panic!("Invalid range");
        } else if start == end {
            start
        } else {
            let diff = ((end as i64) - (start as i64) + 1) as i32;
            start + self.next_int_n(diff)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Xrng;
    use crate::core::pos::CPos;

    #[test]
    fn next_long() {
        let mut xrng = Xrng::with_seed(12345);
        assert_eq!(xrng.j_next_long(), -8118485272768813798);
    }

    #[test]
    fn next_double() {
        let mut xrng = Xrng::with_seed(12345);
        assert!(xrng.next_double() == 0.5598960313977008);
    }

    #[test]
    fn next_int() {
        let mut xrng = Xrng::with_seed(12345);
        let mut sum = 0;
        for _ in 0..20 {
            sum += xrng.next_int_n(100);
        }
        assert_eq!(sum, 1085);
    }

    #[test]
    fn next_bool() {
        let mut xrng = Xrng::with_seed(12345);
        let mut sum = 0;
        for i in 0..20 {
            if xrng.next_bool() {
                sum += i;
            }
        }
        assert_eq!(sum, 93);
    }

    #[test]
    fn pop_seed() {
        let mut xrng = Xrng::with_seed(0);
        let seed = xrng.set_pop_seed(12345, &CPos::new(50, -60));
        assert_eq!(seed, 4957585666032085657);
    }
}
