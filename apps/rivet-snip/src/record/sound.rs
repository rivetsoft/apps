//! The recorded sound, made into one track as long as the picture. rivet-capture writes each
//! source to its own WAV while the screen records; both stop together, so the sound's extra
//! length is at its start.

use std::io::{self, Read};
use std::path::{Path, PathBuf};

use rivet_capture::wav::Writer;

/// Mix `sources` (16-bit WAVs of one format) into `out`, keeping the last `seconds` of each.
pub fn mix(sources: &[PathBuf], seconds: f64, out: &Path) -> io::Result<()> {
    let mut tracks = Vec::new();
    let mut format = (48_000u32, 2u16);
    for path in sources {
        let mut h = [0u8; 44];
        let mut bytes = Vec::new();
        let mut f = std::fs::File::open(path)?;
        f.read_exact(&mut h)?;
        f.read_to_end(&mut bytes)?;
        format = (u32::from_le_bytes([h[24], h[25], h[26], h[27]]), u16::from_le_bytes([h[22], h[23]]).max(1));
        tracks.push(bytes);
    }
    let frame = 2 * format.1 as usize;
    let keep = (seconds.max(0.0) * format.0 as f64) as usize * frame;
    let mut mixed = vec![0i32; keep / 2];
    for t in &tracks {
        let t = &t[..t.len() - t.len() % frame];
        // A source that started late is silent at the start.
        let take = t.len().min(keep);
        let at = (keep - take) / 2;
        for (sum, s) in mixed[at..].iter_mut().zip(t[t.len() - take..].as_chunks::<2>().0) {
            *sum += i16::from_le_bytes(*s) as i32;
        }
    }
    let pcm: Vec<u8> = mixed.iter().flat_map(|v| (*v).clamp(i16::MIN as i32, i16::MAX as i32).to_le_bytes()[..2].to_vec()).collect();
    let mut writer = Writer::create_with(out, format.0, format.1)?;
    writer.write(&pcm)?;
    writer.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(path: &Path, samples: &[i16]) {
        let mut w = Writer::create_with(path, 10, 1).unwrap();
        w.write(&samples.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        w.finish().unwrap();
    }

    #[test]
    fn two_sources_end_together() {
        let dir = std::env::temp_dir().join(format!("rivet-snip-mix-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b, out) = (dir.join("a.wav"), dir.join("b.wav"), dir.join("out.wav"));
        // Ten samples a second: half a second is five.
        wav(&a, &[9, 9, 1, 2, 3, 4, 30000]);
        wav(&b, &[100, 30000]);
        mix(&[a, b], 0.5, &out).unwrap();
        let bytes = std::fs::read(&out).unwrap();
        let got: Vec<i16> = bytes[44..].as_chunks::<2>().0.iter().map(|s| i16::from_le_bytes(*s)).collect();
        assert_eq!(got, [1, 2, 3, 104, i16::MAX]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
