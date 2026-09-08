use crate::rand::{JavaRandom, Xrng};

pub trait LootRandom {
    fn next_int_n(&mut self, n: i32) -> i32;
    fn next_float(&mut self) -> f32;
    fn next_boolean(&mut self) -> bool;
}

impl LootRandom for JavaRandom {
    fn next_int_n(&mut self, n: i32) -> i32 {
        self.next_int_n(n)
    }

    fn next_float(&mut self) -> f32 {
        self.next_float()
    }
    fn next_boolean(&mut self) -> bool {
        self.next_boolean()
    }
}

impl LootRandom for Xrng {
    fn next_int_n(&mut self, n: i32) -> i32 {
        self.next_int_n(n)
    }

    fn next_float(&mut self) -> f32 {
        self.next_float()
    }
    fn next_boolean(&mut self) -> bool {
        self.next_bool()
    }
}
