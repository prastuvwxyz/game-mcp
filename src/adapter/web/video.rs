//! A short video of a game, as an animated WebP: every browser and GitHub show it, and Chrome makes the
//! pictures, so nothing else is needed.
//!
//! The game is stopped while a picture is taken. So the video runs smoothly, however slowly it was drawn.

use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use headless_chrome::protocol::cdp::Page;

use super::WebGame;
use crate::domain::report::{Format, Shot};

/// A picture every so many steps: 20 in a second.
pub(super) const EVERY: u32 = 3;
/// 30 seconds.
const MOST_PICTURES: usize = 600;
/// Larger ones are made smaller.
const MOST_WIDTH: f64 = 640.0;
const QUALITY: u32 = 70;

/// A video that is being taken.
pub(super) struct Video {
    name: String,
    /// Each picture, and how many steps it is shown.
    pictures: Vec<(Vec<u8>, u32)>,
    /// Steps since the last one.
    steps: u32,
}

impl WebGame {
    pub(super) fn start_video(&self, name: &str) -> Result<()> {
        ensure!(
            self.video.borrow().is_none(),
            "a video is being taken; end it with video:end"
        );
        let first = (self.small_picture()?, 0);
        *self.video.borrow_mut() = Some(Video {
            name: name.to_owned(),
            pictures: vec![first],
            steps: 0,
        });
        Ok(())
    }

    /// To be called after the game was moved so many steps. It need not be drawn.
    pub(super) fn film(&self, steps: u32) -> Result<()> {
        let mut video = self.video.borrow_mut();
        let Some(video) = video.as_mut() else {
            return Ok(());
        };
        video.steps += steps;
        if video.steps < EVERY {
            return Ok(());
        }
        ensure!(
            video.pictures.len() < MOST_PICTURES,
            "a video is 30 seconds at most; start it later, or end it with video:end"
        );
        if let Some((_, shown)) = video.pictures.last_mut() {
            *shown = std::mem::take(&mut video.steps);
        }
        self.redraw()?;
        video.pictures.push((self.small_picture()?, EVERY));
        Ok(())
    }

    /// The video as a file, when one was being taken.
    pub(super) fn end_video(&self) -> Result<Option<Shot>> {
        let Some(video) = self.video.take() else {
            return Ok(None);
        };
        Ok(Some(Shot {
            name: video.name,
            format: Format::WebP,
            bytes: animated(&video.pictures)?,
        }))
    }

    fn small_picture(&self) -> Result<Vec<u8>> {
        let size = self.evaluate("[innerWidth, innerHeight]")?;
        let side = |i: usize| size[i].as_f64().context("the page has no size");
        let (width, height) = (side(0)?, side(1)?);
        let picture = self.page.call(Page::CaptureScreenshot {
            format: Some(Page::CaptureScreenshotFormatOption::Webp),
            quality: Some(QUALITY),
            clip: Some(Page::Viewport {
                x: 0.0,
                y: 0.0,
                width,
                height,
                scale: (MOST_WIDTH / width).min(1.0),
            }),
            from_surface: Some(true),
            capture_beyond_viewport: None,
            optimize_for_speed: None,
        })?;
        Ok(BASE64_STANDARD.decode(picture.data)?)
    }
}

/// Puts pictures one after another, as in <https://developers.google.com/speed/webp/docs/riff_container>.
fn animated(pictures: &[(Vec<u8>, u32)]) -> Result<Vec<u8>> {
    let mut frames = Vec::new();
    let (mut wide, mut high) = (1, 1);
    // A loop, not a map: each picture may be broken.
    for (picture, steps) in pictures {
        let (image, (width, height)) = image(picture)?;
        (wide, high) = (wide.max(width), high.max(height));
        let mut frame = vec![0; 6]; // it starts in the corner
        frame.extend(three_bytes(width - 1));
        frame.extend(three_bytes(height - 1));
        frame.extend(three_bytes(steps * 1000 / 60));
        frame.push(0b10); // it covers what was there
        frame.extend(image);
        frames.extend(chunk(*b"ANMF", &frame)?);
    }
    let mut about = vec![0b10, 0, 0, 0]; // it is an animation
    about.extend(three_bytes(wide - 1));
    about.extend(three_bytes(high - 1));
    let body = [
        b"WEBP".to_vec(),
        chunk(*b"VP8X", &about)?,
        chunk(*b"ANIM", &[0; 6])?, // for ever
        frames,
    ]
    .concat();
    chunk(*b"RIFF", &body)
}

/// The part of a WebP that holds the image, with its head, and its size.
fn image(webp: &[u8]) -> Result<(&[u8], (u32, u32))> {
    let mut rest = webp.get(12..).context("Chrome gave no WebP")?;
    while let Some((head, after)) = rest.split_at_checked(8) {
        let length = u32::from_le_bytes(head[4..].try_into()?) as usize;
        let whole = 8 + length + length % 2;
        if &head[..4] == b"VP8 " {
            let size = after.get(6..10).context("the picture is cut off")?;
            let side = |i: usize| u32::from(u16::from_le_bytes([size[i], size[i + 1]]) & 0x3FFF);
            let image = rest.get(..whole).context("the picture is cut off")?;
            return Ok((image, (side(0), side(2))));
        }
        rest = rest.get(whole..).unwrap_or_default();
    }
    bail!("Chrome gave a WebP of another kind")
}

fn chunk(name: [u8; 4], data: &[u8]) -> Result<Vec<u8>> {
    let length = u32::try_from(data.len()).context("the video is too large")?;
    let mut chunk = [&name[..], &length.to_le_bytes(), data].concat();
    if data.len() % 2 == 1 {
        chunk.push(0);
    }
    Ok(chunk)
}

fn three_bytes(number: u32) -> [u8; 3] {
    let [a, b, c, _] = number.to_le_bytes();
    [a, b, c]
}
