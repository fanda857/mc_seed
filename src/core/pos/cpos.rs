use super::{BPos, RPos};
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CPos {
    pub x: i32,
    pub z: i32,
}
impl CPos {
    #[inline]
    pub const fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }
    #[inline]
    pub const fn from_block(x: i32, z: i32) -> Self {
        Self {
            x: x >> 4,
            z: z >> 4,
        }
    }
    pub const fn to_bpos(&self) -> BPos {
        BPos::new(self.x << 4, 0, self.z << 4)
    }
    pub const fn to_rpos(&self, region_size: i32) -> RPos {
        RPos::new(
            self.x.div_euclid(region_size),
            self.z.div_euclid(region_size),
            region_size,
        )
    }
    pub const fn manhattan_distance(&self, other: Self) -> i32 {
        (self.x - other.x).abs() + (self.z - other.z).abs()
    }
    pub const fn squared_distance(&self, other: Self) -> i32 {
        let dx = self.x - other.x;
        let dz = self.z - other.z;
        dx * dx + dz * dz
    }
    pub fn chebyshev_distance(&self, other: Self) -> i32 {
        (self.x - other.x).abs().max((self.z - other.z).abs())
    }
}

impl Add for CPos {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.z + other.z)
    }
}

impl Add<&Self> for CPos {
    type Output = Self;

    fn add(self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.z + other.z)
    }
}

impl Sub for CPos {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.z - other.z)
    }
}

impl Sub<&Self> for CPos {
    type Output = Self;

    fn sub(self, other: &Self) -> Self {
        Self::new(self.x - other.x, self.z - other.z)
    }
}

impl AddAssign for CPos {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.z += other.z;
    }
}

impl SubAssign for CPos {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.z -= other.z;
    }
}
