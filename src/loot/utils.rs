use serde::Deserialize;

use super::rand::LootRandom;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum NumberProvider {
    Constant(f64),
    Typed(TypedNumberProvider),
    Uniform { min: f64, max: f64 },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum TypedNumberProvider {
    #[serde(rename = "minecraft:constant")]
    Constant { value: f64 },

    #[serde(rename = "minecraft:uniform")]
    Uniform { min: f64, max: f64 },

    #[serde(rename = "minecraft:binomial")]
    Binomial { n: i32, p: f64 },
}

pub const fn default_bonus_rolls() -> NumberProvider {
    NumberProvider::Constant(0.0)
}

impl NumberProvider {
    pub fn get_number(&self, rand: &mut impl LootRandom) -> i32 {
        match self {
            Self::Constant(value) => *value as i32,
            Self::Uniform { min, max } => {
                let min = *min as i32;
                let max = *max as i32;
                if max <= min {
                    min
                } else {
                    min + rand.next_int_n(max - min + 1)
                }
            }
            Self::Typed(typed) => match typed {
                TypedNumberProvider::Constant { value } => *value as i32,
                TypedNumberProvider::Uniform { min, max } => {
                    let min = *min as i32;
                    let max = *max as i32;
                    if max <= min {
                        min
                    } else {
                        min + rand.next_int_n(max - min + 1)
                    }
                }
                TypedNumberProvider::Binomial { n, p } => {
                    let mut successes = 0;
                    for _ in 0..*n {
                        if (rand.next_float() as f64) < *p {
                            successes += 1;
                        }
                    }
                    successes
                }
            },
        }
    }
}
