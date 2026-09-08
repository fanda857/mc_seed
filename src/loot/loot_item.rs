use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct LootItem {
    pub name: String,
    pub count: i32,
    pub enchants: Vec<(String, u8)>,
    pub extra: HashMap<String, String>,
}
