pub const fn bitmask(n: u32) -> u64 {
    if n >= 64 { !0u64 } else { (1u64 << n) - 1 }
}

pub trait Mask {
    fn mask(&self, bits: usize) -> Self;
}

impl Mask for i64 {
    fn mask(&self, bits: usize) -> Self {
        if bits >= 64 {
            *self
        } else {
            *self & ((1 << bits) - 1)
        }
    }
}

impl Mask for u64 {
    fn mask(&self, bits: usize) -> Self {
        if bits >= 64 {
            *self
        } else {
            *self & ((1 << bits) - 1)
        }
    }
}

impl Mask for i32 {
    fn mask(&self, bits: usize) -> Self {
        if bits >= 32 {
            *self
        } else {
            *self & ((1 << bits) - 1)
        }
    }
}

impl Mask for u32 {
    fn mask(&self, bits: usize) -> Self {
        if bits >= 32 {
            *self
        } else {
            *self & ((1 << bits) - 1)
        }
    }
}
