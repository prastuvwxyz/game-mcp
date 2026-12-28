//! Puts the frames of a move side by side in one picture.

use anyhow::{Result, ensure};

use super::effect::Drawn;

/// The longest side of a sheet; phones do not show larger textures.
pub(crate) const MAX_SIDE: u32 = 4096;

/// Columns and rows for so many frames of this size: as square as it can be.
pub(crate) fn layout(frames: u32, [width, tall]: [u32; 2]) -> Result<[u32; 2]> {
    // The side that is too long decides.
    let columns = (1..=frames)
        .min_by_key(|columns| (columns * width).max(frames.div_ceil(*columns) * tall))
        .unwrap_or(1);
    let rows = frames.div_ceil(columns);
    ensure!(
        columns * width <= MAX_SIDE && rows * tall <= MAX_SIDE,
        "{frames} frames of {width}x{tall} pixels do not fit in a sheet of {MAX_SIDE}; use fewer or a smaller height"
    );
    Ok([columns, rows])
}

pub(crate) fn join(
    pictures: &[Vec<u8>],
    [columns, rows]: [u32; 2],
    [width, tall]: [u32; 2],
) -> Drawn {
    let whole = (columns * width) as usize;
    let mut pixels = vec![0; whole * (rows * tall) as usize * 4];
    for (number, picture) in pictures.iter().enumerate() {
        let (column, row) = (number % columns as usize, number / columns as usize);
        for (y, line) in picture.chunks_exact(width as usize * 4).enumerate() {
            let start = ((row * tall as usize + y) * whole + column * width as usize) * 4;
            pixels[start..start + line.len()].copy_from_slice(line);
        }
    }
    Drawn {
        width: columns * width,
        height: rows * tall,
        pixels,
    }
}

/// A place for each picture of its own size, in rows from the highest to the lowest, and the size of the whole.
pub(crate) fn pack(sizes: &[[u32; 2]]) -> Result<(Vec<[u32; 2]>, [u32; 2])> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|n| std::cmp::Reverse(sizes[*n][1]));
    let widest = sizes.iter().map(|size| size[0]).max().unwrap_or(1);
    let try_width = |wide: u32| {
        let mut places = vec![[0; 2]; sizes.len()];
        let ([mut x, mut y], mut row, mut reach) = ([0, 0], 0, 0);
        for n in &order {
            let [width, tall] = sizes[*n];
            if x > 0 && x + width > wide {
                (x, y, row) = (0, y + row, 0);
            }
            places[*n] = [x, y];
            x += width;
            row = row.max(tall);
            reach = reach.max(x);
        }
        (places, [reach, y + row])
    };
    // The width that leaves the least empty.
    let best = (0..=16)
        .map(|step| widest + (MAX_SIDE.saturating_sub(widest)) * step / 16)
        .map(try_width)
        .filter(|(_, whole)| whole.iter().all(|side| *side <= MAX_SIDE))
        .min_by_key(|(_, [wide, tall])| u64::from(*wide) * u64::from(*tall));
    best.ok_or_else(|| {
        anyhow::anyhow!("the parts do not fit in a picture of {MAX_SIDE}; use a smaller height")
    })
}

/// Puts each picture in its place.
pub(crate) fn arrange(
    pictures: &[Vec<u8>],
    sizes: &[[u32; 2]],
    places: &[[u32; 2]],
    [width, height]: [u32; 2],
) -> Drawn {
    let mut pixels = vec![0; (width * height * 4) as usize];
    for ((picture, size), [left, top]) in pictures.iter().zip(sizes).zip(places) {
        for (y, line) in picture.chunks_exact(size[0] as usize * 4).enumerate() {
            let start = ((*top as usize + y) * width as usize + *left as usize) * 4;
            pixels[start..start + line.len()].copy_from_slice(line);
        }
    }
    Drawn {
        width,
        height,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_pictures_do_not_lie_on_each_other() {
        let sizes = [
            [300, 700],
            [120, 650],
            [90, 90],
            [400, 200],
            [80, 420],
            [64, 64],
        ];
        let (places, [wide, tall]) = pack(&sizes).unwrap();
        for (n, ([x, y], [w, h])) in places.iter().zip(sizes).enumerate() {
            assert!(x + w <= wide && y + h <= tall);
            for ([u, v], [p, q]) in places.iter().zip(sizes).skip(n + 1) {
                assert!(x + w <= *u || u + p <= *x || y + h <= *v || v + q <= *y);
            }
        }
        // Not much more than what they need.
        let need: u32 = sizes.iter().map(|[w, h]| w * h).sum();
        assert!(wide * tall < need * 2, "{wide} {tall} {need}");
        assert!(pack(&[[5000, 10]]).is_err());
    }
}
