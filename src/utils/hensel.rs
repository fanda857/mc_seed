use crate::utils::mask::Mask;

pub fn hensel_inner(
    func: &impl Fn(i64) -> i64,
    value: i64,
    bit: usize,
    max_bits: usize,
    offset: usize,
    results: &mut Vec<i64>,
    target: i64,
) {
    if bit >= max_bits {
        if target.mask(bit + offset) == func(value).mask(bit + offset) {
            results.push(value);
        }
    } else if target.mask(bit) == func(value).mask(bit) {
        hensel_inner(func, value, bit + 1, max_bits, offset, results, target);

        let next_value = value | (1 << (bit + offset));
        hensel_inner(func, next_value, bit + 1, max_bits, offset, results, target);
    }
}

pub fn hensel(func: &impl Fn(i64) -> i64, target: i64, bits: usize) -> Vec<i64> {
    let mut results = Vec::new();
    hensel_inner(func, 0, 0, bits, 0, &mut results, target);
    results
}
