use crate::rand::Xrng;

use super::perlin::PerlinNoise;

#[derive(Debug, Clone)]
pub struct OctaveNoise {
    pub octaves: Vec<PerlinNoise>,
}

const MD5_OCTAVE_HASHES: [(u64, u64); 13] = [
    (0xb198de63a8012672, 0x7b84cad43ef7b5a8),
    (0x0fd787bfbc403ec3, 0x74a4a31ca21b48b8),
    (0x36d326eed40efeb2, 0x5be9ce18223c636a),
    (0x082fe255f8be6631, 0x4e96119e22dedc81),
    (0x0ef68ec68504005e, 0x48b6bf93a2789640),
    (0xf11268128982754f, 0x257a1d670430b0aa),
    (0xe51c98ce7d1de664, 0x5f9478a733040c45),
    (0x6d7b49e7e429850a, 0x2e3063c622a24777),
    (0xbd90d5377ba1b762, 0xc07317d419a7548d),
    (0x53d39c6752dac858, 0xbcd1c5a80ab65b3e),
    (0xb4a24d7a84e7677b, 0x023ff9668e89b5c4),
    (0xdffa22b534c5f608, 0xb9b67517d3665ca9),
    (0xd50708086cef4d7c, 0x6e1651ecc7f43309),
];

const LACUNARITY_VALUES: [f64; 13] = [
    1.0 / 4096.0,
    1.0 / 2048.0,
    1.0 / 1024.0,
    1.0 / 512.0,
    1.0 / 256.0,
    1.0 / 128.0,
    1.0 / 64.0,
    1.0 / 32.0,
    1.0 / 16.0,
    1.0 / 8.0,
    1.0 / 4.0,
    1.0 / 2.0,
    1.0,
];

const PERSISTANCE_VALUES: [f64; 10] = [
    0.0,
    1.0,
    2.0 / 3.0,
    4.0 / 7.0,
    8.0 / 15.0,
    16.0 / 31.0,
    32.0 / 63.0,
    64.0 / 127.0,
    128.0 / 255.0,
    256.0 / 511.0,
];

impl OctaveNoise {
    pub fn new(xrng: &mut Xrng, omin: i32, amplitudes: &[f64]) -> Self {
        let len = amplitudes.len();
        let mut lacunarity = LACUNARITY_VALUES[(12 + omin) as usize];
        let mut persistence = PERSISTANCE_VALUES[len];

        let mut octaves = Vec::with_capacity(len);

        let xlo = xrng.next_long();
        let xhi = xrng.next_long();

        for (i, &amp) in amplitudes.iter().enumerate() {
            if amp != 0.0 {
                let salt_idk = (12 + omin + i as i32) as usize;
                let mut xrng = Xrng::new(
                    (xlo ^ MD5_OCTAVE_HASHES[salt_idk].0 as i64) as u64,
                    (xhi ^ MD5_OCTAVE_HASHES[salt_idk].1 as i64) as u64,
                );
                let mut perlin = PerlinNoise::new(&mut xrng);
                perlin.amplitude = amp * persistence;
                perlin.lacunarity = lacunarity;
                octaves.push(perlin);
            }
            lacunarity *= 2.0;
            persistence *= 0.5;
        }

        Self { octaves }
    }

    pub fn sample(&self, x: f64, y: f64, z: f64) -> f64 {
        self.octaves.iter().fold(0.0, |acc, oct| {
            oct.amplitude.mul_add(
                oct.sample(x * oct.lacunarity, y * oct.lacunarity, z * oct.lacunarity),
                acc,
            )
        })
    }
}
