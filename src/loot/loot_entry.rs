use super::rand::LootRandom;

use super::loot_functions::LootFunction;
use super::loot_item::LootItem;
use serde::Deserialize;
use serde_json::Value;

const fn default_weight() -> i32 {
    1
}
const fn default_quality() -> i32 {
    0
}
const fn get_default_functions() -> Vec<LootFunction> {
    Vec::new()
}

#[derive(Deserialize, Debug)]
pub struct LootEntry {
    pub conditions: Option<Value>,
    #[serde(default = "get_default_functions")]
    pub functions: Vec<LootFunction>,
    #[serde(default = "default_weight")]
    pub weight: i32,
    #[serde(default = "default_quality")]
    pub quality: i32,
    #[serde(flatten)]
    pub entry: LootEntryType,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum LootEntryType {
    #[serde(rename = "minecraft:item", alias = "item")]
    Item { name: String },
    #[serde(rename = "minecraft:empty")]
    Empty,
}

impl LootEntry {
    pub fn get_items(&self, rand: &mut impl LootRandom) -> Vec<LootItem> {
        let mut items = match &self.entry {
            LootEntryType::Item { name } => vec![LootItem {
                name: name.clone(),
                count: 1,
                enchants: Vec::new(),
                extra: std::collections::HashMap::new(),
            }],
            LootEntryType::Empty => vec![],
        };
        items.iter_mut().for_each(|item| {
            for function in &self.functions {
                function.apply(item, rand);
            }
        });
        items
    }
}
