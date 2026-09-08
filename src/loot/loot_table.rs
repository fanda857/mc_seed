use super::rand::LootRandom;

use super::loot_functions::LootFunction;
use super::loot_item::LootItem;
use super::loot_pool::LootPool;
use serde::Deserialize;

const fn get_default_functions() -> Vec<LootFunction> {
    Vec::new()
}

#[derive(Deserialize, Debug)]
pub struct LootTable {
    #[serde(default = "get_default_functions")]
    pub functions: Vec<LootFunction>,
    pub pools: Vec<LootPool>,
}

impl LootTable {
    pub fn from_json(json_data: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json_data)
    }

    pub fn get_items(&self, rand: &mut impl LootRandom) -> Vec<LootItem> {
        let mut items = Vec::new();
        for pool in &self.pools {
            items.extend(pool.get_items(rand));
        }
        items.iter_mut().for_each(|item| {
            for function in &self.functions {
                function.apply(item, rand);
            }
        });
        items
    }

    pub fn get_items_shuffled(&self, rand: &mut impl LootRandom) -> Vec<Option<LootItem>> {
        let size: usize = 27;
        let original_items = self.get_items(rand);

        let mut slots: Vec<usize> = (0..size).collect();
        Self::shuffle(&mut slots, rand);

        let mut single_items = Vec::new();
        let mut multi_items = Vec::new();

        for item in original_items {
            if item.count <= 1 {
                single_items.push(item);
            } else {
                multi_items.push(item);
            }
        }

        while (single_items.len() + multi_items.len()) < size && !multi_items.is_empty() {
            let idx = if multi_items.len() == 1 {
                0
            } else {
                rand.next_int_n(multi_items.len() as i32) as usize
            };
            let mut item_to_split = multi_items.remove(idx);

            let half = item_to_split.count / 2;
            let split_count = if half <= 1 {
                1
            } else {
                rand.next_int_n(half) + 1
            };

            let mut new_piece = item_to_split.clone();
            new_piece.count = split_count;
            item_to_split.count -= split_count;

            if item_to_split.count > 1 && rand.next_boolean() {
                multi_items.push(item_to_split);
            } else {
                single_items.push(item_to_split);
            }

            if new_piece.count > 1 && rand.next_boolean() {
                multi_items.push(new_piece);
            } else {
                single_items.push(new_piece);
            }
        }

        let mut final_item_list = multi_items;
        final_item_list.extend(single_items);
        Self::shuffle(&mut final_item_list, rand);

        let mut result = vec![None; size];

        for item in final_item_list {
            if let Some(slot_index) = slots.pop() {
                if slot_index < size {
                    result[slot_index] = Some(item);
                }
            } else {
                break;
            }
        }

        result
    }

    pub fn shuffle<T>(list: &mut [T], rand: &mut impl LootRandom) {
        let len = list.len();
        if len < 2 {
            return;
        }
        for i in (1..len).rev() {
            let j = rand.next_int_n(i as i32 + 1) as usize;
            list.swap(i, j);
        }
    }
}
