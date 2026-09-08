use super::rand::LootRandom;

use super::loot_entry::LootEntry;
use super::loot_functions::LootFunction;
use super::loot_item::LootItem;
use super::utils::*;
use serde::Deserialize;
use serde_json::Value;

const fn get_default_functions() -> Vec<LootFunction> {
    Vec::new()
}

#[derive(Deserialize, Debug)]
pub struct LootPool {
    pub conditions: Option<Value>,
    #[serde(default = "get_default_functions")]
    pub functions: Vec<LootFunction>,
    pub rolls: NumberProvider,
    #[serde(default = "default_bonus_rolls")]
    pub bonus_rolls: NumberProvider,
    pub entries: Vec<LootEntry>,
}

impl LootPool {
    pub fn get_items(&self, rand: &mut impl LootRandom) -> Vec<LootItem> {
        let rolls = self.rolls.get_number(rand);
        let mut items = Vec::new();
        for _ in 0..rolls {
            if self.entries.len() == 1 {
                items.extend(self.entries[0].get_items(rand));
                continue;
            }
            let total_weight: i32 = self.entries.iter().map(|e| e.weight).sum();
            let mut roll = rand.next_int_n(total_weight);
            for entry in &self.entries {
                if roll < entry.weight {
                    items.extend(entry.get_items(rand));
                    break;
                }
                roll -= entry.weight;
            }
        }
        items.iter_mut().for_each(|item| {
            for function in &self.functions {
                function.apply(item, rand);
            }
        });
        items
    }
}
