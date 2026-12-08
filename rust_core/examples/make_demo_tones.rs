//! Writes a few short sine-tone WAV files to try the scanner and the CLI on.
//!
//! ```text
//! cargo run --example make_demo_tones -- <out_dir>
//! ```
//!
//! The files are generated tones (16-bit mono PCM, 22050 Hz), so they are safe to
//! share and to show in the README. Three carry RIFF LIST/INFO tags (title,
//! artist, album); `மல்லி.wav` has none, to show the file-name fallback.

use std::f64::consts::TAU;
use std::fs;
use std::path::PathBuf;

const SAMPLE_RATE: u32 = 22_050;
const ARTIST: &str = "IsaiKalam Demo";
const ALBUM: &str = "Demo Tones";

/// One demo file.
struct Tone {
    file_name: &'static str,
    /// `None` writes no tags at all.
    title: Option<&'static str>,
    frequency_hz: f64,
    seconds: u32,
}

const TONES: [Tone; 4] = [
    Tone {
        file_name: "mazhai.wav",
        title: Some("Mazhai (demo tone)"),
        frequency_hz: 440.0,
        seconds: 3,
    },
    Tone {
        file_name: "thendral.wav",
        title: Some("Thendral (demo tone)"),
        frequency_hz: 523.25,
        seconds: 2,
    },
    Tone {
        file_name: "nila.wav",
        title: Some("Nila (demo tone)"),
        frequency_hz: 659.25,
        seconds: 4,
    },
    Tone {
        file_name: "மல்லி.wav",
        title: None,
        frequency_hz: 392.0,
        seconds: 2,
    },
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: cargo run --example make_demo_tones -- <out_dir>")?;
    fs::create_dir_all(&out_dir)?;

    for tone in &TONES {
        let tags: Vec<(&[u8; 4], &str)> = match tone.title {
            Some(title) => vec![(b"INAM", title), (b"IART", ARTIST), (b"IPRD", ALBUM)],
            None => Vec::new(),
        };
        let samples = sine_samples(tone.frequency_hz, tone.seconds);
        let path = out_dir.join(tone.file_name);
        fs::write(&path, wav_bytes(&samples, &tags))?;
        println!("Wrote {} ({} s)", path.display(), tone.seconds);
    }
    Ok(())
}

/// A sine tone with short fades so it starts and stops without a click.
fn sine_samples(frequency_hz: f64, seconds: u32) -> Vec<i16> {
    let count = SAMPLE_RATE * seconds;
    let fade = f64::from(SAMPLE_RATE) * 0.02;
    (0..count)
        .map(|n| {
            let t = f64::from(n) / f64::from(SAMPLE_RATE);
            let edge = f64::from(n.min(count - 1 - n));
            let envelope = (edge / fade).min(1.0);
            let value = 0.3 * envelope * (TAU * frequency_hz * t).sin();
            (value * f64::from(i16::MAX)) as i16
        })
        .collect()
}

/// A 16-bit mono PCM WAV file, with a LIST/INFO chunk when `tags` is not empty.
fn wav_bytes(samples: &[i16], tags: &[(&[u8; 4], &str)]) -> Vec<u8> {
    let mut fmt = Vec::with_capacity(16);
    fmt.extend_from_slice(&1u16.to_le_bytes()); // PCM
    fmt.extend_from_slice(&1u16.to_le_bytes()); // mono
    fmt.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    fmt.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    fmt.extend_from_slice(&2u16.to_le_bytes()); // block align
    fmt.extend_from_slice(&16u16.to_le_bytes()); // bits per sample

    let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();

    let mut body = b"WAVE".to_vec();
    push_chunk(&mut body, b"fmt ", &fmt);
    if !tags.is_empty() {
        let mut info = b"INFO".to_vec();
        for (id, text) in tags {
            let mut value = text.as_bytes().to_vec();
            value.push(0); // null-terminated
            push_chunk(&mut info, id, &value);
        }
        push_chunk(&mut body, b"LIST", &info);
    }
    push_chunk(&mut body, b"data", &data);

    let mut file = b"RIFF".to_vec();
    file.extend_from_slice(&chunk_len(&body).to_le_bytes());
    file.extend_from_slice(&body);
    file
}

/// Appends a RIFF chunk, padded to an even length.
fn push_chunk(out: &mut Vec<u8>, id: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(id);
    out.extend_from_slice(&chunk_len(payload).to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len() % 2 == 1 {
        out.push(0);
    }
}

fn chunk_len(bytes: &[u8]) -> u32 {
    u32::try_from(bytes.len()).expect("demo chunks are far below 4 GiB")
}
