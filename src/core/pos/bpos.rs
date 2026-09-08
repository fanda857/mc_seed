use super::{CPos, RPos};
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BPos {
    #[inline]
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
    pub const fn to_cpos(&self) -> CPos {
        CPos::new(self.x >> 4, self.z >> 4)
    }
    pub const fn to_rpos(&self, region_size: i32) -> RPos {
        RPos::new(
            (self.x >> 4).div_euclid(region_size),
            (self.z >> 4).div_euclid(region_size),
            region_size,
        )
    }

    pub const fn distance_squared(&self, other: &Self) -> i32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }

    pub const fn rotate_around_y(self, other: &Self, times: u8) -> Self {
        let times = times % 4;
        match times {
            0 => self,
            1 => Self::new(
                other.x - (self.z - other.z),
                self.y,
                other.z + (self.x - other.x),
            ),
            2 => Self::new(
                other.x - (self.x - other.x),
                self.y,
                other.z - (self.z - other.z),
            ),
            3 => Self::new(
                other.x + (self.z - other.z),
                self.y,
                other.z - (self.x - other.x),
            ),
            _ => unreachable!(),
        }
    }

    pub const fn mirror_against(self, other: &Self, axis: usize) -> Self {
        match axis {
            0 => Self::new(other.x - (self.x - other.x), self.y, self.z),
            1 => Self::new(self.x, other.y - (self.y - other.y), self.z),
            2 => Self::new(self.x, self.y, other.z - (self.z - other.z)),
            _ => self,
        }
    }

    pub const fn in_chunk(&self) -> Self {
        Self::new(self.x & 15, self.y, self.z & 15)
    }
}

impl Add for BPos {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Add<&Self> for BPos {
    type Output = Self;

    fn add(self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for BPos {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Sub<&Self> for BPos {
    type Output = Self;

    fn sub(self, other: &Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<i32> for BPos {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl AddAssign for BPos {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
}

impl SubAssign for BPos {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
        self.z -= other.z;
    }
}
