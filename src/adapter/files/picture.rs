//! Pictures as .png.

use std::{fs, io::Cursor, path::Path};

use anyhow::{Context, Result, ensure};

use crate::domain::effect::Drawn;

/// Writes it as a .png.
pub fn save(picture: &Drawn, file: &Path) -> Result<()> {
    ensure!(
        file.extension()
            .is_some_and(|kind| kind.eq_ignore_ascii_case("png")),
        "a picture is a .png file, not {}",
        file.display()
    );
    write(picture)
        .and_then(|png| Ok(fs::write(file, png)?))
        .with_context(|| format!("could not write {}", file.display()))
}

/// The bytes of a .png.
pub(crate) fn write(picture: &Drawn) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&picture.pixels)?;
    writer.finish()?;
    Ok(bytes)
}

/// The largest screen a game is opened with.
const MAX_PIXELS: u64 = 4096 * 4096;

/// Width and height as the file says them, without reading the pixels.
pub(crate) fn size(png: &[u8]) -> Result<(u32, u32)> {
    let reader = png::Decoder::new(Cursor::new(png)).read_info()?;
    Ok(reader.info().size())
}

/// Reads a .png as Chrome, Unity or [`write`] makes it.
pub(crate) fn read(png: &[u8]) -> Result<Drawn> {
    let mut decoder = png::Decoder::new(Cursor::new(png));
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info()?;
    let (width, height) = reader.info().size();
    ensure!(
        u64::from(width) * u64::from(height) <= MAX_PIXELS,
        "a picture of {width}x{height} is too large"
    );
    let size = reader
        .output_buffer_size()
        .context("the picture is too large")?;
    let mut pixels = vec![0; size];
    let info = reader.next_frame(&mut pixels)?;
    ensure!(
        info.color_type == png::ColorType::Rgba,
        "it is a picture without colours"
    );
    pixels.truncate(info.buffer_size());
    Ok(Drawn {
        width: info.width,
        height: info.height,
        pixels,
    })
}
