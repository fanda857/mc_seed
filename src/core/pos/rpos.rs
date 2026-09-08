use super::{BPos, CPos};
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RPos {
    pub x: i32,
    pub z: i32,
    pub region_size: i32,
}
impl RPos {
    #[inline]
    pub const fn new(x: i32, z: i32, region_size: i32) -> Self {
        Self { x, z, region_size }
    }
    pub const fn to_cpos(&self) -> CPos {
        CPos::new(self.x * self.region_size, self.z * self.region_size)
    }
    pub const fn to_bpos(&self) -> BPos {
        BPos::new(
            (self.x * self.region_size) << 4,
            0,
            (self.z * self.region_size) << 4,
        )
    }
}

impl Add for RPos {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.z + other.z, self.region_size)
    }
}

impl Add<&Self> for RPos {
    type Output = Self;

    fn add(self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.z + other.z, self.region_size)
    }
}

impl Sub for RPos {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.z - other.z, self.region_size)
    }
}

impl Sub<&Self> for RPos {
    type Output = Self;

    fn sub(self, other: &Self) -> Self {
        Self::new(self.x - other.x, self.z - other.z, self.region_size)
    }
}

impl AddAssign for RPos {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.z += other.z;
    }
}

impl SubAssign for RPos {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.z -= other.z;
    }
}
