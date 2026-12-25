//! The recorded sound, made into one track as long as the picture. rivet-capture writes each
//! source to its own WAV while the screen records; both stop together, so the sound's extra
//! length is at its start.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use rivet_capture::wav::Writer;

/// How much is mixed at a time: a recording an hour long never sits in memory whole.
const CHUNK: u64 = 64 * 1024;

/// One source, read from where its kept part starts.
struct Input {
    file: BufReader<File>,
    /// Bytes of silence before it: a source that started late.
    lead: u64,
}

/// Mix `sources` (16-bit WAVs of one format) into `out`, keeping the last `seconds` of each.
pub fn mix(sources: &[PathBuf], seconds: f64, out: &Path) -> io::Result<()> {
    let mut format = (48_000u32, 2u16);
    let mut opened = Vec::new();
    for path in sources {
        let mut file = File::open(path)?;
        let mut h = [0u8; 44];
        file.read_exact(&mut h)?;
        format = (u32::from_le_bytes([h[24], h[25], h[26], h[27]]), u16::from_le_bytes([h[22], h[23]]).max(1));
        // The file's length, not its header: a track cut short still has what it wrote.
        let data = file.metadata()?.len().saturating_sub(44);
        opened.push((file, data));
    }
    let frame = 2 * format.1 as u64;
    let keep = (seconds.max(0.0) * format.0 as f64) as u64 * frame;
    let mut inputs = Vec::new();
    for (mut file, data) in opened {
        let data = data - data % frame;
        let skip = data.saturating_sub(keep);
        file.seek(SeekFrom::Start(44 + skip))?;
        inputs.push(Input { file: BufReader::new(file), lead: keep - (data - skip) });
    }
    let mut writer = Writer::create_with(out, format.0, format.1)?;
    let mut bytes = vec![0u8; CHUNK as usize];
    let mut pos = 0u64;
    while pos < keep {
        let n = CHUNK.min(keep - pos);
        let mut sum = vec![0i32; n as usize / 2];
        for input in &mut inputs {
            let from = input.lead.max(pos);
            if from >= pos + n {
                continue;
            }
            let at = (from - pos) as usize;
            let part = &mut bytes[..(pos + n - from) as usize];
            read_or_silence(&mut input.file, part)?;
            for (s, b) in sum[at / 2..].iter_mut().zip(part.as_chunks::<2>().0) {
                *s += i16::from_le_bytes(*b) as i32;
            }
        }
        let pcm: Vec<u8> = sum.iter().flat_map(|v| ((*v).clamp(i16::MIN as i32, i16::MAX as i32) as i16).to_le_bytes()).collect();
        writer.write(&pcm)?;
        pos += n;
    }
    writer.finish()
}

/// Fill `buf` from `r`, with silence past its end.
fn read_or_silence(r: &mut impl Read, buf: &mut [u8]) -> io::Result<()> {
    let mut got = 0;
    while got < buf.len() {
        match r.read(&mut buf[got..])? {
            0 => break,
            n => got += n,
        }
    }
    buf[got..].fill(0);
    Ok(())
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
