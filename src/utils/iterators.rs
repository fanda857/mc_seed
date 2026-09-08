use crate::core::pos::CPos;

pub fn chunk_iter(start: CPos, end: CPos) -> impl Iterator<Item = CPos> {
    (start.x..=end.x).flat_map(move |x| (start.z..=end.z).map(move |z| CPos::new(x, z)))
}

pub fn chunk_iter_centered(center: &CPos, radius: i32) -> impl Iterator<Item = CPos> {
    let start = CPos::new(center.x - radius, center.z - radius);
    let end = CPos::new(center.x + radius, center.z + radius);
    chunk_iter(start, end)
}

pub fn spiral_iterator(center: (i32, i32), radius: i32) -> impl Iterator<Item = (i32, i32)> {
    let (cx, cz) = center;
    let mut x = 0;
    let mut z = 0;
    let mut dx = 0;
    let mut dz = -1;

    let count = if radius < 0 {
        0
    } else {
        (2 * radius as usize + 1).pow(2)
    };
    let mut i = 0;

    std::iter::from_fn(move || {
        if i >= count {
            return None;
        }
        i += 1;

        let res = (cx + x, cz + z);

        if (x == z) || (x < 0 && x == -z) || (x > 0 && x == 1 - z) {
            let temp = dx;
            dx = -dz;
            dz = temp;
        }
        x += dx;
        z += dz;

        Some(res)
    })
}

#[inline]
pub fn chunk_spiral_iterator(center: CPos, radius: i32) -> impl Iterator<Item = CPos> {
    spiral_iterator((center.x, center.z), radius).map(|(x, z)| CPos::new(x, z))
}
