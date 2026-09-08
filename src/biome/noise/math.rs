#[inline]
pub fn lerp(d: f64, a: f64, b: f64) -> f64 {
    d.mul_add(b - a, a)
}

#[inline]
pub fn lerp2(d_x: f64, d_y: f64, a: f64, b: f64, c: f64, d: f64) -> f64 {
    let ab = lerp(d_x, a, b);
    let cd = lerp(d_x, c, d);
    lerp(d_y, ab, cd)
}

#[inline]
#[allow(clippy::too_many_arguments)]
pub fn lerp3(
    d_x: f64,
    d_y: f64,
    d_z: f64,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
    g: f64,
    h: f64,
) -> f64 {
    let ab_cd = lerp2(d_x, d_y, a, b, c, d);
    let ef_gh = lerp2(d_x, d_y, e, f, g, h);
    lerp(d_z, ab_cd, ef_gh)
}

#[inline]
pub fn grad(hash: i8, x: f64, y: f64, z: f64) -> f64 {
    let h = hash & 15;
    let u = if h < 8 { x } else { y };
    let v = if h < 4 {
        y
    } else if h == 12 || h == 14 {
        x
    } else {
        z
    };
    let a = if (h & 1) == 0 { u } else { -u };
    let b = if (h & 2) == 0 { v } else { -v };
    a + b
}

#[inline]
pub fn smooth_step(x: f64) -> f64 {
    x * x * x * x.mul_add(x.mul_add(6.0f64, -15.0f64), 10.0f64)
}

#[inline]
pub fn mod_floor(x: f64) -> (f64, f64) {
    let floored = x.floor();
    (floored, x - floored)
}
