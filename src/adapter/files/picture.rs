//! Writes a picture that was drawn here.

use std::{fs, io::BufWriter, path::Path};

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
    let about = || format!("could not write {}", file.display());
    let mut encoder = png::Encoder::new(
        BufWriter::new(fs::File::create(file).with_context(about)?),
        picture.width,
        picture.height,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| {
            writer.write_image_data(&picture.pixels)?;
            writer.finish()
        })
        .with_context(about)
}
