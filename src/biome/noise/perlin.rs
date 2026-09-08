use super::math::*;
use crate::rand::JavaRandom;
use crate::rand::Xrng;

pub trait NoiseRandom {
    fn next_double(&mut self) -> f64;
    fn next_int_n(&mut self, n: i32) -> i32;
}

impl NoiseRandom for JavaRandom {
    fn next_double(&mut self) -> f64 {
        self.next_double()
    }

    fn next_int_n(&mut self, n: i32) -> i32 {
        self.next_int_n(n)
    }
}

impl NoiseRandom for Xrng {
    fn next_double(&mut self) -> f64 {
        self.next_double()
    }

    fn next_int_n(&mut self, n: i32) -> i32 {
        self.next_int_n(n)
    }
}

#[derive(Debug, Clone)]
pub struct PerlinNoise {
    pub origin_x: f64,
    pub origin_y: f64,
    pub origin_z: f64,
    pub permutations: [i8; 256],
    pub amplitude: f64,
    pub lacunarity: f64,
}

impl PerlinNoise {
    pub fn new<R: NoiseRandom>(rng: &mut R) -> Self {
        let origin_x = rng.next_double() * 256.0;
        let origin_y = rng.next_double() * 256.0;
        let origin_z = rng.next_double() * 256.0;

        let mut permutations: [i8; 256] = (0..256)
            .map(|x| x as i8)
            .collect::<Vec<i8>>()
            .try_into()
            .unwrap();
        for i in 0..256 {
            let random_index = (rng.next_int_n(256 - i) + i) as usize;
            permutations.swap(i as usize, random_index);
        }

        Self {
            origin_x,
            origin_y,
            origin_z,
            permutations,
            amplitude: 1.0,
            lacunarity: 1.0,
        }
    }

    pub fn sample(&self, x: f64, y: f64, z: f64) -> f64 {
        let dx = x + self.origin_x;
        let dy = y + self.origin_y;
        let dz = z + self.origin_z;

        let (sect_x, frac_x) = mod_floor(dx);
        let (sect_y, frac_y) = mod_floor(dy);
        let (sect_z, frac_z) = mod_floor(dz);

        self.sample_and_lerp(
            sect_x as i32,
            sect_y as i32,
            sect_z as i32,
            frac_x,
            frac_y,
            frac_z,
            frac_y,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn sample_and_lerp(
        &self,
        sect_x: i32,
        sect_y: i32,
        sect_z: i32,
        f_x: f64,
        f_y: f64,
        f_z: f64,
        f_y_original: f64,
    ) -> f64 {
        let p0 = self.lookup(sect_x) as i32;
        let p1 = self.lookup(sect_x + 1) as i32;

        let p00 = self.lookup(p0 + sect_y) as i32;
        let p10 = self.lookup(p1 + sect_y) as i32;
        let p01 = self.lookup(p0 + sect_y + 1) as i32;
        let p11 = self.lookup(p1 + sect_y + 1) as i32;

        let f_x_m1 = f_x - 1.0;
        let f_y_m1 = f_y - 1.0;
        let f_z_m1 = f_z - 1.0;

        let x1 = grad(self.lookup(p00 + sect_z), f_x, f_y, f_z);
        let x2 = grad(self.lookup(p10 + sect_z), f_x_m1, f_y, f_z);
        let x3 = grad(self.lookup(p01 + sect_z), f_x, f_y_m1, f_z);
        let x4 = grad(self.lookup(p11 + sect_z), f_x_m1, f_y_m1, f_z);
        let x5 = grad(self.lookup(p00 + sect_z + 1), f_x, f_y, f_z_m1);
        let x6 = grad(self.lookup(p10 + sect_z + 1), f_x_m1, f_y, f_z_m1);
        let x7 = grad(self.lookup(p01 + sect_z + 1), f_x, f_y_m1, f_z_m1);
        let x8 = grad(self.lookup(p11 + sect_z + 1), f_x_m1, f_y_m1, f_z_m1);

        lerp3(
            smooth_step(f_x),
            smooth_step(f_y_original),
            smooth_step(f_z),
            x1,
            x2,
            x3,
            x4,
            x5,
            x6,
            x7,
            x8,
        )
    }

    #[inline]
    pub const fn lookup(&self, index: i32) -> i8 {
        self.permutations[(index & 0xFF) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::PerlinNoise;

    fn noise() -> PerlinNoise {
        let permutations = std::array::from_fn(|i| i as i8);
        PerlinNoise {
            origin_x: 123.456,
            origin_y: 67.89,
            origin_z: 200.123,
            permutations,
            amplitude: 1.0,
            lacunarity: 1.0,
        }
    }

    #[test]
    fn sample_matches_reference() {
        let n = noise();
        let cases: [(f64, f64, f64, f64); 4] = [
            (0.0, 0.0, 0.0, -0.33229540389102935),
            (5.5, -3.25, 100.75, 0.5231115180264252),
            (-8.125, 2.375, -4.5, -0.08482348632735037),
            (31.5, 0.5, -15.5, -0.055109751497850135),
        ];
        for (x, y, z, expected) in cases {
            assert!(
                (n.sample(x, y, z) - expected).abs() < 1e-12,
                "sample({x}, {y}, {z}) = {} != {expected}",
                n.sample(x, y, z)
            );
        }
    }
}
