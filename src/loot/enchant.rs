use serde::Deserialize;

use super::loot_item::LootItem;
use super::rand::LootRandom;

#[derive(Deserialize, Debug)]
#[serde(untagged)]
pub enum EnchantOptions {
    Specific(Enchant),
    Choice(Vec<Enchant>),
    EnchantTag(EnchantTag),
    None,
}

impl EnchantOptions {
    pub fn enchant_item(&self, item: &mut LootItem, rand: &mut impl LootRandom) {
        let enchant = match self {
            Self::Specific(enchant) => *enchant,
            Self::Choice(choices) => choices[rand.next_int_n(choices.len() as i32) as usize],
            Self::EnchantTag(_) | Self::None => return,
        };
        let (min_level, max_level) = enchant.get_levels();
        let level = if min_level == max_level {
            min_level
        } else {
            rand.next_int_n((max_level - min_level + 1) as i32) as u8 + min_level
        };
        item.enchants.push((enchant.id().to_string(), level));
    }
}

#[derive(Deserialize, Debug, Copy, Clone)]
pub enum Enchant {
    #[serde(rename = "minecraft:soul_speed")]
    SoulSpeed,
}

impl Enchant {
    pub const fn get_levels(&self) -> (u8, u8) {
        match self {
            Self::SoulSpeed => (1, 3),
        }
    }
    pub const fn id(&self) -> &'static str {
        match self {
            Self::SoulSpeed => "minecraft:soul_speed",
        }
    }
}

#[derive(Deserialize, Debug)]
pub enum EnchantTag {}
