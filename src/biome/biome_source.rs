use super::biome_data::{Point, get_biome};
use super::noise::double_perlin::DoublePerlinNoise;
use crate::biome::biome_data::BiomeParams;
use crate::rand::Xrng;

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Point {{ temperature: {:.3}, humidity: {:.3}, continentalness: {:.3}, erosion: {:.3}, weirdness: {:.3} }}",
            self.temperature, self.humidity, self.continentalness, self.erosion, self.weirdness
        )
    }
}

pub enum NoiseType {
    Temperature,
    Humidity,
    Continentalness,
    Erosion,
    Weirdness,
}

#[derive(Clone)]
pub struct BiomeSource {
    pub shift: DoublePerlinNoise,
    pub temperature: DoublePerlinNoise,
    pub humidity: DoublePerlinNoise,
    pub continentalness: DoublePerlinNoise,
    pub erosion: DoublePerlinNoise,
    pub weirdness: DoublePerlinNoise,
}

impl BiomeSource {
    fn init_noise(
        lo: u64,
        hi: u64,
        salt_lo: u64,
        salt_hi: u64,
        amplitudes: &[f64],
        omin: i32,
    ) -> DoublePerlinNoise {
        let mut xrng = Xrng { lo, hi };
        DoublePerlinNoise::new_salted(&mut xrng, salt_lo, salt_hi, amplitudes, omin)
    }

    pub fn new(seed: u64) -> Self {
        let mut xrng = Xrng::with_seed(seed);
        let lo = xrng.next_long() as u64;
        let hi = xrng.next_long() as u64;

        Self {
            shift: Self::init_noise(
                lo,
                hi,
                0x080518cf6af25384,
                0x3f3dfb40a54febd5,
                &[1.0, 1.0, 1.0, 0.0],
                -3,
            ),
            temperature: Self::init_noise(
                lo,
                hi,
                0x5c7e6b29735f0d7f,
                0xf7d86f1bbc734988,
                &[1.5, 0.0, 1.0, 0.0, 0.0, 0.0],
                -10,
            ),
            humidity: Self::init_noise(
                lo,
                hi,
                0x81bb4d22e8dc168e,
                0xf1c8b4bea16303cd,
                &[1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
                -8,
            ),
            continentalness: Self::init_noise(
                lo,
                hi,
                0x83886c9d0ae3a662,
                0xafa638a61b42e8ad,
                &[1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0],
                -9,
            ),
            erosion: Self::init_noise(
                lo,
                hi,
                0xd02491e6058f6fd8,
                0x4792512c94c17a80,
                &[1.0, 1.0, 0.0, 1.0, 1.0],
                -9,
            ),
            weirdness: Self::init_noise(
                lo,
                hi,
                0xefc8ef4d36102b34,
                0x1beeeb324a0f24ea,
                &[1.0, 2.0, 1.0, 0.0, 0.0, 0.0],
                -7,
            ),
        }
    }

    pub fn new_large(seed: u64) -> Self {
        let mut xrng = Xrng::with_seed(seed);
        let lo = xrng.next_long() as u64;
        let hi = xrng.next_long() as u64;

        Self {
            shift: Self::init_noise(
                lo,
                hi,
                0x080518cf6af25384,
                0x3f3dfb40a54febd5,
                &[1.0, 1.0, 1.0, 0.0],
                -3,
            ),
            temperature: Self::init_noise(
                lo,
                hi,
                0x944b0073edf549db,
                0x4ff44347e9d22b96,
                &[1.5, 0.0, 1.0, 0.0, 0.0, 0.0],
                -12,
            ),
            humidity: Self::init_noise(
                lo,
                hi,
                0x71b8ab943dbd5301,
                0xbb63ddcf39ff7a2b,
                &[1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
                -10,
            ),
            continentalness: Self::init_noise(
                lo,
                hi,
                0x9a3f51a113fce8dc,
                0xee2dbd157e5dcdad,
                &[1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0],
                -11,
            ),
            erosion: Self::init_noise(
                lo,
                hi,
                0x8c984b1f8702a951,
                0xead7b1f92bae535f,
                &[1.0, 1.0, 0.0, 1.0, 1.0],
                -11,
            ),
            weirdness: Self::init_noise(
                lo,
                hi,
                0xefc8ef4d36102b34,
                0x1beeeb324a0f24ea,
                &[1.0, 2.0, 1.0, 0.0, 0.0, 0.0],
                -7,
            ),
        }
    }

    pub fn sample(&self, x: i32, z: i32) -> Point {
        let x = (x >> 2) as f64;
        let z = (z >> 2) as f64;

        let shift_x = self.shift.sample(x, 0.0, z) * 4.0;
        let shift_z = self.shift.sample(z, x, 0.0) * 4.0;

        let warped_x = x + shift_x;
        let warped_z = z + shift_z;

        Point {
            temperature: self
                .temperature
                .sample(warped_x, 0.0, warped_z)
                .clamp(-1.0, 1.0)
                * 10_000.0,
            humidity: self
                .humidity
                .sample(warped_x, 0.0, warped_z)
                .clamp(-1.0, 1.0)
                * 10_000.0,
            continentalness: self
                .continentalness
                .sample(warped_x, 0.0, warped_z)
                .clamp(-1.2, 1.0)
                * 10_000.0,
            erosion: self
                .erosion
                .sample(warped_x, 0.0, warped_z)
                .clamp(-1.0, 1.0)
                * 10_000.0,
            weirdness: self
                .weirdness
                .sample(warped_x, 0.0, warped_z)
                .clamp(-1.0, 1.0)
                * 10_000.0,
        }
    }

    pub fn sample_biome(&self, x: i32, z: i32) -> &'static str {
        let point = self.sample(x, z);
        let params = get_biome(&point);

        params.map_or("minecraft:plains", |biome| biome.name)
    }

    pub fn sample_biome_cached(
        &self,
        x: i32,
        z: i32,
        last_params: &mut Option<BiomeParams>,
    ) -> &'static str {
        let point = self.sample(x, z);
        if let Some(last) = last_params
            && point.temperature as i64 >= last.temperature.0
            && point.temperature as i64 <= last.temperature.1
            && point.humidity as i64 >= last.humidity.0
            && point.humidity as i64 <= last.humidity.1
            && point.continentalness as i64 >= last.continentalness.0
            && point.continentalness as i64 <= last.continentalness.1
            && point.erosion as i64 >= last.erosion.0
            && point.erosion as i64 <= last.erosion.1
            && point.weirdness as i64 >= last.weirdness.0
            && point.weirdness as i64 <= last.weirdness.1
        {
            return last.name;
        }
        let params = get_biome(&point);
        *last_params = params;

        params.map_or("minecraft:plains", |biome| biome.name)
    }

