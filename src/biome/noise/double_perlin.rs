use super::octave::OctaveNoise;
use crate::rand::Xrng;

const AMPS: [f64; 10] = [
    0.0,
    5.0 / 6.0,
    10.0 / 9.0,
    15.0 / 12.0,
    20.0 / 15.0,
    25.0 / 18.0,
    30.0 / 21.0,
    35.0 / 24.0,
    40.0 / 27.0,
    45.0 / 30.0,
];

#[derive(Debug, Clone)]
pub struct DoublePerlinNoise {
    pub amplitude: f64,
    pub oct_a: OctaveNoise,
    pub oct_b: OctaveNoise,
}

impl DoublePerlinNoise {
    pub fn new(xrng: &mut Xrng, amplitudes: &[f64], omin: i32) -> Self {
        let oct_a = OctaveNoise::new(xrng, omin, amplitudes);
        let oct_b = OctaveNoise::new(xrng, omin, amplitudes);

        let mut span: i32 = amplitudes.len() as i32;
        let mut i = span - 1;

        while i >= 0 && amplitudes[i as usize] == 0.0 {
            span -= 1;
            i -= 1;
        }
        i = 0;
        while i < amplitudes.len() as i32 && amplitudes[i as usize] == 0.0 {
            span -= 1;
            i += 1;
        }
        Self {
            amplitude: AMPS[span as usize],
            oct_a,
            oct_b,
        }
    }

    pub fn new_salted(
        xrng: &mut Xrng,
        salt_lo: u64,
        salt_hi: u64,
        amplitudes: &[f64],
        omin: i32,
    ) -> Self {
        xrng.lo ^= salt_lo;
        xrng.hi ^= salt_hi;
        Self::new(xrng, amplitudes, omin)
    }

    pub fn sample(&self, x: f64, y: f64, z: f64) -> f64 {
        let f = 337.0 / 331.0;
        (self.oct_a.sample(x, y, z) + self.oct_b.sample(x * f, y * f, z * f)) * self.amplitude
    }
}
