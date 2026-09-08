use super::enchant::EnchantOptions;

use super::rand::LootRandom;

use super::loot_item::LootItem;
use super::utils::*;
use serde;
use serde::Deserialize;

const fn default_add() -> bool {
    false
}

const fn default_enchant_options() -> EnchantOptions {
    EnchantOptions::None
}

#[derive(Deserialize, Debug)]
#[serde(tag = "function")]
pub enum LootFunction {
    #[serde(rename = "minecraft:set_count", alias = "set_count")]
    SetCount {
        #[serde(default = "default_add")]
        add: bool,
        count: NumberProvider,
    },
    #[serde(rename = "minecraft:enchant_randomly", alias = "enchant_randomly")]
    EnchantRandomly {
        #[serde(default = "default_enchant_options")]
        options: EnchantOptions,
    },
    #[serde(rename = "minecraft:set_potion", alias = "set_potion")]
    SetPotion { id: String },
}

impl LootFunction {
    pub fn apply(&self, item: &mut LootItem, rand: &mut impl LootRandom) {
        match self {
            Self::SetCount { add, count } => {
                let value = count.get_number(rand);
                if *add {
                    item.count += value;
                } else {
                    item.count = value;
                }
            }
            Self::EnchantRandomly { options } => {
                options.enchant_item(item, rand);
            }
            Self::SetPotion { id } => {
                item.extra.insert("potion".to_string(), id.clone());
            }
        }
    }
}
