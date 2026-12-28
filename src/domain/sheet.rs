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
