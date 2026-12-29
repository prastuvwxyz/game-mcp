//! Reads a recording, whatever it is, and writes a .wav.

use std::{
    fs::File,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use symphonia::core::{
    codecs::audio::AudioDecoderOptions,
    errors::Error,
    formats::{FormatOptions, TrackType, probe::Hint},
    io::MediaSourceStream,
    meta::MetadataOptions,
};

use crate::domain::sound::{RATE, to_our_rate};

/// The endings that [`read`] understands.
const KINDS: [&str; 4] = ["wav", "ogg", "mp3", "flac"];
/// Ten minutes: hours of sound would fill the memory.
const MOST_SECONDS: usize = 600;

/// All channels mixed into one, with our number of samples in a second.
pub fn read(file: &Path) -> Result<Vec<f32>> {
    let about = || format!("could not read {}", file.display());
    // A pipe would never end.
    ensure!(file.is_file(), "{} is not a file", file.display());
    let source = MediaSourceStream::new(
        Box::new(File::open(file).with_context(about)?),
        Default::default(),
    );
    let mut hint = Hint::new();
    if let Some(kind) = file.extension().and_then(|it| it.to_str()) {
        hint.with_extension(kind);
    }
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            source,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .with_context(|| format!("{}; it must be .wav, .ogg, .mp3 or .flac", about()))?;
    let track = format
        .default_track(TrackType::Audio)
        .context("it holds no sound")
        .with_context(about)?;
    let id = track.id;
    let mut decoder = track
        .codec_params
        .as_ref()
        .and_then(|it| it.audio())
        .context("it does not say how it is packed")
        .and_then(|how| {
            Ok(symphonia::default::get_codecs()
                .make_audio_decoder(how, &AudioDecoderOptions::default())?)
        })
        .with_context(about)?;
    let (mut samples, mut rate, mut part) = (Vec::new(), RATE, Vec::<f32>::new());
    // A loop: each piece may be broken, and the last one ends it.
    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            // Another song in the same file is left out.
            Ok(None) | Err(Error::ResetRequired) => break,
            // A recording that was cut off still has its beginning.
            Err(Error::IoError(_)) if !samples.is_empty() => break,
            Err(error) => return Err(error).with_context(about),
        };
        if packet.track_id != id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(Error::DecodeError(_)) => continue,
            Err(error) => return Err(error).with_context(about),
        };
        rate = decoded.spec().rate();
        let channels = decoded.spec().channels().count().max(1);
        part.resize(decoded.samples_interleaved(), 0.0);
        decoded.copy_to_slice_interleaved(&mut part);
        samples.extend(
            part.chunks_exact(channels)
                .map(|it| it.iter().sum::<f32>() / channels as f32)
                // A damaged file may hold what is no number, and it would spread.
                .map(|it| if it.is_finite() { it } else { 0.0 }),
        );
        ensure!(
            samples.len() <= MOST_SECONDS * rate as usize,
            "{} is longer than ten minutes",
            file.display()
        );
    }
    Ok(to_our_rate(samples, rate))
}

/// By its ending.
pub fn is_recording(file: &Path) -> bool {
    file.extension()
        .and_then(|kind| kind.to_str())
        .is_some_and(|kind| KINDS.iter().any(|known| kind.eq_ignore_ascii_case(known)))
}

/// Every recording that is meant: a folder stands for the ones in it, sorted by name.
pub fn listed(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    // A loop, not a map: a folder may be missing, and gives many.
    for path in paths {
        if !path.is_dir() {
            files.push(path.clone());
            continue;
        }
        let mut inside = path
            .read_dir()
            .with_context(|| format!("could not read {}", path.display()))?
            .flatten()
            .map(|entry| entry.path())
            .filter(|it| is_recording(it))
            .collect::<Vec<_>>();
        inside.sort();
        files.extend(inside);
    }
    ensure!(!files.is_empty(), "no recordings there");
    Ok(files)
}

/// 16 bit. `channels`: one, or left and right, equally long.
pub fn wav(channels: &[&[f32]]) -> Vec<u8> {
    let count = channels.len() as u32;
    let samples = channels.first().map_or(0, |it| it.len());
    let long = samples as u32 * count * 2;
    let head = [
        &b"RIFF"[..],
        &(36 + long).to_le_bytes(),
        b"WAVEfmt ",
        &16_u32.to_le_bytes(),
        &1_u16.to_le_bytes(),
        &(count as u16).to_le_bytes(),
        &RATE.to_le_bytes(),
        &(RATE * count * 2).to_le_bytes(),
        &(count as u16 * 2).to_le_bytes(),
        &16_u16.to_le_bytes(),
        b"data",
        &long.to_le_bytes(),
    ]
    .concat();
    head.into_iter()
        .chain(
            (0..samples)
                .flat_map(|i| channels.iter().map(move |it| it[i]))
                .flat_map(|it| ((it.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes()),
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn what_was_written_is_read_again() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a.wav");
        let samples = [0.0, 0.5, -0.5, 1.0];
        fs::write(&file, wav(&[&samples])).unwrap();
        let again = read(&file).unwrap();
        assert_eq!(again.len(), samples.len());
        assert!(
            samples
                .iter()
                .zip(&again)
                .all(|(a, b)| (a - b).abs() < 0.001)
        );
    }

    #[test]
    fn a_broken_file_is_refused_and_named() {
        let folder = tempfile::tempdir().unwrap();
        for (i, bytes) in [&b""[..], b"not a sound at all", b"RIFF    WAVE"]
            .iter()
            .enumerate()
        {
            let file = folder.path().join(format!("{i}.wav"));
            fs::write(&file, bytes).unwrap();
            let error = format!("{:#}", read(&file).unwrap_err());
            assert!(error.contains(&format!("{i}.wav")), "{error}");
        }
        assert!(read(folder.path()).is_err());
        assert!(listed(&[folder.path().join("none")]).is_ok_and(|it| read(&it[0]).is_err()));
    }

    #[test]
    fn what_is_no_number_is_silence() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a.wav");
        // The same head, but for samples of 32 bits with a point.
        let mut bytes = wav(&[&[0.0; 8]]);
        bytes[20..22].copy_from_slice(&3_u16.to_le_bytes());
        bytes[28..32].copy_from_slice(&(RATE * 4).to_le_bytes());
        bytes[32..34].copy_from_slice(&4_u16.to_le_bytes());
        bytes[34..36].copy_from_slice(&32_u16.to_le_bytes());
        for (i, it) in [0.5, f32::NAN, f32::INFINITY, 0.25].iter().enumerate() {
            bytes[44 + i * 4..48 + i * 4].copy_from_slice(&it.to_le_bytes());
        }
        fs::write(&file, bytes).unwrap();
        assert_eq!(read(&file).unwrap(), [0.5, 0.0, 0.0, 0.25]);
    }

    #[test]
    fn a_folder_stands_for_its_recordings() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["b.OGG", "a.wav", "notes.txt"] {
            fs::write(folder.path().join(name), "").unwrap();
        }
        let names = listed(&[folder.path().to_owned()]).unwrap();
        assert_eq!(
            names,
            [folder.path().join("a.wav"), folder.path().join("b.OGG")]
        );
    }
}
