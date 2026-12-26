//! Points and turns in space.

pub type Point = [f32; 3];

/// Around x first, then y, then z.
pub fn rotation(degrees: Point) -> [Point; 3] {
    let [(sx, cx), (sy, cy), (sz, cz)] = degrees.map(|n| n.to_radians().sin_cos());
    [
        [cz * cy, cz * sy * sx - sz * cx, cz * sy * cx + sz * sx],
        [sz * cy, sz * sy * sx + cz * cx, sz * sy * cx - cz * sx],
        [-sy, cy * sx, cy * cx],
    ]
}

pub fn transposed(m: [Point; 3]) -> [Point; 3] {
    [0, 1, 2].map(|row| [0, 1, 2].map(|column| m[column][row]))
}

pub fn apply(m: &[Point; 3], p: Point) -> Point {
    [0, 1, 2].map(|row| dot(m[row], p))
}

pub fn minus(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|k| a[k] - b[k])
}

pub fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn length(p: Point) -> f32 {
    dot(p, p).sqrt()
}

pub fn unit(p: Point) -> Point {
    let long = length(p);
    if long > 0.0 {
        p.map(|n| n / long)
    } else {
        [0.0, 1.0, 0.0]
    }
}

pub fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