    pub fn sample_single(&self, x: i32, z: i32, shift: bool, noise: &NoiseType) -> f64 {
        let value = self.sample_single_raw(x, z, shift, noise);

        match noise {
            NoiseType::Continentalness => value.clamp(-1.2, 1.0) * 10_000.0,
            _ => value.clamp(-1.0, 1.0) * 10_000.0,
        }
    }

    pub fn sample_single_raw(&self, x: i32, z: i32, shift: bool, noise: &NoiseType) -> f64 {
        let x = (x >> 2) as f64;
        let z = (z >> 2) as f64;

        let mut warped_x = x;
        let mut warped_z = z;

        if shift {
            let shift_x = self.shift.sample(x, 0.0, z) * 4.0;
            let shift_z = self.shift.sample(z, x, 0.0) * 4.0;
            warped_x += shift_x;
            warped_z += shift_z;
        }

        match noise {
            NoiseType::Temperature => self.temperature.sample(warped_x, 0.0, warped_z),
            NoiseType::Humidity => self.humidity.sample(warped_x, 0.0, warped_z),
            NoiseType::Continentalness => self.continentalness.sample(warped_x, 0.0, warped_z),
            NoiseType::Erosion => self.erosion.sample(warped_x, 0.0, warped_z),
            NoiseType::Weirdness => self.weirdness.sample(warped_x, 0.0, warped_z),
        }
    }
}
